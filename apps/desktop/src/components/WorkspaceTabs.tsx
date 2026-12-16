import { X } from "lucide-react";
import type { Workspace } from "../lib/types";

type Props = {
  activeId: string;
  openWorkspaces: Workspace[];
  onSelect: (workspace: Workspace) => void | Promise<void>;
  onClose: (workspace: Workspace) => void;
  busy?: boolean;
};

export function WorkspaceTabs({
  activeId,
  openWorkspaces,
  onSelect,
  onClose,
  busy,
}: Props) {
  if (openWorkspaces.length === 0) return null;

  return (
    <div className="workspace-tabstrip" role="tablist" aria-label="Workspaces abertos">
      <div className="workspace-tabstrip-tabs">
        {openWorkspaces.map((item) => {
          const active = item.id === activeId;
          return (
            <div
              key={item.id}
              className={`workspace-chrome-tab${active ? " active" : ""}`}
              role="tab"
              aria-selected={active}
            >
              <button
                type="button"
                className="workspace-chrome-tab-main"
                disabled={busy}
                title={item.name}
                onClick={() => {
                  if (!active) void onSelect(item);
                }}
              >
                <span className="workspace-chrome-tab-label">{item.name}</span>
              </button>
              <button
                type="button"
                className="workspace-chrome-tab-close"
                disabled={busy}
                title={`Fechar ${item.name}`}
                aria-label={`Fechar ${item.name}`}
                onPointerDown={(event) => {
                  event.preventDefault();
                  event.stopPropagation();
                }}
                onClick={(event) => {
                  event.preventDefault();
                  event.stopPropagation();
                  onClose(item);
                }}
              >
                <X size={12} strokeWidth={2.25} />
              </button>
            </div>
          );
        })}
      </div>
    </div>
  );
}
