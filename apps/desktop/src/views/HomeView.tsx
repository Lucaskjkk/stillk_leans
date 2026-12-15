import { motion } from "framer-motion";
import { FolderGit2, Trash2 } from "lucide-react";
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
      <motion.section
        className="hero"
        initial={{ opacity: 0, y: 10 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.35 }}
      >
        <p className="hero-kicker">workspace · {workspace.name}</p>
        <h2>Adicione um repositório</h2>
        <p className="hero-copy">
          Escolha uma pasta local com código. A análise é estática e roda no
          seu Mac — nada de source enviado por padrão.
        </p>
        <div className="actions">
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAdd}
            disabled={busy}
          >
            <FolderGit2 size={16} />
            Abrir repositório
          </button>
        </div>
        {workspace.members.length > 0 ? (
          <p className="muted" style={{ marginTop: 12 }}>
            Membros:{" "}
            {workspace.members.map((m) => m.email).join(" · ") || "só você"}
          </p>
        ) : (
          <p className="muted" style={{ marginTop: 12 }}>
            Workspace sem convites — só você por enquanto.
          </p>
        )}
      </motion.section>

      <motion.div
        className="grid-cards"
        initial="hidden"
        animate="show"
        variants={{
          hidden: {},
          show: { transition: { staggerChildren: 0.05 } },
        }}
      >
        {projects.length === 0 ? (
          <motion.div
            className="card"
            variants={{
              hidden: { opacity: 0, y: 8 },
              show: { opacity: 1, y: 0 },
            }}
          >
            <h3>Nenhum projeto</h3>
            <p>
              Depois de abrir um repositório, ele aparece aqui para análise,
              docs e grafo.
            </p>
          </motion.div>
        ) : (
          projects.map((project) => (
            <motion.div
              key={project.id}
              className="card"
              variants={{
                hidden: { opacity: 0, y: 8 },
                show: { opacity: 1, y: 0 },
              }}
              style={{
                outline:
                  selectedId === project.id
                    ? "1px solid rgba(63,185,80,0.55)"
                    : undefined,
              }}
            >
              <div
                role="button"
                tabIndex={0}
                onClick={() => onSelect(project)}
                onKeyDown={(e) => {
                  if (e.key === "Enter") onSelect(project);
                }}
              >
                <h3 title={project.name}>{project.name}</h3>
                <span className="card-path" title={project.root_path}>
                  {project.root_path}
                </span>
                <p style={{ marginTop: 8 }}>
                  {project.last_analyzed_at
                    ? `Analisado · ${project.last_analyzed_at}`
                    : "Sem análise ainda"}
                </p>
              </div>
              <div className="actions" style={{ marginTop: 12 }}>
                <button
                  type="button"
                  className="btn"
                  onClick={() => onSelect(project)}
                >
                  Abrir
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={() => onDelete(project)}
                  aria-label="Remover projeto"
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </motion.div>
          ))
        )}
      </motion.div>
    </div>
  );
}
