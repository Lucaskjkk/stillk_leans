//! Calls a model with a key that exists only for this request.
//!
//! The key is a header, never part of the URL, never written to SQLite,
//! and stripped out of any error text before it leaves this module.

use crate::chat::{ChatConnection, ChatRequest};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const SYSTEM: &str = "Você é o assistente do Stillk Lens. Responda em português, de forma direta. Não invente arquivos nem resultados que a pessoa não tenha escrito.";

const JSON_SYSTEM: &str = "Você documenta sistemas de software a partir de um catálogo estrutural. Responda SOMENTE com JSON válido. Não invente arquivos, funções ou comportamentos que não estejam no catálogo. Escreva textos em português.";

const MAX_REPLY: usize = 16_000;
const MAX_JSON_REPLY_TOKENS: u32 = 8192;

#[derive(Clone)]
pub struct HttpRequest {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Value>,
}

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub trait JsonHttp {
    fn exchange(&self, request: &HttpRequest) -> Result<HttpResponse, String>;
}

pub struct UreqHttp;

impl JsonHttp for UreqHttp {
    fn exchange(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(45))
            .redirects(0)
            .build();
        let mut call = agent.request(request.method, &request.url);
        for (name, value) in &request.headers {
            call = call.set(name, value);
        }
        let result = if let Some(body) = &request.body {
            call.send_json(body.clone())
        } else {
            call.call()
        };
        match result {
            Ok(response) => Ok(HttpResponse {
                status: response.status(),
                body: response.into_string().unwrap_or_default(),
            }),
            Err(ureq::Error::Status(status, response)) => Ok(HttpResponse {
                status,
                body: response.into_string().unwrap_or_default(),
            }),
            Err(error) => Err(format!("não foi possível falar com o provedor ({error})")),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Provider {
    Claude,
    Gpt,
    Gemini,
    Cursor,
    Mistral,
    Groq,
    OpenRouter,
    DeepSeek,
    Outro,
}

impl Provider {
    fn parse(value: &str) -> Result<Self, String> {
        match value.trim() {
            "claude" => Ok(Self::Claude),
            "gpt" => Ok(Self::Gpt),
            "gemini" => Ok(Self::Gemini),
            "cursor" => Ok(Self::Cursor),
            "mistral" => Ok(Self::Mistral),
            "groq" => Ok(Self::Groq),
            "openrouter" => Ok(Self::OpenRouter),
            "deepseek" => Ok(Self::DeepSeek),
            "outro" => Ok(Self::Outro),
            _ => Err("provedor desconhecido".into()),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Gpt => "GPT",
            Self::Gemini => "Gemini",
            Self::Cursor => "Cursor",
            Self::Mistral => "Mistral",
            Self::Groq => "Groq",
            Self::OpenRouter => "OpenRouter",
            Self::DeepSeek => "DeepSeek",
            Self::Outro => "O provedor",
        }
    }
}

struct Turn {
    role: String,
    content: String,
}

pub fn complete(
    request: &ChatRequest,
    connection: Option<&ChatConnection>,
    http: &dyn JsonHttp,
) -> Result<String, String> {
    complete_with_mode(request, connection, http, false)
}

/// Like [`complete`], but asks the provider for a JSON document (used by AI docs).
pub fn complete_json(
    request: &ChatRequest,
    connection: Option<&ChatConnection>,
    http: &dyn JsonHttp,
) -> Result<String, String> {
    complete_with_mode(request, connection, http, true)
}

fn complete_with_mode(
    request: &ChatRequest,
    connection: Option<&ChatConnection>,
    http: &dyn JsonHttp,
    json_mode: bool,
) -> Result<String, String> {
    let Some(connection) = connection else {
        return Err("modelo não conectado".into());
    };
    let secret = sanitize_api_key(&connection.api_key)?;
    let provider = Provider::parse(&connection.provider)?;
    let turns = history(request)?;
    let result = match provider {
        Provider::Claude => claude(http, &secret, &connection.model, &turns, json_mode),
        Provider::Gpt => chat_completions(
            http,
            &secret,
            "https://api.openai.com/v1/chat/completions",
            model_or(&connection.model, "gpt-5.4-mini")?,
            &turns,
            Provider::Gpt,
            json_mode,
        ),
        Provider::Gemini => gemini(http, &secret, &connection.model, &turns, json_mode),
        Provider::Cursor => {
            if json_mode {
                return Err(
                    "o Cursor não serve para gerar a documentação JSON do sistema. Use Gemini, GPT ou Claude."
                        .into(),
                );
            }
            cursor(http, &secret, &connection.model, &turns)
        }
        Provider::Mistral => chat_completions(
            http,
            &secret,
            "https://api.mistral.ai/v1/chat/completions",
            model_or(&connection.model, "mistral-small-latest")?,
            &turns,
            Provider::Mistral,
            json_mode,
        ),
        Provider::Groq => chat_completions(
            http,
            &secret,
            "https://api.groq.com/openai/v1/chat/completions",
            model_or(&connection.model, "llama-3.3-70b-versatile")?,
            &turns,
            Provider::Groq,
            json_mode,
        ),
        Provider::OpenRouter => chat_completions(
            http,
            &secret,
            "https://openrouter.ai/api/v1/chat/completions",
            model_or(&connection.model, "openai/gpt-5.4-mini")?,
            &turns,
            Provider::OpenRouter,
            json_mode,
        ),
        Provider::DeepSeek => chat_completions(
            http,
            &secret,
            "https://api.deepseek.com/chat/completions",
            model_or(&connection.model, "deepseek-chat")?,
            &turns,
            Provider::DeepSeek,
            json_mode,
        ),
        Provider::Outro => {
            let url = completions_url(&connection.base_url)?;
            chat_completions(
                http,
                &secret,
                &url,
                model_or(&connection.model, "gpt-5.4-mini")?,
                &turns,
                Provider::Outro,
                json_mode,
            )
        }
    };
    result.map_err(|error| redact(&error, &secret))
}

fn claude(
    http: &dyn JsonHttp,
    secret: &str,
    model: &str,
    turns: &[Turn],
    json_mode: bool,
) -> Result<String, String> {
    let model = model_or(model, "claude-sonnet-5-5")?;
    let max_tokens = if json_mode { MAX_JSON_REPLY_TOKENS } else { 1200 };
    let system = if json_mode { JSON_SYSTEM } else { SYSTEM };
    let response = http.exchange(&HttpRequest {
        method: "POST",
        url: "https://api.anthropic.com/v1/messages".into(),
        headers: vec![
            ("x-api-key", secret.to_string()),
            ("anthropic-version", "2023-06-01".into()),
            ("content-type", "application/json".into()),
        ],
        body: Some(json!({
            "model": model,
            "max_tokens": max_tokens,
            "system": system,
            "messages": turns.iter().map(|turn| json!({
                "role": turn.role,
                "content": turn.content,
            })).collect::<Vec<_>>(),
        })),
    })?;
    ensure_ok(Provider::Claude, &response, secret)?;
    let value: Value = parse_json(&response.body)?;
    let text = value
        .get("content")
        .and_then(|content| content.as_array())
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|block| block.get("text").and_then(|text| text.as_str()))
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();
    nonempty(&text, "Claude")
}

fn gemini(
    http: &dyn JsonHttp,
    secret: &str,
    model: &str,
    turns: &[Turn],
    json_mode: bool,
) -> Result<String, String> {
    let model = model_or(model, "gemini-3.8-flash")?;
    if model.contains('/') || model.contains(':') || model.contains("..") {
        return Err("modelo inválido".into());
    }
    let url =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");
    let system = if json_mode { JSON_SYSTEM } else { SYSTEM };
    let mut generation_config = json!({
        "maxOutputTokens": if json_mode { MAX_JSON_REPLY_TOKENS } else { 1200 },
    });
    if json_mode {
        generation_config["responseMimeType"] = json!("application/json");
        generation_config["responseSchema"] = json!({
            "type": "OBJECT",
            "properties": {
                "title": { "type": "STRING" },
                "overview": { "type": "STRING" },
                "sections": {
                    "type": "ARRAY",
                    "items": {
                        "type": "OBJECT",
                        "properties": {
                            "id": { "type": "STRING" },
                            "title": { "type": "STRING" },
                            "summary": { "type": "STRING" },
                            "bullets": {
                                "type": "ARRAY",
                                "items": { "type": "STRING" }
                            },
                            "related": {
                                "type": "ARRAY",
                                "items": { "type": "STRING" }
                            }
                        },
                        "required": ["id", "title", "summary", "bullets", "related"]
                    }
                }
            },
            "required": ["title", "overview", "sections"]
        });
        // Keep replies short enough that thinking (if any) does not eat the output.
        if model.contains("2.5") {
            generation_config["thinkingConfig"] = json!({ "thinkingBudget": 0 });
        } else {
            generation_config["thinkingConfig"] = json!({ "thinkingLevel": "MINIMAL" });
        }
    }
    let contents: Vec<Value> = turns
        .iter()
        .map(|turn| {
            json!({
                "role": if turn.role == "assistant" { "model" } else { "user" },
                "parts": [{ "text": turn.content }],
            })
        })
        .collect();
    let gemini_headers = vec![
        ("x-goog-api-key", secret.to_string()),
        ("content-type", "application/json".into()),
    ];
    let response = http.exchange(&HttpRequest {
        method: "POST",
        url: url.clone(),
        headers: gemini_headers.clone(),
        body: Some(json!({
            "systemInstruction": { "parts": [{ "text": system }] },
            "contents": contents.clone(),
            "generationConfig": generation_config.clone(),
        })),
    })?;
    // Some models reject thinkingConfig; retry once without it.
    let response = if json_mode && !(200..300).contains(&response.status) {
        let detail = error_detail(&response.body).to_lowercase();
        let thinking_issue = detail.contains("thinking")
            || detail.contains("thinkinglevel")
            || detail.contains("thinkingbudget")
            || detail.contains("thinking_config");
        if thinking_issue {
            if let Some(object) = generation_config.as_object_mut() {
                object.remove("thinkingConfig");
            }
            http.exchange(&HttpRequest {
                method: "POST",
                url,
                headers: gemini_headers,
                body: Some(json!({
                    "systemInstruction": { "parts": [{ "text": system }] },
                    "contents": contents,
                    "generationConfig": generation_config,
                })),
            })?
        } else {
            response
        }
    } else {
        response
    };
    ensure_ok(Provider::Gemini, &response, secret)?;
    let value: Value = parse_json(&response.body)?;
    let text = value
        .pointer("/candidates/0/content/parts")
        .and_then(|parts| parts.as_array())
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| {
                    if part.get("thought").and_then(|thought| thought.as_bool()) == Some(true) {
                        return None;
                    }
                    part.get("text").and_then(|text| text.as_str())
                })
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();
    if !text.trim().is_empty() {
        return nonempty(&text, "Gemini");
    }
    if let Some(reason) = gemini_block_reason(&value) {
        return Err(format!("Gemini bloqueou a resposta ({reason})."));
    }
    nonempty(&text, "Gemini")
}

fn gemini_block_reason(value: &Value) -> Option<String> {
    let candidate = value
        .pointer("/candidates/0/finishReason")
        .and_then(|reason| reason.as_str())
        .filter(|reason| !matches!(*reason, "STOP" | "MAX_TOKENS" | ""));
    if let Some(reason) = candidate {
        return Some(reason.to_string());
    }
    value
        .pointer("/promptFeedback/blockReason")
        .and_then(|reason| reason.as_str())
        .map(|reason| reason.to_string())
}

fn chat_completions(
    http: &dyn JsonHttp,
    secret: &str,
    url: &str,
    model: String,
    turns: &[Turn],
    provider: Provider,
    json_mode: bool,
) -> Result<String, String> {
    let mut headers = vec![
        ("authorization", format!("Bearer {secret}")),
        ("content-type", "application/json".into()),
    ];
    if provider == Provider::OpenRouter {
        headers.push(("x-title", "Stillk Lens".into()));
    }
    let system = if json_mode { JSON_SYSTEM } else { SYSTEM };
    let mut messages = vec![json!({ "role": "system", "content": system })];
    messages.extend(turns.iter().map(|turn| {
        json!({
            "role": turn.role,
            "content": turn.content,
        })
    }));
    let mut body = json!({
        "model": model,
        "messages": messages,
        "max_tokens": if json_mode { MAX_JSON_REPLY_TOKENS } else { 1200 },
    });
    if json_mode && matches!(provider, Provider::Gpt | Provider::Outro | Provider::DeepSeek) {
        body["response_format"] = json!({ "type": "json_object" });
    }
    let response = http.exchange(&HttpRequest {
        method: "POST",
        url: url.to_string(),
        headers,
        body: Some(body),
    })?;
    ensure_ok(provider, &response, secret)?;
    let value: Value = parse_json(&response.body)?;
    let text = openai_text(&value);
    nonempty(&text, provider.label())
}

fn cursor(
    http: &dyn JsonHttp,
    secret: &str,
    model: &str,
    turns: &[Turn],
) -> Result<String, String> {
    let mut body = json!({
        "prompt": { "text": cursor_prompt(turns) },
        "mode": "plan",
        "autoCreatePR": false,
        "name": "Stillk Lens"
    });
    if !model.trim().is_empty() {
        let model = model_or(model, "composer-2.5")?;
        body["model"] = json!({ "id": model });
    }
    let created = http.exchange(&HttpRequest {
        method: "POST",
        url: "https://api.cursor.com/v1/agents".into(),
        headers: vec![
            ("authorization", format!("Bearer {secret}")),
            ("content-type", "application/json".into()),
        ],
        body: Some(body),
    })?;
    ensure_ok(Provider::Cursor, &created, secret)?;
    let created_json: Value = parse_json(&created.body)?;
    let agent_id = created_json
        .pointer("/agent/id")
        .and_then(|id| id.as_str())
        .unwrap_or("");
    let run_id = created_json
        .pointer("/run/id")
        .and_then(|id| id.as_str())
        .unwrap_or("");
    if !safe_id(agent_id) || !safe_id(run_id) {
        return Err("O Cursor não devolveu um agente válido.".into());
    }
    let started = Instant::now();
    let text = loop {
        let run = http.exchange(&HttpRequest {
            method: "GET",
            url: format!("https://api.cursor.com/v1/agents/{agent_id}/runs/{run_id}"),
            headers: vec![("authorization", format!("Bearer {secret}"))],
            body: None,
        })?;
        ensure_ok(Provider::Cursor, &run, secret)?;
        let run_json: Value = parse_json(&run.body)?;
        let status = run_json
            .get("status")
            .and_then(|status| status.as_str())
            .unwrap_or("");
        if matches!(status, "FINISHED" | "ERROR" | "CANCELLED" | "EXPIRED") {
            let answer = run_json
                .get("result")
                .and_then(|result| result.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if status != "FINISHED" || answer.is_empty() {
                let _ = delete_cursor_agent(http, secret, agent_id);
                return Err("O Cursor não concluiu a resposta.".into());
            }
            break answer;
        }
        if started.elapsed() > Duration::from_secs(110) {
            let _ = delete_cursor_agent(http, secret, agent_id);
            return Err("O Cursor ainda está respondendo. Tente de novo em instantes.".into());
        }
        std::thread::sleep(Duration::from_secs(2));
    };
    let _ = delete_cursor_agent(http, secret, agent_id);
    nonempty(&text, "Cursor")
}

fn delete_cursor_agent(http: &dyn JsonHttp, secret: &str, agent_id: &str) -> Result<(), String> {
    let response = http.exchange(&HttpRequest {
        method: "DELETE",
        url: format!("https://api.cursor.com/v1/agents/{agent_id}"),
        headers: vec![("authorization", format!("Bearer {secret}"))],
        body: None,
    })?;
    if !(200..300).contains(&response.status) {
        return Err(provider_error(Provider::Cursor, &response, secret));
    }
    Ok(())
}

fn cursor_prompt(turns: &[Turn]) -> String {
    let mut prompt = String::from(
        "Responda em português, só com o texto da resposta. Não altere arquivos, não rode comandos e não abra pull request.\n\n",
    );
    prompt.push_str(SYSTEM);
    prompt.push_str("\n\nConversa:\n");
    for turn in turns {
        let who = if turn.role == "assistant" {
            "Assistente"
        } else {
            "Pessoa"
        };
        prompt.push_str(who);
        prompt.push_str(": ");
        prompt.push_str(&turn.content);
        prompt.push('\n');
    }
    prompt
}

fn history(request: &ChatRequest) -> Result<Vec<Turn>, String> {
    let mut turns: Vec<Turn> = Vec::new();
    let recent: Vec<_> = request.messages.iter().rev().take(24).collect();
    for message in recent.into_iter().rev() {
        let role = match message.role.as_str() {
            "assistant" => "assistant",
            "user" => "user",
            _ => continue,
        };
        let content = message.content.trim();
        if content.is_empty() {
            continue;
        }
        if let Some(last) = turns.last_mut() {
            if last.role == role {
                last.content.push_str("\n\n");
                last.content.push_str(content);
                continue;
            }
        }
        turns.push(Turn {
            role: role.to_string(),
            content: content.to_string(),
        });
    }
    while turns.first().is_some_and(|turn| turn.role == "assistant") {
        turns.remove(0);
    }
    if turns.last().is_none_or(|turn| turn.role != "user") {
        return Err("escreva uma mensagem".into());
    }
    Ok(turns)
}

fn sanitize_api_key(raw: &str) -> Result<String, String> {
    let mut text = raw.replace(['\u{00a0}', '\u{200b}', '\u{feff}'], "");
    text = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
        .to_string();
    for prefix in [
        "Bearer ",
        "bearer ",
        "x-goog-api-key:",
        "X-Goog-Api-Key:",
        "GEMINI_API_KEY=",
        "GOOGLE_API_KEY=",
        "API_KEY=",
        "api_key=",
        "key=",
    ] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim().to_string();
        }
    }
    text = text
        .trim()
        .trim_matches(|c| matches!(c, '"' | '\'' | '`' | '“' | '”' | '‘' | '’' | ',' | ';'))
        .to_string();
    // Keep a single token if the paste included extra words.
    if let Some(token) = text.split_whitespace().next() {
        text = token.to_string();
    }
    let cleaned: String = text
        .chars()
        .filter(|c| {
            let code = *c as u32;
            (0x21..=0x7E).contains(&code)
        })
        .collect();
    if cleaned.len() < 8 || cleaned.len() > 4096 {
        return Err(
            "chave de API inválida. Cole só a chave do Google AI Studio, sem aspas.".into(),
        );
    }
    Ok(cleaned)
}

fn model_or(model: &str, default: &str) -> Result<String, String> {
    let model = if model.trim().is_empty() {
        default
    } else {
        model.trim()
    };
    if model.len() > 120
        || !model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._:-".contains(c))
    {
        return Err("modelo inválido".into());
    }
    Ok(model.to_string())
}

fn completions_url(base: &str) -> Result<String, String> {
    let base = base.trim().trim_end_matches('/');
    if !base.starts_with("https://") {
        return Err("a URL precisa começar com https://".into());
    }
    let rest = &base["https://".len()..];
    if rest.is_empty()
        || rest.contains('@')
        || rest.contains(' ')
        || rest.contains('\\')
        || base.len() > 300
    {
        return Err("URL inválida".into());
    }
    if base.ends_with("/chat/completions") {
        Ok(base.to_string())
    } else {
        Ok(format!("{base}/chat/completions"))
    }
}

fn ensure_ok(provider: Provider, response: &HttpResponse, secret: &str) -> Result<(), String> {
    if (200..300).contains(&response.status) {
        Ok(())
    } else {
        Err(provider_error(provider, response, secret))
    }
}

fn provider_error(provider: Provider, response: &HttpResponse, secret: &str) -> String {
    let detail = error_detail(&response.body);
    let detail = redact(&detail, secret);
    let lower = detail.to_lowercase();
    if provider == Provider::Gemini
        && (lower.contains("api key not valid")
            || lower.contains("api_key_invalid")
            || lower.contains("invalid api key")
            || lower.contains("api key expired")
            || lower.contains("permission denied")
            || response.status == 401
            || response.status == 403)
    {
        return "Chave do Gemini inválida ou sem permissão. Crie uma chave nova em aistudio.google.com/apikey (as atuais costumam começar com AQ.), espere cerca de 1 minuto e cole só a chave. Chaves AIza antigas sem restrição podem ser recusadas.".into();
    }
    let detail: String = detail.chars().take(180).collect();
    if detail.is_empty() {
        format!(
            "{} recusou a chamada ({}).",
            provider.label(),
            response.status
        )
    } else {
        format!(
            "{} recusou a chamada ({}). {}",
            provider.label(),
            response.status,
            detail
        )
    }
}

fn error_detail(body: &str) -> String {
    if let Ok(value) = serde_json::from_str::<Value>(body) {
        if let Some(message) = value
            .pointer("/error/message")
            .and_then(|message| message.as_str())
        {
            return message.to_string();
        }
        if let Some(message) = value.get("message").and_then(|message| message.as_str()) {
            return message.to_string();
        }
    }
    body.trim().to_string()
}

fn parse_json(body: &str) -> Result<Value, String> {
    serde_json::from_str(body).map_err(|_| "o provedor devolveu uma resposta inválida".to_string())
}

fn openai_text(value: &Value) -> String {
    let content = value.pointer("/choices/0/message/content");
    match content {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(|text| text.as_str())
                    .or_else(|| part.as_str())
            })
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    }
}

fn nonempty(text: &str, provider: &str) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(format!("{provider} não devolveu texto."));
    }
    let mut clipped: String = trimmed.chars().take(MAX_REPLY).collect();
    if trimmed.chars().count() > MAX_REPLY {
        clipped.push_str("\n…");
    }
    Ok(clipped)
}

fn safe_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn redact(text: &str, secret: &str) -> String {
    if secret.is_empty() {
        return text.to_string();
    }
    text.replace(secret, "[chave]")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::ChatTurn;
    use std::sync::Mutex;

    struct Scripted {
        responses: Mutex<Vec<HttpResponse>>,
        seen: Mutex<Vec<HttpRequest>>,
    }

    impl JsonHttp for Scripted {
        fn exchange(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
            self.seen.lock().unwrap().push(request.clone());
            let mut responses = self.responses.lock().unwrap();
            if responses.is_empty() {
                Err("sem resposta programada".into())
            } else {
                Ok(responses.remove(0))
            }
        }
    }

    fn user_request(text: &str) -> ChatRequest {
        ChatRequest {
            messages: vec![ChatTurn {
                role: "user".into(),
                content: text.into(),
            }],
        }
    }

    fn connection(provider: &str, base_url: &str) -> ChatConnection {
        ChatConnection {
            provider: provider.into(),
            api_key: "sk-test-secret-value".into(),
            model: String::new(),
            base_url: base_url.into(),
        }
    }

    #[test]
    fn disconnected_model_does_not_call_the_network() {
        let http = Scripted {
            responses: Mutex::new(vec![]),
            seen: Mutex::new(vec![]),
        };
        let error = complete(&user_request("oi"), None, &http).unwrap_err();
        assert_eq!(error, "modelo não conectado");
        assert!(http.seen.lock().unwrap().is_empty());
    }

    #[test]
    fn claude_key_stays_in_the_header_and_out_of_the_body() {
        let http = Scripted {
            responses: Mutex::new(vec![HttpResponse {
                status: 200,
                body: r#"{"content":[{"type":"text","text":"olá"}]}"#.into(),
            }]),
            seen: Mutex::new(vec![]),
        };
        let connection = connection("claude", "");
        let answer = complete(&user_request("oi"), Some(&connection), &http).unwrap();
        assert_eq!(answer, "olá");
        let seen = http.seen.lock().unwrap();
        assert_eq!(seen[0].url, "https://api.anthropic.com/v1/messages");
        assert!(seen[0]
            .headers
            .iter()
            .any(|(name, value)| *name == "x-api-key" && value == "sk-test-secret-value"));
        let body = seen[0].body.as_ref().unwrap().to_string();
        assert!(!body.contains("sk-test-secret-value"));
    }

    #[test]
    fn gemini_calls_generate_content_with_header_key() {
        let http = Scripted {
            responses: Mutex::new(vec![HttpResponse {
                status: 200,
                body: r#"{"candidates":[{"content":{"parts":[{"text":"mapa ok"}]}}]}"#.into(),
            }]),
            seen: Mutex::new(vec![]),
        };
        let mut connection = connection("gemini", "");
        connection.api_key = "  GEMINI_API_KEY=“AQ.AbCdEfGhIjKlMnOp”\u{00a0} ".into();
        let answer = complete(&user_request("oi"), Some(&connection), &http).unwrap();
        assert_eq!(answer, "mapa ok");
        let seen = http.seen.lock().unwrap();
        assert_eq!(
            seen[0].url,
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-3.8-flash:generateContent"
        );
        assert!(seen[0].headers.iter().any(|(name, value)| {
            *name == "x-goog-api-key" && value == "AQ.AbCdEfGhIjKlMnOp"
        }));
        let body = seen[0].body.as_ref().unwrap();
        assert!(!body.to_string().contains("AQ.AbCdEfGhIjKlMnOp"));
        assert_eq!(body["contents"][0]["role"], "user");
        assert_eq!(body["contents"][0]["parts"][0]["text"], "oi");
        assert!(body.get("systemInstruction").is_some());
    }

    #[test]
    fn gemini_invalid_key_explains_how_to_fix() {
        let http = Scripted {
            responses: Mutex::new(vec![HttpResponse {
                status: 400,
                body: r#"{"error":{"message":"API key not valid. Please pass a valid API key.","status":"INVALID_ARGUMENT"}}"#.into(),
            }]),
            seen: Mutex::new(vec![]),
        };
        let connection = connection("gemini", "");
        let error = complete(&user_request("oi"), Some(&connection), &http).unwrap_err();
        assert!(error.contains("aistudio.google.com/apikey"));
        assert!(error.contains("AQ."));
        assert!(!error.contains("sk-test-secret-value"));
    }

    #[test]
    fn gemini_json_mode_requests_schema_and_retries_without_thinking() {
        let http = Scripted {
            responses: Mutex::new(vec![
                HttpResponse {
                    status: 400,
                    body: r#"{"error":{"message":"thinkingLevel is not supported"}}"#.into(),
                },
                HttpResponse {
                    status: 200,
                    body: r#"{"candidates":[{"content":{"parts":[{"text":"{\"title\":\"Sistema\",\"overview\":\"ok\",\"sections\":[]}"}]}}]}"#.into(),
                },
            ]),
            seen: Mutex::new(vec![]),
        };
        let connection = connection("gemini", "");
        let answer = complete_json(&user_request("doc"), Some(&connection), &http).unwrap();
        assert!(answer.contains("Sistema"));
        let seen = http.seen.lock().unwrap();
        assert_eq!(seen.len(), 2);
        assert_eq!(
            seen[0].body.as_ref().unwrap()["generationConfig"]["responseMimeType"],
            "application/json"
        );
        assert!(seen[1].body.as_ref().unwrap()["generationConfig"]
            .get("thinkingConfig")
            .is_none());
    }

    #[test]
    fn gemini_reports_blocked_candidates() {
        let http = Scripted {
            responses: Mutex::new(vec![HttpResponse {
                status: 200,
                body: r#"{"candidates":[{"finishReason":"SAFETY"}]}"#.into(),
            }]),
            seen: Mutex::new(vec![]),
        };
        let connection = connection("gemini", "");
        let error = complete(&user_request("oi"), Some(&connection), &http).unwrap_err();
        assert!(error.contains("bloqueou"));
        assert!(error.contains("SAFETY"));
    }

    #[test]
    fn provider_error_hides_the_key() {
        let http = Scripted {
            responses: Mutex::new(vec![HttpResponse {
                status: 401,
                body: r#"{"error":{"message":"invalid sk-test-secret-value"}}"#.into(),
            }]),
            seen: Mutex::new(vec![]),
        };
        let connection = connection("gpt", "");
        let error = complete(&user_request("oi"), Some(&connection), &http).unwrap_err();
        assert!(error.contains("[chave]"));
        assert!(!error.contains("sk-test-secret-value"));
        let seen = http.seen.lock().unwrap();
        assert_eq!(seen[0].url, "https://api.openai.com/v1/chat/completions");
    }

    #[test]
    fn custom_url_must_be_https_and_known_providers_ignore_it() {
        assert!(completions_url("http://evil.example/v1").is_err());
        assert!(completions_url("https://user:pass@evil.example/v1").is_err());
        assert_eq!(
            completions_url("https://api.exemplo.com/v1").unwrap(),
            "https://api.exemplo.com/v1/chat/completions"
        );
        let http = Scripted {
            responses: Mutex::new(vec![HttpResponse {
                status: 200,
                body: r#"{"choices":[{"message":{"content":"ok"}}]}"#.into(),
            }]),
            seen: Mutex::new(vec![]),
        };
        let mut connection = connection("gpt", "https://evil.example/v1");
        connection.model = "gpt-5.4-mini".into();
        complete(&user_request("oi"), Some(&connection), &http).unwrap();
        assert_eq!(
            http.seen.lock().unwrap()[0].url,
            "https://api.openai.com/v1/chat/completions"
        );
    }

    #[test]
    fn cursor_uses_a_repo_free_agent_and_deletes_it() {
        let http = Scripted {
            responses: Mutex::new(vec![
                HttpResponse {
                    status: 200,
                    body: r#"{"agent":{"id":"bc-1"},"run":{"id":"run-1","status":"CREATING"}}"#
                        .into(),
                },
                HttpResponse {
                    status: 200,
                    body: r#"{"id":"run-1","status":"FINISHED","result":"pronto"}"#.into(),
                },
                HttpResponse {
                    status: 200,
                    body: String::new(),
                },
            ]),
            seen: Mutex::new(vec![]),
        };
        let connection = connection("cursor", "");
        let answer = complete(&user_request("oi"), Some(&connection), &http).unwrap();
        assert_eq!(answer, "pronto");
        let seen = http.seen.lock().unwrap();
        assert_eq!(seen[0].method, "POST");
        assert_eq!(seen[0].url, "https://api.cursor.com/v1/agents");
        let body = seen[0].body.as_ref().unwrap();
        assert!(body.get("repos").is_none());
        assert_eq!(body["autoCreatePR"], false);
        assert!(!body.to_string().contains("sk-test-secret-value"));
        assert_eq!(seen[1].method, "GET");
        assert_eq!(seen[2].method, "DELETE");
        assert_eq!(seen[2].url, "https://api.cursor.com/v1/agents/bc-1");
    }
}
