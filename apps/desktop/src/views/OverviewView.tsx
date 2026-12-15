import { motion } from "framer-motion";
import { Play } from "lucide-react";
import type { AnalysisResult, Project } from "../lib/types";

type Props = {
  project: Project | null;
  analysis: AnalysisResult | null;
  busy: boolean;
  onAnalyze: () => void;
  error?: string | null;
};

export function OverviewView({
  project,
  analysis,
  busy,
  onAnalyze,
  error,
}: Props) {
  if (!project) {
    return <p className="muted">Selecione um projeto em Projetos.</p>;
  }

  const stats = analysis?.stats;
  const languages = analysis?.languages?.languages ?? [];

  return (
    <motion.div
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.35 }}
    >
      <div className="panel">
        <div className="panel-header">
          <div>
            <h3 style={{ margin: 0 }}>{project.name}</h3>
            <p className="muted">{project.root_path}</p>
          </div>
          <button
            type="button"
            className="btn btn-primary"
            onClick={onAnalyze}
            disabled={busy}
          >
            <Play size={15} />
            {busy ? "Analisando…" : "Rodar análise"}
          </button>
        </div>
        <div className="panel-body">
          <div className="stats">
            <div className="stat">
              <strong>{stats?.entity_count ?? 0}</strong>
              <span>Entidades</span>
            </div>
            <div className="stat">
              <strong>{stats?.edge_count ?? 0}</strong>
              <span>Relações</span>
            </div>
            <div className="stat">
              <strong>{stats?.document_count ?? 0}</strong>
              <span>Docs</span>
            </div>
            <div className="stat">
              <strong>{stats?.file_count ?? 0}</strong>
              <span>Módulos</span>
            </div>
          </div>

          <div style={{ marginTop: "1.25rem" }} className="actions">
            {languages.map((lang) => (
              <span key={lang} className="badge electric">
                {lang}
              </span>
            ))}
            {!languages.length ? (
              <span className="badge">Sem linguagens detectadas ainda</span>
            ) : null}
          </div>

          {error ? <p className="toast-error">{error}</p> : null}
          {analysis ? (
            <p className="toast-ok">
              Última análise pronta · run {analysis.run_id.slice(0, 8)}
            </p>
          ) : null}
        </div>
      </div>
    </motion.div>
  );
}
