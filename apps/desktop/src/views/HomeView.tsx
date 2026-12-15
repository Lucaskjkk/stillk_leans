import { motion } from "framer-motion";
import { FolderPlus, Trash2 } from "lucide-react";
import type { Project } from "../lib/types";

type Props = {
  projects: Project[];
  selectedId: string | null;
  onSelect: (project: Project) => void;
  onAdd: () => void;
  onDelete: (project: Project) => void;
  busy?: boolean;
};

export function HomeView({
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
        initial={{ opacity: 0, y: 18 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.55, ease: [0.22, 1, 0.36, 1] }}
      >
        <p className="hero-kicker">Stillk Lens Alpha</p>
        <h2>Conectou o repositório. Já está entendendo.</h2>
        <p className="hero-copy">
          Transforme código, modelos e banco em conhecimento visual,
          pesquisável e documentado — local-first, sem enviar source por
          padrão.
        </p>
        <div className="actions">
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAdd}
            disabled={busy}
          >
            <FolderPlus size={16} />
            Abrir projeto
          </button>
        </div>
      </motion.section>

      <motion.div
        className="grid-cards"
        initial="hidden"
        animate="show"
        variants={{
          hidden: {},
          show: { transition: { staggerChildren: 0.06 } },
        }}
      >
        {projects.length === 0 ? (
          <motion.div
            className="card"
            variants={{
              hidden: { opacity: 0, y: 10 },
              show: { opacity: 1, y: 0 },
            }}
          >
            <h3>Nenhum projeto ainda</h3>
            <p>
              Selecione uma pasta com código Python/Django para começar a
              análise estática.
            </p>
          </motion.div>
        ) : (
          projects.map((project) => (
            <motion.div
              key={project.id}
              className="card"
              variants={{
                hidden: { opacity: 0, y: 10 },
                show: { opacity: 1, y: 0 },
              }}
              style={{
                outline:
                  selectedId === project.id
                    ? "1px solid rgba(59,139,255,0.55)"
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
                <h3>{project.name}</h3>
                <p>{project.root_path}</p>
                <p style={{ marginTop: 8 }}>
                  {project.last_analyzed_at
                    ? `Analisado · ${project.last_analyzed_at}`
                    : "Ainda sem análise"}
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
