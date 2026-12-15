import type { AuthProvider, AuthSession, RemoteRepo } from "./types";
import {
  clearAuthSession,
  clearPendingRepos,
  createLocalAuthSession,
  detectProvider as detectRepoProvider,
  getAuthSession,
  listPendingRepos,
  parseRemoteRepo,
  saveAuthSession,
  savePendingRepos,
} from "./api";

const AUTH_KEY = "stillk.auth.session";
const REPOS_KEY = "stillk.onboarding.repos";

const PROVIDER_LABELS: Record<AuthProvider, string> = {
  google: "Google",
  github: "GitHub",
  bitbucket: "Bitbucket",
  atlassian: "Atlassian / Jira",
  gitlab: "GitLab",
};

/** UI label only — session/repo logic lives in Rust. */
export function providerLabel(provider: AuthProvider): string {
  return PROVIDER_LABELS[provider];
}

function readLegacyAuth(): AuthSession | null {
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

function readLegacyRepos(): RemoteRepo[] {
  try {
    const raw = localStorage.getItem(REPOS_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as RemoteRepo[];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

/** One-shot import from pre-Rust localStorage into SQLite. */
export async function migrateLegacyOnboarding(): Promise<void> {
  const existingAuth = await getAuthSession();
  const legacyAuth = readLegacyAuth();
  if (!existingAuth && legacyAuth) {
    await saveAuthSession(legacyAuth);
  }

  const existingRepos = await listPendingRepos();
  const legacyRepos = readLegacyRepos();
  if (existingRepos.length === 0 && legacyRepos.length > 0) {
    await savePendingRepos(legacyRepos);
  }

  localStorage.removeItem(AUTH_KEY);
  localStorage.removeItem(REPOS_KEY);
}

export {
  clearAuthSession,
  clearPendingRepos,
  createLocalAuthSession,
  detectRepoProvider,
  getAuthSession,
  listPendingRepos,
  parseRemoteRepo,
  saveAuthSession,
  savePendingRepos,
};
