import { useEffect, useState } from "react";
import type { Project, ProjectSettings } from "../lib/types";
import { enginePing } from "../lib/api";

type Props = {
  project: Project | null;
  onSave: (settings: ProjectSettings) => Promise<void>;
};

export function SettingsView({ project, onSave }: Props) {
  const [dsn, setDsn] = useState("");
  const [schema, setSchema] = useState("public");
  const [engineStatus, setEngineStatus] = useState("—");
  const [message, setMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!project) return;
    try {
      const parsed = JSON.parse(project.settings_json || "{}") as ProjectSettings;
      setDsn(parsed.postgres_dsn || "");
      setSchema(parsed.postgres_schema || "public");
    } catch {
      setDsn("");
      setSchema("public");
    }
  }, [project]);

  useEffect(() => {
    enginePing("health")
      .then((r) => setEngineStatus(`online · v${r.engine_version}`))
      .catch((e) => setEngineStatus(`offline · ${String(e)}`));
  }, []);

  if (!project) {
    return <p className="muted">Selecione um projeto para configurar.</p>;
  }

  return (
    <div className="panel">
      <div className="panel-header">
        <div>
          <h3 style={{ margin: 0 }}>Configurações do projeto</h3>
          <p className="muted">Engine: {engineStatus}</p>
        </div>
      </div>
      <div className="panel-body" style={{ display: "grid", gap: "0.9rem" }}>
        <div className="field">
          <label htmlFor="dsn">PostgreSQL DSN (somente leitura)</label>
          <input
            id="dsn"
            value={dsn}
            onChange={(e) => setDsn(e.target.value)}
            placeholder="postgresql://readonly:****@localhost:5432/app"
          />
        </div>
        <div className="field">
          <label htmlFor="schema">Schema</label>
          <input
            id="schema"
            value={schema}
            onChange={(e) => setSchema(e.target.value)}
          />
        </div>
        <p className="muted">
          Alpha: o DSN fica no SQLite local deste app. Em versões seguintes
          migramos para o keychain do SO. Nunca sincronize secrets.
        </p>
        <div className="actions">
          <button
            type="button"
            className="btn btn-primary"
            onClick={async () => {
              await onSave({
                postgres_dsn: dsn,
                postgres_schema: schema || "public",
              });
              setMessage("Configurações salvas.");
            }}
          >
            Salvar
          </button>
        </div>
        {message ? <p className="toast-ok">{message}</p> : null}
      </div>
    </div>
  );
}
