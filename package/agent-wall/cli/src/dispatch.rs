//! What:
//!     Routes one decoded service request to the store,
//!     history,
//!     hooks or sessions.
//! Why:
//!     The serving loop owns the socket and database but must not grow a branch for every
//!     `aw` subcommand;
//!     this file is the one place that turns an `Action` into rows and reply text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function dispatch(paths: Paths, db: Database, request: Request): Response;
//! ```

/// The runtime and socket locations of this account's service.
/// What:
///     `Paths` is the record of the state folder,
///     the runtime folder and the socket path that the service works with.
/// Why:
///     Registering,
/// unregistering and pending notice reads need the runtime
///     folder to create or look for a session's signal file,
///     while the service takes the paths from its parent module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Paths } from './service.ts';
/// ```
use super::Paths;
/// The command types one request carries.
/// What:
///     `Action` is the parsed `aw` subcommand with its arguments,
///     `Request` is the JSON envelope with the client version,
///     the caller and that action,
///     and `Response` is the reply text,
/// warning and flags sent back to the CLI.
/// Why:
///     `dispatch` matches on the action and wraps each operation's text in a `Response::text`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action, Request, Response } from './command.ts';
/// ```
use crate::command::{
    Action,
    Request,
    Response,
};
/// The modules each kind of request is routed to.
/// What:
///     `delivery` claims,
/// acknowledges and prepares notice files,
///     `history` reads,
/// reports and clears posts,
///     `hooks` handles native host events,
///     `journal` runs the selected journal commands,
///     `sessions` manages the roster and its wall names,
///     and `store` stores and routes posts.
/// Why:
///     Each request kind is implemented by the module that owns its data,
///     and `dispatch` only parses the action fields and calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as delivery from './delivery.ts';
/// import * as history from './history.ts';
/// import * as hooks from './hooks.ts';
/// import * as journal from './journal.ts';
/// import * as sessions from './sessions.ts';
/// import * as store from './store.ts';
/// ```
use crate::{
    delivery,
    history,
    hooks,
    journal,
    sessions,
    store,
};
/// The error type and validation helpers a request checks with.
/// What:
///     `Result<T>` is `anyhow::Result`,
///     `ensure!(condition, message)` returns an error when a request breaks a rule,
///     and `bail!(message)` always returns that error.
/// Why:
///     A bad session name,
/// an unknown hook host or a hidden `serve` call
///     must answer with a readable error while succeeds return reply text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use anyhow::{
    Result,
    bail,
    ensure,
};
/// SQLite access for the requests that run statements directly.
/// What:
///     `rusqlite` is the Rust binding to SQLite,
///     `Connection` is the open service database,
///     and `params!` binds values to the `?` placeholders of a statement.
/// Why:
///     `aw name` and the `action` lookups read or write rows in the shared connection
///     passed in by the serve loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import Database from 'better-sqlite3';
/// db.prepare('INSERT INTO names(run, alias) VALUES(?, ?) ...').run(session.run, name);
/// ```
use rusqlite::{
    Connection,
    params,
};

/// What:
///     Executes one decoded request against `db` under the service paths.
/// Why:
///     The serve loop calls this for every ordinary client request;
///     each branch returns the reply text the CLI prints or an error wrapped by the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dispatch(paths: Paths, db: Database, request: Request): Response {
///   const { caller, action } = request;
///   const identify = () => identifySender(caller, roster(db));
///   switch (action.kind) {
///     case 'send': return store.send(db, identify(), action.targets, action.words.join(' '), null);
///     // ... every other action
///   }
/// }
/// ```
pub(super) fn dispatch(
    paths: &Paths,
    db: &mut Connection,
    request: Request,
) -> Result<Response> {
    let Request {
        caller,
        action,
        ..
    } = request;
    let identify = |conn: &Connection| -> Result<sessions::Sender> {
        return Ok(sessions::identify(&caller, &sessions::roster(conn)?));
    };
    let out = match action {
        Action::Send {
            targets,
            words,
        } => {
            let sender = identify(db)?;
            return store::send(db, sender, &targets, Some(&words.join(" ")), None);
        }
        Action::Notify {
            id,
            targets,
        } => {
            let sender = identify(db)?;
            return store::send(db, sender, &targets, None, Some(id));
        }
        Action::Name {
            agent,
            id,
            name,
        } => {
            let session = delivery::lookup(db, &agent, &id)?;
            ensure!(
                !name.is_empty()
                    && !name.starts_with('@')
                    && name != "everyone"
                    && !sessions::FAMILIES.contains(&name.as_str())
                    && !name.chars().any(char::is_control),
                "Choose a nonempty session name without a leading @ or a group name"
            );
            db.execute(
                "INSERT INTO names(run, alias) VALUES(?,?)
                ON CONFLICT(run) DO UPDATE SET alias=excluded.alias",
                params![session.run, name],
            )?;
            format!("Address {agent}/{id} as @{name}")
        }
        Action::Read {
            id,
            before,
            limit,
            json,
        } => history::read(db, id, before, limit, json)?,
        Action::Status {
            id,
        } => history::status(db, id)?,
        Action::Clear {
            before,
            preview,
            confirm,
        } => history::clear(db, before, preview, confirm)?,
        Action::Who {
            json,
        } => {
            let sessions = sessions::roster(db)?;
            if json {
                serde_json::to_string(&sessions)?
            } else {
                sessions
                    .iter()
                    .map(|s| format!("{}\t{}\t{}\t{}", s.agent, s.name, s.id, s.wake))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        Action::Register {
            agent,
            id,
            name,
            pid,
            wake,
        } => {
            let run = sessions::register(
                db,
                sessions::Registration {
                    agent: &agent,
                    id: &id,
                    name: name.as_deref(),
                    pid: pid.unwrap_or(sessions::parent(caller.pid)?),
                    wake: &wake,
                    endpoint: "",
                },
            )?;
            delivery::prepare_file(&paths.runtime, run)?
                .display()
                .to_string()
        }
        Action::Unregister {
            agent,
            id,
        } => {
            for s in sessions::roster(db)? {
                if s.agent == agent && s.id == id {
                    sessions::retire(db, &paths.runtime, s.run)?;
                }
            }
            String::new()
        }
        Action::Pending {
            agent,
            id,
            json,
        } => {
            let run = delivery::lookup(db, &agent, &id)?.run;
            let notices = delivery::claim(db, run, sessions::parent(caller.pid)?, false)?;
            if json {
                serde_json::to_string(&notices)?
            } else {
                notices
                    .iter()
                    .map(|n| return delivery::reference(n.id))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        }
        Action::Ack {
            agent,
            id,
            posts,
        } => {
            delivery::ack(db, delivery::lookup(db, &agent, &id)?.run, &posts)?;
            String::new()
        }
        Action::Hook {
            agent,
            event,
            payload,
        } => return hooks::handle(db, &paths.runtime, &caller, &agent, &event, &payload),
        Action::Journal {
            args,
        } => journal::command(db, &args)?,
        Action::Shutdown => String::from("Stopped. Inbox retained."),
        Action::Serve => bail!("The server is already running"),
    };
    return Ok(Response::text(out));
}
