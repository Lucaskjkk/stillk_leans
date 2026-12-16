import { useCallback, useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { open } from "@tauri-apps/plugin-dialog";
import { Ambient } from "./components/Ambient";
import { ProjectTitleDialog } from "./components/ProjectTitleDialog";
import { Sidebar } from "./components/Sidebar";
import { WorkbenchTabs } from "./components/WorkbenchTabs";
import { WorkspacePicker } from "./components/WorkspacePicker";
import { WorkspaceTabs } from "./components/WorkspaceTabs";
import { DependencyGraph } from "./components/DependencyGraph";
import { WelcomeView } from "./views/WelcomeView";
import { LoginView } from "./views/LoginView";
import { RepoConnectView } from "./views/RepoConnectView";
import { WorkspaceSetupView } from "./views/WorkspaceSetupView";
import { HomeView } from "./views/HomeView";
import { OverviewView } from "./views/OverviewView";
import { DocsView } from "./views/DocsView";
import { ImpactView } from "./views/ImpactView";
import { DatabaseView } from "./views/DatabaseView";
import { SettingsView } from "./views/SettingsView";
import {
  addWorkspaceMember,
  analyzeProject,
  createProject,
  createWorkspace,
  deleteProject,
  getAuthSession,
  getBootstrapState,
  getLatestAnalysis,
  getProfile,
  listImpactReports,
  listProjects,
  listWorkspaces,
  removeWorkspaceMember,
  runImpact,
  savePendingRepos,
  setActiveWorkspace,
  updateProfile,
  updateProjectSettings,
  updateWorkspace,
} from "./lib/api";
import { migrateLegacyOnboarding } from "./lib/auth";
import {
  isRemoteProject,
  projectForRemote,
  remoteTitle,
} from "./lib/remoteProject";
import type {
  AnalysisResult,
  AuthSession,
  ImpactReport,
  OnboardingStep,
  Profile,
  Project,
  ProjectSettings,
  RemoteRepo,
  ViewId,
  Workspace,
} from "./lib/types";

const titles: Record<ViewId, { title: string; subtitle: string }> = {
  home: {
    title: "Projetos",
    subtitle: "Repositórios neste workspace",
  },
  overview: {
    title: "Overview",
    subtitle: "Rodar o projeto e ver o interligado",
  },
  graph: {
    title: "Arquitetura",
    subtitle: "Grafo de dependências",
  },
  docs: {
    title: "Documentação",
    subtitle: "Estrutural, com evidências",
  },
  impact: {
    title: "Impacto",
    subtitle: "O que uma mudança afeta",
  },
  database: {
    title: "Dados",
    subtitle: "Postgres e refs código↔banco",
  },
  settings: {
    title: "Configurações",
    subtitle: "Perfil, workspace, membros e sistema",
  },
};

function App() {
  const [bootstrapping, setBootstrapping] = useState(true);
  const [onboarding, setOnboarding] = useState<OnboardingStep>("welcome");
  const [auth, setAuth] = useState<AuthSession | null>(null);
  const [remoteRepos, setRemoteRepos] = useState<RemoteRepo[]>([]);
  const remoteReposRef = useRef<RemoteRepo[]>([]);
  remoteReposRef.current = remoteRepos;
  const [profile, setProfile] = useState<Profile | null>(null);
  const [workspace, setWorkspace] = useState<Workspace | null>(null);
  const [workspaces, setWorkspaces] = useState<Workspace[]>([]);
  const [openWorkspaceIds, setOpenWorkspaceIds] = useState<string[]>([]);
  const openWorkspaceIdsRef = useRef<string[]>([]);
  openWorkspaceIdsRef.current = openWorkspaceIds;
  const [view, setView] = useState<ViewId>("home");
  const [projects, setProjects] = useState<Project[]>([]);
  const [project, setProject] = useState<Project | null>(null);
  const [analysis, setAnalysis] = useState<AnalysisResult | null>(null);
  const [impact, setImpact] = useState<ImpactReport | null>(null);
  const [impactHistory, setImpactHistory] = useState<ImpactReport[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [forceRemoteForm, setForceRemoteForm] = useState(false);
  const [pendingLocal, setPendingLocal] = useState<{
    path: string;
    suggested: string;
  } | null>(null);

  const refreshProjects = useCallback(async () => {
    const list = await listProjects();
    setProjects(list);
    return list;
  }, []);

  useEffect(() => {
    (async () => {
      try {
        await migrateLegacyOnboarding();
        const boot = await getBootstrapState();
        setAuth(boot.auth);
        setRemoteRepos(boot.pendingRepos);
        setWorkspace(boot.workspace);
        setWorkspaces(boot.workspaces ?? []);
        setOpenWorkspaceIds(boot.workspace ? [boot.workspace.id] : []);
        setProfile(boot.profile);
        setProjects(boot.projects);
        setOnboarding((boot.onboarding as OnboardingStep) || "welcome");
      } catch (e) {
        setError(String(e));
      } finally {
        setBootstrapping(false);
      }
    })();
  }, []);

  const loadAnalysis = useCallback(async (p: Project) => {
    const latest = await getLatestAnalysis(p.id);
    setAnalysis(latest);
    const history = await listImpactReports(p.id);
    setImpactHistory(history);
    setImpact(history[0] ?? null);
    return latest;
  }, []);

  const projectSettings = useCallback((p: Project): ProjectSettings => {
    try {
      return JSON.parse(p.settings_json || "{}") as ProjectSettings;
    } catch {
      return {};
    }
  }, []);

  const runProject = useCallback(
    async (p: Project) => {
      if (openWorkspaceIdsRef.current.length === 0) return;
      setProject(p);
      setView("overview");
      setBusy(true);
      setError(null);
      try {
        const cfg = projectSettings(p);
        const result = await analyzeProject({
          projectId: p.id,
          rootPath: p.root_path,
          postgresDsn: cfg.postgres_dsn,
          postgresSchema: cfg.postgres_schema,
        });
        if (openWorkspaceIdsRef.current.length === 0) return;
        setAnalysis(result);
        const list = await refreshProjects();
        if (openWorkspaceIdsRef.current.length === 0) return;
        const updated = list.find((item) => item.id === p.id) || p;
        setProject(updated);
        const history = await listImpactReports(p.id);
        if (openWorkspaceIdsRef.current.length === 0) return;
        setImpactHistory(history);
        setImpact(history[0] ?? null);
      } catch (e) {
        if (openWorkspaceIdsRef.current.length === 0) return;
        setError(String(e));
      } finally {
        setBusy(false);
      }
    },
    [projectSettings, refreshProjects],
  );

  const selectProject = async (p: Project) => {
    if (openWorkspaceIdsRef.current.length === 0) return;
    setProject(p);
    setError(null);
    setView("overview");
    if (isRemoteProject(p)) {
      setAnalysis(null);
      setImpact(null);
      return;
    }
    try {
      const latest = await loadAnalysis(p);
      if (openWorkspaceIdsRef.current.length === 0) return;
      if (!latest && !p.last_analyzed_at) {
        await runProject(p);
      }
    } catch (e) {
      if (openWorkspaceIdsRef.current.length === 0) return;
      setError(String(e));
    }
  };

  const addProject = async () => {
    if (!workspace) return;
    setError(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Selecionar repositório / pasta",
      });
      if (!selected || Array.isArray(selected)) return;
      const suggested =
        selected.split(/[/\\]/).filter(Boolean).pop() || "Projeto";
      setPendingLocal({ path: selected, suggested });
    } catch (e) {
      setError(String(e));
    }
  };

  const confirmLocalProject = async (title: string) => {
    if (!workspace || !pendingLocal) return;
    setBusy(true);
    setError(null);
    try {
      const created = await createProject(
        title,
        pendingLocal.path,
        workspace.id,
      );
      setPendingLocal(null);
      await refreshProjects();
      await runProject(created);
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

  const onAnalyze = async () => {
    if (!project || isRemoteProject(project)) return;
    await runProject(project);
  };

  const onImpact = async (target: string, changeKind: string) => {
    if (!project || isRemoteProject(project)) return;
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
    let prev: Record<string, unknown> = {};
    try {
      prev = JSON.parse(project.settings_json || "{}") as Record<string, unknown>;
    } catch {
      prev = {};
    }
    const settingsJson = JSON.stringify({ ...prev, ...next });
    await updateProjectSettings(project.id, settingsJson);
    const list = await refreshProjects();
    const updated = list.find((p) => p.id === project.id);
    if (updated) setProject(updated);
  };

  const onCreateWorkspace = async (args: {
    workspaceName: string;
    profileName: string;
    profileEmail?: string;
    emails: string[];
  }) => {
    setBusy(true);
    setError(null);
    try {
      const ws = await createWorkspace({
        name: args.workspaceName,
        memberEmails: args.emails,
        profileName: args.profileName,
        profileEmail: args.profileEmail,
      });
      const me = await getProfile();
      setWorkspace(ws);
      setWorkspaces(await listWorkspaces());
      setOpenWorkspaceIds([ws.id]);
      setProfile(me);
      setOnboarding("ready");
      setView("home");
      for (const repo of remoteReposRef.current) {
        await createProject(remoteTitle(repo), repo.url, ws.id);
      }
      await refreshProjects();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const openWorkspaceTab = (id: string) => {
    setOpenWorkspaceIds((prev) => (prev.includes(id) ? prev : [...prev, id]));
  };

  const switchWorkspace = async (next: Workspace) => {
    openWorkspaceTab(next.id);
    if (workspace?.id === next.id) {
      setView("home");
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const ws = await setActiveWorkspace(next.id);
      setWorkspace(ws);
      setWorkspaces(await listWorkspaces());
      setProject(null);
      setAnalysis(null);
      setImpact(null);
      setImpactHistory([]);
      setForceRemoteForm(false);
      setView("home");
      await refreshProjects();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const closeWorkspaceTab = (target: Workspace) => {
    const index = openWorkspaceIds.indexOf(target.id);
    if (index < 0) return;
    const nextIds = openWorkspaceIds.filter((id) => id !== target.id);
    const closingActive = workspace?.id === target.id;
    const fallbackId = closingActive
      ? (nextIds[Math.max(0, index - 1)] ?? nextIds[0] ?? null)
      : null;
    const fallback = fallbackId
      ? workspaces.find((item) => item.id === fallbackId) ?? null
      : null;
    setOpenWorkspaceIds(nextIds);
    if (fallback) {
      void switchWorkspace(fallback);
      return;
    }
    if (closingActive || nextIds.length === 0) {
      setProject(null);
      setAnalysis(null);
      setImpact(null);
      setImpactHistory([]);
      setForceRemoteForm(false);
      setView("home");
    }
  };

  const addWorkspaceFromSidebar = async (name: string) => {
    setBusy(true);
    setError(null);
    try {
      const ws = await createWorkspace({
        name,
        memberEmails: [],
      });
      setWorkspace(ws);
      setWorkspaces(await listWorkspaces());
      setOpenWorkspaceIds((prev) =>
        prev.includes(ws.id) ? prev : [...prev, ws.id],
      );
      setProject(null);
      setAnalysis(null);
      setImpact(null);
      setImpactHistory([]);
      setForceRemoteForm(false);
      setView("home");
      await refreshProjects();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const onSaveProfile = async (displayName: string, email?: string) => {
    const me = await updateProfile(displayName, email);
    setProfile(me);
  };

  const onSaveWorkspace = async (name: string) => {
    if (!workspace || openWorkspaceIdsRef.current.length === 0) return;
    const ws = await updateWorkspace(workspace.id, name);
    setWorkspace(ws);
    setWorkspaces(await listWorkspaces());
  };

  const onAddMember = async (email: string) => {
    if (!workspace || openWorkspaceIdsRef.current.length === 0) return;
    const ws = await addWorkspaceMember(workspace.id, email);
    setWorkspace(ws);
    setWorkspaces(await listWorkspaces());
  };

  const onRemoveMember = async (email: string) => {
    if (!workspace || openWorkspaceIdsRef.current.length === 0) return;
    const ws = await removeWorkspaceMember(workspace.id, email);
    setWorkspace(ws);
    setWorkspaces(await listWorkspaces());
  };

  if (bootstrapping) {
    return (
      <div className="app-root">
        <Ambient />
        <div className="onboarding-screen">
          <p className="muted">carregando…</p>
        </div>
      </div>
    );
  }

  if (onboarding !== "ready" || !workspace) {
    return (
      <div className="app-root">
        <Ambient />
        <div className="shell onboarding">
          <AnimatePresence mode="wait">
            <motion.div
              key={onboarding}
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.2 }}
            >
              {onboarding === "welcome" ? (
                <WelcomeView
                  onStart={() => {
                    setError(null);
                    setOnboarding("login");
                  }}
                />
              ) : null}
              {onboarding === "login" ? (
                <LoginView
                  busy={busy}
                  error={error}
                  onBack={() => {
                    setError(null);
                    setOnboarding("welcome");
                  }}
                  onSignedIn={async () => {
                    setAuth(await getAuthSession());
                    setError(null);
                    setOnboarding("repo");
                  }}
                />
              ) : null}
              {onboarding === "repo" ? (
                <RepoConnectView
                  busy={busy}
                  error={error}
                  initialRepos={remoteRepos}
                  onBack={() => {
                    setError(null);
                    setOnboarding("login");
                  }}
                  onContinue={async (repos) => {
                    await savePendingRepos(repos);
                    setRemoteRepos(repos);
                    setError(null);
                    setOnboarding("workspace");
                  }}
                />
              ) : null}
              {onboarding === "workspace" ? (
                <WorkspaceSetupView
                  busy={busy}
                  error={error}
                  initialProfileName={
                    auth?.displayName || profile?.display_name || ""
                  }
                  initialProfileEmail={
                    auth?.email || profile?.email || undefined
                  }
                  linkedRepoCount={remoteRepos.length}
                  onBack={() => {
                    setError(null);
                    setOnboarding("repo");
                  }}
                  onCreate={onCreateWorkspace}
                />
              ) : null}
            </motion.div>
          </AnimatePresence>
        </div>
      </div>
    );
  }

  const showWorkbench = Boolean(project) && view !== "home" && view !== "settings";

  const openRemoteProject = async (repo: RemoteRepo) => {
    if (!workspace || openWorkspaceIdsRef.current.length === 0) return;
    const list = await listProjects();
    let match = projectForRemote(list, repo);
    if (!match) {
      match = await createProject(remoteTitle(repo), repo.url, workspace.id);
      await refreshProjects();
    }
    if (match) await selectProject(match);
  };

  const persistRemote = async (repo: RemoteRepo) => {
    const next = [
      ...remoteReposRef.current.filter((r) => r.id !== repo.id),
      repo,
    ];
    remoteReposRef.current = next;
    setRemoteRepos(next);
    await savePendingRepos(next);
    if (workspace && openWorkspaceIdsRef.current.length > 0) {
      const created = await createProject(
        remoteTitle(repo),
        repo.url,
        workspace.id,
      );
      await refreshProjects();
      await selectProject(created);
    }
  };

  const dropRemote = async (repo: RemoteRepo) => {
    const next = remoteReposRef.current.filter((r) => r.id !== repo.id);
    remoteReposRef.current = next;
    setRemoteRepos(next);
    await savePendingRepos(next);
    const list = await listProjects();
    const match = projectForRemote(list, repo);
    if (match) await removeProject(match);
  };

  const openWorkspaces = openWorkspaceIds
    .map((id) => workspaces.find((item) => item.id === id))
    .filter((item): item is Workspace => Boolean(item));
  const workspaceFocused = openWorkspaces.length > 0;

  return (
    <div className="app-root">
      <Ambient />
      <div className="shell">
        <Sidebar
          view={view}
          onChange={(next) => {
            if (next === "settings") {
              setView("settings");
              return;
            }
            setView(next);
          }}
          profile={profile}
          workspace={workspace}
          workspaces={workspaces}
          workspaceFocused={workspaceFocused}
          projects={projects}
          selectedId={project?.id ?? null}
          onSelectProject={selectProject}
          onAddProject={addProject}
          onDeleteProject={removeProject}
          onSwitchWorkspace={switchWorkspace}
          onCreateWorkspace={addWorkspaceFromSidebar}
          remoteRepos={remoteRepos}
          onAddRemote={() => {
            setView("home");
            setForceRemoteForm(true);
          }}
          onOpenRemote={(repo) => {
            void openRemoteProject(repo);
          }}
          onRemoveRemote={dropRemote}
          busy={busy}
        />
        <div className="main">
          <WorkspaceTabs
            activeId={workspace.id}
            openWorkspaces={openWorkspaces}
            onSelect={switchWorkspace}
            onClose={closeWorkspaceTab}
            busy={busy}
          />
          {workspaceFocused && showWorkbench && project ? (
            <WorkbenchTabs
              view={view}
              projectName={project.name}
              onChange={setView}
              disabled={busy}
            />
          ) : (
            <header className="topbar">
              <div>
                <h1>
                  {workspaceFocused || view === "settings"
                    ? titles[view].title
                    : "Workspace"}
                </h1>
                <p>
                  {workspaceFocused || view === "settings"
                    ? titles[view].subtitle
                    : "Selecione um workspace disponível para continuar"}
                </p>
              </div>
            </header>
          )}
          <main className="content">
            <AnimatePresence mode="wait">
              <motion.div
                className="view-frame"
                key={
                  view === "settings"
                    ? "settings"
                    : workspaceFocused
                      ? `${workspace.id}:${view}`
                      : "workspace-unselected"
                }
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -4 }}
                transition={{ duration: 0.22 }}
              >
                {!workspaceFocused && view !== "settings" ? (
                  <WorkspacePicker
                    workspaces={workspaces}
                    onSelect={switchWorkspace}
                    onCreate={addWorkspaceFromSidebar}
                    busy={busy}
                  />
                ) : null}
                {workspaceFocused && view === "home" ? (
                  <HomeView
                    workspace={workspace}
                    projects={projects}
                    remoteRepos={remoteRepos}
                    onAdd={addProject}
                    onAddRemote={persistRemote}
                    onOpenRemote={(repo) => {
                      void openRemoteProject(repo);
                    }}
                    onRemoveRemote={dropRemote}
                    forceRemoteForm={forceRemoteForm}
                    onRemoteFormHandled={() => setForceRemoteForm(false)}
                    busy={busy}
                  />
                ) : null}
                {workspaceFocused && view === "overview" ? (
                  <OverviewView
                    project={project}
                    analysis={analysis}
                    busy={busy}
                    onAnalyze={onAnalyze}
                    onNavigate={setView}
                    error={error}
                  />
                ) : null}
                {workspaceFocused && view === "graph" ? (
                  <DependencyGraph analysis={analysis} busy={busy} />
                ) : null}
                {workspaceFocused && view === "docs" ? (
                  <DocsView analysis={analysis} />
                ) : null}
                {workspaceFocused && view === "impact" ? (
                  <ImpactView
                    project={project}
                    report={impact}
                    history={impactHistory}
                    busy={busy}
                    onRun={onImpact}
                    error={error}
                  />
                ) : null}
                {workspaceFocused && view === "database" ? (
                  <DatabaseView analysis={analysis} />
                ) : null}
                {view === "settings" ? (
                  <SettingsView
                    profile={profile}
                    workspace={workspaceFocused ? workspace : null}
                    project={workspaceFocused ? project : null}
                    onSaveProfile={onSaveProfile}
                    onSaveWorkspace={onSaveWorkspace}
                    onAddMember={onAddMember}
                    onRemoveMember={onRemoveMember}
                    onSaveProjectSettings={onSaveSettings}
                  />
                ) : null}
              </motion.div>
            </AnimatePresence>
          </main>
        </div>
      </div>

      <ProjectTitleDialog
        open={pendingLocal !== null}
        suggestedTitle={pendingLocal?.suggested ?? ""}
        heading="Título do projeto"
        description="O nome da pasta vem como sugestão. Edite se quiser outro título principal."
        confirmLabel="Abrir projeto"
        busy={busy}
        onCancel={() => {
          if (!busy) setPendingLocal(null);
        }}
        onConfirm={(title) => {
          void confirmLocalProject(title);
        }}
      />
    </div>
  );
}

export default App;
