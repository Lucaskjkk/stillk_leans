import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import {
  ArrowLeft,
  ArrowRight,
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
  onContinue: (repos: RemoteRepo[]) => void | Promise<void>;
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
  const [liveProvider, setLiveProvider] = useState<
    RemoteRepo["provider"] | null
  >(null);
  const [busyLocal, setBusyLocal] = useState(false);

  useEffect(() => {
    let cancelled = false;
    const timer = window.setTimeout(async () => {
      const provider = await detectRepoProvider(url);
      if (!cancelled) setLiveProvider(provider);
    }, 120);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [url]);

  const parseAndMerge = async (
    current: RemoteRepo[],
    rawUrl: string,
  ): Promise<RemoteRepo[] | null> => {
    const parsed = await parseRemoteRepo(rawUrl);
    if (!parsed) {
      setLocalError(
        "Cole uma URL válida do GitHub, Bitbucket ou GitLab (ex.: https://github.com/org/repo).",
      );
      return null;
    }
    if (current.some((r) => r.id === parsed.id)) {
      setLocalError("Esse repositório já foi adicionado.");
      return null;
    }
    setLocalError(null);
    return [...current, parsed];
  };

  const addRepo = async () => {
    if (!url.trim() || busyLocal) return;
    setBusyLocal(true);
    try {
      const next = await parseAndMerge(repos, url);
      if (!next) return;
      setRepos(next);
      setUrl("");
    } finally {
      setBusyLocal(false);
    }
  };

  const handleContinue = async () => {
    if (busyLocal) return;
    setBusyLocal(true);
    try {
      let next = repos;
      if (url.trim()) {
        const merged = await parseAndMerge(repos, url);
        if (!merged) return;
        next = merged;
        setRepos(next);
        setUrl("");
      }
      await onContinue(next);
    } finally {
      setBusyLocal(false);
    }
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
                  disabled={busy || busyLocal}
                />
              </div>
            </div>
            <button
              type="button"
              className="btn btn-primary repo-add-btn"
              onClick={addRepo}
              disabled={busy || busyLocal || !url.trim()}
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
          ) : null}

          {localError || error ? (
            <p className="toast-error">{localError || error}</p>
          ) : null}

          <div className="actions" style={{ marginTop: "1.25rem" }}>
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy || busyLocal}
              onClick={handleContinue}
            >
              Continuar
              <ArrowRight size={15} />
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={onBack}
              disabled={busy || busyLocal}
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
