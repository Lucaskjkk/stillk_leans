import { useCallback, useEffect, useRef, useState } from "react";
import {
  checkForAppUpdate,
  downloadAndInstallUpdate,
  emptyUpdaterSnapshot,
  relaunchApp,
  type UpdaterSnapshot,
} from "../lib/updater";
import type { Update } from "@tauri-apps/plugin-updater";

type Options = {
  /** Auto-check shortly after mount (desktop builds only). */
  autoCheck?: boolean;
};

export function useAppUpdater(options: Options = {}) {
  const { autoCheck = true } = options;
  const [snapshot, setSnapshot] = useState<UpdaterSnapshot>(emptyUpdaterSnapshot);
  const updateRef = useRef<Update | null>(null);
  const dismissedRef = useRef(false);

  const checkNow = useCallback(async (opts?: { quiet?: boolean }) => {
    const quiet = opts?.quiet ?? false;
    setSnapshot((prev) => ({
      ...prev,
      phase: "checking",
      error: null,
      progress: null,
    }));
    try {
      const { currentVersion, update } = await checkForAppUpdate();
      updateRef.current = update;
      if (!update) {
        setSnapshot({
          phase: "up-to-date",
          currentVersion,
          availableVersion: null,
          notes: null,
          progress: null,
          error: null,
        });
        return null;
      }
      if (dismissedRef.current && quiet) {
        setSnapshot({
          phase: "idle",
          currentVersion,
          availableVersion: update.version,
          notes: update.body ?? null,
          progress: null,
          error: null,
        });
        return update;
      }
      setSnapshot({
        phase: "available",
        currentVersion,
        availableVersion: update.version,
        notes: update.body ?? null,
        progress: null,
        error: null,
      });
      return update;
    } catch (e) {
      const message = String(e);
      // Dev / browser / offline: keep quiet unless the user asked.
      if (quiet) {
        setSnapshot((prev) => ({
          ...prev,
          phase: "idle",
          error: null,
        }));
        return null;
      }
      setSnapshot((prev) => ({
        ...prev,
        phase: "error",
        error: message,
      }));
      throw e instanceof Error ? e : new Error(message);
    }
  }, []);

  const dismiss = useCallback(() => {
    dismissedRef.current = true;
    setSnapshot((prev) => ({
      ...prev,
      phase: prev.phase === "available" ? "idle" : prev.phase,
    }));
  }, []);

  const install = useCallback(async () => {
    const update = updateRef.current;
    if (!update) {
      const found = await checkNow({ quiet: false });
      if (!found) return;
    }
    const pending = updateRef.current;
    if (!pending) return;

    setSnapshot((prev) => ({
      ...prev,
      phase: "downloading",
      progress: 0,
      error: null,
      availableVersion: pending.version,
    }));

    try {
      await downloadAndInstallUpdate(pending, (progress) => {
        setSnapshot((prev) => ({
          ...prev,
          phase: "downloading",
          progress,
        }));
      });
      setSnapshot((prev) => ({
        ...prev,
        phase: "ready",
        progress: 100,
      }));
      await relaunchApp();
    } catch (e) {
      setSnapshot((prev) => ({
        ...prev,
        phase: "error",
        error: String(e),
        progress: null,
      }));
    }
  }, [checkNow]);

  useEffect(() => {
    if (!autoCheck) return;
    const timer = window.setTimeout(() => {
      void checkNow({ quiet: true });
    }, 2500);
    return () => window.clearTimeout(timer);
  }, [autoCheck, checkNow]);

  return {
    snapshot,
    checkNow,
    install,
    dismiss,
    showBanner: snapshot.phase === "available" || snapshot.phase === "downloading",
  };
}
