import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { Plus } from "lucide-react";
import type { Workspace } from "../lib/types";
import { ProjectTitleDialog } from "./ProjectTitleDialog";

type Props = {
  workspaces: Workspace[];
  onSelect: (workspace: Workspace) => void | Promise<void>;
  onCreate: (name: string) => void | Promise<void>;
  busy?: boolean;
};

export function WorkspacePicker({
  workspaces,
  onSelect,
  onCreate,
  busy = false,
}: Props) {
  const [creating, setCreating] = useState(false);
  const [locking, setLocking] = useState(false);
  const wasBusy = useRef(false);
  const blocked = busy || locking;

  // Unlock after a failed create/switch: picker stays mounted and busy clears.
  useEffect(() => {
    if (wasBusy.current && !busy) {
      setLocking(false);
    }
    wasBusy.current = busy;
  }, [busy]);

  return (
    <>
      <div
        className={`workspace-picker${blocked ? " locked" : ""}`}
        aria-busy={blocked || undefined}
      >
        <p className="workspace-picker-kicker">Workspaces</p>
        <h2>Escolha um workspace</h2>
        <p className="workspace-picker-copy">
          Selecione um workspace disponível para abrir projetos e collections.
        </p>

        <div className="workspace-picker-list" role="list">
          {workspaces.map((item) => (
            <button
              key={item.id}
              type="button"
              role="listitem"
              className="workspace-picker-item"
              disabled={blocked}
              onClick={() => {
                if (blocked) return;
                setLocking(true);
                void onSelect(item);
              }}
            >
              <span className="workspace-picker-item-copy">
                <strong title={item.name}>{item.name}</strong>
                <span>
                  {item.members.length === 0
                    ? "só você"
                    : `${item.members.length}/2 membros`}
                  {item.local_path ? " · neste computador" : ""}
                </span>
              </span>
            </button>
          ))}
        </div>

        <button
          type="button"
          className="workspace-picker-add"
          disabled={blocked}
          onClick={() => {
            if (!blocked) setCreating(true);
          }}
        >
          <Plus size={14} />
          {workspaces.length === 0 ? "Criar workspace" : "Novo workspace"}
        </button>
      </div>

      {createPortal(
        <ProjectTitleDialog
          open={creating}
          suggestedTitle=""
          heading="Novo workspace"
          description="O workspace novo ganha uma pasta neste computador."
          fieldLabel="Nome"
          placeholder="ex.: axis, client-a"
          confirmLabel="Criar"
          busy={busy}
          onCancel={() => {
            if (!busy) setCreating(false);
          }}
          onConfirm={(name) => {
            setCreating(false);
            setLocking(true);
            void onCreate(name);
          }}
        />,
        document.body,
      )}
    </>
  );
}
