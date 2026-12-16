import { useEffect, useRef, useState } from "react";
import {
  Boxes,
  Database,
  FileText,
  GitBranch,
  Home,
  Network,
  Settings,
} from "lucide-react";
import type { Profile, ViewId, Workspace } from "../lib/types";
import { BrandLogo } from "./BrandLogo";

const explore: Array<{ id: ViewId; label: string; icon: typeof Home }> = [
  { id: "home", label: "Projetos", icon: Home },
  { id: "overview", label: "Overview", icon: Boxes },
  { id: "graph", label: "Arquitetura", icon: Network },
];

const insights: Array<{ id: ViewId; label: string; icon: typeof Home }> = [
  { id: "docs", label: "Docs", icon: FileText },
  { id: "impact", label: "Impacto", icon: GitBranch },
  { id: "database", label: "Dados", icon: Database },
];

type Props = {
  view: ViewId;
  onChange: (view: ViewId) => void;
  profile: Profile | null;
  workspace: Workspace;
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

export function Sidebar({ view, onChange, profile, workspace }: Props) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const profileLabel = profile?.display_name?.trim() || "Sem nome";

  useEffect(() => {
    const onDocClick = (event: MouseEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", onDocClick);
    return () => document.removeEventListener("mousedown", onDocClick);
  }, []);

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark brand-mark-logo">
          <BrandLogo variant="mark" size={32} />
        </div>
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
            <button
              type="button"
              className="account-menu-item"
              onClick={() => {
                setOpen(false);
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
          className={`account-trigger${open || view === "settings" ? " open" : ""}`}
          onClick={() => setOpen((v) => !v)}
        >
          <span className="account-avatar">{initials(profileLabel)}</span>
          <span className="account-meta">
            <strong title={profileLabel}>{profileLabel}</strong>
            <span title={workspace.name}>{workspace.name}</span>
          </span>
        </button>
      </div>
    </aside>
  );
}
