import { useCallback, useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { open } from "@tauri-apps/plugin-dialog";
import { Ambient } from "./components/Ambient";
import { AssistantChat } from "./components/AssistantChat";
import { ProjectTitleDialog } from "./components/ProjectTitleDialog";
import { Sidebar } from "./components/Sidebar";
import { UpdateBanner } from "./components/UpdateBanner";
import { WorkbenchTabs } from "./components/WorkbenchTabs";
import { WorkspacePicker } from "./components/WorkspacePicker";
import { WorkspaceTabs } from "./components/WorkspaceTabs";
import { DependencyGraph } from "./components/DependencyGraph";
import { useAppUpdater } from "./hooks/useAppUpdater";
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
  listPendingRepos,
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
import { projectForRemote, remoteTitle } from "./lib/remoteProject";
import { projectInWorkspace, projectsInWorkspace } from "./lib/workspaceScope";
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
    subtitle: "Arquivos ligados e o que existe dentro de cada um",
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
  const workspaceEpoch = useRef(0);
  const activeWorkspaceIdRef = useRef<string | null>(null);
  const selectionByWorkspace = useRef<Record<string, string>>({});
  const workspaceStillCurrent = (epoch: number, workspaceId: string | null) =>
    workspaceEpoch.current === epoch &&
    activeWorkspaceIdRef.current === workspaceId;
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
  const {
    snapshot: updaterSnapshot,
    checkNow: checkAppUpdate,
    install: installAppUpdate,
    dismiss: dismissAppUpdate,
    showBanner: showUpdateBanner,
  } = useAppUpdater({ autoCheck: true });

  const refreshProjects = useCallback(async () => {
    const epoch = workspaceEpoch.current;
    const wsId = activeWorkspaceIdRef.current;
    const list = projectsInWorkspace(await listProjects(), wsId);
    if (!workspaceStillCurrent(epoch, wsId)) return list;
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
        activeWorkspaceIdRef.current = boot.workspace?.id ?? null;
        setWorkspaces(boot.workspaces ?? []);
        setOpenWorkspaceIds(boot.workspace ? [boot.workspace.id] : []);
        setProfile(boot.profile);
        setProjects(projectsInWorkspace(boot.projects, boot.workspace?.id));
        setOnboarding((boot.onboarding as OnboardingStep) || "welcome");
      } catch (e) {
        setError(String(e));
      } finally {
        setBootstrapping(false);
      }
    })();
  }, []);

  const loadAnalysis = useCallback(async (p: Project) => {
    const epoch = workspaceEpoch.current;
    const wsId = activeWorkspaceIdRef.current;
    const latest = await getLatestAnalysis(p.id);
    const history = await listImpactReports(p.id);
    if (
      !workspaceStillCurrent(epoch, wsId) ||
      p.workspace_id !== wsId
    ) {
      return latest;
    }
    setAnalysis(latest);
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
      const wsId = activeWorkspaceIdRef.current;
      const epoch = workspaceEpoch.current;
      if (!wsId || p.workspace_id !== wsId) return;
      if (openWorkspaceIdsRef.current.length === 0) return;
      selectionByWorkspace.current[wsId] = p.id;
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
        if (!workspaceStillCurrent(epoch, wsId)) return;
        setAnalysis(result);
        const list = await refreshProjects();
        if (!workspaceStillCurrent(epoch, wsId)) return;
        const updated = list.find(
          (item) => item.id === p.id && item.workspace_id === wsId,
        );
        if (!updated) return;
        setProject(updated);
        const history = await listImpactReports(p.id);
        if (!workspaceStillCurrent(epoch, wsId)) return;
        setImpactHistory(history);
        setImpact(history[0] ?? null);
      } catch (e) {
        if (!workspaceStillCurrent(epoch, wsId)) return;
        setError(String(e));
      } finally {
        if (workspaceStillCurrent(epoch, wsId)) setBusy(false);
      }
    },
    [projectSettings, refreshProjects],
  );

  const selectProject = async (p: Project) => {
    const wsId = activeWorkspaceIdRef.current;
    const epoch = workspaceEpoch.current;
    if (!wsId || p.workspace_id !== wsId) return;
    if (openWorkspaceIdsRef.current.length === 0) return;
    selectionByWorkspace.current[wsId] = p.id;
    setProject(p);
    setError(null);
    setView("overview");
    try {
      const latest = await loadAnalysis(p);
      if (!workspaceStillCurrent(epoch, wsId)) return;
      if (!latest && !p.last_analyzed_at) {
        await runProject(p);
      }
    } catch (e) {
      if (!workspaceStillCurrent(epoch, wsId)) return;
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
        if (p.workspace_id && selectionByWorkspace.current[p.workspace_id] === p.id) {
          delete selectionByWorkspace.current[p.workspace_id];
        }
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
    if (!project) return;
    await runProject(project);
  };

  const onImpact = async (target: string, changeKind: string) => {
    if (!project || project.workspace_id !== activeWorkspaceIdRef.current) return;
    const epoch = workspaceEpoch.current;
    const wsId = activeWorkspaceIdRef.current;
    const current = project;
    setBusy(true);
    setError(null);
    try {
      const report = await runImpact({
        projectId: current.id,
        rootPath: current.root_path,
        targetQualifiedName: target,
        changeKind,
      });
      if (!workspaceStillCurrent(epoch, wsId)) return;
      setImpact(report);
      setImpactHistory(await listImpactReports(current.id));
    } catch (e) {
      if (!workspaceStillCurrent(epoch, wsId)) return;
      setError(String(e));
    } finally {
      if (workspaceStillCurrent(epoch, wsId)) setBusy(false);
    }
  };

  const onSaveSettings = async (next: ProjectSettings) => {
    if (!project || project.workspace_id !== activeWorkspaceIdRef.current) return;
    let prev: Record<string, unknown> = {};
    try {
      prev = JSON.parse(project.settings_json || "{}") as Record<string, unknown>;
    } catch {
      prev = {};
    }
    const settingsJson = JSON.stringify({ ...prev, ...next });
    await updateProjectSettings(project.id, settingsJson);
    const list = await refreshProjects();
    const updated = list.find(
      (item) =>
        item.id === project.id &&
        item.workspace_id === activeWorkspaceIdRef.current,
    );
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
      const epoch = ++workspaceEpoch.current;
      const ws = await createWorkspace({
        name: args.workspaceName,
        memberEmails: args.emails,
        profileName: args.profileName,
        profileEmail: args.profileEmail,
      });
      if (workspaceEpoch.current !== epoch) return;
      const me = await getProfile();
      activeWorkspaceIdRef.current = ws.id;
      setWorkspace(ws);
      setWorkspaces(await listWorkspaces());
      setOpenWorkspaceIds([ws.id]);
      setProfile(me);
      setProject(null);
      setAnalysis(null);
      setImpact(null);
      setImpactHistory([]);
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

  const rememberSelection = () => {
    const currentId = activeWorkspaceIdRef.current;
    if (!currentId || !project || project.workspace_id !== currentId) return;
    selectionByWorkspace.current[currentId] = project.id;
  };

  const switchWorkspace = async (next: Workspace) => {
    openWorkspaceTab(next.id);
    if (workspace?.id === next.id) {
      setView("home");
      return;
    }
    rememberSelection();
    const epoch = ++workspaceEpoch.current;
    activeWorkspaceIdRef.current = next.id;
    setWorkspace(next);
    setProjects((prev) => projectsInWorkspace(prev, next.id));
    setProject(null);
    setAnalysis(null);
    setImpact(null);
    setImpactHistory([]);
    setRemoteRepos([]);
    setForceRemoteForm(false);
    setPendingLocal(null);
    setError(null);
    setView("home");
    setBusy(true);
    try {
      const ws = await setActiveWorkspace(next.id);
      if (!workspaceStillCurrent(epoch, next.id)) return;
      activeWorkspaceIdRef.current = ws.id;
      setWorkspace(ws);
      setWorkspaces(await listWorkspaces());
      if (!workspaceStillCurrent(epoch, ws.id)) return;
      const list = await refreshProjects();
      const repos = await listPendingRepos();
      if (!workspaceStillCurrent(epoch, ws.id)) return;
      setRemoteRepos(repos);
      const rememberedId = selectionByWorkspace.current[ws.id];
      const remembered = rememberedId
        ? list.find((item) => item.id === rememberedId)
        : undefined;
      if (remembered) await selectProject(remembered);
    } catch (e) {
      if (!workspaceStillCurrent(epoch, next.id)) return;
      setError(String(e));
    } finally {
      if (workspaceStillCurrent(epoch, next.id)) setBusy(false);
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
    rememberSelection();
    const epoch = ++workspaceEpoch.current;
    setBusy(true);
    setError(null);
    setProject(null);
    setAnalysis(null);
    setImpact(null);
    setImpactHistory([]);
    setRemoteRepos([]);
    setProjects([]);
    setForceRemoteForm(false);
    setView("home");
    try {
      const ws = await createWorkspace({
        name,
        memberEmails: [],
      });
      if (workspaceEpoch.current !== epoch) return;
      activeWorkspaceIdRef.current = ws.id;
      setWorkspace(ws);
      setWorkspaces(await listWorkspaces());
      setOpenWorkspaceIds((prev) =>
        prev.includes(ws.id) ? prev : [...prev, ws.id],
      );
      const repos = await listPendingRepos();
      if (!workspaceStillCurrent(epoch, ws.id)) return;
      setRemoteRepos(repos);
      await refreshProjects();
    } catch (e) {
      if (workspaceEpoch.current !== epoch) return;
      setError(String(e));
    } finally {
      if (workspaceEpoch.current === epoch) setBusy(false);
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

  const scopedProjects = projectsInWorkspace(projects, workspace?.id);
  const scopedProject = projectInWorkspace(project, workspace?.id);
  const scopedAnalysis = scopedProject ? analysis : null;
  const showWorkbench =
    Boolean(scopedProject) && view !== "home" && view !== "settings";

  const openRemoteProject = async (repo: RemoteRepo) => {
    const wsId = activeWorkspaceIdRef.current;
    const epoch = workspaceEpoch.current;
    if (!wsId || openWorkspaceIdsRef.current.length === 0) return;
    const list = projectsInWorkspace(await listProjects(), wsId);
    let match = projectForRemote(list, repo);
    if (!match) {
      match = await createProject(remoteTitle(repo), repo.url, wsId);
      if (!workspaceStillCurrent(epoch, wsId)) return;
      await refreshProjects();
    }
    if (!workspaceStillCurrent(epoch, wsId) || match.workspace_id !== wsId) return;
    await selectProject(match);
  };

  const persistRemote = async (repo: RemoteRepo) => {
    const wsId = activeWorkspaceIdRef.current;
    const epoch = workspaceEpoch.current;
    const next = [
      ...remoteReposRef.current.filter((r) => r.id !== repo.id),
      repo,
    ];
    remoteReposRef.current = next;
    setRemoteRepos(next);
    await savePendingRepos(next);
    if (!workspaceStillCurrent(epoch, wsId) || !wsId) return;
    if (openWorkspaceIdsRef.current.length === 0) return;
    const created = await createProject(remoteTitle(repo), repo.url, wsId);
    if (!workspaceStillCurrent(epoch, wsId) || created.workspace_id !== wsId) return;
    await refreshProjects();
    await selectProject(created);
  };

  const dropRemote = async (repo: RemoteRepo) => {
    const next = remoteReposRef.current.filter((r) => r.id !== repo.id);
    remoteReposRef.current = next;
    setRemoteRepos(next);
    await savePendingRepos(next);
    const list = projectsInWorkspace(
      await listProjects(),
      activeWorkspaceIdRef.current,
    );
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
      {showUpdateBanner ? (
        <UpdateBanner
          snapshot={updaterSnapshot}
          onInstall={() => {
            void installAppUpdate();
          }}
          onDismiss={dismissAppUpdate}
        />
      ) : null}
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
          projects={scopedProjects}
          selectedId={scopedProject?.id ?? null}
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
          {workspaceFocused && showWorkbench && scopedProject ? (
            <WorkbenchTabs
              view={view}
              projectName={scopedProject.name}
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
                    projects={scopedProjects}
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
                    project={scopedProject}
                    analysis={scopedAnalysis}
                    busy={busy}
                    onAnalyze={onAnalyze}
                    onNavigate={setView}
                    error={error}
                  />
                ) : null}
                {workspaceFocused && view === "graph" ? (
                  <DependencyGraph analysis={scopedAnalysis} busy={busy} />
                ) : null}
                {workspaceFocused && view === "docs" ? (
                  <DocsView
                    analysis={scopedAnalysis}
                    projectId={scopedProject?.id}
                  />
                ) : null}
                {workspaceFocused && view === "impact" ? (
                  <ImpactView
                    project={scopedProject}
                    analysis={scopedAnalysis}
                    report={scopedProject ? impact : null}
                    history={scopedProject ? impactHistory : []}
                    busy={busy}
                    onRun={onImpact}
                    onRecall={setImpact}
                    error={error}
                  />
                ) : null}
                {workspaceFocused && view === "database" ? (
                  <DatabaseView analysis={scopedAnalysis} />
                ) : null}
                {view === "settings" ? (
                  <SettingsView
                    profile={profile}
                    workspace={workspaceFocused ? workspace : null}
                    project={workspaceFocused ? scopedProject : null}
                    onSaveProfile={onSaveProfile}
                    onSaveWorkspace={onSaveWorkspace}
                    onAddMember={onAddMember}
                    onRemoveMember={onRemoveMember}
                    onSaveProjectSettings={onSaveSettings}
                    updater={updaterSnapshot}
                    onCheckUpdate={() => checkAppUpdate({ quiet: false })}
                    onInstallUpdate={() => {
                      void installAppUpdate();
                    }}
                  />
                ) : null}
              </motion.div>
            </AnimatePresence>
          </main>
          <AssistantChat workspaceId={workspace.id} />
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
