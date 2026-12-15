import {
  Boxes,
  FileText,
  GitBranch,
  Home,
  Network,
  Settings,
  Database,
} from "lucide-react";
import type { ViewId } from "../lib/types";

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
  projectName?: string | null;
  workspaceName?: string | null;
};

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
  projectName,
  workspaceName,
}: Props) {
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

      <div className="sidebar-footer">
        <span className="dot" />
        engine ready
        {"\n"}
        {workspaceName ? `ws/${workspaceName}` : "sem workspace"}
        {projectName ? `\nproj/${projectName}` : ""}
      </div>
    </aside>
  );
}
