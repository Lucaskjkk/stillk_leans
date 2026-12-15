use std::path::{Component, Path, PathBuf};

/// Normalize and reject unsafe project roots before handing them to the engine.
pub fn sanitize_project_root(root_path: &str) -> Result<PathBuf, String> {
    let trimmed = root_path.trim();
    if trimmed.is_empty() {
        return Err("caminho do projeto é obrigatório".into());
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err("caminho do projeto deve ser absoluto".into());
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("caminho do projeto inválido".into());
    }
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("caminho inacessível: {e}"))?;
    if !canonical.is_dir() {
        return Err("caminho do projeto precisa ser um diretório".into());
    }
    // Extra guard: refuse obvious system roots
    if is_dangerous_root(&canonical) {
        return Err("caminho do projeto não permitido".into());
    }
    Ok(canonical)
}

fn is_dangerous_root(path: &Path) -> bool {
    let s = path.to_string_lossy();
    matches!(
        s.as_ref(),
        "/" | "/etc" | "/usr" | "/bin" | "/sbin" | "/System" | "/Windows" | "C:\\" | "C:\\Windows"
    ) || s == "/root"
        || s.starts_with("/etc/")
        || s.starts_with("/usr/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn rejects_empty_and_relative() {
        assert!(sanitize_project_root("").is_err());
        assert!(sanitize_project_root("./src").is_err());
        assert!(sanitize_project_root("../secret").is_err());
    }

    #[test]
    fn accepts_existing_temp_dir() {
        let dir = std::env::temp_dir().join(format!("stillk-path-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let ok = sanitize_project_root(dir.to_str().unwrap()).unwrap();
        assert!(ok.is_dir());
        let _ = fs::remove_dir_all(&dir);
    }
}
