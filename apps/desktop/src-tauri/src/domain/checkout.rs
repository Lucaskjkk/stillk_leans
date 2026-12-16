//! Shallow checkout of a connected remote. The user never picks a folder.

use super::repo::parse_remote_repo;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn checkout_dest(base: &Path, url: &str) -> Result<PathBuf, String> {
    let repo = parse_remote_repo(url).ok_or_else(|| "repositório remoto inválido".to_string())?;
    for part in [&repo.provider, &repo.owner, &repo.name] {
        if part.is_empty() || part.contains("..") || part.contains('/') || part.contains('\\') {
            return Err("nome de repositório inválido".into());
        }
    }
    Ok(base.join(&repo.provider).join(&repo.owner).join(&repo.name))
}

pub fn ensure_remote_checkout(base: &Path, url: &str) -> Result<PathBuf, String> {
    let repo = parse_remote_repo(url).ok_or_else(|| "repositório remoto inválido".to_string())?;
    let dest = checkout_dest(base, &repo.url)?;
    if dest.join(".git").is_dir() {
        let _ = git(&[
            "-C",
            dest.to_str().ok_or("caminho de checkout inválido")?,
            "pull",
            "--ff-only",
            "--depth",
            "1",
        ]);
        return Ok(dest);
    }
    if dest.exists() {
        std::fs::remove_dir_all(&dest).map_err(|e| format!("limpar checkout: {e}"))?;
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("criar checkout: {e}"))?;
    }
    let dest_str = dest
        .to_str()
        .ok_or("caminho de checkout inválido")?
        .to_string();
    let status = git(&["clone", "--depth", "1", "--", &repo.url, &dest_str])?;
    if !status {
        let _ = std::fs::remove_dir_all(&dest);
        return Err(format!(
            "não foi possível clonar {}. Confira se o repositório é público e se o git está instalado.",
            repo.url
        ));
    }
    Ok(dest)
}

fn git(args: &[&str]) -> Result<bool, String> {
    let output = Command::new("git")
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(args)
        .output()
        .map_err(|e| format!("git não encontrado: {e}"))?;
    Ok(output.status.success())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn dest_follows_provider_owner_name() {
        let dest = checkout_dest(
            Path::new("/tmp/stillk"),
            "https://github.com/acme/widget.git",
        )
        .unwrap();
        assert_eq!(dest, PathBuf::from("/tmp/stillk/github/acme/widget"));
    }

    #[test]
    fn rejects_non_remote() {
        assert!(checkout_dest(Path::new("/tmp"), "/tmp/local").is_err());
    }

    #[test]
    fn clones_local_repository() {
        let root = std::env::temp_dir().join(format!("stillk-checkout-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let src = root.join("src");
        fs::create_dir_all(&src).unwrap();
        assert!(Command::new("git")
            .args(["init"])
            .current_dir(&src)
            .status()
            .unwrap()
            .success());
        fs::write(src.join("hello.txt"), "hi").unwrap();
        assert!(Command::new("git")
            .args(["add", "hello.txt"])
            .current_dir(&src)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("git")
            .args([
                "-c",
                "user.email=t@t",
                "-c",
                "user.name=t",
                "commit",
                "-m",
                "init"
            ])
            .current_dir(&src)
            .status()
            .unwrap()
            .success());
        let dest = root.join("dest");
        let status = git(&[
            "clone",
            "--depth",
            "1",
            "--",
            src.to_str().unwrap(),
            dest.to_str().unwrap(),
        ])
        .unwrap();
        assert!(status);
        assert!(dest.join("hello.txt").is_file());
        let _ = fs::remove_dir_all(&root);
    }
}
