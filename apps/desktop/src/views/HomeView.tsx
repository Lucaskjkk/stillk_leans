import { useEffect, useRef, useState } from "react";
import { motion } from "framer-motion";
import {
  ChevronRight,
  FolderGit2,
  FolderOpen,
  Link2,
  Trash2,
} from "lucide-react";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { ProjectTitleDialog } from "../components/ProjectTitleDialog";
import { ProviderIcon } from "../components/ProviderIcons";
import { parseRemoteRepo } from "../lib/api";
import { localProjects } from "../lib/remoteProject";
import type { Project, RemoteRepo, Workspace } from "../lib/types";

type Props = {
  workspace: Workspace;
  projects: Project[];
  remoteRepos?: RemoteRepo[];
  onAdd: () => void;
  onAddRemote?: (repo: RemoteRepo) => Promise<void> | void;
  onOpenRemote?: (repo: RemoteRepo) => void;
  onRemoveRemote?: (repo: RemoteRepo) => void;
  forceRemoteForm?: boolean;
  onRemoteFormHandled?: () => void;
  busy?: boolean;
};

function providerLabel(provider: RemoteRepo["provider"]): string {
  if (provider === "github") return "GitHub";
  if (provider === "bitbucket") return "Bitbucket";
  return "GitLab";
}

function remoteTitle(repo: RemoteRepo): string {
  const custom = repo.title?.trim();
  return custom || repo.name;
}

export function HomeView({
  workspace,
  projects,
  remoteRepos = [],
  onAdd,
  onAddRemote,
  onOpenRemote,
  onRemoveRemote,
  forceRemoteForm = false,
  onRemoteFormHandled,
  busy,
}: Props) {
  const locals = localProjects(projects);
  const isEmpty = locals.length === 0 && remoteRepos.length === 0;
  const [connecting, setConnecting] = useState(forceRemoteForm);
  const [remoteUrl, setRemoteUrl] = useState("");
  const [remoteError, setRemoteError] = useState<string | null>(null);
  const [addingRemote, setAddingRemote] = useState(false);
  const [pendingRemote, setPendingRemote] = useState<RemoteRepo | null>(null);
  const [titleDraft, setTitleDraft] = useState<RemoteRepo | null>(null);
  const submitEpoch = useRef(0);

  useEffect(() => {
    if (forceRemoteForm) {
      setConnecting(true);
      setRemoteError(null);
      onRemoteFormHandled?.();
    }
  }, [forceRemoteForm, onRemoteFormHandled]);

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
      setTitleDraft(parsed);
    } finally {
      if (epoch === submitEpoch.current) {
        setAddingRemote(false);
      }
    }
  };

  const confirmRemoteTitle = async (title: string) => {
    if (!onAddRemote || !titleDraft) return;
    setAddingRemote(true);
    try {
      await onAddRemote({ ...titleDraft, title });
      setTitleDraft(null);
      setRemoteUrl("");
      setConnecting(false);
    } finally {
      setAddingRemote(false);
    }
  };

  const dialogs = (
    <>
      <ProjectTitleDialog
        open={titleDraft !== null}
        suggestedTitle={titleDraft?.name ?? ""}
        heading="Título do remoto"
        description="O nome do repositório vem como sugestão. Edite se quiser outro título principal."
        confirmLabel="Adicionar remoto"
        busy={addingRemote || busy}
        onCancel={() => {
          if (!addingRemote) setTitleDraft(null);
        }}
        onConfirm={(title) => {
          void confirmRemoteTitle(title);
        }}
      />
      <ConfirmDialog
        open={pendingRemote !== null}
        title="Remover remoto?"
        description={
          pendingRemote
            ? `Tem certeza que deseja remover “${remoteTitle(pendingRemote)}”?`
            : ""
        }
        confirmLabel="Remover"
        busy={busy}
        onCancel={() => {
          if (!busy) setPendingRemote(null);
        }}
        onConfirm={() => {
          if (!pendingRemote || !onRemoveRemote) return;
          onRemoveRemote(pendingRemote);
          setPendingRemote(null);
        }}
      />
    </>
  );

  const remoteForm = connecting ? (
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
  ) : null;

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
            Abra um repositório local ou conecte um remoto. Os projetos aparecem
            na sidebar, no estilo de collections.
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

          {remoteForm}
        </motion.div>
        {dialogs}
      </div>
    );
  }

  return (
    <div className="home-screen home-hub">
      <motion.div
        className="page-header home-header"
        initial={{ opacity: 0, y: 8 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.3 }}
      >
        <div>
          <p className="page-kicker">workspace / {workspace.name}</p>
          <h2>
            {locals.length === 0 ? "Selecione um remoto" : "Selecione uma collection"}
          </h2>
          <p className="page-copy">
            {locals.length === 0
              ? "Abra o repositório remoto para ver o run e as métricas. Ele fica em Remotos, não em Collections."
              : "Escolha um repositório na sidebar para abrir Overview, grafo, docs e impacto — como uma collection no Postman."}
          </p>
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
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAdd}
            disabled={busy}
          >
            <FolderGit2 size={15} />
            Abrir pasta
          </button>
        </div>
      </motion.div>

      {remoteForm}

      {remoteRepos.length > 0 ? (
        <motion.div
          className="remote-repos-panel"
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <div className="remote-repos-head">
            <strong>Remotos</strong>
            <span className="muted">
              Conectados pela URL. Não precisam de pasta local.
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
                    <strong>{remoteTitle(repo)}</strong>
                    <div
                      className="muted"
                      style={{
                        fontFamily: "var(--font-mono)",
                        fontSize: "0.72rem",
                      }}
                    >
                      {repo.owner}/{repo.name}
                    </div>
                  </div>
                </div>
                <div className="actions">
                  {onOpenRemote ? (
                    <button
                      type="button"
                      className="btn"
                      onClick={() => onOpenRemote(repo)}
                      disabled={busy}
                    >
                      <FolderGit2 size={14} />
                      Abrir
                    </button>
                  ) : null}
                  {onRemoveRemote ? (
                    <button
                      type="button"
                      className="btn btn-icon btn-danger"
                      aria-label={`Remover ${remoteTitle(repo)}`}
                      onClick={() => setPendingRemote(repo)}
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

      {dialogs}
    </div>
  );
}
