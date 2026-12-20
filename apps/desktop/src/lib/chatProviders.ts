import type { ChatProvider } from "./types";

export type ChatModelOption = {
  id: string;
  label: string;
};

export type ChatProviderOption = {
  id: ChatProvider;
  label: string;
  models: ChatModelOption[];
};

export const CHAT_PROVIDERS: ChatProviderOption[] = [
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

export function defaultChatModel(provider: ChatProviderOption): string {
  return provider.models[0]?.id ?? "";
}

export function chatProviderById(id: ChatProvider): ChatProviderOption {
  return CHAT_PROVIDERS.find((item) => item.id === id) ?? CHAT_PROVIDERS[0];
}
