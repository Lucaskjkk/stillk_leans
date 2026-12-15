import type { AuthProvider } from "./types";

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

export {
  clearAuthSession,
  clearPendingRepos,
  createLocalAuthSession,
  detectProvider as detectRepoProvider,
  getAuthSession,
  listPendingRepos,
  parseRemoteRepo,
  savePendingRepos,
} from "./api";
