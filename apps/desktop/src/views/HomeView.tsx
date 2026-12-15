import { useRef, useState } from "react";
import { motion } from "framer-motion";
<<<<<<< HEAD
import {
  ChevronRight,
  FolderGit2,
  FolderOpen,
  Link2,
  Play,
  Trash2,
} from "lucide-react";
import { ProviderIcon } from "../components/ProviderIcons";
import { parseRemoteRepo } from "../lib/api";
import type { Project, RemoteRepo, Workspace } from "../lib/types";
=======
import { Plus, Trash2 } from "lucide-react";
import type { Project, Workspace } from "../lib/types";
>>>>>>> 4d478f3 (refactor(desktop): atualizar tipografia e simplificar o design da interface do usuário)

type Props = {
  workspace: Workspace;
  projects: Project[];
  remoteRepos?: RemoteRepo[];
  selectedId: string | null;
  onSelect: (project: Project) => void;
  onRun: (project: Project) => void;
  onAdd: () => void;
  onDelete: (project: Project) => void;
  onAddRemote?: (repo: RemoteRepo) => Promise<void> | void;
  onRemoveRemote?: (repo: RemoteRepo) => void;
  busy?: boolean;
};

function shortPath(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean);
  if (parts.length <= 3) return path;
  return `…/${parts.slice(-3).join("/")}`;
}

function providerLabel(provider: RemoteRepo["provider"]): string {
  if (provider === "github") return "GitHub";
  if (provider === "bitbucket") return "Bitbucket";
  return "GitLab";
}

export function HomeView({
  workspace,
  projects,
  remoteRepos = [],
  selectedId,
  onSelect,
  onRun,
  onAdd,
  onDelete,
  onAddRemote,
  onRemoveRemote,
  busy,
}: Props) {
  const isEmpty = projects.length === 0 && remoteRepos.length === 0;
  const [connecting, setConnecting] = useState(false);
  const [remoteUrl, setRemoteUrl] = useState("");
  const [remoteError, setRemoteError] = useState<string | null>(null);
  const [addingRemote, setAddingRemote] = useState(false);
  const submitEpoch = useRef(0);

  const dismissRemoteForm = () => {
    submitEpoch.current += 1;
    setAddingRemote(false);
    setConnecting(false);
    setRemoteUrl("");
    setRemoteError(null);
  };

  const submitRemote = async () => {
    if (!onAddRemote || !remoteUrl.trim() || addingRemote) return;
    const epoch = ++submitEpoch.current;
    setAddingRemote(true);
    setRemoteError(null);
    try {
      const parsed = await parseRemoteRepo(remoteUrl);
      if (epoch !== submitEpoch.current) return;
      if (!parsed) {
        setRemoteError(
          "Cole uma URL válida do GitHub, Bitbucket ou GitLab.",
        );
        return;
      }
      if (remoteRepos.some((r) => r.id === parsed.id)) {
        setRemoteError("Esse repositório já foi adicionado.");
        return;
      }
      await onAddRemote(parsed);
      if (epoch !== submitEpoch.current) return;
      setRemoteUrl("");
      setConnecting(false);
    } finally {
      if (epoch === submitEpoch.current) {
        setAddingRemote(false);
      }
    }
  };

  if (isEmpty) {
    return (
      <div className="start-screen">
        <motion.div
          className="start-panel"
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.28 }}
        >
          <p className="start-kicker">{workspace.name}</p>
          <h2 className="start-title">Começar</h2>
          <p className="start-copy">
            Abra um repositório local ou conecte um remoto para montar o mapa do
            código.
          </p>

          <div className="start-actions">
            <button
              type="button"
              className="start-action"
              onClick={onAdd}
              disabled={busy || addingRemote}
            >
              <span className="start-action-icon">
                <FolderOpen size={18} />
              </span>
              <span className="start-action-copy">
                <strong>Abrir pasta local</strong>
                <span>Escolha um diretório no disco para analisar</span>
              </span>
              <ChevronRight size={16} className="start-action-chevron" />
            </button>

            <button
              type="button"
              className={`start-action${connecting ? " active" : ""}`}
              onClick={() => {
                if (addingRemote) return;
                setConnecting((v) => !v);
                setRemoteError(null);
              }}
              disabled={busy || !onAddRemote || addingRemote}
            >
              <span className="start-action-icon">
                <Link2 size={18} />
              </span>
              <span className="start-action-copy">
                <strong>Conectar remoto</strong>
                <span>GitHub, Bitbucket ou GitLab via URL</span>
              </span>
              <ChevronRight size={16} className="start-action-chevron" />
            </button>
          </div>

          {connecting ? (
            <div className="start-remote-form">
              <label className="field">
                <span>URL do repositório</span>
                <input
                  value={remoteUrl}
                  onChange={(e) => {
                    setRemoteUrl(e.target.value);
                    setRemoteError(null);
                  }}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      e.preventDefault();
                      void submitRemote();
                    }
                  }}
                  placeholder="https://github.com/org/repo"
                  disabled={busy || addingRemote}
                  autoFocus
                />
              </label>
              {remoteError ? <p className="toast-error">{remoteError}</p> : null}
              <div className="actions">
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={() => void submitRemote()}
                  disabled={busy || addingRemote || !remoteUrl.trim()}
                >
                  <Link2 size={14} />
                  Adicionar remoto
                </button>
                <button
                  type="button"
                  className="btn btn-ghost"
                  onClick={dismissRemoteForm}
                  disabled={addingRemote}
                >
                  Cancelar
                </button>
              </div>
            </div>
          ) : null}
        </motion.div>
      </div>
    );
  }

  return (
    <div className="home-screen">
      <motion.div
        className="page-header home-header"
        initial={{ opacity: 0, y: 8 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.3 }}
      >
        <div>
          <p className="page-kicker">workspace / {workspace.name}</p>
<<<<<<< HEAD
          <h2>Repositórios</h2>
        </div>
        <div className="actions">
          {onAddRemote ? (
            <button
              type="button"
              className="btn"
              onClick={() => {
                if (addingRemote) return;
                if (connecting) dismissRemoteForm();
                else {
                  setConnecting(true);
                  setRemoteError(null);
                }
              }}
              disabled={busy || addingRemote}
            >
              <Link2 size={15} />
              Remoto
            </button>
          ) : null}
=======
          <h2>
            Repositórios <span className="accent">locais</span>
          </h2>
          <p className="page-copy">
            Pastas no seu disco, análise estática, sem sync automático de
            source. Abra um repo e o Lens monta o mapa.
          </p>
          <div className="meta-chips">
            <span className="meta-text">
              {workspace.members.length === 0
                ? "só você"
                : `${workspace.members.length}/2 membros`}
            </span>
            <span className="meta-dot" aria-hidden>
              ·
            </span>
            <span className="meta-text">
              {projects.length}{" "}
              {projects.length === 1 ? "projeto" : "projetos"}
            </span>
          </div>
        </div>
        <button
          type="button"
          className="btn btn-primary"
          onClick={onAdd}
          disabled={busy}
        >
          <Plus size={15} />
          Abrir repositório
        </button>
      </motion.div>

      {projects.length === 0 ? (
        <motion.div
          className="empty-state"
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <h3>Nenhum repositório ainda</h3>
          <p>
            Abra uma pasta com código Python/Django para gerar grafo, docs e
            análise de impacto.
          </p>
>>>>>>> 4d478f3 (refactor(desktop): atualizar tipografia e simplificar o design da interface do usuário)
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAdd}
            disabled={busy}
          >
<<<<<<< HEAD
            <FolderGit2 size={15} />
            Abrir pasta
=======
            <Plus size={15} />
            Escolher pasta
>>>>>>> 4d478f3 (refactor(desktop): atualizar tipografia e simplificar o design da interface do usuário)
          </button>
        </div>
      </motion.div>

      {connecting && onAddRemote ? (
        <div className="start-remote-form home-remote-form">
          <label className="field">
            <span>URL do repositório</span>
            <input
              value={remoteUrl}
              onChange={(e) => {
                setRemoteUrl(e.target.value);
                setRemoteError(null);
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  void submitRemote();
                }
              }}
              placeholder="https://github.com/org/repo"
              disabled={busy || addingRemote}
              autoFocus
            />
          </label>
          {remoteError ? <p className="toast-error">{remoteError}</p> : null}
          <div className="actions">
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => void submitRemote()}
              disabled={busy || addingRemote || !remoteUrl.trim()}
            >
              Adicionar remoto
            </button>
            <button
              type="button"
              className="btn btn-ghost"
              onClick={dismissRemoteForm}
              disabled={addingRemote}
            >
              Cancelar
            </button>
          </div>
        </div>
      ) : null}

      {remoteRepos.length > 0 ? (
        <motion.div
          className="remote-repos-panel"
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <div className="remote-repos-head">
            <strong>Remotos</strong>
            <span className="muted">
              Abra a pasta local correspondente para analisar
            </span>
          </div>
          <ul className="repo-link-list home-remotes">
            {remoteRepos.map((repo) => (
              <li key={repo.id}>
                <div className="repo-link-meta">
                  <span className={`repo-provider-chip ${repo.provider}`}>
                    <ProviderIcon provider={repo.provider} size={14} />
                    {providerLabel(repo.provider)}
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
                <div className="actions">
                  <button
                    type="button"
                    className="btn"
                    onClick={onAdd}
                    disabled={busy}
                  >
                    <FolderGit2 size={14} />
                    Abrir pasta
                  </button>
                  {onRemoveRemote ? (
                    <button
                      type="button"
                      className="btn btn-icon btn-danger"
                      aria-label={`Remover ${repo.name}`}
                      onClick={() => onRemoveRemote(repo)}
                      disabled={busy}
                    >
                      <Trash2 size={14} />
                    </button>
                  ) : null}
                </div>
              </li>
            ))}
          </ul>
        </motion.div>
      ) : null}

      {projects.length === 0 ? (
        <div className="home-hint">
          <FolderOpen size={16} />
          <span>
            Nenhum projeto local ainda — abra a pasta do repo para gerar o mapa.
          </span>
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAdd}
            disabled={busy}
          >
            Abrir pasta
          </button>
        </div>
      ) : (
        <motion.div
          className="project-table"
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <div className="project-table-head">
            <span>Projeto</span>
            <span>Caminho</span>
            <span>Status</span>
            <span>Ações</span>
          </div>
          {projects.map((project) => {
            const active = selectedId === project.id;
            const analyzed = Boolean(project.last_analyzed_at);
            return (
              <div
                key={project.id}
                className={`project-row${active ? " active" : ""}`}
                onClick={() => onSelect(project)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") onSelect(project);
                }}
                role="button"
                tabIndex={0}
              >
                <div className="project-name">
                  <strong title={project.name}>{project.name}</strong>
                </div>
                <span className="project-path" title={project.root_path}>
                  {shortPath(project.root_path)}
                </span>
                <span className={`status-pill${analyzed ? " ok" : ""}`}>
                  {analyzed ? "Analisado" : "Pendente"}
                </span>
                <div
                  className="row-actions actions"
                  onClick={(e) => e.stopPropagation()}
                  onKeyDown={(e) => e.stopPropagation()}
                >
                  <button
                    type="button"
                    className="btn btn-primary"
                    onClick={() => onRun(project)}
                    disabled={busy}
                  >
                    <Play size={14} />
                    Rodar
                  </button>
                  <button
                    type="button"
                    className="btn"
                    onClick={() => onSelect(project)}
                    disabled={busy}
                  >
                    Abrir
                  </button>
                  <button
                    type="button"
                    className="btn btn-icon btn-danger"
                    onClick={() => onDelete(project)}
                    aria-label="Remover projeto"
                    disabled={busy}
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              </div>
            );
          })}
        </motion.div>
      )}
    </div>
  );
}
