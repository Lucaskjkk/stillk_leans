use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RepoProvider {
    Github,
    Bitbucket,
    Gitlab,
}

impl RepoProvider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Bitbucket => "bitbucket",
            Self::Gitlab => "gitlab",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteRepo {
    pub id: String,
    pub provider: String,
    pub url: String,
    pub owner: String,
    pub name: String,
}

pub fn detect_repo_provider(url: &str) -> Option<RepoProvider> {
    let trimmed = url.trim().to_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.contains("github.com") || trimmed.starts_with("gh:") {
        return Some(RepoProvider::Github);
    }
    if trimmed.contains("bitbucket.org") || trimmed.contains("bitbucket.com") {
        return Some(RepoProvider::Bitbucket);
    }
    if trimmed.contains("gitlab.com") || trimmed.contains("gitlab.") {
        return Some(RepoProvider::Gitlab);
    }
    if trimmed.contains("atlassian.net") {
        return Some(RepoProvider::Bitbucket);
    }
    None
}

pub fn parse_remote_repo(url: &str) -> Option<RemoteRepo> {
    let trimmed = url.trim().trim_end_matches(".git");
    if trimmed.is_empty() {
        return None;
    }
    let provider = detect_repo_provider(trimmed)?;

    let mut normalized = trimmed.to_string();
    if let Some(rest) = normalized.strip_prefix("git@") {
        if let Some((host, path)) = rest.split_once(':') {
            normalized = format!("https://{host}/{path}");
            normalized = normalized.trim_end_matches(".git").to_string();
        }
    }
    if let Some(rest) = normalized.strip_prefix("gh:") {
        normalized = format!("https://github.com/{rest}");
    }

    let with_scheme = if normalized.starts_with("http://") || normalized.starts_with("https://") {
        normalized
    } else {
        format!("https://{normalized}")
    };

    let without_scheme = with_scheme
        .strip_prefix("https://")
        .or_else(|| with_scheme.strip_prefix("http://"))?;
    let (host_and_path, _) = without_scheme
        .split_once('?')
        .unwrap_or((without_scheme, ""));
    let (host_and_path, _) = host_and_path
        .split_once('#')
        .unwrap_or((host_and_path, ""));
    let mut parts = host_and_path.split('/').filter(|p| !p.is_empty());
    let host = parts.next()?;
    let owner = parts.next()?.to_string();
    let name = parts.next()?.to_string();
    if owner.is_empty() || name.is_empty() {
        return None;
    }

    let canonical = format!("https://{host}/{owner}/{name}");

    Some(RemoteRepo {
        id: format!("{}:{}/{}", provider.as_str(), owner, name),
        provider: provider.as_str().to_string(),
        url: canonical,
        owner,
        name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_https() {
        let repo = parse_remote_repo("https://github.com/acme/widget.git").unwrap();
        assert_eq!(repo.id, "github:acme/widget");
        assert_eq!(repo.provider, "github");
        assert_eq!(repo.url, "https://github.com/acme/widget");
        assert_eq!(repo.owner, "acme");
        assert_eq!(repo.name, "widget");
    }

    #[test]
    fn parses_bitbucket_and_gitlab() {
        assert_eq!(
            detect_repo_provider("https://bitbucket.org/team/app"),
            Some(RepoProvider::Bitbucket)
        );
        assert_eq!(
            detect_repo_provider("https://gitlab.com/team/app"),
            Some(RepoProvider::Gitlab)
        );
        let bb = parse_remote_repo("https://bitbucket.org/team/app").unwrap();
        assert_eq!(bb.owner, "team");
        assert_eq!(bb.provider, "bitbucket");
    }

    #[test]
    fn parses_ssh_and_gh_shortcut() {
        let ssh = parse_remote_repo("git@github.com:acme/widget.git").unwrap();
        assert_eq!(ssh.id, "github:acme/widget");
        let gh = parse_remote_repo("gh:acme/widget").unwrap();
        assert_eq!(gh.url, "https://github.com/acme/widget");
    }

    #[test]
    fn rejects_unknown_hosts() {
        assert!(parse_remote_repo("https://example.com/acme/widget").is_none());
    }
}
