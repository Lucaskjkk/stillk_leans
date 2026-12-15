import { useState } from "react";
import { motion } from "framer-motion";
import { Plus, Users } from "lucide-react";

type Props = {
  busy?: boolean;
  error?: string | null;
  onCreate: (name: string, emails: string[]) => Promise<void>;
  onBack: () => void;
};

export function WorkspaceSetupView({ busy, error, onCreate, onBack }: Props) {
  const [name, setName] = useState("");
  const [email1, setEmail1] = useState("");
  const [email2, setEmail2] = useState("");

  return (
    <div className="onboarding-screen">
      <motion.div
        className="onboarding-card"
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.35 }}
      >
        <div className="logo-row">
          <div className="brand-mark">
            <Users size={14} />
          </div>
          <div>
            <strong>Novo workspace</strong>
            <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
              max 2 convites
            </div>
          </div>
        </div>

        <h2>Crie seu espaço.</h2>
        <p className="lede">
          Um workspace agrupa seus projetos. Você pode chamar até duas pessoas
          para acompanhar o conhecimento gerado.
        </p>

        <div style={{ display: "grid", gap: "0.85rem" }}>
          <div className="field">
            <label htmlFor="ws-name">Nome do workspace</label>
            <input
              id="ws-name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="ex.: time-backend"
              disabled={busy}
            />
          </div>

          <div className="field">
            <label htmlFor="ws-email-1">Pessoa 1 (opcional)</label>
            <input
              id="ws-email-1"
              type="email"
              value={email1}
              onChange={(e) => setEmail1(e.target.value)}
              placeholder="dev@exemplo.com"
              disabled={busy}
            />
          </div>

          <div className="field">
            <label htmlFor="ws-email-2">Pessoa 2 (opcional)</label>
            <input
              id="ws-email-2"
              type="email"
              value={email2}
              onChange={(e) => setEmail2(e.target.value)}
              placeholder="dev2@exemplo.com"
              disabled={busy}
            />
            <span className="field-hint">
              No alpha os convites ficam locais; sync em nuvem vem depois.
            </span>
          </div>
        </div>

        {error ? <p className="toast-error">{error}</p> : null}

        <div className="actions" style={{ marginTop: "1.25rem" }}>
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !name.trim()}
            onClick={() =>
              onCreate(
                name.trim(),
                [email1, email2].map((e) => e.trim()).filter(Boolean),
              )
            }
          >
            <Plus size={15} />
            {busy ? "Criando…" : "Criar workspace"}
          </button>
          <button
            type="button"
            className="btn btn-ghost"
            onClick={onBack}
            disabled={busy}
          >
            Voltar
          </button>
        </div>
      </motion.div>
    </div>
  );
}
