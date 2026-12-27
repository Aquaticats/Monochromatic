//! Native events carry identity and fixed references.
//! A hook never forwards the text of a post.
use crate::{
    command::{
        Caller,
        Response,
    },
    delivery,
    sessions::{
        self,
        Registration,
    },
};
use anyhow::{
    Context,
    Result,
    ensure,
};
use rusqlite::Connection;
use serde_json::{
    Value,
    json,
};
use std::path::Path;

fn field<'a>(
    input: &'a Value,
    keys: &[&str],
) -> Option<&'a str> {
    return keys.iter().find_map(|key| return input.get(key)?.as_str());
}

pub fn handle(
    db: &Connection,
    runtime: &Path,
    caller: &Caller,
    agent: &str,
    event: &str,
    input: &Value,
) -> Result<Response> {
    ensure!(
        matches!(agent, "claude" | "agy" | "codex"),
        "Unknown hook host {agent}"
    );
    let id = field(input, &["conversationId", "thread_id", "session_id"])
        .context("Missing hook session ID")?;
    let pid = sessions::hook_owner(caller.pid, agent)?;
    let empty = Response::text("{}".to_owned());
    if event == "SessionEnd" {
        for s in sessions::roster(db)? {
            if s.agent == agent && s.pid == pid && s.id == id {
                sessions::retire(db, runtime, s.run)?;
            }
        }
        return Ok(empty);
    }
    let name = field(
        input,
        &[
            "session_title",
            "session_name",
            "conversationTitle",
            "thread_name",
        ],
    );
    let endpoint = caller.codex_socket.as_deref().unwrap_or("");
    let wake = match agent {
        "claude" => "file",
        "codex" if Path::new(endpoint).is_absolute() => "codex",
        _ => "event",
    };
    if agent == "claude" && event == "SessionStart" {
        // A clear, resume or fork can replace the identity attached to this same process.
        for s in sessions::roster(db)? {
            if s.agent == "claude" && s.pid == pid && s.id != id {
                sessions::retire(db, runtime, s.run)?;
            }
        }
    }
    let run = sessions::register(
        db,
        Registration {
            agent,
            id,
            name,
            pid,
            wake,
            endpoint,
        },
    )?;
    if agent == "claude" && event == "SessionStart" {
        let file = delivery::prepare_file(runtime, run)?;
        return Ok(Response::text(
            json!({"hookSpecificOutput":{
                "hookEventName":"SessionStart","watchPaths":[file]
            }})
            .to_string(),
        ));
    }
    let file_event = agent == "claude" && event == "FileChanged";
    if file_event {
        let path = field(input, &["file_path"]).context("FileChanged lacks file_path")?;
        if Path::new(path) != sessions::signal_path(runtime, run) {
            return Ok(empty);
        }
    } else if !matches!(event, "UserPromptSubmit" | "PostToolUse" | "PreInvocation") {
        return Ok(empty);
    }
    let batch = delivery::claim(db, run, caller.pid, file_event)?;
    if batch.is_empty() {
        return Ok(empty);
    }
    let text = batch
        .iter()
        .map(|entry| return delivery::reference(entry.id))
        .collect::<Vec<_>>()
        .join("\n");
    let ids = batch.iter().map(|entry| return entry.id).collect();
    let ack = Some((agent.to_owned(), id.to_owned(), ids));
    if file_event && batch.iter().any(|entry| return entry.wake) {
        return Ok(Response {
            warning: text,
            wake: true,
            ack,
            ..Response::default()
        });
    }
    let value = if agent == "agy" {
        json!({"injectSteps":[{"systemMessage":{"systemMessage":text}}]})
    } else {
        json!({"hookSpecificOutput":{"hookEventName":event,"additionalContext":text}})
    };
    return Ok(Response {
        out: value.to_string(),
        ack,
        ..Response::default()
    });
}
