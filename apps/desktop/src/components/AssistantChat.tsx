import { FormEvent, useEffect, useRef, useState } from "react";
import { MessageCircle, Send, X } from "lucide-react";
import { listChatMessages, sendChatMessage } from "../lib/api";
import type { ChatConnection, ChatMessage, ChatProvider } from "../lib/types";

type Props = {
  workspaceId: string;
};

type ModelOption = {
  id: string;
  label: string;
};

type ProviderOption = {
  id: ChatProvider;
  label: string;
  models: ModelOption[];
};

const PROVIDERS: ProviderOption[] = [
  {
    id: "gemini",
    label: "Gemini",
    models: [
      { id: "gemini-3.8-flash", label: "Gemini 3.8 Flash" },
      { id: "gemini-3.5-flash-lite", label: "Gemini 3.5 Flash-Lite" },
      { id: "gemini-3.5-flash", label: "Gemini 3.5 Flash" },
      { id: "gemini-helium", label: "Gemini Helium" },
      { id: "gemini-4-neon", label: "Gemini 4 Neon" },
      { id: "gemini-4-carbon", label: "Gemini 4 Carbon" },
      { id: "gemini-2.5-flash-lite", label: "Gemini 2.5 Flash-Lite" },
    ],
  },
  {
    id: "claude",
    label: "Claude",
    models: [
      { id: "claude-sonnet-5-5", label: "Claude Sonnet 5.5" },
      { id: "claude-opus-5-5", label: "Claude Opus 5.5" },
      { id: "claude-haiku-4-5", label: "Claude Haiku 4.5" },
    ],
  },
  {
    id: "gpt",
    label: "GPT",
    models: [
      { id: "gpt-5.4-mini", label: "GPT-5.4 Mini" },
      { id: "gpt-5.4", label: "GPT-5.4" },
      { id: "gpt-5.1", label: "GPT-5.1" },
      { id: "gpt-4.1-mini", label: "GPT-4.1 Mini" },
      { id: "gpt-4.1", label: "GPT-4.1" },
      { id: "o4-mini", label: "o4-mini" },
    ],
  },
  {
    id: "cursor",
    label: "Cursor",
    models: [
      { id: "", label: "Padrão da conta" },
      { id: "composer-2.5", label: "Composer 2.5" },
      { id: "composer-1.5", label: "Composer 1.5" },
    ],
  },
  {
    id: "mistral",
    label: "Mistral",
    models: [
      { id: "mistral-small-latest", label: "Mistral Small" },
      { id: "mistral-medium-latest", label: "Mistral Medium" },
      { id: "mistral-large-latest", label: "Mistral Large" },
      { id: "codestral-latest", label: "Codestral" },
    ],
  },
  {
    id: "groq",
    label: "Groq",
    models: [
      { id: "llama-3.3-70b-versatile", label: "Llama 3.3 70B" },
      { id: "llama-3.1-8b-instant", label: "Llama 3.1 8B Instant" },
      { id: "openai/gpt-oss-120b", label: "GPT-OSS 120B" },
      { id: "qwen/qwen3-32b", label: "Qwen3 32B" },
    ],
  },
  {
    id: "openrouter",
    label: "OpenRouter",
    models: [
      { id: "openai/gpt-5.4-mini", label: "OpenAI GPT-5.4 Mini" },
      { id: "anthropic/claude-sonnet-5.5", label: "Claude Sonnet 5.5" },
      { id: "google/gemini-3.8-flash", label: "Gemini 3.8 Flash" },
      { id: "deepseek/deepseek-chat", label: "DeepSeek Chat" },
      { id: "meta-llama/llama-3.3-70b-instruct", label: "Llama 3.3 70B" },
    ],
  },
  {
    id: "deepseek",
    label: "DeepSeek",
    models: [
      { id: "deepseek-chat", label: "DeepSeek Chat" },
      { id: "deepseek-reasoner", label: "DeepSeek Reasoner" },
    ],
  },
  {
    id: "outro",
    label: "Outro",
    models: [],
  },
];

function defaultModelFor(provider: ProviderOption): string {
  return provider.models[0]?.id ?? "";
}

export function AssistantChat({ workspaceId }: Props) {
  const [open, setOpen] = useState(false);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [draft, setDraft] = useState("");
  const [modelNote, setModelNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [provider, setProvider] = useState<ChatProvider>("gemini");
  const [model, setModel] = useState(defaultModelFor(PROVIDERS[0]));
  const [customModel, setCustomModel] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [keyDraft, setKeyDraft] = useState("");
  const [connectedLabel, setConnectedLabel] = useState<string | null>(null);
  const sessionRef = useRef<ChatConnection | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const selected = PROVIDERS.find((item) => item.id === provider) ?? PROVIDERS[0];

  useEffect(() => {
    setMessages([]);
    setModelNote(null);
    setError(null);
    if (!open) return;
    let cancelled = false;
    listChatMessages(workspaceId)
      .then((list) => {
        if (!cancelled) setMessages(list);
      })
      .catch((cause: unknown) => {
        if (!cancelled) {
          setError(cause instanceof Error ? cause.message : "Não foi possível abrir o chat.");
        }
      });
    return () => {
      cancelled = true;
    };
  }, [open, workspaceId]);

  useEffect(() => {
    const node = listRef.current;
    if (node) node.scrollTop = node.scrollHeight;
  }, [messages, open]);

  const connect = (event: FormEvent) => {
    event.preventDefault();
    const apiKey = keyDraft.trim();
    if (apiKey.length < 8) {
      setError("Cole a chave de API.");
      return;
    }
    const url = baseUrl.trim();
    if (provider === "outro" && !url.startsWith("https://")) {
      setError("A URL precisa começar com https://");
      return;
    }
    const chosenModel =
      provider === "outro" ? customModel.trim() : model;
    if (provider === "outro" && !chosenModel) {
      setError("Informe o modelo da API.");
      return;
    }
    sessionRef.current = {
      provider,
      apiKey,
      model: chosenModel,
      baseUrl: provider === "outro" ? url : undefined,
    };
    setKeyDraft("");
    setConnectedLabel(selected.label);
    setError(null);
    setModelNote(null);
  };

  const disconnect = () => {
    sessionRef.current = null;
    setConnectedLabel(null);
    setKeyDraft("");
    setModelNote(null);
  };

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    const content = draft.trim();
    if (!content || busy) return;
    setBusy(true);
    setError(null);
    setDraft("");
    const session = sessionRef.current;
    try {
      const reply = await sendChatMessage(workspaceId, content, session);
      setMessages(reply.messages);
      setModelNote(
        reply.modelError
          ? session
            ? reply.modelError
            : "Mensagem salva neste computador. O modelo ainda não está conectado."
          : null,
      );
    } catch (cause: unknown) {
      setDraft(content);
      setError(cause instanceof Error ? cause.message : "Não foi possível enviar.");
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <button
        type="button"
        className={`ai-chat-toggle${open ? " open" : ""}`}
        aria-label={open ? "Fechar assistente" : "Abrir assistente"}
        aria-expanded={open}
        onClick={() => setOpen((value) => !value)}
      >
        {open ? <X size={16} /> : <MessageCircle size={16} />}
      </button>
      {open ? (
        <section className="ai-chat" aria-label="Assistente">
          <header className="ai-chat-head">
            <MessageCircle size={14} />
            <strong>Assistente</strong>
            {connectedLabel ? (
              <span className="ai-chat-status">
                {connectedLabel}
                <button type="button" className="btn btn-ghost ai-chat-disconnect" onClick={disconnect}>
                  Desconectar
                </button>
              </span>
            ) : null}
          </header>
          <div className="ai-chat-log" ref={listRef}>
            {messages.length === 0 ? (
              <p className="ai-chat-empty">
                {connectedLabel
                  ? "Escreva uma mensagem. A conversa fica neste computador."
                  : "Nenhuma IA conectada. Cole uma chave para esta sessão."}
              </p>
            ) : (
              messages.map((message) => (
                <article
                  key={message.id}
                  className={`ai-chat-bubble role-${message.role}`}
                >
                  <span>{message.role === "assistant" ? "Assistente" : "Você"}</span>
                  <p>{message.content}</p>
                </article>
              ))
            )}
          </div>
          {connectedLabel ? null : (
            <form className="ai-chat-connect" onSubmit={connect}>
              <p className="ai-chat-empty">
                A chave fica só nesta janela. O Stillk Lens não grava ela.
              </p>
              <label className="field">
                <span>Provedor</span>
                <select
                  aria-label="Provedor"
                  value={provider}
                  onChange={(event) => {
                    const next = event.target.value as ChatProvider;
                    const option = PROVIDERS.find((item) => item.id === next) ?? PROVIDERS[0];
                    setProvider(option.id);
                    setModel(defaultModelFor(option));
                    if (option.id !== "outro") setCustomModel("");
                  }}
                >
                  {PROVIDERS.map((option) => (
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
                    aria-label="Modelo"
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
                    aria-label="Modelo"
                    value={model}
                    onChange={(event) => setModel(event.target.value)}
                  >
                    {selected.models.map((option) => (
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
                    aria-label="URL da API"
                    value={baseUrl}
                    placeholder="https://api.exemplo.com/v1"
                    autoComplete="off"
                    spellCheck={false}
                    onChange={(event) => setBaseUrl(event.target.value)}
                  />
                </label>
              ) : null}
              {provider === "gemini" ? (
                <p className="ai-chat-empty">
                  Use uma chave do Google AI Studio.
                </p>
              ) : null}
              {provider === "cursor" ? (
                <p className="ai-chat-empty">
                  O Cursor responde por um agente sem repositório. Pode demorar um pouco.
                </p>
              ) : null}
              <label className="field">
                <span>Chave de API</span>
                <input
                  aria-label="Chave de API"
                  type="password"
                  name="stillk-model-session"
                  value={keyDraft}
                  autoComplete="off"
                  autoCorrect="off"
                  spellCheck={false}
                  data-1p-ignore="true"
                  data-lpignore="true"
                  onChange={(event) => setKeyDraft(event.target.value)}
                />
              </label>
              <button type="submit" className="btn btn-primary ai-chat-connect-btn" disabled={keyDraft.trim().length < 8}>
                Usar nesta sessão
              </button>
            </form>
          )}
          {modelNote ? <p className="ai-chat-note">{modelNote}</p> : null}
          {error ? <p className="toast-error ai-chat-error">{error}</p> : null}
          <form className="ai-chat-form" onSubmit={(event) => void submit(event)}>
            <input
              value={draft}
              onChange={(event) => setDraft(event.target.value)}
              placeholder="Escreva uma mensagem"
              aria-label="Mensagem para o assistente"
              disabled={busy}
            />
            <button
              type="submit"
              className="btn btn-primary"
              aria-label="Enviar mensagem"
              disabled={busy || !draft.trim()}
            >
              <Send size={14} />
            </button>
          </form>
        </section>
      ) : null}
    </>
  );
}
