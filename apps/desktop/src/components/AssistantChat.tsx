import { FormEvent, useEffect, useRef, useState } from "react";
import { MessageCircle, Send, X } from "lucide-react";
import { listChatMessages, sendChatMessage } from "../lib/api";
import {
  CHAT_PROVIDERS,
  chatProviderById,
  defaultChatModel,
} from "../lib/chatProviders";
import type { ChatConnection, ChatMessage, ChatProvider } from "../lib/types";

type Props = {
  workspaceId: string;
};

export function AssistantChat({ workspaceId }: Props) {
  const [open, setOpen] = useState(false);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [draft, setDraft] = useState("");
  const [modelNote, setModelNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [provider, setProvider] = useState<ChatProvider>("gemini");
  const [model, setModel] = useState(defaultChatModel(CHAT_PROVIDERS[0]));
  const [customModel, setCustomModel] = useState("");
  const [baseUrl, setBaseUrl] = useState("");
  const [keyDraft, setKeyDraft] = useState("");
  const [connectedLabel, setConnectedLabel] = useState<string | null>(null);
  const sessionRef = useRef<ChatConnection | null>(null);
  const listRef = useRef<HTMLDivElement>(null);
  const selected = chatProviderById(provider);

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
    const chosenModel = provider === "outro" ? customModel.trim() : model;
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
                  Use uma chave nova do Google AI Studio (aistudio.google.com/apikey). As atuais costumam começar com AQ.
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
