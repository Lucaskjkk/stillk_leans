import { useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  Check,
  ChevronDown,
  FolderGit2,
  Plus,
  Settings,
  Trash2,
} from "lucide-react";
import { localProjects, projectForRemote } from "../lib/remoteProject";
import type { Profile, Project, RemoteRepo, ViewId, Workspace } from "../lib/types";
import { BrandLogo } from "./BrandLogo";
import { ConfirmDialog } from "./ConfirmDialog";
import { ProjectTitleDialog } from "./ProjectTitleDialog";
import { ProviderIcon } from "./ProviderIcons";

type PendingDelete =
  | { kind: "project"; project: Project }
  | { kind: "remote"; repo: RemoteRepo };

type Props = {
  view: ViewId;
  onChange: (view: ViewId) => void;
  profile: Profile | null;
  workspace: Workspace;
  workspaces: Workspace[];
  workspaceFocused: boolean;
  projects: Project[];
  selectedId: string | null;
  onSelectProject: (project: Project) => void;
  onAddProject: () => void;
  onDeleteProject: (project: Project) => void;
  onSwitchWorkspace: (workspace: Workspace) => void | Promise<void>;
  onCreateWorkspace: (name: string) => void | Promise<void>;
  remoteRepos?: RemoteRepo[];
  onAddRemote?: () => void;
  onOpenRemote?: (repo: RemoteRepo) => void;
  onRemoveRemote?: (repo: RemoteRepo) => void;
  busy?: boolean;
};

function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "?";
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return `${parts[0][0]}${parts[1][0]}`.toUpperCase();
}

function shortPath(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean);
  if (parts.length <= 2) return path;
  return `…/${parts.slice(-2).join("/")}`;
}

function remoteTitle(repo: RemoteRepo): string {
  const custom = repo.title?.trim();
  return custom || repo.name;
}

export function Sidebar({
  view,
  onChange,
  profile,
  workspace,
  workspaces,
  workspaceFocused,
  projects,
  selectedId,
  onSelectProject,
  onAddProject,
  onDeleteProject,
  onSwitchWorkspace,
  onCreateWorkspace,
  remoteRepos = [],
  onAddRemote,
  onOpenRemote,
  onRemoveRemote,
  busy,
}: Props) {
  const [accountOpen, setAccountOpen] = useState(false);
  const [workspaceOpen, setWorkspaceOpen] = useState(false);
  const [creatingWorkspace, setCreatingWorkspace] = useState(false);
  const [collectionsOpen, setCollectionsOpen] = useState(true);
  const collections = localProjects(projects);
  const [remotesOpen, setRemotesOpen] = useState(true);
  const [pendingDelete, setPendingDelete] = useState<PendingDelete | null>(
    null,
  );
  const accountRef = useRef<HTMLDivElement>(null);
  const workspaceRef = useRef<HTMLDivElement>(null);
  const profileLabel = profile?.display_name?.trim() || "Sem nome";

  const confirmTitle =
    pendingDelete?.kind === "project"
      ? "Excluir collection?"
      : pendingDelete?.kind === "remote"
        ? "Remover remoto?"
        : "";
  const confirmDescription =
    pendingDelete?.kind === "project"
      ? `Tem certeza que deseja excluir “${pendingDelete.project.name}”? Essa ação não pode ser desfeita.`
      : pendingDelete?.kind === "remote"
        ? `Tem certeza que deseja remover “${remoteTitle(pendingDelete.repo)}”?`
        : "";

  useEffect(() => {
    const onDocClick = (event: MouseEvent) => {
      const target = event.target as Node;
      if (!accountRef.current?.contains(target)) {
        setAccountOpen(false);
      }
      if (!workspaceRef.current?.contains(target)) {
        setWorkspaceOpen(false);
      }
    };
    document.addEventListener("mousedown", onDocClick);
    return () => document.removeEventListener("mousedown", onDocClick);
  }, []);

  return (
    <aside className="sidebar">
      <div className="sidebar-workspace-wrap" ref={workspaceRef}>
        <button
          type="button"
          className={`sidebar-workspace${workspaceOpen ? " open" : ""}`}
          onClick={() => {
            setAccountOpen(false);
            setWorkspaceOpen((v) => !v);
          }}
          title="Trocar ou adicionar workspace"
          aria-haspopup="menu"
          aria-expanded={workspaceOpen}
        >
          <div className="brand-mark brand-mark-logo">
            <BrandLogo variant="mark" size={28} />
          </div>
          <div className="sidebar-workspace-meta">
            <strong
              title={workspaceFocused ? workspace.name : "Selecionar workspace"}
            >
              {workspaceFocused ? workspace.name : "Selecionar workspace"}
            </strong>
            <span>Workspace</span>
          </div>
          <ChevronDown
            size={14}
            className={`sidebar-workspace-chevron${workspaceOpen ? " open" : ""}`}
          />
        </button>

        {workspaceOpen ? (
          <div className="workspace-popover" role="menu">
            <p className="workspace-popover-label">Workspaces</p>
            <div className="workspace-popover-list">
              {workspaces.map((item) => {
                const active = workspaceFocused && item.id === workspace.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    role="menuitemradio"
                    aria-checked={active}
                    className={`workspace-popover-item${active ? " active" : ""}`}
                    disabled={busy}
                    onClick={() => {
                      setWorkspaceOpen(false);
                      // Always open/focus the tab — including the already-active
                      // workspace after its tab was closed.
                      void onSwitchWorkspace(item);
                    }}
                  >
                    <span className="workspace-popover-copy">
                      <strong title={item.name}>{item.name}</strong>
                      <span>
                        {item.members.length === 0
                          ? "só você"
                          : `${item.members.length}/2 membros`}
                      </span>
                    </span>
                    {active ? <Check size={14} /> : null}
                  </button>
                );
              })}
            </div>
            <button
              type="button"
              className="workspace-popover-add"
              disabled={busy}
              onClick={() => {
                setWorkspaceOpen(false);
                setCreatingWorkspace(true);
              }}
            >
              <Plus size={14} />
              {workspaces.length <= 1
                ? "Adicionar workspace"
                : "Novo workspace"}
            </button>
          </div>
        ) : null}
      </div>

      <div className="sidebar-scroll">
        {workspaceFocused ? (
          <>
            <div className="sidebar-section">
              <div className="sidebar-section-head">
                <button
                  type="button"
                  className="sidebar-section-toggle"
                  onClick={() => setCollectionsOpen((v) => !v)}
                >
                  <ChevronDown
                    size={14}
                    className={`sidebar-chevron${collectionsOpen ? "" : " collapsed"}`}
                  />
                  <span>Collections</span>
                  <span className="sidebar-count">{collections.length}</span>
                </button>
                <button
                  type="button"
                  className="sidebar-section-add"
                  aria-label="Abrir pasta"
                  title="Abrir pasta"
                  onClick={onAddProject}
                  disabled={busy}
                >
                  <Plus size={14} />
                </button>
              </div>

              {collectionsOpen ? (
                <div className="sidebar-collection">
                  {collections.length === 0 ? (
                    <p className="sidebar-empty">Nenhum repositório local</p>
                  ) : (
                    collections.map((project) => {
                      const active = selectedId === project.id;
                      return (
                        <div
                          key={project.id}
                          className={`sidebar-item${active ? " active" : ""}`}
                        >
                          <button
                            type="button"
                            className="sidebar-item-main"
                            onClick={() => onSelectProject(project)}
                            title={project.root_path}
                          >
                            <FolderGit2 size={14} className="sidebar-item-icon" />
                            <span className="sidebar-item-copy">
                              <strong>{project.name}</strong>
                              <span>{shortPath(project.root_path)}</span>
                            </span>
                          </button>
                          <button
                            type="button"
                            className="sidebar-item-action"
                            aria-label={`Remover ${project.name}`}
                            disabled={busy}
                            onClick={(e) => {
                              e.stopPropagation();
                              setPendingDelete({ kind: "project", project });
                            }}
                          >
                            <Trash2 size={13} />
                          </button>
                        </div>
                      );
                    })
                  )}
                </div>
              ) : null}
            </div>

            <div className="sidebar-section">
              <div className="sidebar-section-head">
                <button
                  type="button"
                  className="sidebar-section-toggle"
                  onClick={() => setRemotesOpen((v) => !v)}
                >
                  <ChevronDown
                    size={14}
                    className={`sidebar-chevron${remotesOpen ? "" : " collapsed"}`}
                  />
                  <span>Remotos</span>
                  <span className="sidebar-count">{remoteRepos.length}</span>
                </button>
                {onAddRemote ? (
                  <button
                    type="button"
                    className="sidebar-section-add"
                    aria-label="Conectar remoto"
                    title="Conectar remoto"
                    onClick={onAddRemote}
                    disabled={busy}
                  >
                    <Plus size={14} />
                  </button>
                ) : null}
              </div>

              {remotesOpen ? (
                <div className="sidebar-collection">
                  {remoteRepos.length === 0 ? (
                    <p className="sidebar-empty">Nenhum remoto conectado</p>
                  ) : (
                    remoteRepos.map((repo) => (
                      <div
                        key={repo.id}
                        className={`sidebar-item${
                          projectForRemote(projects, repo)?.id === selectedId
                            ? " active"
                            : ""
                        }`}
                      >
                        <button
                          type="button"
                          className="sidebar-item-main"
                          onClick={() => onOpenRemote?.(repo)}
                          disabled={!onOpenRemote || busy}
                        >
                          <span className="sidebar-item-icon remote">
                            <ProviderIcon provider={repo.provider} size={14} />
                          </span>
                          <span className="sidebar-item-copy">
                            <strong>{remoteTitle(repo)}</strong>
                            <span>
                              {repo.owner}/{repo.name}
                            </span>
                          </span>
                        </button>
                        {onRemoveRemote ? (
                          <button
                            type="button"
                            className="sidebar-item-action"
                            aria-label={`Remover ${remoteTitle(repo)}`}
                            disabled={busy}
                            onClick={() =>
                              setPendingDelete({ kind: "remote", repo })
                            }
                          >
                            <Trash2 size={13} />
                          </button>
                        ) : null}
                      </div>
                    ))
                  )}
                </div>
              ) : null}
            </div>
          </>
        ) : (
          <p className="sidebar-empty sidebar-empty-prompt">
            Escolha um workspace acima para ver collections e remotos.
          </p>
        )}
      </div>

      {createPortal(
        <ConfirmDialog
          open={pendingDelete !== null}
          title={confirmTitle}
          description={confirmDescription}
          confirmLabel={
            pendingDelete?.kind === "remote" ? "Remover" : "Excluir"
          }
          busy={busy}
          onCancel={() => {
            if (!busy) setPendingDelete(null);
          }}
          onConfirm={() => {
            if (!pendingDelete) return;
            if (pendingDelete.kind === "project") {
              onDeleteProject(pendingDelete.project);
            } else {
              onRemoveRemote?.(pendingDelete.repo);
            }
            setPendingDelete(null);
          }}
        />,
        document.body,
      )}

      {createPortal(
        <ProjectTitleDialog
          open={creatingWorkspace}
          suggestedTitle=""
          heading="Novo workspace"
          description="Crie outro workspace local para organizar collections e remotos."
          fieldLabel="Nome"
          placeholder="ex.: axis, client-a"
          confirmLabel="Criar"
          busy={busy}
          onCancel={() => {
            if (!busy) setCreatingWorkspace(false);
          }}
          onConfirm={(name) => {
            setCreatingWorkspace(false);
            void onCreateWorkspace(name);
          }}
        />,
        document.body,
      )}

      <div className="account-footer" ref={accountRef}>
        {accountOpen ? (
          <div className="account-popover">
            <button
              type="button"
              className="account-menu-item"
              onClick={() => {
                setAccountOpen(false);
                onChange("settings");
              }}
            >
              <Settings size={14} />
              Configurações
            </button>
          </div>
        ) : null}

        <button
          type="button"
          className={`account-trigger${accountOpen || view === "settings" ? " open" : ""}`}
          onClick={() => {
            setWorkspaceOpen(false);
            setAccountOpen((v) => !v);
          }}
        >
          <span className="account-avatar">{initials(profileLabel)}</span>
          <span className="account-meta">
            <strong title={profileLabel}>{profileLabel}</strong>
            <span title={workspaceFocused ? workspace.name : "Sem workspace"}>
              {workspaceFocused ? workspace.name : "Sem workspace"}
            </span>
          </span>
        </button>
      </div>
    </aside>
  );
}
