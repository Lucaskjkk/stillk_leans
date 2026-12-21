import { FormEvent, useEffect, useMemo, useRef, useState } from "react";
import { ChevronDown, FileText, Sparkles } from "lucide-react";
import { generateAiSystemDocs, getAiSystemDocs } from "../lib/api";
import {
  CHAT_PROVIDERS,
  chatProviderById,
  defaultChatModel,
} from "../lib/chatProviders";
import { groupDocsByLanguage, kindLabel } from "../lib/docsTopics";
import { invokeErrorMessage } from "../lib/errors";
import type {
  AiSystemDoc,
  AiSystemDocSection,
  AnalysisResult,
  ChatConnection,
  ChatProvider,
  DocEntity,
} from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
  projectId?: string | null;
};

type DocsMode = "structural" | "ai";

function shortTitle(title: string): string {
  const parts = title.split(".").filter(Boolean);
  return parts[parts.length - 1] || title;
}

function DocDetail({ doc }: { doc: DocEntity }) {
  const kind = String(doc.body_json?.kind || "doc");
  const language =
    typeof doc.body_json?.language === "string" ? doc.body_json.language : "";
  const inputs = doc.inputs ?? [];
  const dependencies = doc.dependencies ?? [];
  const evidence = doc.evidence ?? [];

  return (
    <>
      <div className="panel-header docs-detail-head">
        <div className="docs-detail-title">
          <p className="page-kicker">documentação</p>
          <h3>{shortTitle(doc.title)}</h3>
          <p className="muted docs-qualified">{doc.title}</p>
        </div>
        <div className="docs-detail-badges">
          <span className="badge accent">{kindLabel(kind)}</span>
          {language ? <span className="badge">{language}</span> : null}
        </div>
      </div>
      <div className="panel-body docs-detail-body">
        {doc.summary ? (
          <section>
            <h4>Resumo</h4>
            <p>{doc.summary}</p>
          </section>
        ) : null}
        {doc.responsibility ? (
          <section>
            <h4>Papel</h4>
            <p>{doc.responsibility}</p>
          </section>
        ) : null}
        {inputs.length > 0 ? (
          <section>
            <h4>Entradas</h4>
            <ul>
              {inputs.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
        ) : null}
        {dependencies.length > 0 ? (
          <section>
            <h4>Dependências</h4>
            <ul>
              {dependencies.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
        ) : null}
        {evidence.length > 0 ? (
          <section>
            <h4>Onde está</h4>
            <ul className="docs-evidence">
              {evidence.map((ev, index) => (
                <li key={`${ev.path}:${ev.line_start}:${index}`}>
                  <code>{ev.path}</code>
                  <span>
                    L{ev.line_start}–{ev.line_end}
                  </span>
                </li>
              ))}
            </ul>
          </section>
        ) : null}
      </div>
    </>
  );
}

function AiSectionDetail({
  doc,
  section,
}: {
  doc: AiSystemDoc;
  section: AiSystemDocSection | null;
}) {
  if (!section) {
    return (
      <>
        <div className="panel-header docs-detail-head">
          <div className="docs-detail-title">
            <p className="page-kicker">sistema · ia</p>
            <h3>{doc.title}</h3>
            <p className="muted docs-qualified">
              Gerado com {doc.provider}
              {doc.model ? ` · ${doc.model}` : ""} · {doc.docCount} docs
              estruturais
            </p>
          </div>
          <div className="docs-detail-badges">
            <span className="badge accent">IA</span>
          </div>
        </div>
        <div className="panel-body docs-detail-body">
          <section>
            <h4>Visão do sistema</h4>
            <p>{doc.overview}</p>
          </section>
        </div>
      </>
    );
  }

  const bullets = section.bullets ?? [];
  const related = section.related ?? [];

  return (
    <>
      <div className="panel-header docs-detail-head">
        <div className="docs-detail-title">
          <p className="page-kicker">sistema · ia</p>
          <h3>{section.title}</h3>
          <p className="muted docs-qualified">{doc.title}</p>
        </div>
        <div className="docs-detail-badges">
          <span className="badge accent">IA</span>
        </div>
      </div>
      <div className="panel-body docs-detail-body">
        {section.summary ? (
          <section>
            <h4>Resumo</h4>
            <p>{section.summary}</p>
          </section>
        ) : null}
        {bullets.length > 0 ? (
          <section>
            <h4>Detalhes</h4>
            <ul>
              {bullets.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
        ) : null}
        {related.length > 0 ? (
          <section>
            <h4>Docs relacionados</h4>
            <ul>
              {related.map((item) => (
                <li key={item}>{item}</li>
              ))}
            </ul>
          </section>
        ) : null}
      </div>
    </>
  );
}

export function DocsView({ analysis, projectId }: Props) {
  const [mode, setMode] = useState<DocsMode>("structural");
  const [query, setQuery] = useState("");
  const [openLanguage, setOpenLanguage] = useState<string | null>(null);
  const [openTopic, setOpenTopic] = useState<string | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);

  const [aiDoc, setAiDoc] = useState<AiSystemDoc | null>(null);
  const [aiSectionId, setAiSectionId] = useState<string | null>(null);
  const [aiBusy, setAiBusy] = useState(false);
  const [aiError, setAiError] = useState<string | null>(null);
  const [provider, setProvider] = useState<ChatProvider>("gemini");
  const [model, setModel] = useState(defaultChatModel(CHAT_PROVIDERS[0]));
  const [customModel, setCustomModel] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [keyDraft, setKeyDraft] = useState("");
  const sessionRef = useRef<ChatConnection | null>(null);
  const [connectedLabel, setConnectedLabel] = useState<string | null>(null);
  const selectedProvider = chatProviderById(provider);

  const languages = useMemo(
    () =>
      groupDocsByLanguage(
        analysis?.documents ?? [],
        analysis?.languages?.languages ?? [],
        query,
      ),
    [analysis, query],
  );

  useEffect(() => {
    if (!openLanguage) return;
    if (!languages.some((language) => language.id === openLanguage)) {
      setOpenLanguage(null);
      setOpenTopic(null);
    }
  }, [languages, openLanguage]);

  useEffect(() => {
    setAiDoc(null);
    setAiSectionId(null);
    setAiError(null);
    if (!projectId || mode !== "ai") return;
    let cancelled = false;
    getAiSystemDocs(projectId)
      .then((doc) => {
        if (!cancelled) setAiDoc(doc);
      })
      .catch((cause: unknown) => {
        if (!cancelled) {
          setAiError(
            invokeErrorMessage(
              cause,
              "Não foi possível carregar a documentação com IA.",
            ),
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, [projectId, mode]);

  const selected = useMemo(() => {
    for (const language of languages) {
      for (const topic of language.topics) {
        const hit = topic.docs.find((doc) => doc.entity_id === selectedId);
        if (hit) return hit;
      }
    }
    return null;
  }, [languages, selectedId]);

  const selectedAiSection = useMemo(() => {
    if (!aiDoc || !aiSectionId) return null;
    return aiDoc.sections.find((section) => section.id === aiSectionId) ?? null;
  }, [aiDoc, aiSectionId]);

  if (!analysis) {
    return <p className="muted">Rode uma análise para gerar documentação.</p>;
  }

  const total = analysis.documents?.length ?? 0;

  const connect = (event: FormEvent) => {
    event.preventDefault();
    const apiKey = keyDraft.trim();
    if (apiKey.length < 8) {
      setAiError("Cole a chave de API.");
      return;
    }
    const url = baseUrl.trim();
    if (provider === "outro" && !url.startsWith("https://")) {
      setAiError("A URL precisa começar com https://");
      return;
    }
    const chosenModel = provider === "outro" ? customModel.trim() : model;
    if (provider === "outro" && !chosenModel) {
      setAiError("Informe o modelo da API.");
      return;
    }
    sessionRef.current = {
      provider,
      apiKey,
      model: chosenModel,
      baseUrl: provider === "outro" ? url : "",
    };
    setKeyDraft("");
    setConnectedLabel(selectedProvider.label);
    setAiError(null);
  };

  const generate = async () => {
    if (!projectId || aiBusy) return;
    const session = sessionRef.current;
    if (!session) {
      setAiError("Conecte um provedor para gerar a documentação com IA.");
      return;
    }
    setAiBusy(true);
    setAiError(null);
    try {
      const doc = await generateAiSystemDocs(projectId, session);
      setAiDoc(doc);
      setAiSectionId(null);
    } catch (cause: unknown) {
      setAiError(
        invokeErrorMessage(
          cause,
          "Não foi possível gerar a documentação com IA.",
        ),
      );
    } finally {
      setAiBusy(false);
    }
  };

  return (
    <div className="docs-screen">
      <div className="docs-toolbar">
        <div className="docs-mode" role="tablist" aria-label="Modo da documentação">
          <button
            type="button"
            role="tab"
            aria-selected={mode === "structural"}
            className={`docs-mode-btn${mode === "structural" ? " active" : ""}`}
            onClick={() => setMode("structural")}
          >
            Estrutural
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={mode === "ai"}
            className={`docs-mode-btn${mode === "ai" ? " active" : ""}`}
            onClick={() => setMode("ai")}
          >
            <Sparkles size={13} />
            Sistema (IA)
          </button>
        </div>
        {mode === "structural" ? (
          <>
            <div className="field">
              <label htmlFor="doc-search">Pesquisar documentação</label>
              <input
                id="doc-search"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="página, componente, função…"
              />
            </div>
            <p className="docs-count">
              {languages.length}{" "}
              {languages.length === 1 ? "linguagem" : "linguagens"} · {total}{" "}
              {total === 1 ? "documento" : "documentos"}
            </p>
          </>
        ) : (
          <p className="docs-count">
            Detalhes de todos os docs do sistema, gerados com IA
          </p>
        )}
      </div>

      {mode === "structural" ? (
        <div className="docs-split">
          <aside className="docs-rail" aria-label="Linguagens da documentação">
            {languages.length === 0 ? (
              <p className="docs-empty">Nenhuma linguagem encontrada.</p>
            ) : (
              languages.map((language) => {
                const languageOpen = openLanguage === language.id;
                return (
                  <section key={language.id} className="docs-language">
                    <button
                      type="button"
                      className={`docs-language-toggle${languageOpen ? " open" : ""}`}
                      aria-expanded={languageOpen}
                      onClick={() => {
                        setOpenLanguage((current) =>
                          current === language.id ? null : language.id,
                        );
                        setOpenTopic(null);
                      }}
                    >
                      <ChevronDown size={14} className="docs-topic-chevron" />
                      <span className="docs-topic-copy">
                        <strong>{language.title}</strong>
                        <span>
                          {language.docCount === 0
                            ? "Identificada, sem documentos"
                            : "Abra para ver os documentos"}
                        </span>
                      </span>
                      <span className="docs-topic-count">{language.docCount}</span>
                    </button>
                    {languageOpen ? (
                      <div className="docs-language-body">
                        {language.topics.length === 0 ? (
                          <p className="docs-empty">Nenhum documento nesta linguagem.</p>
                        ) : (
                          language.topics.map((topic) => {
                            const topicKey = `${language.id}:${topic.id}`;
                            const topicOpen = openTopic === topicKey;
                            return (
                              <section key={topicKey} className="docs-topic">
                                <button
                                  type="button"
                                  className={`docs-topic-toggle${topicOpen ? " open" : ""}`}
                                  aria-expanded={topicOpen}
                                  onClick={() =>
                                    setOpenTopic((current) =>
                                      current === topicKey ? null : topicKey,
                                    )
                                  }
                                >
                                  <ChevronDown size={14} className="docs-topic-chevron" />
                                  <span className="docs-topic-copy">
                                    <strong>{topic.title}</strong>
                                    <span>{topic.blurb}</span>
                                  </span>
                                  <span className="docs-topic-count">
                                    {topic.docs.length}
                                  </span>
                                </button>
                                {topicOpen ? (
                                  <div className="docs-topic-list">
                                    {topic.docs.map((doc) => {
                                      const active = selected?.entity_id === doc.entity_id;
                                      const kind = String(doc.body_json?.kind || "doc");
                                      return (
                                        <button
                                          key={doc.entity_id}
                                          type="button"
                                          className={`docs-item${active ? " active" : ""}`}
                                          onClick={() => setSelectedId(doc.entity_id)}
                                        >
                                          <FileText size={14} />
                                          <span className="docs-item-copy">
                                            <strong>{shortTitle(doc.title)}</strong>
                                            <span>{doc.title}</span>
                                          </span>
                                          <span className="badge">{kindLabel(kind)}</span>
                                        </button>
                                      );
                                    })}
                                  </div>
                                ) : null}
                              </section>
                            );
                          })
                        )}
                      </div>
                    ) : null}
                  </section>
                );
              })
            )}
          </aside>

          <div className="panel docs-detail">
            {selected ? (
              <DocDetail doc={selected} />
            ) : (
              <div className="panel-body docs-placeholder">
                <strong>Escolha uma linguagem</strong>
                <p className="muted">
                  Todas as linguagens do projeto aparecem primeiro. Abra uma delas,
                  depois o tópico, e só então o documento.
                </p>
              </div>
            )}
          </div>
        </div>
      ) : (
        <div className="docs-split">
          <aside className="docs-rail" aria-label="Documentação do sistema com IA">
            {!projectId ? (
              <p className="docs-empty">Selecione um projeto para gerar a visão com IA.</p>
            ) : (
              <>
                <section className="docs-language docs-ai-panel">
                  <div className="docs-ai-head">
                    <strong>Gerar com IA</strong>
                    <span>
                      Usa o catálogo estrutural. A chave fica só nesta sessão.
                    </span>
                  </div>
                  {connectedLabel ? (
                    <div className="docs-ai-connected">
                      <span>{connectedLabel}</span>
                      <button
                        type="button"
                        className="btn btn-ghost"
                        onClick={() => {
                          sessionRef.current = null;
                          setConnectedLabel(null);
                        }}
                      >
                        Trocar
                      </button>
                    </div>
                  ) : (
                    <form className="docs-ai-connect" onSubmit={connect}>
                      <label className="field">
                        <span>Provedor</span>
                        <select
                          aria-label="Provedor da documentação IA"
                          value={provider}
                          onChange={(event) => {
                            const next = event.target.value as ChatProvider;
                            const option = chatProviderById(next);
                            setProvider(option.id);
                            setModel(defaultChatModel(option));
                            if (option.id !== "outro") setCustomModel("");
                          }}
                        >
                          {CHAT_PROVIDERS.map((option) => (
                            <option key={option.id} value={option.id}>
                              {option.label}
                            </option>
                          ))}
                        </select>
                      </label>
                      {provider === "outro" ? (
                        <label className="field">
                          <span>Modelo</span>
                          <input
                            aria-label="Modelo da documentação IA"
                            value={customModel}
                            placeholder="nome-do-modelo"
                            autoComplete="off"
                            spellCheck={false}
                            onChange={(event) => setCustomModel(event.target.value)}
                          />
                        </label>
                      ) : (
                        <label className="field">
                          <span>Modelo</span>
                          <select
                            aria-label="Modelo da documentação IA"
                            value={model}
                            onChange={(event) => setModel(event.target.value)}
                          >
                            {selectedProvider.models.map((option) => (
                              <option key={option.id || "default"} value={option.id}>
                                {option.label}
                              </option>
                            ))}
                          </select>
                        </label>
                      )}
                      {provider === "outro" ? (
                        <label className="field">
                          <span>URL da API</span>
                          <input
                            aria-label="URL da API da documentação IA"
                            value={baseUrl}
                            placeholder="https://api.exemplo.com/v1"
                            autoComplete="off"
                            spellCheck={false}
                            onChange={(event) => setBaseUrl(event.target.value)}
                          />
                        </label>
                      ) : null}
                      {provider === "gemini" ? (
                        <p className="docs-empty">
                          Crie uma chave em aistudio.google.com/apikey. As novas
                          costumam começar com AQ. Chaves AIza antigas podem ser
                          recusadas.
                        </p>
                      ) : null}
                      <label className="field">
                        <span>Chave de API</span>
                        <input
                          aria-label="Chave de API da documentação IA"
                          type="password"
                          value={keyDraft}
                          autoComplete="off"
                          spellCheck={false}
                          onChange={(event) => setKeyDraft(event.target.value)}
                        />
                      </label>
                      <button
                        type="submit"
                        className="btn btn-primary"
                        disabled={keyDraft.trim().length < 8}
                      >
                        Usar nesta sessão
                      </button>
                    </form>
                  )}
                  <button
                    type="button"
                    className="btn btn-primary docs-ai-generate"
                    disabled={aiBusy || !connectedLabel}
                    onClick={() => void generate()}
                  >
                    {aiBusy
                      ? "Gerando…"
                      : aiDoc
                        ? "Atualizar documentação"
                        : "Gerar documentação do sistema"}
                  </button>
                  {aiError ? <p className="toast-error">{aiError}</p> : null}
                </section>

                {aiDoc ? (
                  <section className="docs-language">
                    <button
                      type="button"
                      className={`docs-item${aiSectionId === null ? " active" : ""}`}
                      onClick={() => setAiSectionId(null)}
                    >
                      <Sparkles size={14} />
                      <span className="docs-item-copy">
                        <strong>Visão geral</strong>
                        <span>{aiDoc.title}</span>
                      </span>
                    </button>
                    <div className="docs-topic-list docs-ai-sections">
                      {aiDoc.sections.map((section) => {
                        const active = aiSectionId === section.id;
                        return (
                          <button
                            key={section.id}
                            type="button"
                            className={`docs-item${active ? " active" : ""}`}
                            onClick={() => setAiSectionId(section.id)}
                          >
                            <FileText size={14} />
                            <span className="docs-item-copy">
                              <strong>{section.title}</strong>
                              <span>{section.summary || "Seção do sistema"}</span>
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  </section>
                ) : null}
              </>
            )}
          </aside>

          <div className="panel docs-detail">
            {aiDoc ? (
              <AiSectionDetail doc={aiDoc} section={selectedAiSection} />
            ) : (
              <div className="panel-body docs-placeholder">
                <strong>Documentação do sistema com IA</strong>
                <p className="muted">
                  Conecte um provedor e gere uma visão com os detalhes de todos os
                  docs estruturais do projeto. O código-fonte não é enviado.
                </p>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
