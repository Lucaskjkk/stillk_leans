import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { ArrowLeft, ArrowUpRight, ShieldCheck } from "lucide-react";
import type { AuthProvider } from "../lib/types";
import { createLocalAuthSession, providerLabel } from "../lib/auth";
import { BrandLogo } from "../components/BrandLogo";
import { ProviderIcon, providerHost } from "../components/ProviderIcons";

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
  { id: "google", hint: "Workspace ou conta pessoal" },
  { id: "github", hint: "Identidade e repositórios" },
  { id: "bitbucket", hint: "Cloud ou Server" },
  { id: "atlassian", hint: "Jira · Confluence" },
  { id: "gitlab", hint: "gitlab.com ou self-hosted" },
];

export function LoginView({ busy, error, onBack, onSignedIn }: Props) {
  const [redirecting, setRedirecting] = useState<AuthProvider | null>(null);

  useEffect(() => {
    if (!redirecting) return;
    let cancelled = false;
    const timer = window.setTimeout(async () => {
      await createLocalAuthSession(redirecting);
      if (!cancelled) onSignedIn(redirecting);
    }, 1400);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [redirecting, onSignedIn]);

  return (
    <div className="onboarding-screen">
      <AnimatePresence mode="wait">
        {redirecting ? (
          <motion.div
            key="oauth-redirect"
            className="onboarding-card oauth-card"
            initial={{ opacity: 0, y: 14, scale: 0.98 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -8 }}
            transition={{ duration: 0.35, ease: [0.22, 1, 0.36, 1] }}
          >
            <div className="window-chrome">
              <span className="traffic r" />
              <span className="traffic y" />
              <span className="traffic g" />
              <span className="title">oauth · {providerHost(redirecting)}</span>
            </div>

            <div className="oauth-redirect-body">
              <div className="oauth-brand-stack">
                <div className="oauth-brand-chip stillk brand-mark-logo">
                  <BrandLogo variant="mark" size={28} />
                </div>
                <motion.div
                  className="oauth-link-beam"
                  initial={{ scaleX: 0 }}
                  animate={{ scaleX: 1 }}
                  transition={{ duration: 0.9, ease: [0.22, 1, 0.36, 1] }}
                />
                <div className={`oauth-brand-chip provider ${redirecting}`}>
                  <ProviderIcon provider={redirecting} size={22} />
                </div>
              </div>

              <h2>
                Redirecionando para{" "}
                <span className="accent">{providerLabel(redirecting)}</span>
              </h2>
              <p className="lede">
                Abrindo {providerHost(redirecting)} para autorizar o Stillk
                Lens. Você volta pra cá em seguida.
              </p>

              <div className="oauth-progress" aria-hidden>
                <motion.span
                  initial={{ width: "8%" }}
                  animate={{ width: "92%" }}
                  transition={{ duration: 1.25, ease: "easeInOut" }}
                />
              </div>

              <div className="oauth-secure">
                <ShieldCheck size={14} />
                Login seguro · sessão local até o cloud OAuth
              </div>
            </div>
          </motion.div>
        ) : (
          <motion.div
            key="login"
            className="onboarding-card login-card"
            initial={{ opacity: 0, y: 16, scale: 0.985 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -8 }}
            transition={{ duration: 0.4, ease: [0.22, 1, 0.36, 1] }}
          >
            <div className="window-chrome">
              <span className="traffic r" />
              <span className="traffic y" />
              <span className="traffic g" />
              <span className="title">stillk-lens · sign in</span>
            </div>

            <div className="onboarding-body login-body">
              <div className="login-hero">
                <div className="brand-mark brand-mark-logo">
                  <BrandLogo variant="mark" size={40} />
                </div>
                <div>
                  <strong>Entrar no Stillk Lens</strong>
                  <div
                    className="muted"
                    style={{ fontFamily: "var(--font-mono)" }}
                  >
                    escolha um provedor · OAuth
                  </div>
                </div>
              </div>

              <h2>
                Login com <span className="accent">um clique</span>
              </h2>
              <p className="lede">
                Google, GitHub, Bitbucket, Jira ou GitLab. Clicou → redireciona
                → volta autenticado.
              </p>

              <div className="provider-grid">
                {PROVIDERS.map((p, index) => (
                  <motion.button
                    key={p.id}
                    type="button"
                    className={`provider-tile provider-${p.id}`}
                    disabled={busy || Boolean(redirecting)}
                    onClick={() => setRedirecting(p.id)}
                    initial={{ opacity: 0, y: 10 }}
                    animate={{ opacity: 1, y: 0 }}
                    transition={{ delay: 0.05 * index, duration: 0.3 }}
                  >
                    <span className="provider-tile-icon">
                      <ProviderIcon provider={p.id} size={22} />
                    </span>
                    <span className="provider-tile-copy">
                      <strong>Continuar com {providerLabel(p.id)}</strong>
                      <span>{p.hint}</span>
                    </span>
                    <ArrowUpRight size={16} className="provider-tile-arrow" />
                  </motion.button>
                ))}
              </div>

              {error ? <p className="toast-error">{error}</p> : null}

              <div className="actions" style={{ marginTop: "1.2rem" }}>
                <button
                  type="button"
                  className="btn btn-ghost"
                  onClick={onBack}
                  disabled={busy || Boolean(redirecting)}
                >
                  <ArrowLeft size={15} />
                  Voltar
                </button>
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
