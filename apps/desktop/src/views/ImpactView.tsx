import { useMemo, useState } from "react";
import { motion } from "framer-motion";
import { GitBranch, Search } from "lucide-react";
import type { AnalysisResult, Entity, ImpactReport, Project } from "../lib/types";

type Props = {
  project: Project | null;
  analysis: AnalysisResult | null;
  report: ImpactReport | null;
  history: ImpactReport[];
  busy: boolean;
  onRun: (target: string, changeKind: string) => void;
  onRecall?: (report: ImpactReport) => void;
  error?: string | null;
};

const CHANGES = [
  {
    id: "field_change",
    title: "Mudar o valor",
    detail: "Quem lê esse nome pode passar a ver outro resultado.",
  },
  {
    id: "rename",
    title: "Renomear",
    detail: "Referências ao nome antigo e imports do arquivo precisam ser atualizados.",
  },
  {
    id: "delete",
    title: "Remover",
    detail: "Usos diretos quebram, e quem importa o arquivo também.",
  },
] as const;

const PICKABLE = new Set([
  "function",
  "method",
  "class",
  "variable",
  "module",
  "django_model",
]);

function kindLabel(kind: string): string {
  switch (kind) {
    case "module":
      return "módulo";
    case "class":
      return "classe";
    case "django_model":
      return "modelo";
    case "function":
      return "função";
    case "method":
      return "método";
    case "variable":
      return "variável";
    default:
      return kind;
  }
}

function roleLabel(role: string | undefined): string {
  switch (role) {
    case "usa":
      return "Usa o nome";
    case "declara":
      return "Declara";
    case "importa":
      return "Importa o arquivo";
    default:
      return "Relacionado";
  }
}

function shortName(entity: { name?: string; qualified_name: string }): string {
  return entity.name || entity.qualified_name.split(".").pop() || entity.qualified_name;
}

export function ImpactView({
  project,
  analysis,
  report,
  history,
  busy,
  onRun,
  onRecall,
  error,
}: Props) {
  const [query, setQuery] = useState("");
  const [target, setTarget] = useState("");
  const [changeKind, setChangeKind] = useState<string>("field_change");

  const symbols = useMemo(() => {
    const q = query.trim().toLowerCase();
    return (analysis?.entities ?? [])
      .filter((entity) => PICKABLE.has(entity.kind))
      .filter((entity) => {
        if (!q) return true;
        return (
          entity.qualified_name.toLowerCase().includes(q) ||
          entity.name.toLowerCase().includes(q) ||
          entity.file_path.toLowerCase().includes(q)
        );
      })
      .sort((a, b) => a.qualified_name.localeCompare(b.qualified_name))
      .slice(0, 80);
  }, [analysis, query]);

  const selected = useMemo(
    () =>
      (analysis?.entities ?? []).find(
        (entity) => entity.qualified_name === target || entity.name === target,
      ) ?? null,
    [analysis, target],
  );

  if (!project) {
    return <p className="muted">Selecione um projeto primeiro.</p>;
  }

  const byId = new Map((report?.impacted_entities ?? []).map((entity) => [entity.id, entity]));
  for (const entity of report?.targets ?? []) byId.set(entity.id, entity);

  return (
    <div className="impact-screen">
      <div className="panel">
        <div className="panel-header">
          <div>
            <p className="page-kicker">impacto</p>
            <h3 style={{ margin: "0.15rem 0 0" }}>O que essa mudança afeta</h3>
            <p className="muted" style={{ margin: "0.35rem 0 0" }}>
              Escolha um símbolo do projeto e o tipo de mudança. O resultado
              mostra quem usa o nome e quais arquivos revisar.
            </p>
          </div>
          <button
            type="button"
            className="btn btn-primary"
            disabled={busy || !target.trim()}
            onClick={() => onRun(target.trim(), changeKind)}
          >
            <GitBranch size={15} />
            {busy ? "Rastreando…" : "Ver impacto"}
          </button>
        </div>
        <div className="panel-body impact-form">
          {!analysis ? (
            <p className="muted">
              Rode o projeto antes. Sem a análise não há símbolos para escolher.
            </p>
          ) : (
            <>
              <div className="field">
                <label htmlFor="impact-search">Símbolo</label>
                <div className="impact-search">
                  <Search size={14} />
                  <input
                    id="impact-search"
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder="Busque por nome ou arquivo"
                  />
                </div>
                <p className="field-hint">
                  {selected
                    ? `Selecionado: ${selected.qualified_name}`
                    : "Clique em um símbolo da lista."}
                </p>
              </div>
              <div className="impact-symbols" role="listbox" aria-label="Símbolos do projeto">
                {symbols.length === 0 ? (
                  <p className="docs-empty">Nenhum símbolo com esse filtro.</p>
                ) : (
                  symbols.map((entity) => {
                    const active = entity.qualified_name === target;
                    return (
                      <button
                        key={entity.id}
                        type="button"
                        role="option"
                        aria-selected={active}
                        className={`impact-symbol${active ? " active" : ""}`}
                        onClick={() => setTarget(entity.qualified_name)}
                      >
                        <span className="docs-item-copy">
                          <strong>{shortName(entity)}</strong>
                          <span>
                            {entity.file_path}:{entity.line_start}
                          </span>
                        </span>
                        <span className="badge">{kindLabel(entity.kind)}</span>
                      </button>
                    );
                  })
                )}
              </div>
            </>
          )}

          <div className="impact-kinds" role="radiogroup" aria-label="Tipo de mudança">
            {CHANGES.map((change) => (
              <button
                key={change.id}
                type="button"
                role="radio"
                aria-checked={changeKind === change.id}
                className={`impact-kind${changeKind === change.id ? " active" : ""}`}
                onClick={() => setChangeKind(change.id)}
              >
                <strong>{change.title}</strong>
                <span>{change.detail}</span>
              </button>
            ))}
          </div>
          {error ? <p className="toast-error">{error}</p> : null}
        </div>
      </div>

      {report ? <ImpactResult report={report} byId={byId} /> : null}

      {history.length > 0 ? (
        <div className="impact-history">
          <p className="muted">Consultas recentes</p>
          <div className="list">
            {history.map((item, index) => (
              <button
                key={`${item.query.target_qualified_name}-${index}`}
                type="button"
                className="list-item impact-history-item"
                onClick={() => {
                  setTarget(item.query.target_qualified_name);
                  setChangeKind(item.query.change_kind);
                  onRecall?.(item);
                }}
              >
                <div>
                  <strong>{item.query.target_qualified_name}</strong>
                  <p className="muted">{item.headline || item.summary}</p>
                </div>
                <span className="badge">
                  {CHANGES.find((change) => change.id === item.query.change_kind)?.title ||
                    item.query.change_kind}
                </span>
              </button>
            ))}
          </div>
        </div>
      ) : null}
    </div>
  );
}

function ImpactResult({
  report,
  byId,
}: {
  report: ImpactReport;
  byId: Map<string, Entity>;
}) {
  const target = report.targets?.[0];
  const groups = ["usa", "declara", "importa", "relaciona"]
    .map((role) => ({
      role,
      edges: report.edges.filter((edge) => (edge.role || "relaciona") === role),
    }))
    .filter((group) => group.edges.length > 0);

  return (
    <motion.div
      className="panel"
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
    >
      <div className="panel-header">
        <div>
          <h3 style={{ margin: 0 }}>{report.headline || report.summary}</h3>
          <p className="muted">{report.explanation}</p>
        </div>
      </div>
      <div className="panel-body impact-result">
        {target ? (
          <section>
            <h4>Símbolo</h4>
            <p>
              <strong>{shortName(target)}</strong>
              <span className="muted">
                {" "}
                {kindLabel(target.kind)} em {target.file_path}:{target.line_start}
              </span>
            </p>
          </section>
        ) : null}

        {groups.length === 0 ? (
          <p className="muted">Nada além do próprio símbolo entra nessa mudança.</p>
        ) : (
          groups.map((group) => (
            <section key={group.role}>
              <h4>
                {roleLabel(group.role)} · {group.edges.length}
              </h4>
              <div className="list">
                {group.edges.map((edge) => {
                  const entity = byId.get(edge.from_id);
                  return (
                    <div key={`${edge.from_id}-${edge.reason}`} className="list-item">
                      <div>
                        <strong>
                          {entity ? shortName(entity) : edge.from_id}
                        </strong>
                        <p className="muted">
                          {edge.reason}
                          {entity
                            ? ` · ${entity.file_path}:${entity.line_start}`
                            : ""}
                        </p>
                      </div>
                      {entity ? (
                        <span className="badge accent">{kindLabel(entity.kind)}</span>
                      ) : null}
                    </div>
                  );
                })}
              </div>
            </section>
          ))
        )}

        {report.files.length > 0 ? (
          <section>
            <h4>Arquivos para revisar</h4>
            <ul className="docs-evidence">
              {report.files.map((file) => (
                <li key={file}>
                  <code>{file}</code>
                </li>
              ))}
            </ul>
          </section>
        ) : null}
      </div>
    </motion.div>
  );
}
