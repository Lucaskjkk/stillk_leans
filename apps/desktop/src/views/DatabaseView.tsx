import type { AnalysisResult } from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
};

export function DatabaseView({ analysis }: Props) {
  const tables = analysis?.db_schema?.tables ?? [];
  const refs = analysis?.code_db_refs ?? [];

  if (!analysis) {
    return (
      <p className="muted">
        Rode uma análise com DSN PostgreSQL em Configurações → Sistema para
        mapear tabelas.
      </p>
    );
  }

  if (!tables.length) {
    return (
      <div className="panel">
        <div className="panel-body">
          <h3 style={{ marginTop: 0 }}>Sem snapshot de banco</h3>
          <p className="muted">
            Configure um DSN read-only em Configurações → Sistema e rode a
            análise novamente. Credenciais não são sincronizadas por padrão.
          </p>
          <p className="muted" style={{ marginTop: 12 }}>
            Tabelas inferidas de Django models:{" "}
            {
              analysis.entities.filter((e) => e.kind === "django_model")
                .length
            }
          </p>
        </div>
      </div>
    );
  }

  return (
    <div className="split">
      <div className="list">
        {tables.map((t) => (
          <div key={t.id} className="list-item">
            <div>
              <strong>
                {t.schema_name}.{t.name}
              </strong>
              <p className="muted">{t.columns.length} colunas</p>
            </div>
            <span className="badge success">table</span>
          </div>
        ))}
      </div>
      <div className="panel">
        <div className="panel-header">
          <h3 style={{ margin: 0 }}>Code ↔ Database</h3>
        </div>
        <div className="panel-body list">
          {refs.length === 0 ? (
            <p className="muted">Nenhuma referência heurística encontrada.</p>
          ) : (
            refs.map((r, i) => (
              <div key={i} className="list-item">
                <div>
                  <strong>{r.db_table}</strong>
                  <p className="muted">entity {r.code_entity_id}</p>
                </div>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
