import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import { ArrowRight, Play, RefreshCw } from "lucide-react";
import { DependencyGraph } from "../components/DependencyGraph";
import {
  kindLabel,
  summarizeInterconnect,
  type InterconnectSummary,
} from "../lib/interconnect";
import { isRemoteProject } from "../lib/remoteProject";
import type { AnalysisResult, Project, ViewId } from "../lib/types";

type Props = {
  project: Project | null;
  analysis: AnalysisResult | null;
  busy: boolean;
  onAnalyze: () => void;
  onNavigate?: (view: ViewId) => void;
  error?: string | null;
};

export function OverviewView({
  project,
  analysis,
  busy,
  onAnalyze,
  onNavigate,
  error,
}: Props) {
  const [summary, setSummary] = useState<InterconnectSummary | null>(null);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      const next = await summarizeInterconnect(analysis);
      if (!cancelled) setSummary(next);
    })();
    return () => {
      cancelled = true;
    };
  }, [analysis]);

  if (!project) {
    return <p className="muted">Selecione um projeto em Projetos.</p>;
  }

  const stats = analysis?.stats;
  const languages = analysis?.languages?.languages ?? [];
  const hasMap = Boolean(analysis?.graph?.nodes?.length);
  const remoteOnly = isRemoteProject(project);

  return (
    <motion.div
      className="overview-stack"
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.35 }}
    >
      <div className="panel">
        <div className="panel-header">
          <div>
            <p className="page-kicker">projeto / run</p>
            <h3 style={{ margin: "0.2rem 0 0" }}>{project.name}</h3>
            <p className="muted" style={{ margin: "0.35rem 0 0" }}>
              {project.root_path}
            </p>
          </div>
          {remoteOnly ? null : (
            <button
              type="button"
              className="btn btn-primary"
              onClick={onAnalyze}
              disabled={busy}
            >
              {busy ? (
                <RefreshCw size={15} className="spin" />
              ) : (
                <Play size={15} />
              )}
              {busy
                ? "Rodando…"
                : analysis
                  ? "Rodar de novo"
                  : "Rodar projeto"}
            </button>
          )}
        </div>
        <div className="panel-body">
          {remoteOnly ? (
            <p className="muted" style={{ marginTop: 0 }}>
              Conectado pela URL do repositório. Este projeto não pede pasta
              local.
            </p>
          ) : null}

          {busy && !analysis ? (
            <div className="run-progress">
              <div className="run-progress-bar" aria-hidden>
                <span />
              </div>
              <strong>Montando o mapa do projeto…</strong>
              <p className="muted">
                Lendo módulos, classes, imports e relações. O interligado aparece
                assim que a análise terminar.
              </p>
            </div>
          ) : null}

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

          <div style={{ marginTop: "1.1rem" }} className="actions">
            {languages.map((lang) => (
              <span key={lang} className="badge accent">
                {lang}
              </span>
            ))}
            {!languages.length && !busy ? (
              <span className="badge">Sem linguagens detectadas ainda</span>
            ) : null}
            {summary ? (
              <>
                <span className="badge">{summary.importCount} imports</span>
                <span className="badge">{summary.containsCount} contains</span>
              </>
            ) : null}
          </div>

          {error ? <p className="toast-error">{error}</p> : null}
          {analysis && !busy ? (
            <p className="toast-ok">
              Projeto rodado · run {analysis.run_id.slice(0, 8)} · mapa pronto
            </p>
          ) : null}
        </div>
      </div>

      {summary ? (
        <div className="interconnect-grid">
          <section className="panel interconnect-panel">
            <div className="panel-header">
              <div>
                <h3 style={{ margin: 0 }}>O que tem no projeto</h3>
                <p className="muted">Tipos detectados pela análise</p>
              </div>
            </div>
            <div className="panel-body">
              <ul className="kind-list">
                {summary.kindCounts.map((item) => (
                  <li key={item.kind}>
                    <span>{kindLabel(item.kind)}</span>
                    <strong>{item.count}</strong>
                  </li>
                ))}
              </ul>
            </div>
          </section>

          <section className="panel interconnect-panel">
            <div className="panel-header">
              <div>
                <h3 style={{ margin: 0 }}>Hubs (mais ligados)</h3>
                <p className="muted">Nós com mais conexões</p>
              </div>
            </div>
            <div className="panel-body">
              <ul className="hub-list">
                {summary.hubs.map((hub) => (
                  <li key={hub.id}>
                    <div>
                      <strong>{hub.label}</strong>
                      <span className="muted">{kindLabel(hub.kind)}</span>
                    </div>
                    <span className="badge accent">{hub.degree} links</span>
                  </li>
                ))}
              </ul>
            </div>
          </section>

          <section className="panel interconnect-panel interconnect-wide">
            <div className="panel-header">
              <div>
                <h3 style={{ margin: 0 }}>Interligado</h3>
                <p className="muted">Imports e relações entre entidades</p>
              </div>
              {onNavigate ? (
                <button
                  type="button"
                  className="btn"
                  onClick={() => onNavigate("graph")}
                >
                  Ver grafo
                  <ArrowRight size={14} />
                </button>
              ) : null}
            </div>
            <div className="panel-body">
              {summary.links.length === 0 ? (
                <p className="muted">Nenhuma relação de import detectada.</p>
              ) : (
                <ul className="link-list">
                  {summary.links.map((link) => (
                    <li key={link.id}>
                      <strong>{link.from}</strong>
                      <span className="link-edge">{link.edgeType}</span>
                      <strong>{link.to}</strong>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </section>
        </div>
      ) : null}

      {hasMap ? (
        <section className="panel">
          <div className="panel-header">
            <div>
              <h3 style={{ margin: 0 }}>Mapa ao vivo</h3>
              <p className="muted">Grafo de dependências do último run</p>
            </div>
          </div>
          <div className="panel-body overview-graph">
            <DependencyGraph analysis={analysis} compact />
          </div>
        </section>
      ) : null}
    </motion.div>
  );
}
