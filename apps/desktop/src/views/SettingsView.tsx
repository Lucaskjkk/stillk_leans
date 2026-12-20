import { useEffect, useState } from "react";
import {
  Download,
  Pencil,
  RefreshCw,
  Settings,
  Trash2,
  UserPlus,
  UserRound,
  Users,
} from "lucide-react";
import type {
  Profile,
  Project,
  ProjectSettings,
  Workspace,
} from "../lib/types";
import { enginePing } from "../lib/api";
import type { UpdaterSnapshot } from "../lib/updater";

type Section = "profile" | "workspace" | "members" | "system";

const sections: Array<{
  id: Section;
  label: string;
  hint: string;
  icon: typeof UserRound;
}> = [
  {
    id: "profile",
    label: "Perfil",
    hint: "Nome e e-mail",
    icon: UserRound,
  },
  {
    id: "workspace",
    label: "Workspace",
    hint: "Nome do espaço",
    icon: Pencil,
  },
  {
    id: "members",
    label: "Membros",
    hint: "Convites e pessoas",
    icon: Users,
  },
  {
    id: "system",
    label: "Sistema",
    hint: "Atualizações, engine e Postgres",
    icon: Settings,
  },
];

type Props = {
  profile: Profile | null;
  workspace: Workspace | null;
  project: Project | null;
  onSaveProfile: (displayName: string, email?: string) => Promise<void>;
  onSaveWorkspace: (name: string) => Promise<void>;
  onAddMember: (email: string) => Promise<void>;
  onRemoveMember: (email: string) => Promise<void>;
  onSaveProjectSettings: (settings: ProjectSettings) => Promise<void>;
  updater?: UpdaterSnapshot;
  onCheckUpdate?: () => Promise<unknown>;
  onInstallUpdate?: () => Promise<void> | void;
};

export function SettingsView({
  profile,
  workspace,
  project,
  onSaveProfile,
  onSaveWorkspace,
  onAddMember,
  onRemoveMember,
  onSaveProjectSettings,
  updater,
  onCheckUpdate,
  onInstallUpdate,
}: Props) {
  const [section, setSection] = useState<Section>("profile");
  const [displayName, setDisplayName] = useState(profile?.display_name ?? "");
  const [email, setEmail] = useState(profile?.email ?? "");
  const [workspaceName, setWorkspaceName] = useState(workspace?.name ?? "");
  const [inviteEmail, setInviteEmail] = useState("");
  const [dsn, setDsn] = useState("");
  const [schema, setSchema] = useState("public");
  const [engineStatus, setEngineStatus] = useState("—");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ok, setOk] = useState<string | null>(null);
  const navSections = workspace
    ? sections
    : sections.filter((item) => item.id === "profile" || item.id === "system");

  useEffect(() => {
    setDisplayName(profile?.display_name ?? "");
    setEmail(profile?.email ?? "");
  }, [profile]);

  useEffect(() => {
    setWorkspaceName(workspace?.name ?? "");
  }, [workspace?.name]);

  useEffect(() => {
    if (!workspace && (section === "workspace" || section === "members")) {
      setSection("profile");
    }
  }, [workspace, section]);

  useEffect(() => {
    if (!project) {
      setDsn("");
      setSchema("public");
      return;
    }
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
    if (section !== "system") return;
    enginePing("health")
      .then((r) => setEngineStatus(`online · v${r.engine_version}`))
      .catch((e) => setEngineStatus(`offline · ${String(e)}`));
  }, [section]);

  useEffect(() => {
    setError(null);
    setOk(null);
  }, [section]);

  const run = async (label: string, fn: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    setOk(null);
    try {
      await fn();
      setOk(label);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const ownerLabel = profile?.display_name?.trim() || "Você";
  const ownerEmail = profile?.email?.trim() || null;
  const seatsLeft = Math.max(0, 2 - (workspace?.members.length ?? 0));
  const active =
    navSections.find((s) => s.id === section) ?? navSections[0]!;

  return (
    <div className="settings-page">
      <div className="page-header">
        <div>
          <p className="page-kicker">conta / workspace</p>
          <h2>
            Configurações <span className="accent">locais</span>
          </h2>
          <p className="page-copy">
            {workspace
              ? "Escolha uma opção ao lado para editar perfil, workspace, membros ou sistema."
              : "Sem workspace aberto: edite perfil e sistema. Abra um workspace para gerenciar membros."}
          </p>
        </div>
      </div>

      <div className="settings-layout">
        <nav className="settings-nav" aria-label="Opções de configuração">
          {navSections.map((item) => {
            const Icon = item.icon;
            const selected = section === item.id;
            return (
              <button
                key={item.id}
                type="button"
                className={`settings-nav-item${selected ? " active" : ""}`}
                onClick={() => setSection(item.id)}
              >
                <Icon size={15} />
                <span>
                  <strong>{item.label}</strong>
                  <em>{item.hint}</em>
                </span>
              </button>
            );
          })}
        </nav>

        <section className="panel settings-panel">
          <div className="panel-header">
            <div>
              <h3 style={{ margin: 0 }}>{active.label}</h3>
              <p className="muted">{active.hint}</p>
            </div>
          </div>
          <div className="panel-body settings-panel-body">
            {error ? <p className="toast-error">{error}</p> : null}
            {ok ? <p className="toast-ok">{ok}</p> : null}

            {section === "profile" ? (
              <>
                <div className="field">
                  <label htmlFor="settings-profile-name">Nome</label>
                  <input
                    id="settings-profile-name"
                    value={displayName}
                    onChange={(e) => setDisplayName(e.target.value)}
                    disabled={busy}
                  />
                </div>
                <div className="field">
                  <label htmlFor="settings-profile-email">E-mail</label>
                  <input
                    id="settings-profile-email"
                    type="email"
                    value={email ?? ""}
                    onChange={(e) => setEmail(e.target.value)}
                    disabled={busy}
                  />
                </div>
                <div className="actions">
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={busy || !displayName.trim()}
                    onClick={() =>
                      run("Perfil salvo.", () =>
                        onSaveProfile(
                          displayName.trim(),
                          email.trim() || undefined,
                        ),
                      )
                    }
                  >
                    Salvar perfil
                  </button>
                </div>
              </>
            ) : null}

            {section === "workspace" && workspace ? (
              <>
                {workspace.local_path ? (
                  <div className="field">
                    <label htmlFor="settings-ws-path">Pasta neste computador</label>
                    <input
                      id="settings-ws-path"
                      value={workspace.local_path}
                      readOnly
                    />
                  </div>
                ) : null}
                <div className="field">
                  <label htmlFor="settings-ws-name">Nome</label>
                  <input
                    id="settings-ws-name"
                    value={workspaceName}
                    onChange={(e) => setWorkspaceName(e.target.value)}
                    disabled={busy}
                  />
                </div>
                <div className="actions">
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={busy || !workspaceName.trim()}
                    onClick={() =>
                      run("Workspace salvo.", () =>
                        onSaveWorkspace(workspaceName.trim()),
                      )
                    }
                  >
                    Salvar workspace
                  </button>
                </div>
              </>
            ) : null}

            {section === "members" && workspace ? (
              <>
                <p className="muted" style={{ margin: 0 }}>
                  Até 2 convidados · {workspace.members.length}/2
                </p>
                <div className="settings-member-list">
                  <div className="settings-member-row">
                    <div>
                      <strong>{ownerLabel}</strong>
                      <span>{ownerEmail || "perfil local"} · você</span>
                    </div>
                    <em className="settings-member-badge">owner</em>
                  </div>
                  {workspace.members.map((member) => (
                    <div key={member.email} className="settings-member-row">
                      <div>
                        <strong>{member.email}</strong>
                        <span>convidado · {member.role}</span>
                      </div>
                      <button
                        type="button"
                        className="btn btn-ghost"
                        disabled={busy}
                        title="Remover convite"
                        onClick={() =>
                          run("Convite removido.", () =>
                            onRemoveMember(member.email),
                          )
                        }
                      >
                        <Trash2 size={14} />
                      </button>
                    </div>
                  ))}
                  {workspace.members.length === 0 ? (
                    <p className="muted" style={{ margin: 0 }}>
                      Ninguém convidado ainda.
                    </p>
                  ) : null}
                </div>

                {seatsLeft > 0 ? (
                  <div className="field">
                    <label htmlFor="settings-invite">
                      Adicionar membro ({seatsLeft} vaga
                      {seatsLeft > 1 ? "s" : ""})
                    </label>
                    <div className="member-row">
                      <input
                        id="settings-invite"
                        type="email"
                        value={inviteEmail}
                        onChange={(e) => setInviteEmail(e.target.value)}
                        placeholder="dev@exemplo.com"
                        disabled={busy}
                      />
                      <button
                        type="button"
                        className="btn btn-primary"
                        disabled={busy || !inviteEmail.trim()}
                        onClick={() =>
                          run("Convite adicionado.", async () => {
                            await onAddMember(inviteEmail.trim());
                            setInviteEmail("");
                          })
                        }
                      >
                        <UserPlus size={14} />
                        Convidar
                      </button>
                    </div>
                  </div>
                ) : (
                  <p className="muted" style={{ margin: 0 }}>
                    Limite de 2 convidados atingido.
                  </p>
                )}
              </>
            ) : null}

            {section === "system" ? (
              <>
                <div className="settings-update-block">
                  <p className="muted" style={{ margin: 0 }}>
                    App:{" "}
                    {updater?.currentVersion
                      ? `v${updater.currentVersion}`
                      : "—"}
                  </p>
                  <p className="muted" style={{ margin: 0 }}>
                    {updater?.phase === "checking"
                      ? "Procurando atualização…"
                      : updater?.phase === "available"
                        ? `Nova versão disponível: v${updater.availableVersion}`
                        : updater?.phase === "downloading"
                          ? `Baixando atualização${
                              updater.progress != null
                                ? ` (${updater.progress}%)`
                                : ""
                            }…`
                          : updater?.phase === "up-to-date"
                            ? "Você já está na versão mais recente."
                            : updater?.phase === "error"
                              ? `Falha ao atualizar: ${updater.error}`
                              : "Atualizações são baixadas e instaladas pelo próprio app."}
                  </p>
                  <div className="actions">
                    <button
                      type="button"
                      className="btn btn-ghost"
                      disabled={
                        busy ||
                        !onCheckUpdate ||
                        updater?.phase === "checking" ||
                        updater?.phase === "downloading"
                      }
                      onClick={() =>
                        onCheckUpdate &&
                        run("Verificação concluída.", async () => {
                          await onCheckUpdate();
                        })
                      }
                    >
                      <RefreshCw size={14} aria-hidden />
                      Verificar atualização
                    </button>
                    {updater?.phase === "available" ||
                    updater?.phase === "downloading" ? (
                      <button
                        type="button"
                        className="btn btn-primary"
                        disabled={
                          busy ||
                          !onInstallUpdate ||
                          updater.phase === "downloading"
                        }
                        onClick={() => onInstallUpdate?.()}
                      >
                        <Download size={14} aria-hidden />
                        {updater.phase === "downloading"
                          ? "Atualizando…"
                          : "Atualizar agora"}
                      </button>
                    ) : null}
                  </div>
                </div>
                <p className="muted" style={{ margin: 0 }}>
                  Engine: {engineStatus}
                </p>
                {!project ? (
                  <p className="muted" style={{ margin: 0 }}>
                    Selecione um projeto para configurar Postgres e conexões.
                  </p>
                ) : (
                  <>
                    <p className="muted" style={{ margin: 0 }}>
                      Projeto: {project.name}
                    </p>
                    <div className="field">
                      <label htmlFor="settings-dsn">
                        PostgreSQL DSN (somente leitura)
                      </label>
                      <input
                        id="settings-dsn"
                        value={dsn}
                        onChange={(e) => setDsn(e.target.value)}
                        placeholder="postgresql://readonly:****@localhost:5432/app"
                        disabled={busy}
                      />
                    </div>
                    <div className="field">
                      <label htmlFor="settings-schema">Schema</label>
                      <input
                        id="settings-schema"
                        value={schema}
                        onChange={(e) => setSchema(e.target.value)}
                        disabled={busy}
                      />
                    </div>
                    <p className="muted" style={{ margin: 0 }}>
                      A configuração fica na pasta do workspace, neste computador.
                    </p>
                    <div className="actions">
                      <button
                        type="button"
                        className="btn btn-primary"
                        disabled={busy}
                        onClick={() =>
                          run("Configurações do projeto salvas.", () =>
                            onSaveProjectSettings({
                              postgres_dsn: dsn,
                              postgres_schema: schema || "public",
                            }),
                          )
                        }
                      >
                        Salvar sistema
                      </button>
                    </div>
                  </>
                )}
              </>
            ) : null}
          </div>
        </section>
      </div>
    </div>
  );
}
