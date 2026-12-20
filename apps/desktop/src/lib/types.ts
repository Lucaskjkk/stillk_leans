export type Profile = {
  id: string;
  display_name: string;
  email?: string | null;
};

export type WorkspaceMember = {
  email: string;
  role: string;
};

export type Workspace = {
  id: string;
  name: string;
  created_at: string;
  local_path?: string | null;
  members: WorkspaceMember[];
};

export type Project = {
  id: string;
  workspace_id?: string | null;
  name: string;
  root_path: string;
  created_at: string;
  last_analyzed_at: string | null;
  settings_json: string;
};

export type ProjectSettings = {
  postgres_dsn?: string;
  postgres_schema?: string;
};

export type Entity = {
  id: string;
  kind: string;
  name: string;
  qualified_name: string;
  file_path: string;
  line_start: number;
  line_end: number;
  language?: string;
  payload?: Record<string, unknown>;
};

export type Edge = {
  id: string;
  from_id: string;
  to_id: string;
  edge_type: string;
  payload?: Record<string, unknown>;
};

export type DocEntity = {
  entity_id: string;
  title: string;
  summary?: string | null;
  responsibility?: string | null;
  inputs?: string[];
  dependencies?: string[];
  evidence?: Array<{
    path: string;
    line_start: number;
    line_end: number;
  }>;
  provenance?: string;
  body_json?: Record<string, unknown>;
};

export type AnalysisResult = {
  run_id: string;
  languages?: {
    languages?: string[];
    primary?: string | null;
    counts?: Record<string, number>;
  };
  entities: Entity[];
  edges: Edge[];
  documents: DocEntity[];
  name_uses?: Array<{
    id: string;
    from_id: string;
    to_id: string;
    edge_type: string;
    payload?: { name?: string };
  }>;
  graph: {
    nodes: Array<{
      id: string;
      kind: string;
      label: string;
      layer?: string | null;
      payload?: Record<string, unknown>;
    }>;
    edges: Array<{
      id: string;
      from_id: string;
      to_id: string;
      edge_type: string;
    }>;
  };
  db_schema?: {
    tables: Array<{
      id: string;
      name: string;
      schema_name: string;
      columns: Array<{
        name: string;
        data_type: string;
        is_nullable: boolean;
        is_primary_key: boolean;
      }>;
      foreign_keys: string[];
    }>;
  };
  code_db_refs?: Array<{
    code_entity_id: string;
    db_table: string;
  }>;
  stats: {
    entity_count: number;
    edge_count: number;
    document_count: number;
    file_count: number;
  };
};

export type ImpactReport = {
  query: {
    target_qualified_name: string;
    change_kind: string;
  };
  found?: boolean;
  headline?: string;
  explanation?: string;
  targets?: Entity[];
  impacted_entities: Entity[];
  edges: Array<{
    from_id: string;
    to_id: string;
    reason: string;
    role?: string;
  }>;
  files: string[];
  summary: string;
};

export type ViewId =
  | "home"
  | "overview"
  | "graph"
  | "docs"
  | "impact"
  | "database"
  | "settings";

export type AuthProvider =
  | "google"
  | "github"
  | "bitbucket"
  | "atlassian"
  | "gitlab";

export type AuthSession = {
  provider: AuthProvider;
  displayName: string;
  email?: string | null;
  avatarUrl?: string | null;
  signedInAt: string;
};

export type RemoteRepo = {
  id: string;
  provider: "github" | "bitbucket" | "gitlab";
  url: string;
  owner: string;
  name: string;
  /** Título principal exibido na UI (fallback: name). */
  title?: string | null;
};

export type ChatMessage = {
  id: string;
  workspaceId: string;
  role: "user" | "assistant" | string;
  content: string;
  createdAt: string;
};

export type ChatReply = {
  messages: ChatMessage[];
  modelError?: string | null;
};

export type ChatProvider =
  | "claude"
  | "gpt"
  | "gemini"
  | "cursor"
  | "mistral"
  | "groq"
  | "openrouter"
  | "deepseek"
  | "outro";

/** Kept in memory for the open window. Never written by the app. */
export type ChatConnection = {
  provider: ChatProvider;
  apiKey: string;
  model: string;
  baseUrl?: string;
};

export type AiSystemDocSection = {
  id: string;
  title: string;
  summary: string;
  bullets?: string[];
  related?: string[];
};

export type AiSystemDoc = {
  title: string;
  overview: string;
  sections: AiSystemDocSection[];
  provider: string;
  model: string;
  generatedAt: string;
  runId?: string | null;
  docCount: number;
};

export type OnboardingStep =
  | "welcome"
  | "login"
  | "repo"
  | "workspace"
  | "ready";
