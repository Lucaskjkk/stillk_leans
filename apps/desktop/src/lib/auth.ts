import type { AuthProvider, AuthSession, RemoteRepo } from "./types";

const AUTH_KEY = "stillk.auth.session";
const REPOS_KEY = "stillk.onboarding.repos";

const PROVIDER_LABELS: Record<AuthProvider, string> = {
  google: "Google",
  github: "GitHub",
  bitbucket: "Bitbucket",
  atlassian: "Atlassian / Jira",
  gitlab: "GitLab",
};

export function providerLabel(provider: AuthProvider): string {
  return PROVIDER_LABELS[provider];
}

export function loadAuthSession(): AuthSession | null {
  try {
    const raw = localStorage.getItem(AUTH_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as AuthSession;
    if (!parsed?.provider || !parsed?.displayName) return null;
    return parsed;
  } catch {
    return null;
  }
}

export function saveAuthSession(session: AuthSession): void {
  localStorage.setItem(AUTH_KEY, JSON.stringify(session));
}

export function clearAuthSession(): void {
  localStorage.removeItem(AUTH_KEY);
}

export function loadPendingRepos(): RemoteRepo[] {
  try {
    const raw = localStorage.getItem(REPOS_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as RemoteRepo[];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function savePendingRepos(repos: RemoteRepo[]): void {
  localStorage.setItem(REPOS_KEY, JSON.stringify(repos));
}

export function clearPendingRepos(): void {
  localStorage.removeItem(REPOS_KEY);
}

/** Local-first stub: records the chosen provider until cloud OAuth is wired. */
export function createLocalAuthSession(provider: AuthProvider): AuthSession {
  const label = providerLabel(provider);
  const session: AuthSession = {
    provider,
    displayName: `Dev ${label}`,
    email: `dev@${provider === "atlassian" ? "atlassian" : provider}.local`,
    avatarUrl: null,
    signedInAt: new Date().toISOString(),
  };
  saveAuthSession(session);
  return session;
}

export function detectRepoProvider(
  url: string,
): RemoteRepo["provider"] | null {
  const trimmed = url.trim().toLowerCase();
  if (!trimmed) return null;
  if (trimmed.includes("github.com") || trimmed.startsWith("gh:")) return "github";
  if (trimmed.includes("bitbucket.org") || trimmed.includes("bitbucket.com"))
    return "bitbucket";
  if (trimmed.includes("gitlab.com") || trimmed.includes("gitlab.")) return "gitlab";
  if (trimmed.includes("atlassian.net")) return "bitbucket";
  return null;
}

export function parseRemoteRepo(url: string): RemoteRepo | null {
  const trimmed = url.trim().replace(/\.git$/, "");
  if (!trimmed) return null;

  const provider = detectRepoProvider(trimmed);
  if (!provider) return null;

  let normalized = trimmed;
  if (normalized.startsWith("git@")) {
    normalized = normalized
      .replace(/^git@([^:]+):/, "https://$1/")
      .replace(/\.git$/, "");
  }
  if (normalized.startsWith("gh:")) {
    normalized = `https://github.com/${normalized.slice(3)}`;
  }

  try {
    const parsed = new URL(
      normalized.startsWith("http") ? normalized : `https://${normalized}`,
    );
    const parts = parsed.pathname.split("/").filter(Boolean);
    if (parts.length < 2) return null;
    const owner = parts[0];
    const name = parts[1];
    return {
      id: `${provider}:${owner}/${name}`,
      provider,
      url: parsed.toString().replace(/\/$/, ""),
      owner,
      name,
    };
  } catch {
    return null;
  }
}
