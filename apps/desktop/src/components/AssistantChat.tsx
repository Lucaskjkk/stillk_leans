import { FormEvent, useEffect, useRef, useState } from "react";
import { MessageCircle, Send, Sparkles, X } from "lucide-react";
import { listChatMessages, sendChatMessage } from "../lib/api";
import type { ChatMessage } from "../lib/types";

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
  const listRef = useRef<HTMLDivElement>(null);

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

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    const content = draft.trim();
    if (!content || busy) return;
    setBusy(true);
    setError(null);
    setDraft("");
    try {
      const reply = await sendChatMessage(workspaceId, content);
      setMessages(reply.messages);
      setModelNote(
        reply.modelError
          ? "Mensagem salva neste computador. O modelo ainda não está conectado."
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
        {!open ? <Sparkles size={11} className="ai-chat-spark" /> : null}
      </button>
      {open ? (
        <section className="ai-chat" aria-label="Assistente">
          <header className="ai-chat-head">
            <Sparkles size={14} />
            <strong>Assistente</strong>
          </header>
          <div className="ai-chat-log" ref={listRef}>
            {messages.length === 0 ? (
              <p className="ai-chat-empty">
                Escreva uma mensagem. Ela fica salva neste computador, neste workspace.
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
