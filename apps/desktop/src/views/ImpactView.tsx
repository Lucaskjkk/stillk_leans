import { useState } from "react";
import { motion } from "framer-motion";
import { GitBranch } from "lucide-react";
import type { ImpactReport, Project } from "../lib/types";

type Props = {
  project: Project | null;
  report: ImpactReport | null;
  history: ImpactReport[];
  busy: boolean;
  onRun: (target: string, changeKind: string) => void;
  error?: string | null;
};

export function ImpactView({
  project,
  report,
  history,
  busy,
  onRun,
  error,
}: Props) {
  const [target, setTarget] = useState("preco");
  const [changeKind, setChangeKind] = useState("field_change");

  if (!project) {
    return <p className="muted">Selecione um projeto primeiro.</p>;
  }

  return (
    <div>
      <div className="panel" style={{ marginBottom: "1rem" }}>
        <div className="panel-header">
          <div>
            <h3 style={{ margin: 0 }}>Change Impact Analysis</h3>
            <p className="muted">
              Ex.: alterar `Produto.preco` e ver consumidores.
            </p>
          </div>
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !target.trim()}
            onClick={() => onRun(target.trim(), changeKind)}
          >
            <GitBranch size={15} />
            {busy ? "Rastreando…" : "Analisar impacto"}
          </button>
        </div>
        <div className="panel-body" style={{ display: "grid", gap: "0.85rem" }}>
          <div className="field">
            <label htmlFor="impact-target">Alvo (qualified name ou campo)</label>
            <input
              id="impact-target"
              value={target}
              onChange={(e) => setTarget(e.target.value)}
              placeholder="Product.preco ou preco"
            />
          </div>
          <div className="field">
            <label htmlFor="impact-kind">Tipo de mudança</label>
            <select
              id="impact-kind"
              value={changeKind}
              onChange={(e) => setChangeKind(e.target.value)}
            >
              <option value="field_change">field_change</option>
              <option value="rename">rename</option>
              <option value="delete">delete</option>
            </select>
          </div>
          {error ? <p className="toast-error">{error}</p> : null}
        </div>
      </div>

      {report ? (
        <motion.div
          className="panel"
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
        >
          <div className="panel-header">
            <div>
              <h3 style={{ margin: 0 }}>Resultado</h3>
              <p className="muted">{report.summary}</p>
            </div>
          </div>
          <div className="panel-body">
            <div className="stats" style={{ marginBottom: "1rem" }}>
              <div className="stat">
                <strong>{report.impacted_entities.length}</strong>
                <span>Entidades</span>
              </div>
              <div className="stat">
                <strong>{report.files.length}</strong>
                <span>Arquivos</span>
              </div>
              <div className="stat">
                <strong>{report.edges.length}</strong>
                <span>Relações</span>
              </div>
              <div className="stat">
                <strong>{report.query.change_kind}</strong>
                <span>Mudança</span>
              </div>
            </div>
            <div className="list">
              {report.impacted_entities.map((e) => (
                <div key={e.id} className="list-item">
                  <div>
                    <strong>{e.qualified_name}</strong>
                    <p className="muted">
                      {e.file_path}:{e.line_start}
                    </p>
                  </div>
                  <span className="badge electric">{e.kind}</span>
                </div>
              ))}
            </div>
          </div>
        </motion.div>
      ) : null}

      {history.length > 0 ? (
        <div style={{ marginTop: "1rem" }}>
          <p className="muted">Histórico recente</p>
          <div className="list" style={{ marginTop: 8 }}>
            {history.map((h, i) => (
              <div key={i} className="list-item">
                <div>
                  <strong>{h.query.target_qualified_name}</strong>
                  <p className="muted">{h.summary}</p>
                </div>
              </div>
            ))}
          </div>
        </div>
      ) : null}
    </div>
  );
}
