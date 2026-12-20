import { invoke } from "@tauri-apps/api/core";
import type {
  AiSystemDoc,
  AnalysisResult,
  AuthSession,
  ChatConnection,
  ChatMessage,
  ChatReply,
  ImpactReport,
  Profile,
  Project,
  RemoteRepo,
  Workspace,
} from "./types";
import type { InterconnectSummary } from "./interconnect";

export type BootstrapState = {
  auth: AuthSession | null;
  pendingRepos: RemoteRepo[];
  profile: Profile | null;
  workspace: Workspace | null;
  workspaces: Workspace[];
  projects: Project[];
  onboarding: string;
};

export async function getBootstrapState(): Promise<BootstrapState> {
  return invoke("get_bootstrap_state");
}

export async function getProfile(): Promise<Profile | null> {
  return invoke("get_profile");
}

export async function updateProfile(
  displayName: string,
  email?: string | null,
): Promise<Profile> {
  return invoke("update_profile", {
    displayName,
    email: email ?? null,
  });
}

export async function getWorkspace(): Promise<Workspace | null> {
  return invoke("get_workspace");
}

export async function listWorkspaces(): Promise<Workspace[]> {
  return invoke("list_workspaces");
}

export async function setActiveWorkspace(
  workspaceId: string,
): Promise<Workspace> {
  return invoke("set_active_workspace", { workspaceId });
}

export async function updateWorkspace(
  workspaceId: string,
  name: string,
): Promise<Workspace> {
  return invoke("update_workspace", { workspaceId, name });
}

export async function createWorkspace(args: {
  name: string;
  memberEmails: string[];
  profileName?: string;
  profileEmail?: string;
}): Promise<Workspace> {
  return invoke("create_workspace", {
    name: args.name,
    memberEmails: args.memberEmails,
    profileName: args.profileName ?? null,
    profileEmail: args.profileEmail ?? null,
  });
}

export async function addWorkspaceMember(
  workspaceId: string,
  email: string,
): Promise<Workspace> {
  return invoke("add_workspace_member", { workspaceId, email });
}

export async function removeWorkspaceMember(
  workspaceId: string,
  email: string,
): Promise<Workspace> {
  return invoke("remove_workspace_member", { workspaceId, email });
}

export async function listProjects(): Promise<Project[]> {
  return invoke("list_projects");
}

export async function createProject(
  name: string,
  rootPath: string,
  workspaceId?: string | null,
): Promise<Project> {
  return invoke("create_project", {
    name,
    rootPath,
    workspaceId: workspaceId ?? null,
  });
}

export async function deleteProject(projectId: string): Promise<void> {
  return invoke("delete_project", { projectId });
}

export async function updateProjectSettings(
  projectId: string,
  settingsJson: string,
): Promise<void> {
  return invoke("update_project_settings", { projectId, settingsJson });
}

export async function analyzeProject(args: {
  projectId: string;
  rootPath: string;
  postgresDsn?: string | null;
  postgresSchema?: string | null;
}): Promise<AnalysisResult> {
  return invoke("analyze_project", {
    projectId: args.projectId,
    rootPath: args.rootPath,
    postgresDsn: args.postgresDsn ?? null,
    postgresSchema: args.postgresSchema ?? null,
  });
}

export async function getLatestAnalysis(
  projectId: string,
): Promise<AnalysisResult | null> {
  return invoke("get_latest_analysis", { projectId });
}

export async function runImpact(args: {
  projectId: string;
  rootPath: string;
  targetQualifiedName: string;
  changeKind: string;
}): Promise<ImpactReport> {
  return invoke("run_impact", {
    projectId: args.projectId,
    rootPath: args.rootPath,
    targetQualifiedName: args.targetQualifiedName,
    changeKind: args.changeKind,
  });
}

export async function listImpactReports(
  projectId: string,
): Promise<ImpactReport[]> {
  return invoke("list_impact_reports", { projectId });
}

export async function enginePing(message: string) {
  return invoke<{ message: string; engine_version: string }>("engine_ping", {
    message,
  });
}

export async function detectProvider(
  url: string,
): Promise<RemoteRepo["provider"] | null> {
  return invoke("detect_provider", { url });
}

export async function parseRemoteRepo(
  url: string,
): Promise<RemoteRepo | null> {
  return invoke("parse_remote_repo_cmd", { url });
}

export async function getAuthSession(): Promise<AuthSession | null> {
  return invoke("get_auth_session");
}

export async function createLocalAuthSession(
  provider: AuthSession["provider"],
): Promise<AuthSession> {
  return invoke("create_local_auth_session", { provider });
}

export async function saveAuthSession(session: AuthSession): Promise<void> {
  return invoke("save_auth_session", { session });
}

export async function clearAuthSession(): Promise<void> {
  return invoke("clear_auth_session");
}

export async function listPendingRepos(): Promise<RemoteRepo[]> {
  return invoke("list_pending_repos");
}

export async function savePendingRepos(repos: RemoteRepo[]): Promise<void> {
  return invoke("save_pending_repos", { repos });
}

export async function clearPendingRepos(): Promise<void> {
  return invoke("clear_pending_repos");
}

export async function summarizeInterconnect(
  analysis: AnalysisResult | null | undefined,
): Promise<InterconnectSummary | null> {
  return invoke("summarize_interconnect_cmd", {
    analysis: analysis ?? null,
  });
}

export async function listChatMessages(
  workspaceId: string,
): Promise<ChatMessage[]> {
  return invoke("list_chat_messages", { workspaceId });
}

export async function sendChatMessage(
  workspaceId: string,
  content: string,
  connection?: ChatConnection | null,
): Promise<ChatReply> {
  return invoke("send_chat_message", {
    workspaceId,
    content,
    connection: connection ?? null,
  });
}

export async function getAiSystemDocs(
  projectId: string,
): Promise<AiSystemDoc | null> {
  return invoke("get_ai_system_docs", { projectId });
}

export async function generateAiSystemDocs(
  projectId: string,
  connection: ChatConnection,
): Promise<AiSystemDoc> {
  return invoke("generate_ai_system_docs", { projectId, connection });
}

export async function summarizeProjectInterconnect(
  projectId: string,
): Promise<InterconnectSummary | null> {
  return invoke("summarize_project_interconnect", { projectId });
}
