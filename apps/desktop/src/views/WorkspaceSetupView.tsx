import { useState } from "react";
import { motion } from "framer-motion";
import { Plus } from "lucide-react";
import { BrandLogo } from "../components/BrandLogo";

type Props = {
  busy?: boolean;
  error?: string | null;
  initialProfileName?: string;
  initialProfileEmail?: string;
  linkedRepoCount?: number;
  onCreate: (args: {
    workspaceName: string;
    profileName: string;
    profileEmail?: string;
    emails: string[];
  }) => Promise<void>;
  onBack: () => void;
};

export function WorkspaceSetupView({
  busy,
  error,
  initialProfileName = "",
  initialProfileEmail = "",
  linkedRepoCount = 0,
  onCreate,
  onBack,
}: Props) {
  const [profileName, setProfileName] = useState(initialProfileName);
  const [profileEmail, setProfileEmail] = useState(initialProfileEmail);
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
        <div className="window-chrome">
          <span className="traffic r" />
          <span className="traffic y" />
          <span className="traffic g" />
          <span className="title">stillk-lens · new workspace</span>
        </div>

        <div className="onboarding-body">
          <div className="logo-row">
            <div className="brand-mark brand-mark-logo">
              <BrandLogo size={40} />
            </div>
            <div>
              <strong>Novo workspace</strong>
              <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
                perfil + max 2 convites
              </div>
            </div>
          </div>

          <h2>
            Monte o espaço do <span className="accent">time</span>
          </h2>
          <p className="lede">
            Defina seu perfil, o workspace e chame até duas pessoas.
            {linkedRepoCount > 0
              ? ` ${linkedRepoCount} repo(s) remoto(s) já conectado(s).`
              : ""}
          </p>

          <div style={{ display: "grid", gap: "0.85rem" }}>
            <div className="field">
              <label htmlFor="profile-name">Seu nome</label>
              <input
                id="profile-name"
                value={profileName}
                onChange={(e) => setProfileName(e.target.value)}
                placeholder="ex.: Lucas"
                disabled={busy}
              />
            </div>

            <div className="field">
              <label htmlFor="profile-email">Seu e-mail (opcional)</label>
              <input
                id="profile-email"
                type="email"
                value={profileEmail}
                onChange={(e) => setProfileEmail(e.target.value)}
                placeholder="voce@exemplo.com"
                disabled={busy}
              />
            </div>

            <div className="field">
              <label htmlFor="ws-name">Nome do workspace</label>
              <input
                id="ws-name"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="ex.: core-platform"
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
            </div>
          </div>

          {error ? <p className="toast-error">{error}</p> : null}

          <div className="actions" style={{ marginTop: "1.25rem" }}>
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy || !name.trim() || !profileName.trim()}
              onClick={() =>
                onCreate({
                  workspaceName: name.trim(),
                  profileName: profileName.trim(),
                  profileEmail: profileEmail.trim() || undefined,
                  emails: [email1, email2].map((e) => e.trim()).filter(Boolean),
                })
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
        </div>
      </motion.div>
    </div>
  );
}
