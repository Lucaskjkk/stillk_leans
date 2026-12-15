import { useCallback, useEffect, useMemo, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { open } from "@tauri-apps/plugin-dialog";
import { Ambient } from "./components/Ambient";
import { Sidebar } from "./components/Sidebar";
import { DependencyGraph } from "./components/DependencyGraph";
import { HomeView } from "./views/HomeView";
import { OverviewView } from "./views/OverviewView";
import { DocsView } from "./views/DocsView";
import { ImpactView } from "./views/ImpactView";
import { DatabaseView } from "./views/DatabaseView";
import { SettingsView } from "./views/SettingsView";
import {
  analyzeProject,
  createProject,
  deleteProject,
  getLatestAnalysis,
  listImpactReports,
  listProjects,
  runImpact,
  updateProjectSettings,
} from "./lib/api";
import type {
  AnalysisResult,
  ImpactReport,
  Project,
  ProjectSettings,
  ViewId,
} from "./lib/types";

const titles: Record<ViewId, { title: string; subtitle: string }> = {
  home: {
    title: "Projetos",
    subtitle: "Fonte local de conhecimento técnico",
  },
  overview: {
    title: "Overview",
    subtitle: "Sinais da última análise",
  },
  graph: {
    title: "Arquitetura",
    subtitle: "Grafo interativo de dependências",
  },
  docs: {
    title: "Documentação",
    subtitle: "Estrutural e verificável",
  },
  impact: {
    title: "Impacto",
    subtitle: "O que muda se você alterar X",
  },
  database: {
    title: "Dados",
    subtitle: "PostgreSQL e referências código↔banco",
  },
  settings: {
    title: "Configurações",
    subtitle: "Conexões e preferências do projeto",
  },
};

function App() {
  const [view, setView] = useState<ViewId>("home");
  const [projects, setProjects] = useState<Project[]>([]);
  const [project, setProject] = useState<Project | null>(null);
  const [analysis, setAnalysis] = useState<AnalysisResult | null>(null);
  const [impact, setImpact] = useState<ImpactReport | null>(null);
  const [impactHistory, setImpactHistory] = useState<ImpactReport[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refreshProjects = useCallback(async () => {
    const list = await listProjects();
    setProjects(list);
    return list;
  }, []);

  useEffect(() => {
    refreshProjects().catch((e) => setError(String(e)));
  }, [refreshProjects]);

  const loadAnalysis = useCallback(async (p: Project) => {
    const latest = await getLatestAnalysis(p.id);
    setAnalysis(latest);
    const history = await listImpactReports(p.id);
    setImpactHistory(history);
    setImpact(history[0] ?? null);
  }, []);

  const selectProject = async (p: Project) => {
    setProject(p);
    setError(null);
    setView("overview");
    try {
      await loadAnalysis(p);
    } catch (e) {
      setError(String(e));
    }
  };

  const addProject = async () => {
    setBusy(true);
    setError(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Selecionar diretório do projeto",
      });
      if (!selected || Array.isArray(selected)) return;
      const name = selected.split(/[/\\]/).filter(Boolean).pop() || "Projeto";
      const created = await createProject(name, selected);
      await refreshProjects();
      await selectProject(created);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const removeProject = async (p: Project) => {
    setBusy(true);
    try {
      await deleteProject(p.id);
      if (project?.id === p.id) {
        setProject(null);
        setAnalysis(null);
        setView("home");
      }
      await refreshProjects();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const settings = useMemo(() => {
    if (!project) return {} as ProjectSettings;
    try {
      return JSON.parse(project.settings_json || "{}") as ProjectSettings;
    } catch {
      return {} as ProjectSettings;
    }
  }, [project]);

  const onAnalyze = async () => {
    if (!project) return;
    setBusy(true);
    setError(null);
    try {
      const result = await analyzeProject({
        projectId: project.id,
        rootPath: project.root_path,
        postgresDsn: settings.postgres_dsn,
        postgresSchema: settings.postgres_schema,
      });
      setAnalysis(result);
      const list = await refreshProjects();
      const updated = list.find((p) => p.id === project.id) || project;
      setProject(updated);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const onImpact = async (target: string, changeKind: string) => {
    if (!project) return;
    setBusy(true);
    setError(null);
    try {
      const report = await runImpact({
        projectId: project.id,
        rootPath: project.root_path,
        targetQualifiedName: target,
        changeKind,
      });
      setImpact(report);
      setImpactHistory(await listImpactReports(project.id));
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const onSaveSettings = async (next: ProjectSettings) => {
    if (!project) return;
    const settingsJson = JSON.stringify(next);
    await updateProjectSettings(project.id, settingsJson);
    const list = await refreshProjects();
    const updated = list.find((p) => p.id === project.id);
    if (updated) setProject(updated);
  };

  const meta = titles[view];

  return (
    <div className="app-root">
      <Ambient />
      <div className="shell">
        <Sidebar
          view={view}
          onChange={setView}
          projectName={project?.name}
        />
        <div className="main">
          <header className="topbar">
            <div>
              <h1>{meta.title}</h1>
              <p>{meta.subtitle}</p>
            </div>
            {project ? <span className="badge electric">{project.name}</span> : null}
          </header>
          <main className="content">
            <AnimatePresence mode="wait">
              <motion.div
                key={view}
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -6 }}
                transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
              >
                {view === "home" ? (
                  <HomeView
                    projects={projects}
                    selectedId={project?.id ?? null}
                    onSelect={selectProject}
                    onAdd={addProject}
                    onDelete={removeProject}
                    busy={busy}
                  />
                ) : null}
                {view === "overview" ? (
                  <OverviewView
                    project={project}
                    analysis={analysis}
                    busy={busy}
                    onAnalyze={onAnalyze}
                    error={error}
                  />
                ) : null}
                {view === "graph" ? (
                  <DependencyGraph analysis={analysis} />
                ) : null}
                {view === "docs" ? <DocsView analysis={analysis} /> : null}
                {view === "impact" ? (
                  <ImpactView
                    project={project}
                    report={impact}
                    history={impactHistory}
                    busy={busy}
                    onRun={onImpact}
                    error={error}
                  />
                ) : null}
                {view === "database" ? (
                  <DatabaseView analysis={analysis} />
                ) : null}
                {view === "settings" ? (
                  <SettingsView project={project} onSave={onSaveSettings} />
                ) : null}
              </motion.div>
            </AnimatePresence>
          </main>
        </div>
      </div>
    </div>
  );
}

export default App;
