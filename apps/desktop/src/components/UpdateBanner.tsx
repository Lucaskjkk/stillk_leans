import { Download, RefreshCw, X } from "lucide-react";
import type { UpdaterSnapshot } from "../lib/updater";

type Props = {
  snapshot: UpdaterSnapshot;
  onInstall: () => void;
  onDismiss: () => void;
};

export function UpdateBanner({ snapshot, onInstall, onDismiss }: Props) {
  const downloading = snapshot.phase === "downloading";
  const label = downloading
    ? snapshot.progress != null
      ? `Baixando ${snapshot.availableVersion}… ${snapshot.progress}%`
      : `Baixando ${snapshot.availableVersion}…`
    : `Nova versão ${snapshot.availableVersion} disponível`;

  return (
    <div className="update-banner" role="status">
      <div className="update-banner-copy">
        <RefreshCw size={14} aria-hidden />
        <div>
          <strong>{label}</strong>
          {snapshot.notes ? <p>{snapshot.notes}</p> : null}
        </div>
      </div>
      <div className="update-banner-actions">
        <button
          type="button"
          className="btn btn-primary"
          disabled={downloading}
          onClick={onInstall}
        >
          <Download size={14} aria-hidden />
          {downloading ? "Atualizando…" : "Atualizar agora"}
        </button>
        {!downloading ? (
          <button
            type="button"
            className="btn btn-ghost update-banner-dismiss"
            aria-label="Dispensar"
            onClick={onDismiss}
          >
            <X size={14} />
          </button>
        ) : null}
      </div>
      {downloading && snapshot.progress != null ? (
        <div
          className="update-banner-progress"
          style={{ width: `${snapshot.progress}%` }}
        />
      ) : null}
    </div>
  );
}
