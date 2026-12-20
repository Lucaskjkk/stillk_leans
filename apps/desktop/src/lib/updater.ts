import { getVersion } from "@tauri-apps/api/app";
import { isTauri } from "@tauri-apps/api/core";
import { check, type DownloadEvent, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export type UpdaterPhase =
  | "idle"
  | "checking"
  | "up-to-date"
  | "available"
  | "downloading"
  | "ready"
  | "error";

export type UpdaterSnapshot = {
  phase: UpdaterPhase;
  currentVersion: string;
  availableVersion: string | null;
  notes: string | null;
  progress: number | null;
  error: string | null;
};

export function emptyUpdaterSnapshot(): UpdaterSnapshot {
  return {
    phase: "idle",
    currentVersion: "",
    availableVersion: null,
    notes: null,
    progress: null,
    error: null,
  };
}

export async function readAppVersion(): Promise<string> {
  if (!isTauri()) return "dev";
  return getVersion();
}

export async function checkForAppUpdate(): Promise<{
  currentVersion: string;
  update: Update | null;
}> {
  const currentVersion = await readAppVersion();
  if (!isTauri()) {
    return { currentVersion, update: null };
  }
  const update = await check();
  return { currentVersion, update };
}

export async function downloadAndInstallUpdate(
  update: Update,
  onProgress?: (progress: number | null) => void,
): Promise<void> {
  let downloaded = 0;
  let contentLength: number | null = null;

  await update.downloadAndInstall((event: DownloadEvent) => {
    switch (event.event) {
      case "Started":
        contentLength = event.data.contentLength ?? null;
        onProgress?.(contentLength && contentLength > 0 ? 0 : null);
        break;
      case "Progress":
        downloaded += event.data.chunkLength;
        if (contentLength && contentLength > 0) {
          onProgress?.(Math.min(99, Math.round((downloaded / contentLength) * 100)));
        } else {
          onProgress?.(null);
        }
        break;
      case "Finished":
        onProgress?.(100);
        break;
    }
  });
}

export async function relaunchApp(): Promise<void> {
  await relaunch();
}
