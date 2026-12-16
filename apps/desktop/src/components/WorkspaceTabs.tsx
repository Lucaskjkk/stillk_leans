import { useState } from "react";
import { createPortal } from "react-dom";
import { Plus } from "lucide-react";
import type { Workspace } from "../lib/types";
import { ProjectTitleDialog } from "./ProjectTitleDialog";

type Props = {
  workspace: Workspace;
  workspaces: Workspace[];
  onSwitch: (workspace: Workspace) => void | Promise<void>;
  onCreate: (name: string) => void | Promise<void>;
  busy?: boolean;
};

export function WorkspaceTabs({
  workspace,
  workspaces,
  onSwitch,
  onCreate,
  busy,
}: Props) {
  const [creating, setCreating] = useState(false);

  return (
    <>
      <div className="workspace-tabstrip" role="tablist" aria-label="Workspaces">
        <div className="workspace-tabstrip-tabs">
          {workspaces.map((item) => {
            const active = item.id === workspace.id;
            return (
              <button
                key={item.id}
                type="button"
                role="tab"
                aria-selected={active}
                className={`workspace-chrome-tab${active ? " active" : ""}`}
                disabled={busy}
                title={item.name}
                onClick={() => {
                  if (!active) void onSwitch(item);
                }}
              >
                <span className="workspace-chrome-tab-label">{item.name}</span>
              </button>
            );
          })}
          <button
            type="button"
            className="workspace-chrome-tab-add"
            disabled={busy}
            title="Adicionar workspace"
            aria-label="Adicionar workspace"
            onClick={() => setCreating(true)}
          >
            <Plus size={14} strokeWidth={2.25} />
          </button>
        </div>
      </div>

      {createPortal(
        <ProjectTitleDialog
          open={creating}
          suggestedTitle=""
          heading="Novo workspace"
          description="Crie outro workspace local para organizar collections e remotos."
          fieldLabel="Nome"
          placeholder="ex.: axis, client-a"
          confirmLabel="Criar"
          busy={busy}
          onCancel={() => {
            if (!busy) setCreating(false);
          }}
          onConfirm={(name) => {
            setCreating(false);
            void onCreate(name);
          }}
        />,
        document.body,
      )}
    </>
  );
}
