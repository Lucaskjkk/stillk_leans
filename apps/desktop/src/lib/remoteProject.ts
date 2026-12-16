import type { Project, RemoteRepo } from "./types";

export function remoteTitle(repo: RemoteRepo): string {
  const custom = repo.title?.trim();
  return custom || repo.name;
}

export function isRemoteProject(project: Project): boolean {
  if (/^https?:\/\//i.test(project.root_path)) return true;
  try {
    const settings = JSON.parse(project.settings_json || "{}") as {
      source?: string;
    };
    return settings.source === "remote";
  } catch {
    return false;
  }
}

export function localProjects(projects: Project[]): Project[] {
  return projects.filter((project) => !isRemoteProject(project));
}

export function projectForRemote(
  projects: Project[],
  repo: RemoteRepo,
): Project | undefined {
  return projects.find((project) => {
    if (project.root_path === repo.url) return true;
    try {
      const settings = JSON.parse(project.settings_json || "{}") as {
        remote_id?: string;
        remote_url?: string;
      };
      return settings.remote_id === repo.id || settings.remote_url === repo.url;
    } catch {
      return false;
    }
  });
}
