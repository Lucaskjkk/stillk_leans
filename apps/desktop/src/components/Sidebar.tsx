import { useEffect, useRef, useState } from "react";
import {
  Boxes,
  ChevronUp,
  Database,
  FileText,
  GitBranch,
  Home,
  Network,
  Pencil,
  Settings,
  UserRound,
} from "lucide-react";
import type { Profile, ViewId, Workspace } from "../lib/types";

const explore: Array<{ id: ViewId; label: string; icon: typeof Home }> = [
  { id: "home", label: "Projetos", icon: Home },
  { id: "overview", label: "Overview", icon: Boxes },
  { id: "graph", label: "Arquitetura", icon: Network },
];

const insights: Array<{ id: ViewId; label: string; icon: typeof Home }> = [
  { id: "docs", label: "Docs", icon: FileText },
  { id: "impact", label: "Impacto", icon: GitBranch },
  { id: "database", label: "Dados", icon: Database },
  { id: "settings", label: "Config", icon: Settings },
];

type Props = {
  view: ViewId;
  onChange: (view: ViewId) => void;
  profile: Profile | null;
  workspace: Workspace;
  onSaveProfile: (displayName: string, email?: string) => Promise<void>;
  onSaveWorkspace: (name: string) => Promise<void>;
};

function initials(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "?";
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return `${parts[0][0]}${parts[1][0]}`.toUpperCase();
}

function NavGroup({
  label,
  items,
  view,
  onChange,
}: {
  label: string;
  items: typeof explore;
  view: ViewId;
  onChange: (view: ViewId) => void;
}) {
  return (
    <div>
      <div className="nav-label">{label}</div>
      <nav className="nav">
        {items.map((item) => {
          const Icon = item.icon;
          const active = view === item.id;
          return (
            <button
              key={item.id}
              type="button"
              className={`nav-btn${active ? " active" : ""}`}
              onClick={() => onChange(item.id)}
            >
              <Icon size={15} className="nav-icon" />
              {item.label}
            </button>
          );
        })}
      </nav>
    </div>
  );
}

export function Sidebar({
  view,
  onChange,
  profile,
  workspace,
  onSaveProfile,
  onSaveWorkspace,
}: Props) {
  const [open, setOpen] = useState(false);
  const [mode, setMode] = useState<"menu" | "profile" | "workspace">("menu");
  const [displayName, setDisplayName] = useState(profile?.display_name ?? "");
  const [email, setEmail] = useState(profile?.email ?? "");
  const [workspaceName, setWorkspaceName] = useState(workspace.name);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    setDisplayName(profile?.display_name ?? "");
    setEmail(profile?.email ?? "");
  }, [profile]);

  useEffect(() => {
    setWorkspaceName(workspace.name);
  }, [workspace.name]);

  useEffect(() => {
    const onDocClick = (event: MouseEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
        setMode("menu");
        setError(null);
      }
    };
    document.addEventListener("mousedown", onDocClick);
    return () => document.removeEventListener("mousedown", onDocClick);
  }, []);

  const profileLabel = profile?.display_name?.trim() || "Sem nome";

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark">SL</div>
        <div className="brand-text">
          <strong>Stillk Lens</strong>
          <span>v0.1 · local-first</span>
        </div>
      </div>

      <NavGroup label="Explore" items={explore} view={view} onChange={onChange} />
      <NavGroup
        label="Insights"
        items={insights}
        view={view}
        onChange={onChange}
      />

      <div className="account-footer" ref={rootRef}>
        {open ? (
          <div className="account-popover">
            {mode === "menu" ? (
              <>
                <div className="account-popover-head">
                  <strong>{profileLabel}</strong>
                  <span>{workspace.name}</span>
                </div>
                <button
                  type="button"
                  className="account-menu-item"
                  onClick={() => setMode("profile")}
                >
                  <UserRound size={14} />
                  Editar perfil
                </button>
                <button
                  type="button"
                  className="account-menu-item"
                  onClick={() => setMode("workspace")}
                >
                  <Pencil size={14} />
                  Editar workspace
                </button>
              </>
            ) : null}

            {mode === "profile" ? (
              <div className="account-edit">
                <strong>Editar perfil</strong>
                <div className="field">
                  <label htmlFor="profile-name">Nome</label>
                  <input
                    id="profile-name"
                    value={displayName}
                    onChange={(e) => setDisplayName(e.target.value)}
                    disabled={saving}
                  />
                </div>
                <div className="field">
                  <label htmlFor="profile-email">E-mail</label>
                  <input
                    id="profile-email"
                    type="email"
                    value={email ?? ""}
                    onChange={(e) => setEmail(e.target.value)}
                    disabled={saving}
                  />
                </div>
                {error ? <p className="toast-error">{error}</p> : null}
                <div className="actions">
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={saving || !displayName.trim()}
                    onClick={async () => {
                      setSaving(true);
                      setError(null);
                      try {
                        await onSaveProfile(
                          displayName.trim(),
                          email.trim() || undefined,
                        );
                        setMode("menu");
                        setOpen(false);
                      } catch (e) {
                        setError(String(e));
                      } finally {
                        setSaving(false);
                      }
                    }}
                  >
                    Salvar
                  </button>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    disabled={saving}
                    onClick={() => {
                      setMode("menu");
                      setError(null);
                    }}
                  >
                    Voltar
                  </button>
                </div>
              </div>
            ) : null}

            {mode === "workspace" ? (
              <div className="account-edit">
                <strong>Editar workspace</strong>
                <div className="field">
                  <label htmlFor="ws-edit-name">Nome</label>
                  <input
                    id="ws-edit-name"
                    value={workspaceName}
                    onChange={(e) => setWorkspaceName(e.target.value)}
                    disabled={saving}
                  />
                </div>
                {error ? <p className="toast-error">{error}</p> : null}
                <div className="actions">
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={saving || !workspaceName.trim()}
                    onClick={async () => {
                      setSaving(true);
                      setError(null);
                      try {
                        await onSaveWorkspace(workspaceName.trim());
                        setMode("menu");
                        setOpen(false);
                      } catch (e) {
                        setError(String(e));
                      } finally {
                        setSaving(false);
                      }
                    }}
                  >
                    Salvar
                  </button>
                  <button
                    type="button"
                    className="btn btn-ghost"
                    disabled={saving}
                    onClick={() => {
                      setMode("menu");
                      setError(null);
                    }}
                  >
                    Voltar
                  </button>
                </div>
              </div>
            ) : null}
          </div>
        ) : null}

        <button
          type="button"
          className={`account-trigger${open ? " open" : ""}`}
          onClick={() => {
            setOpen((v) => !v);
            setMode("menu");
            setError(null);
          }}
        >
          <span className="account-avatar">{initials(profileLabel)}</span>
          <span className="account-meta">
            <strong title={profileLabel}>{profileLabel}</strong>
            <span title={workspace.name}>{workspace.name}</span>
          </span>
          <ChevronUp size={14} className="account-caret" />
        </button>
      </div>
    </aside>
  );
}
