import { invoke } from "@tauri-apps/api/core";
import type {
  AnalysisResult,
  ImpactReport,
  Profile,
  Project,
  Workspace,
} from "./types";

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
