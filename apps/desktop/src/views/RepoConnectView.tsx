import { useMemo, useState } from "react";
import { motion } from "framer-motion";
import {
  ArrowLeft,
  ArrowRight,
  Link2,
  Plus,
  Sparkles,
  Trash2,
} from "lucide-react";
import type { RemoteRepo } from "../lib/types";
import { detectRepoProvider, parseRemoteRepo } from "../lib/auth";
import { BrandLogo } from "../components/BrandLogo";
import { ProviderIcon } from "../components/ProviderIcons";

type Props = {
  busy?: boolean;
  error?: string | null;
  initialRepos?: RemoteRepo[];
  onBack: () => void;
  onContinue: (repos: RemoteRepo[]) => void;
};

function providerBadge(provider: RemoteRepo["provider"]): string {
  if (provider === "github") return "GitHub";
  if (provider === "bitbucket") return "Bitbucket";
  return "GitLab";
}

export function RepoConnectView({
  busy,
  error,
  initialRepos = [],
  onBack,
  onContinue,
}: Props) {
  const [url, setUrl] = useState("");
  const [repos, setRepos] = useState<RemoteRepo[]>(initialRepos);
  const [localError, setLocalError] = useState<string | null>(null);

  const liveProvider = useMemo(() => detectRepoProvider(url), [url]);

  const addRepo = () => {
    const parsed = parseRemoteRepo(url);
    if (!parsed) {
      setLocalError(
        "Cole uma URL válida do GitHub, Bitbucket ou GitLab (ex.: https://github.com/org/repo).",
      );
      return;
    }
    if (repos.some((r) => r.id === parsed.id)) {
      setLocalError("Esse repositório já foi adicionado.");
      return;
    }
    setRepos((prev) => [...prev, parsed]);
    setUrl("");
    setLocalError(null);
  };

  const removeRepo = (id: string) => {
    setRepos((prev) => prev.filter((r) => r.id !== id));
  };

  return (
    <div className="onboarding-screen">
      <motion.div
        className="onboarding-card repo-card"
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.35 }}
      >
        <div className="window-chrome">
          <span className="traffic r" />
          <span className="traffic y" />
          <span className="traffic g" />
          <span className="title">stillk-lens · connect repos</span>
        </div>

        <div className="onboarding-body">
          <div className="logo-row">
            <div className="brand-mark brand-mark-logo">
              <BrandLogo size={40} />
            </div>
            <div>
              <strong>Conectar repositórios</strong>
              <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
                github · bitbucket · gitlab
              </div>
            </div>
          </div>

          <h2>
            Aponte o <span className="accent">código</span>
          </h2>
          <p className="lede">
            Cole a URL do remoto. Detectamos o provedor e deixamos pronto para o
            workspace — pastas locais você abre depois.
          </p>

          <div className="repo-host-pills" aria-hidden>
            <span>
              <ProviderIcon provider="github" size={14} /> GitHub
            </span>
            <span>
              <ProviderIcon provider="bitbucket" size={14} /> Bitbucket
            </span>
            <span>
              <ProviderIcon provider="gitlab" size={14} /> GitLab
            </span>
          </div>

          <div className="repo-composer">
            <div className="repo-composer-field">
              <label htmlFor="repo-url">URL do repositório</label>
              <div className="repo-input-shell">
                <span className="repo-input-icon">
                  {liveProvider ? (
                    <ProviderIcon provider={liveProvider} size={18} />
                  ) : (
                    <Sparkles size={16} />
                  )}
                </span>
                <input
                  id="repo-url"
                  value={url}
                  onChange={(e) => {
                    setUrl(e.target.value);
                    setLocalError(null);
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      addRepo();
                    }
                  }}
                  placeholder="https://github.com/org/app"
                  disabled={busy}
                />
              </div>
            </div>
            <button
              type="button"
              className="btn btn-primary repo-add-btn"
              onClick={addRepo}
              disabled={busy || !url.trim()}
            >
              <Plus size={15} />
              Adicionar
            </button>
          </div>

          {repos.length > 0 ? (
            <ul className="repo-link-list polished">
              {repos.map((repo, index) => (
                <motion.li
                  key={repo.id}
                  initial={{ opacity: 0, y: 8 }}
                  animate={{ opacity: 1, y: 0 }}
                  transition={{ delay: index * 0.04 }}
                >
                  <div className="repo-link-meta">
                    <span className={`repo-provider-chip ${repo.provider}`}>
                      <ProviderIcon provider={repo.provider} size={16} />
                      {providerBadge(repo.provider)}
                    </span>
                    <div>
                      <strong>
                        {repo.owner}/{repo.name}
                      </strong>
                      <div
                        className="muted"
                        style={{
                          fontFamily: "var(--font-mono)",
                          fontSize: "0.72rem",
                        }}
                      >
                        {repo.url}
                      </div>
                    </div>
                  </div>
                  <button
                    type="button"
                    className="btn btn-icon"
                    aria-label={`Remover ${repo.name}`}
                    onClick={() => removeRepo(repo.id)}
                    disabled={busy}
                  >
                    <Trash2 size={14} />
                  </button>
                </motion.li>
              ))}
            </ul>
          ) : (
            <div className="repo-empty-panel">
              <div className="repo-empty-icon">
                <Link2 size={18} />
              </div>
              <div>
                <strong>Nenhum remoto ainda</strong>
                <p className="muted">
                  Opcional — pode pular e abrir pastas locais no workspace.
                </p>
              </div>
            </div>
          )}

          {localError || error ? (
            <p className="toast-error">{localError || error}</p>
          ) : null}

          <div className="actions" style={{ marginTop: "1.25rem" }}>
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy}
              onClick={() => onContinue(repos)}
            >
              Continuar
              <ArrowRight size={15} />
            </button>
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
