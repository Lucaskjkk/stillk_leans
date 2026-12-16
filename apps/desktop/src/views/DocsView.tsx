import { useEffect, useMemo, useState } from "react";
import { ChevronDown, FileText } from "lucide-react";
import { groupDocsByLanguage, kindLabel } from "../lib/docsTopics";
import type { AnalysisResult, DocEntity } from "../lib/types";

type Props = {
  analysis: AnalysisResult | null;
};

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

export function DocsView({ analysis }: Props) {
  const [query, setQuery] = useState("");
  const [openLanguage, setOpenLanguage] = useState<string | null>(null);
  const [openTopic, setOpenTopic] = useState<string | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);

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

  const selected = useMemo(() => {
    for (const language of languages) {
      for (const topic of language.topics) {
        const hit = topic.docs.find((doc) => doc.entity_id === selectedId);
        if (hit) return hit;
      }
    }
    return null;
  }, [languages, selectedId]);

  if (!analysis) {
    return <p className="muted">Rode uma análise para gerar documentação.</p>;
  }

  const total = analysis.documents?.length ?? 0;

  return (
    <div className="docs-screen">
      <div className="docs-toolbar">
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
      </div>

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
    </div>
  );
}
