import { useState } from "react";
import { motion } from "framer-motion";
import { ArrowLeft } from "lucide-react";
import type { AuthProvider } from "../lib/types";
import { createLocalAuthSession, providerLabel } from "../lib/auth";
import { BrandLogo } from "../components/BrandLogo";

type Props = {
  busy?: boolean;
  error?: string | null;
  onBack: () => void;
  onSignedIn: (provider: AuthProvider) => void;
};

const PROVIDERS: Array<{
  id: AuthProvider;
  hint: string;
}> = [
  { id: "google", hint: "Conta Google Workspace ou pessoal" },
  { id: "github", hint: "Repos e identidade de código" },
  { id: "bitbucket", hint: "Bitbucket Cloud / Server" },
  { id: "atlassian", hint: "Jira, Confluence e Atlassian" },
  { id: "gitlab", hint: "GitLab.com ou self-hosted" },
];

function ProviderGlyph({ provider }: { provider: AuthProvider }) {
  const letter =
    provider === "google"
      ? "G"
      : provider === "github"
        ? "GH"
        : provider === "bitbucket"
          ? "BB"
          : provider === "atlassian"
            ? "AT"
            : "GL";
  return <span className="provider-glyph">{letter}</span>;
}

export function LoginView({ busy, error, onBack, onSignedIn }: Props) {
  const [active, setActive] = useState<AuthProvider | null>(null);

  const signIn = (provider: AuthProvider) => {
    setActive(provider);
    createLocalAuthSession(provider);
    onSignedIn(provider);
  };

  return (
    <div className="onboarding-screen">
      <motion.div
        className="onboarding-card"
        initial={{ opacity: 0, y: 16, scale: 0.985 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 0.4, ease: [0.22, 1, 0.36, 1] }}
      >
        <div className="window-chrome">
          <span className="traffic r" />
          <span className="traffic y" />
          <span className="traffic g" />
          <span className="title">stillk-lens · sign in</span>
        </div>

        <div className="onboarding-body">
          <div className="logo-row">
            <div className="brand-mark brand-mark-logo">
              <BrandLogo size={40} />
            </div>
            <div>
              <strong>Entrar</strong>
              <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
                escolha um provedor
              </div>
            </div>
          </div>

          <h2>
            Conecte sua <span className="accent">identidade</span>
          </h2>
          <p className="lede">
            Use Google, GitHub, Bitbucket/Jira ou GitLab para seguir. A sessão
            fica local até o cloud OAuth estar ligado.
          </p>

          <div className="provider-list">
            {PROVIDERS.map((p) => (
              <button
                key={p.id}
                type="button"
                className="provider-btn"
                disabled={busy}
                onClick={() => signIn(p.id)}
              >
                <ProviderGlyph provider={p.id} />
                <span className="provider-copy">
                  <strong>
                    Continuar com {providerLabel(p.id)}
                    {active === p.id && busy ? "…" : ""}
                  </strong>
                  <span className="muted">{p.hint}</span>
                </span>
              </button>
            ))}
          </div>

          {error ? <p className="toast-error">{error}</p> : null}

          <div className="actions" style={{ marginTop: "1.25rem" }}>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={onBack}
              disabled={busy}
            >
              <ArrowLeft size={15} />
              Voltar
            </button>
          </div>
        </div>
      </motion.div>
    </div>
  );
}
