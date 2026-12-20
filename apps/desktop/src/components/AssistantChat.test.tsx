import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ChatReply } from "../lib/types";
import { AssistantChat } from "./AssistantChat";

const listChatMessages = vi.fn(async (_workspaceId: string) => []);
const sendChatMessage = vi.fn(
  async (
    _workspaceId: string,
    _content: string,
    _connection?: unknown,
  ): Promise<ChatReply> => ({
    messages: [
      {
        id: "m1",
        workspaceId: "ws",
        role: "user",
        content: "oi",
        createdAt: "1",
      },
    ],
    modelError: "modelo não conectado",
  }),
);

vi.mock("../lib/api", () => ({
  listChatMessages: (workspaceId: string) => listChatMessages(workspaceId),
  sendChatMessage: (workspaceId: string, content: string, connection?: unknown) =>
    sendChatMessage(workspaceId, content, connection),
}));

describe("AssistantChat", () => {
  afterEach(() => {
    cleanup();
    listChatMessages.mockClear();
    sendChatMessage.mockClear();
  });

  it("opens the chat and stores the message without a model reply", async () => {
    render(<AssistantChat workspaceId="ws" />);
    fireEvent.click(screen.getByRole("button", { name: "Abrir assistente" }));
    await waitFor(() => expect(listChatMessages).toHaveBeenCalledWith("ws"));

    fireEvent.change(screen.getByLabelText("Mensagem para o assistente"), {
      target: { value: "oi" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Enviar mensagem" }));

    expect(await screen.findByText("oi")).toBeTruthy();
    expect(screen.getByText(/O modelo ainda não está conectado/i)).toBeTruthy();
    expect(sendChatMessage).toHaveBeenCalledWith("ws", "oi", null);
  });

  it("keeps the api key only for the session and sends it with the message", async () => {
    const secret = "sk-session-secret";
    sendChatMessage.mockResolvedValueOnce({
      messages: [
        {
          id: "m1",
          workspaceId: "ws",
          role: "user",
          content: "oi",
          createdAt: "1",
        },
        {
          id: "m2",
          workspaceId: "ws",
          role: "assistant",
          content: "olá",
          createdAt: "2",
        },
      ],
      modelError: null,
    });
    render(<AssistantChat workspaceId="ws" />);
    fireEvent.click(screen.getByRole("button", { name: "Abrir assistente" }));
    await waitFor(() => expect(listChatMessages).toHaveBeenCalled());

    fireEvent.change(screen.getByLabelText("Provedor"), { target: { value: "gemini" } });
    fireEvent.change(screen.getByLabelText("Modelo"), {
      target: { value: "gemini-3.5-flash-lite" },
    });
    fireEvent.change(screen.getByLabelText("Chave de API"), { target: { value: secret } });
    fireEvent.click(screen.getByRole("button", { name: "Usar nesta sessão" }));

    expect(screen.queryByLabelText("Chave de API")).toBeNull();
    expect(screen.getByText("Gemini")).toBeTruthy();
    expect(document.body.textContent ?? "").not.toContain(secret);

    fireEvent.change(screen.getByLabelText("Mensagem para o assistente"), {
      target: { value: "oi" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Enviar mensagem" }));

    await waitFor(() => expect(sendChatMessage).toHaveBeenCalled());
    expect(sendChatMessage).toHaveBeenCalledWith("ws", "oi", {
      provider: "gemini",
      apiKey: secret,
      model: "gemini-3.5-flash-lite",
      baseUrl: undefined,
    });
    expect(await screen.findByText("olá")).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "Desconectar" }));
    expect(screen.getByLabelText("Chave de API")).toBeTruthy();
    expect((screen.getByLabelText("Chave de API") as HTMLInputElement).value).toBe("");
  });
});
