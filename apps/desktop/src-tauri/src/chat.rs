//! Assistant chat stored on the user's machine.
//!
//! `complete` is the only function a future model should replace.
//! The command around it already saves the user message and, when
//! `complete` returns text, saves the assistant reply.

use crate::db::{rfc3339_now, DbState};
use rusqlite::{params, Connection};
use serde::Serialize;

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

/// Model hook. Today no provider is connected, so this returns an error
/// and the user message stays saved. A connected model returns the reply text.
pub fn complete(request: &ChatRequest) -> Result<String, String> {
    // The history is the contract a connected model reads. No provider is wired yet.
    for turn in &request.messages {
        let _ = (turn.role.as_str(), turn.content.as_str());
    }
    Err("modelo não conectado".into())
}

pub fn list_messages(db: &DbState, workspace_id: &str) -> Result<Vec<ChatMessage>, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    ensure_workspace(&conn, workspace_id)?;
    messages_in(&conn, workspace_id)
}

pub fn send_message(db: &DbState, workspace_id: &str, content: &str) -> Result<ChatReply, String> {
    let conn = db.0.lock().map_err(|_| "db lock poisoned".to_string())?;
    send_message_in(&conn, workspace_id, content)
}

fn send_message_in(
    conn: &Connection,
    workspace_id: &str,
    content: &str,
) -> Result<ChatReply, String> {
    let text = content.trim();
    if text.is_empty() {
        return Err("escreva uma mensagem".into());
    }
    ensure_workspace(conn, workspace_id)?;
    insert_message(conn, workspace_id, "user", text)?;
    let stored = messages_in(conn, workspace_id)?;
    let request = ChatRequest {
        messages: stored
            .iter()
            .map(|message| ChatTurn {
                role: message.role.clone(),
                content: message.content.clone(),
            })
            .collect(),
    };
    match complete(&request) {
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
            messages: stored,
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

    #[test]
    fn complete_stays_disconnected_until_a_model_is_wired() {
        let error = complete(&ChatRequest { messages: vec![] }).unwrap_err();
        assert_eq!(error, "modelo não conectado");
    }

    #[test]
    fn user_message_is_stored_while_the_model_is_absent() {
        let conn = ready_db();
        let reply = send_message_in(&conn, "ws", "como o projeto se organiza?").unwrap();
        assert_eq!(reply.messages.len(), 1);
        assert_eq!(reply.messages[0].role, "user");
        assert_eq!(reply.messages[0].content, "como o projeto se organiza?");
        assert_eq!(reply.model_error.as_deref(), Some("modelo não conectado"));
        assert!(messages_in(&conn, "other").unwrap().is_empty());
        assert!(send_message_in(&conn, "missing", "oi").is_err());
    }
}
