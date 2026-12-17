import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { AssistantChat } from "./AssistantChat";

const listChatMessages = vi.fn(async (_workspaceId: string) => []);
const sendChatMessage = vi.fn(async (_workspaceId: string, _content: string) => ({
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
}));

vi.mock("../lib/api", () => ({
  listChatMessages: (workspaceId: string) => listChatMessages(workspaceId),
  sendChatMessage: (workspaceId: string, content: string) =>
    sendChatMessage(workspaceId, content),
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
    expect(sendChatMessage).toHaveBeenCalledWith("ws", "oi");
  });
});
