//! Spawns the Python analysis engine and speaks JSON-RPC over stdio.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct EnginePingResult {
    pub message: String,
    pub engine_version: String,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

fn engine_command() -> (String, Vec<String>) {
    if let Ok(bin) = std::env::var("STILLK_ENGINE_BIN") {
        return (bin, vec!["rpc".to_string()]);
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

/// Send a single JSON-RPC request to a freshly spawned engine process.
pub fn rpc_call(method: &str, params: Value, timeout: Duration) -> Result<Value, String> {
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
        // Analysis payloads are one NDJSON line; may be large.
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

pub fn ping(message: &str) -> Result<EnginePingResult, String> {
    let result = rpc_call(
        "ping",
        json!({ "message": message }),
        Duration::from_secs(30),
    )?;
    serde_json::from_value(result).map_err(|e| format!("ping result decode failed: {e}"))
}

pub fn analyze_project(
    root_path: &str,
    postgres_dsn: Option<String>,
    postgres_schema: Option<String>,
) -> Result<Value, String> {
    let mut params = json!({ "root_path": root_path });
    if let Some(dsn) = postgres_dsn {
        params["postgres_dsn"] = Value::String(dsn);
    }
    if let Some(schema) = postgres_schema {
        params["postgres_schema"] = Value::String(schema);
    }
    rpc_call("analyze_project", params, Duration::from_secs(300))
}

pub fn impact_query(
    root_path: &str,
    target_qualified_name: &str,
    change_kind: &str,
    analysis: Option<Value>,
) -> Result<Value, String> {
    let mut params = json!({
        "root_path": root_path,
        "target_qualified_name": target_qualified_name,
        "change_kind": change_kind,
    });
    if let Some(analysis) = analysis {
        params["analysis"] = analysis;
    }
    rpc_call("impact_query", params, Duration::from_secs(180))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_root_points_at_workspace() {
        let root = repo_root();
        assert!(
            root.join("engine").exists() || root.join("pnpm-workspace.yaml").exists(),
            "expected monorepo markers under {root:?}"
        );
    }
}
