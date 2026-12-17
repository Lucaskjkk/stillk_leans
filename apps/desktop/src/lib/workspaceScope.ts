import type { Project } from "./types";

export function projectsInWorkspace(
  projects: Project[],
  workspaceId: string | null | undefined,
): Project[] {
  if (!workspaceId) return [];
  return projects.filter((project) => project.workspace_id === workspaceId);
}

export function projectInWorkspace(
  project: Project | null,
  workspaceId: string | null | undefined,
): Project | null {
  if (!project || !workspaceId) return null;
  if (project.workspace_id !== workspaceId) return null;
  return project;
}
