//! Native events carry identity and fixed references.
//! A hook never forwards the text of a post.
/// What:
///     `command::Caller` is the re-exported caller identity from `sessions`.
///     `command::Response` is the wire reply carrying output and acknowledgement fields.
///     `delivery` holds functions that prepare signal files and claim pending notices.
///     `sessions` holds functions that register and retire live agent sessions.
///     `Registration` is the record that `sessions::register` stores for one session.
/// Why:
///     The hook handler recognizes the calling process and then updates sessions and claims notices for that host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Caller, Response } from './command.rs';
/// import * as delivery from './delivery.rs';
/// import * as sessions from './sessions.rs';
/// import { Registration } from './sessions.rs';
/// ```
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
/// Import the application error result and validation helpers.
/// What:
///     `anyhow` is the common application error library for Rust.
///     `Result` is its alias for `Result<T, anyhow::Error>`.
///     The sibling of `Result` is `std::result::Result<T, E>` with one concrete error type.
///     `Context` is a trait adding `.context(...)` to fallible values.
///     `ensure` is a macro that returns an error when its condition is false.
///     The sibling of `ensure` is the `bail` macro that returns an error unconditionally.
/// Why:
///     `handle` returns a `Result` and adds context when the host event lacks a session ID or file path.
///     The `ensure` check rejects an unknown host before any database work happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: exceptions carry messages and causes:
/// if (!['claude', 'agy', 'codex'].includes(agent)) throw new Error(`Unknown hook host ${agent}`);
/// ```
use anyhow::{
    Context,
    Result,
    ensure,
};
/// Import the SQLite database connection handle.
/// What:
///     `rusqlite` is a Rust binding to the SQLite C library.
///     `Connection` is one open database handle that owns the underlying SQLite connection.
///     The sibling of `Connection` is `Transaction` for a group of writes committed together.
/// Why:
///     The hook handler receives the service's open connection and uses it to read sessions and claim notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// type Connection = Database.Database;
/// ```
use rusqlite::Connection;
/// Import the dynamic JSON value and the JSON literal macro.
/// What:
///     `serde_json` is Rust's JSON library in the Serde ecosystem.
///     `Value` is a dynamic JSON tree of objects and arrays and strings.
///     The sibling of `Value` is a typed struct that derives deserialization.
///     `json` is a macro that writes literal JSON syntax and builds a `Value`.
///     The sibling of `json` is `serde_json::to_string` which turns a value into text.
/// Why:
///     Each host sends a different event object so the handler reads it as a dynamic `Value`.
///     The response also differs between Antigravity and the other hosts so the handler builds it with `json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// const value: Value = JSON.parse(text);
/// const response = { hookSpecificOutput: { hookEventName: event, additionalContext: text } };
/// ```
use serde_json::{
    Value,
    json,
};
/// Import the borrowed filesystem path type.
/// What:
///     `Path` is a borrowed operating-system path slice with no ownership of its bytes.
///     The sibling of `Path` is `PathBuf` which owns a growable path.
/// Why:
///     The handler compares a Codex socket path and a changed file path without allocating new paths.
///     It also passes the service runtime folder to session and delivery helpers by reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///     `field` finds the first key in `keys` that maps to a JSON string inside `input`.
///     `'a` names the lifetime that ties the returned borrow to the input object.
///     `Value` is the dynamic JSON tree and `keys` is a borrowed slice of key strings.
///     `Option<&'a str>` is either a borrowed string view or no value at all.
///     The sibling of `Option` is a sentinel empty string which cannot tell absence from empty text.
/// Why:
///     Hosts spell the session ID and title under different keys so one lookup tries the known names in order.
///     Returning a borrow avoids copying host text that the handler only reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(input: unknown, keys: readonly string[]): string | undefined {
///   for (const key of keys) {
///     const value = (input as Record<string, unknown>)[key];
///     if (typeof value === 'string') return value;
///   }
///   return undefined;
/// }
/// ```
fn field<'a>(
    input: &'a Value,
    keys: &[&str],
) -> Option<&'a str> {
    return keys.iter().find_map(|key| return input.get(key)?.as_str());
}

/// What:
///     `handle` processes one native host hook event from the service.
///     `db` is the service's borrowed SQLite connection and `runtime` is the private runtime folder for signal files.
///     `caller` identifies the process that ran the hook and `agent` names its host family.
///     `event` is the host event name and `input` is the filtered JSON event object.
///     `Result<Response>` is either the reply for `main` or an error explaining what failed.
///     On `SessionEnd` it retires matching sessions and on `SessionStart` it retires stale Claude identities.
///     It registers the current session and returns the Claude file watcher path for `SessionStart`.
///     For prompt or file events it claims queued notices and builds the host-specific injection text.
///     `Response.ack` carries the claimed post IDs so `main` acknowledges them after printing the text.
/// Why:
///     Host adapters send identity and fixed references through this one entry point.
///     Post bodies never travel back through a hook reply.
///     Claiming and acknowledging in separate steps ensures a delivery stays pending until the host received it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handle(db: Connection, runtime: string, caller: Caller,
///                 agent: string, event: string, input: Value): Response {
///   if (!['claude', 'agy', 'codex'].includes(agent)) throw new Error(`Unknown hook host ${agent}`);
///   const id = field(input, ['conversationId', 'thread_id', 'session_id']);
///   if (id === undefined) throw new Error('Missing hook session ID');
///   const pid = sessions.hookOwner(caller.pid, agent);
///   if (event === 'SessionEnd') { retireMatching(db, runtime, agent, pid, id); return Response.text('{}'); }
///   // choose name and wake mode, register session, build response with claimed notices
/// }
/// ```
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
