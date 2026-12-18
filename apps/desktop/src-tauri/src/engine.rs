//! Analysis entrypoints.
//!
//! Project analyze + impact run in-process (Rust). Optional Postgres schema
//! enrichment still uses the Python sidecar when a DSN is provided.

use crate::analyze;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct EnginePingResult {
    pub message: String,
    pub engine_version: String,
}

pub fn ping(message: &str) -> Result<EnginePingResult, String> {
    Ok(EnginePingResult {
        message: message.to_string(),
        engine_version: format!("rust-{}", env!("CARGO_PKG_VERSION")),
    })
}

pub fn analyze_project(
    root_path: &str,
    postgres_dsn: Option<String>,
    postgres_schema: Option<String>,
) -> Result<Value, String> {
    let mut result = analyze::analyze_project(root_path, &[])?;

    if let Some(dsn) = postgres_dsn.filter(|s| !s.trim().is_empty()) {
        // Optional DB enrichment remains on the Python sidecar for now.
        // Surface sidecar failures so a configured DSN is not silently ignored.
        result = rpc_enrich_with_postgres(
            root_path,
            &dsn,
            postgres_schema.as_deref().unwrap_or("public"),
            &result,
        )?;
    }

    Ok(Value::Object(result))
}

pub fn impact_query(
    root_path: &str,
    target_qualified_name: &str,
    change_kind: &str,
    analysis: Option<Value>,
) -> Result<Value, String> {
    let analysis_map = match analysis {
        Some(Value::Object(map)) => Some(map),
        Some(_) => return Err("analysis must be an object".into()),
        None => None,
    };
    let report = analyze::impact_query(
        Some(root_path),
        target_qualified_name,
        change_kind,
        analysis_map,
    )?;
    Ok(Value::Object(report))
}

fn rpc_enrich_with_postgres(
    root_path: &str,
    dsn: &str,
    schema: &str,
    analysis: &Map<String, Value>,
) -> Result<Map<String, Value>, String> {
    // Re-run analyze through Python only for DB linking when DSN is set.
    let params = json!({
        "root_path": root_path,
        "postgres_dsn": dsn,
        "postgres_schema": schema,
    });
    // Prefer merging into the already-computed Rust analysis when possible;
    // for now ask Python for a full analyze+db pass.
    let _ = analysis;
    let result = rpc_call("analyze_project", params, Duration::from_secs(300))?;
    result
        .as_object()
        .cloned()
        .ok_or_else(|| "python enrich result was not an object".into())
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

fn bundled_engine_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    #[cfg(windows)]
    let name = "stillk-engine.exe";
    #[cfg(not(windows))]
    let name = "stillk-engine";

    let next_to_exe = dir.join(name);
    if next_to_exe.is_file() {
        return Some(next_to_exe);
    }

    // Older layouts / resource copies.
    let resources = dir.join("resources").join(name);
    if resources.is_file() {
        return Some(resources);
    }

    None
}

fn engine_command() -> (String, Vec<String>) {
    if let Ok(bin) = std::env::var("STILLK_ENGINE_BIN") {
        return (bin, vec!["rpc".to_string()]);
    }
    if let Some(bundled) = bundled_engine_path() {
        return (
            bundled.to_string_lossy().into_owned(),
            vec!["rpc".to_string()],
        );
    }
    let root = repo_root();
    let engine_dir = root.join("engine");
    (
        "uv".to_string(),
        vec![
            "run".to_string(),
            "--directory".to_string(),
            engine_dir.to_string_lossy().to_string(),
            "stillk-engine".to_string(),
            "rpc".to_string(),
        ],
    )
}

fn rpc_call(method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
    let (program, args) = engine_command();
    let mut child = Command::new(&program)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!(
                "failed to spawn engine (`{} {:?}`): {e}. Set STILLK_ENGINE_BIN or install uv.",
                program, args
            )
        })?;

    let request = json!({
        "jsonrpc": "2.0",
        "id": "1",
        "method": method,
        "params": params,
    });

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "engine stdin unavailable".to_string())?;
        writeln!(stdin, "{request}").map_err(|e| format!("write to engine failed: {e}"))?;
        drop(child.stdin.take());
    }

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "engine stdout unavailable".to_string())?;
    let stderr = child.stderr.take();

    let reader_handle = std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .map_err(|e| format!("read engine stdout failed: {e}"))?;
        Ok::<String, String>(line)
    });

    let line = match reader_handle.join() {
        Ok(Ok(line)) => line,
        Ok(Err(e)) => {
            let _ = child.kill();
            return Err(e);
        }
        Err(_) => {
            let _ = child.kill();
            return Err("engine reader thread panicked".to_string());
        }
    };

    let status = wait_with_timeout(&mut child, timeout)?;
    if !status.success() {
        let err_text = stderr
            .map(|s| std::io::read_to_string(s).unwrap_or_default())
            .unwrap_or_default();
        return Err(format!(
            "engine exited with {status}; stderr: {}",
            err_text.trim()
        ));
    }

    let response: Value =
        serde_json::from_str(line.trim()).map_err(|e| format!("invalid JSON-RPC response: {e}"))?;

    if let Some(err) = response.get("error") {
        return Err(format!("engine JSON-RPC error: {err}"));
    }

    response
        .get("result")
        .cloned()
        .ok_or_else(|| format!("JSON-RPC response missing result: {response}"))
}

fn wait_with_timeout(
    child: &mut std::process::Child,
    timeout: Duration,
) -> Result<std::process::ExitStatus, String> {
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if start.elapsed() < timeout => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("engine timed out after {timeout:?}"));
            }
            Err(e) => return Err(format!("wait failed: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_is_native() {
        let result = ping("hi").unwrap();
        assert!(result.engine_version.starts_with("rust-"));
        assert_eq!(result.message, "hi");
    }
}
