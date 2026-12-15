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

const items: Array<{ id: ViewId; label: string; icon: typeof Home }> = [
  { id: "home", label: "Projetos", icon: Home },
  { id: "overview", label: "Overview", icon: Boxes },
  { id: "graph", label: "Arquitetura", icon: Network },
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
          <span>oss · local-first</span>
        </div>
      </div>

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
              <Icon size={15} />
              {item.label}
            </button>
          );
        })}
      </nav>

      <div className="sidebar-footer">
        {workspaceName ? `ws/${workspaceName}` : "sem workspace"}
        {projectName ? `\nproj/${projectName}` : ""}
      </div>
    </aside>
  );
}
