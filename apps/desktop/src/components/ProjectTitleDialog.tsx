import { useEffect, useRef, useState } from "react";

type Props = {
  open: boolean;
  suggestedTitle: string;
  heading?: string;
  description?: string;
  fieldLabel?: string;
  placeholder?: string;
  confirmLabel?: string;
  busy?: boolean;
  onConfirm: (title: string) => void;
  onCancel: () => void;
};

export function ProjectTitleDialog({
  open,
  suggestedTitle,
  heading = "Título do projeto",
  description = "Você pode manter o nome sugerido ou editar para o título principal.",
  fieldLabel = "Título",
  placeholder,
  confirmLabel = "Adicionar",
  busy,
  onConfirm,
  onCancel,
}: Props) {
  const [title, setTitle] = useState(suggestedTitle);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!open) return;
    setTitle(suggestedTitle);
    const id = window.setTimeout(() => {
      inputRef.current?.focus();
      inputRef.current?.select();
    }, 0);
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !busy) onCancel();
    };
    document.addEventListener("keydown", onKey);
    return () => {
      window.clearTimeout(id);
      document.removeEventListener("keydown", onKey);
    };
  }, [open, suggestedTitle, busy, onCancel]);

  if (!open) return null;

  const trimmed = title.trim();
  const canSubmit = trimmed.length > 0 && !busy;

  return (
    <div
      className="confirm-backdrop"
      role="presentation"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && !busy) onCancel();
      }}
    >
      <div
        className="confirm-dialog project-title-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="project-title-heading"
        aria-describedby="project-title-desc"
      >
        <h3 id="project-title-heading">{heading}</h3>
        <p id="project-title-desc">{description}</p>
        <label className="field" style={{ marginTop: "1rem" }}>
          <span>{fieldLabel}</span>
          <input
            ref={inputRef}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && canSubmit) {
                e.preventDefault();
                onConfirm(trimmed);
              }
            }}
            placeholder={
              placeholder || suggestedTitle || "Nome do projeto"
            }
            disabled={busy}
          />
        </label>
        <div className="confirm-actions">
          <button
            type="button"
            className="btn btn-ghost"
            onClick={onCancel}
            disabled={busy}
          >
            Cancelar
          </button>
          <button
            type="button"
            className="btn btn-primary"
            onClick={() => onConfirm(trimmed)}
            disabled={!canSubmit}
          >
            {busy ? "Salvando…" : confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
