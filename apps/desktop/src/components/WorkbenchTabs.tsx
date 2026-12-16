import {
  Boxes,
  Database,
  FileText,
  GitBranch,
  Network,
} from "lucide-react";
import type { ViewId } from "../lib/types";

const tabs: Array<{ id: ViewId; label: string; icon: typeof Boxes }> = [
  { id: "overview", label: "Overview", icon: Boxes },
  { id: "graph", label: "Arquitetura", icon: Network },
  { id: "docs", label: "Docs", icon: FileText },
  { id: "impact", label: "Impacto", icon: GitBranch },
  { id: "database", label: "Dados", icon: Database },
];

type Props = {
  view: ViewId;
  projectName: string;
  onChange: (view: ViewId) => void;
  disabled?: boolean;
};

export function WorkbenchTabs({
  view,
  projectName,
  onChange,
  disabled,
}: Props) {
  return (
    <header className="workbench-bar">
      <div className="workbench-project">
        <span className="workbench-kicker">Collection</span>
        <strong title={projectName}>{projectName}</strong>
      </div>
      <nav className="workbench-tabs" aria-label="Views do projeto">
        {tabs.map((tab) => {
          const Icon = tab.icon;
          const active = view === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              className={`workbench-tab${active ? " active" : ""}`}
              onClick={() => onChange(tab.id)}
              disabled={disabled}
            >
              <Icon size={14} />
              {tab.label}
            </button>
          );
        })}
      </nav>
    </header>
  );
}
