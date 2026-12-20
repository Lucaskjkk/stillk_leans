//! Assistant chat stored on the user's machine.
//!
//! `complete` is the only function a future model should replace.
//! The command around it already saves the user message and, when
//! `complete` returns text, saves the assistant reply.

#[cfg(test)]
use crate::chat_model::JsonHttp;
use crate::chat_model::{self, UreqHttp};
use crate::db::{rfc3339_now, DbState};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub workspace_id: String,
    pub role: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct ChatTurn {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub messages: Vec<ChatTurn>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatReply {
    pub messages: Vec<ChatMessage>,
    pub model_error: Option<String>,
}

/// Session credentials. They are not serialized back to the UI and are
/// never written to the database.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatConnection {
    pub provider: String,
    pub api_key: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub base_url: String,
}

impl std::fmt::Debug for ChatConnection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChatConnection")
            .field("provider", &self.provider)
            .field("model", &self.model)
            .field("api_key", &"[oculta]")
            .finish()
    }
}

pub fn list_messages(db: &DbState, workspace_id: &str) -> Result<Vec<ChatMessage>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    ensure_workspace(&conn, workspace_id)?;
    messages_in(&conn, workspace_id)
}

pub fn send_message(
    db: &DbState,
    workspace_id: &str,
    content: &str,
    connection: Option<ChatConnection>,
) -> Result<ChatReply, String> {
    let request = {
        let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
        prepare_send(&conn, workspace_id, content)?
    };
    let outcome = chat_model::complete(&request, connection.as_ref(), &UreqHttp);
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    finish_send(&conn, workspace_id, outcome)
}

#[cfg(test)]
fn send_message_in(
    conn: &Connection,
    workspace_id: &str,
    content: &str,
    connection: Option<&ChatConnection>,
    http: &dyn JsonHttp,
) -> Result<ChatReply, String> {
    let request = prepare_send(conn, workspace_id, content)?;
    let outcome = chat_model::complete(&request, connection, http);
    finish_send(conn, workspace_id, outcome)
}

fn prepare_send(
    conn: &Connection,
    workspace_id: &str,
    content: &str,
) -> Result<ChatRequest, String> {
    let text = content.trim();
    if text.is_empty() {
        return Err("escreva uma mensagem".into());
    }
    ensure_workspace(conn, workspace_id)?;
    insert_message(conn, workspace_id, "user", text)?;
    let stored = messages_in(conn, workspace_id)?;
    Ok(ChatRequest {
        messages: stored
            .iter()
            .map(|message| ChatTurn {
                role: message.role.clone(),
                content: message.content.clone(),
            })
            .collect(),
    })
}

fn finish_send(
    conn: &Connection,
    workspace_id: &str,
    outcome: Result<String, String>,
) -> Result<ChatReply, String> {
    match outcome {
        Ok(answer) => {
            let answer = answer.trim();
            if !answer.is_empty() {
                insert_message(conn, workspace_id, "assistant", answer)?;
            }
            Ok(ChatReply {
                messages: messages_in(conn, workspace_id)?,
                model_error: None,
            })
        }
        Err(error) => Ok(ChatReply {
            messages: messages_in(conn, workspace_id)?,
            model_error: Some(error),
        }),
    }
}

fn ensure_workspace(conn: &Connection, workspace_id: &str) -> Result<(), String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM workspaces WHERE id = ?1",
            params![workspace_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if count == 0 {
        Err("workspace não encontrado".into())
    } else {
        Ok(())
    }
}

fn insert_message(
    conn: &Connection,
    workspace_id: &str,
    role: &str,
    content: &str,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO chat_messages (id, workspace_id, role, content, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            uuid::Uuid::new_v4().to_string(),
            workspace_id,
            role,
            content,
            rfc3339_now()
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn messages_in(conn: &Connection, workspace_id: &str) -> Result<Vec<ChatMessage>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, workspace_id, role, content, created_at
             FROM chat_messages
             WHERE workspace_id = ?1
             ORDER BY created_at ASC, rowid ASC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![workspace_id], |row| {
            Ok(ChatMessage {
                id: row.get(0)?,
                workspace_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat_model::JsonHttp;
    use crate::db;
    use rusqlite::Connection;

    fn ready_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        db::apply_schema(&conn).unwrap();
        conn.execute(
            "INSERT INTO workspaces (id, name, created_at) VALUES ('ws', 'Lens', '1')",
            [],
        )
        .unwrap();
        conn
    }

    struct QuietHttp;

    impl JsonHttp for QuietHttp {
        fn exchange(
            &self,
            _request: &chat_model::HttpRequest,
        ) -> Result<chat_model::HttpResponse, String> {
            Err("não deveria chamar a rede".into())
        }
    }

    struct ReplyHttp;

    impl JsonHttp for ReplyHttp {
        fn exchange(
            &self,
            request: &chat_model::HttpRequest,
        ) -> Result<chat_model::HttpResponse, String> {
            let body = request
                .body
                .as_ref()
                .map(|body| body.to_string())
                .unwrap_or_default();
            assert!(!body.contains("sk-session-secret"));
            assert!(request
                .headers
                .iter()
                .any(|(_, value)| value.contains("sk-session-secret")));
            Ok(chat_model::HttpResponse {
                status: 200,
                body: r#"{"choices":[{"message":{"content":"a arquitetura está no mapa"}}]}"#
                    .into(),
            })
        }
    }

    #[test]
    fn user_message_is_stored_while_the_model_is_absent() {
        let conn = ready_db();
        let reply =
            send_message_in(&conn, "ws", "como o projeto se organiza?", None, &QuietHttp).unwrap();
        assert_eq!(reply.messages.len(), 1);
        assert_eq!(reply.messages[0].role, "user");
        assert_eq!(reply.messages[0].content, "como o projeto se organiza?");
        assert_eq!(reply.model_error.as_deref(), Some("modelo não conectado"));
        assert!(messages_in(&conn, "other").unwrap().is_empty());
        assert!(send_message_in(&conn, "missing", "oi", None, &QuietHttp).is_err());
    }

    #[test]
    fn api_key_is_used_for_the_call_and_not_stored() {
        let conn = ready_db();
        let connection = ChatConnection {
            provider: "gpt".into(),
            api_key: "sk-session-secret".into(),
            model: "gpt-5.4-mini".into(),
            base_url: String::new(),
        };
        let reply = send_message_in(
            &conn,
            "ws",
            "o que o mapa mostra?",
            Some(&connection),
            &ReplyHttp,
        )
        .unwrap();
        assert!(reply.model_error.is_none());
        assert_eq!(reply.messages.len(), 2);
        assert_eq!(reply.messages[1].content, "a arquitetura está no mapa");
        let leaked: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM chat_messages WHERE content LIKE '%sk-session-secret%'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(leaked, 0);
        let debug = format!("{connection:?}");
        assert!(!debug.contains("sk-session-secret"));
    }
}
