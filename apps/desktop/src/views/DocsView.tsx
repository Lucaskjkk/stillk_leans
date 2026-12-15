import { useMemo, useState } from "react";
import { motion } from "framer-motion";
import type { AnalysisResult } from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
};

export function DocsView({ analysis }: Props) {
  const [query, setQuery] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);

  const docs = useMemo(() => {
    const all = analysis?.documents ?? [];
    const q = query.trim().toLowerCase();
    if (!q) return all;
    return all.filter(
      (d) =>
        d.title.toLowerCase().includes(q) ||
        (d.summary || "").toLowerCase().includes(q) ||
        (d.responsibility || "").toLowerCase().includes(q),
    );
  }, [analysis, query]);

  const selected =
    docs.find((d) => d.entity_id === selectedId) || docs[0] || null;

  if (!analysis) {
    return <p className="muted">Rode uma análise para gerar documentação.</p>;
  }

  return (
    <div>
      <div className="search-bar">
        <div className="field" style={{ flex: 1 }}>
          <label htmlFor="doc-search">Pesquisar documentação</label>
          <input
            id="doc-search"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Product, apply_discount, services…"
          />
        </div>
      </div>

      <div className="split">
        <div className="list">
          {docs.slice(0, 200).map((doc) => (
            <button
              key={doc.entity_id + doc.title}
              type="button"
              className={`list-item${selected?.entity_id === doc.entity_id ? " active" : ""}`}
              onClick={() => setSelectedId(doc.entity_id)}
            >
              <div>
                <strong style={{ fontSize: "0.9rem" }}>{doc.title}</strong>
                <p className="muted">{doc.summary || doc.responsibility}</p>
              </div>
              <span className="badge accent">
                {String(doc.body_json?.kind || "doc")}
              </span>
            </button>
          ))}
        </div>

        <motion.div
          className="panel"
          key={selected?.entity_id || "empty"}
          initial={{ opacity: 0, x: 8 }}
          animate={{ opacity: 1, x: 0 }}
        >
          {selected ? (
            <>
              <div className="panel-header">
                <div>
                  <h3 style={{ margin: 0 }}>{selected.title}</h3>
                  <p className="muted">
                    provenance: {selected.provenance || "fact"}
                  </p>
                </div>
              </div>
              <div className="panel-body">
                <p>{selected.responsibility}</p>
                {selected.inputs?.length ? (
                  <p className="muted" style={{ marginTop: 12 }}>
                    Inputs: {selected.inputs.join(", ")}
                  </p>
                ) : null}
                {selected.dependencies?.length ? (
                  <p className="muted">
                    Dependências: {selected.dependencies.join(", ")}
                  </p>
                ) : null}
                {selected.evidence?.map((ev, i) => (
                  <p key={i} className="muted" style={{ marginTop: 12 }}>
                    Evidência: `{ev.path}` L{ev.line_start}–{ev.line_end}
                  </p>
                ))}
              </div>
            </>
          ) : (
            <div className="panel-body">
              <p className="muted">Nenhum documento encontrado.</p>
            </div>
          )}
        </motion.div>
      </div>
    </div>
  );
}
