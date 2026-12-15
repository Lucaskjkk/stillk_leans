import { motion } from "framer-motion";
import { FolderGit2, GitBranch, Trash2, Users } from "lucide-react";
import type { Project, Workspace } from "../lib/types";

type Props = {
  workspace: Workspace;
  projects: Project[];
  selectedId: string | null;
  onSelect: (project: Project) => void;
  onAdd: () => void;
  onDelete: (project: Project) => void;
  busy?: boolean;
};

function shortPath(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean);
  if (parts.length <= 3) return path;
  return `…/${parts.slice(-3).join("/")}`;
}

export function HomeView({
  workspace,
  projects,
  selectedId,
  onSelect,
  onAdd,
  onDelete,
  busy,
}: Props) {
  return (
    <div>
      <motion.div
        className="page-header"
        initial={{ opacity: 0, y: 8 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.3 }}
      >
        <div>
          <p className="page-kicker">workspace / {workspace.name}</p>
          <h2>
            Repositórios <span className="accent">locais</span>
          </h2>
          <p className="page-copy">
            Pastas no seu disco, análise estática, sem sync automático de
            source. Abra um repo e o Lens monta o mapa.
          </p>
          <div className="meta-chips">
            <span className="badge accent">
              <Users size={11} style={{ marginRight: 4 }} />
              {workspace.members.length === 0
                ? "só você"
                : `${workspace.members.length}/2 membros`}
            </span>
            <span className="badge">{projects.length} projetos</span>
          </div>
        </div>
        <button
          type="button"
          className="btn btn-primary"
          onClick={onAdd}
          disabled={busy}
        >
          <FolderGit2 size={15} />
          Abrir repositório
        </button>
      </motion.div>

      {projects.length === 0 ? (
        <motion.div
          className="empty-state"
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <div className="empty-icon">
            <GitBranch size={20} />
          </div>
          <h3>Nenhum repositório ainda</h3>
          <p>
            Abra uma pasta com código Python/Django para gerar grafo, docs e
            análise de impacto.
          </p>
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAdd}
            disabled={busy}
          >
            <FolderGit2 size={15} />
            Escolher pasta
          </button>
        </motion.div>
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
                  <div className="project-icon">
                    <FolderGit2 size={14} />
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <strong title={project.name}>{project.name}</strong>
                    <div className="sub">local · git/fs</div>
                  </div>
                </div>
                <span className="project-path" title={project.root_path}>
                  {shortPath(project.root_path)}
                </span>
                <span className={`status-pill${analyzed ? " ok" : ""}`}>
                  <span className="pulse" />
                  {analyzed ? "analisado" : "pendente"}
                </span>
                <div
                  className="row-actions actions"
                  onClick={(e) => e.stopPropagation()}
                  onKeyDown={(e) => e.stopPropagation()}
                >
                  <button
                    type="button"
                    className="btn"
                    onClick={() => onSelect(project)}
                  >
                    Abrir
                  </button>
                  <button
                    type="button"
                    className="btn btn-icon btn-danger"
                    onClick={() => onDelete(project)}
                    aria-label="Remover projeto"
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
