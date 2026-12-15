import { useState } from "react";
import { motion } from "framer-motion";
import { ArrowLeft, ArrowRight, Plus, Trash2 } from "lucide-react";
import type { RemoteRepo } from "../lib/types";
import { parseRemoteRepo } from "../lib/auth";
import { BrandLogo } from "../components/BrandLogo";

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
        className="onboarding-card"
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
              <strong>Repositórios remotos</strong>
              <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
                github · bitbucket · gitlab
              </div>
            </div>
          </div>

          <h2>
            Aponte o <span className="accent">código</span>
          </h2>
          <p className="lede">
            Cole a URL do repo antes de criar o workspace. Você ainda pode
            abrir pastas locais depois.
          </p>

          <div className="repo-connect-row">
            <div className="field" style={{ flex: 1, margin: 0 }}>
              <label htmlFor="repo-url">URL do repositório</label>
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
            <ul className="repo-link-list">
              {repos.map((repo) => (
                <li key={repo.id}>
                  <div className="repo-link-meta">
                    <span className="badge accent">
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
                </li>
              ))}
            </ul>
          ) : (
            <div className="repo-drop" style={{ marginTop: "1rem" }}>
              <strong>Nenhum remoto ainda</strong>
              <p className="muted">
                Opcional — você pode pular e conectar pastas locais no
                workspace.
              </p>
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
