import { useState } from "react";
import { motion } from "framer-motion";
import { Plus, Trash2, UserPlus } from "lucide-react";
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

const MAX_INVITES = 2;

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
  const [inviteDraft, setInviteDraft] = useState("");
  const [emails, setEmails] = useState<string[]>([]);
  const [inviteError, setInviteError] = useState<string | null>(null);

  const seatsLeft = MAX_INVITES - emails.length;

  const addInvite = () => {
    const next = inviteDraft.trim().toLowerCase();
    if (!next) return;
    if (!next.includes("@") || !next.includes(".")) {
      setInviteError("Informe um e-mail válido.");
      return;
    }
    if (emails.includes(next)) {
      setInviteError("Esse e-mail já foi adicionado.");
      return;
    }
    if (emails.length >= MAX_INVITES) {
      setInviteError(`Máximo de ${MAX_INVITES} pessoas.`);
      return;
    }
    setEmails((prev) => [...prev, next]);
    setInviteDraft("");
    setInviteError(null);
  };

  const removeInvite = (email: string) => {
    setEmails((prev) => prev.filter((item) => item !== email));
    setInviteError(null);
  };

  return (
    <div className="onboarding-screen">
      <motion.div
        className="onboarding-card workspace-setup-card"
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
<<<<<<< HEAD
=======
              <div className="muted">
                perfil + max 2 convites
              </div>
>>>>>>> 4d478f3 (refactor(desktop): atualizar tipografia e simplificar o design da interface do usuário)
            </div>
          </div>

          <h2>
            Monte o espaço do <span className="accent">time</span>
          </h2>
          <p className="lede">
            Defina seu perfil, o workspace e chame pessoas por e-mail.
            {linkedRepoCount > 0
              ? ` ${linkedRepoCount} repo(s) remoto(s) já conectado(s).`
              : ""}
          </p>

          <div className="workspace-setup-fields">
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

            <div className="field workspace-invite-field">
              <label htmlFor="ws-invite-email">
                Adicionar pessoas ao workspace
              </label>
              <div className="workspace-invite-row">
                <input
                  id="ws-invite-email"
                  type="email"
                  value={inviteDraft}
                  onChange={(e) => {
                    setInviteDraft(e.target.value);
                    setInviteError(null);
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      addInvite();
                    }
                  }}
                  placeholder="email@exemplo.com"
                  disabled={busy || seatsLeft <= 0}
                />
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={addInvite}
                  disabled={busy || seatsLeft <= 0 || !inviteDraft.trim()}
                >
                  <UserPlus size={15} />
                  Adicionar
                </button>
              </div>

              {emails.length > 0 ? (
                <ul className="workspace-invite-list">
                  {emails.map((email) => (
                    <li key={email} className="workspace-invite-chip">
                      <span>{email}</span>
                      <button
                        type="button"
                        className="btn btn-icon"
                        aria-label={`Remover ${email}`}
                        onClick={() => removeInvite(email)}
                        disabled={busy}
                      >
                        <Trash2 size={14} />
                      </button>
                    </li>
                  ))}
                </ul>
              ) : null}

              {inviteError ? (
                <p className="toast-error" style={{ margin: 0 }}>
                  {inviteError}
                </p>
              ) : null}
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
                  emails,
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
