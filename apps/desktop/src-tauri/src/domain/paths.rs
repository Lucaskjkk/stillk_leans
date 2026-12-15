use std::path::{Component, Path, PathBuf};

/// Validate a project root and return a stable, user-facing absolute path for storage.
/// Does not keep Windows verbatim (`\\?\`) prefixes that break path identity.
pub fn normalize_project_root(root_path: &str) -> Result<String, String> {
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
    if is_dangerous_root(&path) || is_dangerous_root(&canonical) {
        return Err("caminho do projeto não permitido".into());
    }
    Ok(strip_verbatim_prefix(&canonical)
        .to_string_lossy()
        .into_owned())
}

/// Resolve an existing project root for engine execution.
pub fn resolve_project_root(root_path: &str) -> Result<PathBuf, String> {
    let normalized = normalize_project_root(root_path)?;
    PathBuf::from(normalized)
        .canonicalize()
        .map_err(|e| format!("caminho inacessível: {e}"))
        .map(|p| strip_verbatim_prefix(&p))
}

fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    // canonicalize() on Windows may yield \\?\C:\... or \\?\UNC\server\share\...
    if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

fn is_dangerous_root(path: &Path) -> bool {
    let s = strip_verbatim_prefix(path)
        .to_string_lossy()
        .replace('\\', "/");
    let lowered = s.to_ascii_lowercase();
    matches!(
        lowered.as_str(),
        "/" | "/etc"
            | "/private/etc"
            | "/usr"
            | "/bin"
            | "/sbin"
            | "/system"
            | "/windows"
            | "/root"
            | "c:/"
            | "c:/windows"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn rejects_empty_and_relative() {
        assert!(normalize_project_root("").is_err());
        assert!(normalize_project_root("./src").is_err());
        assert!(normalize_project_root("../secret").is_err());
    }

    #[test]
    fn accepts_existing_temp_dir() {
        let dir = std::env::temp_dir().join(format!("stillk-path-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let ok = normalize_project_root(dir.to_str().unwrap()).unwrap();
        assert!(PathBuf::from(&ok).is_absolute());
        assert!(!ok.starts_with(r"\\?\"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn allows_usr_local_style_prefix_check() {
        // Prefix alone must not mark a path dangerous; only exact system roots.
        assert!(!is_dangerous_root(Path::new("/usr/local/src/app")));
        assert!(is_dangerous_root(Path::new("/usr")));
        assert!(is_dangerous_root(Path::new("/private/etc")));
    }

    #[test]
    fn strip_verbatim_handles_drive_and_unc() {
        let drive = strip_verbatim_prefix(Path::new(r"\\?\C:\Users\dev\app"));
        assert_eq!(drive, PathBuf::from(r"C:\Users\dev\app"));
        let unc = strip_verbatim_prefix(Path::new(r"\\?\UNC\fileserver\share\repo"));
        assert_eq!(unc, PathBuf::from(r"\\fileserver\share\repo"));
        let plain = strip_verbatim_prefix(Path::new("/tmp/app"));
        assert_eq!(plain, PathBuf::from("/tmp/app"));
    }
}
