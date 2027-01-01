//! Run one control request:
//!  immediately,
//!  or as a timed sequence that answers when it ends.

/// Standard library items.
use std::sync::mpsc::SyncSender;

/// Sibling modules of this crate.
use crate::{
    control::execute,
    protocol::{
        Command,
        Response,
    },
    state::Compositor,
    timeline,
    timeline_plan::plan,
};

/// Execute a command and answer on its reply channel.
///
/// What:
///      `pub fn run(state: &mut Compositor, command: Command, reply: SyncSender<Response>)`.
///  A command the planner turns into steps starts a timeline that answers at its end;
///  an invalid plan answers `err` at once;
///  every other command runs now.
/// Why:
///       A key held for a second must not stop the event loop that serves the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(state: Compositor, command: Command, reply: (r: Response) => void): void { ... }
/// ```
pub fn run(
    state: &mut Compositor,
    command: Command,
    reply: SyncSender<Response>,
) {
    // What: `Command::Speech(request)` is matched before the timeline planner.
    // Why:  The speech read waits on its own repeating timer and keeps the reply channel until then,
    //       while the timeline planner handles input sequences only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (command.kind === "speech") { controlSpeech.submit(state, command.request, reply); return; }
    // ```
    if let Command::Speech(request) = command {
        crate::control_speech::submit(state, request, reply);
        return;
    }
    // What:     `if let Some(x) = ...` runs the block only when there is a value; `&` lends both.
    // Why:      A refused command must answer before any step of it is sent, held modifier keys included.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = pointerRefusal(state, command); if (reason !== undefined) { reply(err(reason)); return; }
    // ```
    if let Some(message) = crate::pointer_refusal::refusal(state, &command) {
        // `let _ =` ignores a send that fails because the asker has gone.
        let _ = reply.send(Response::Err(message));
        return;
    }
    match plan(&command) {
        Some(Ok(steps)) => timeline::start(state, steps, reply),
        Some(Err(message)) => {
            let _ = reply.send(Response::Err(message));
        }
        None => {
            let response = execute(state, command);
            let _ = reply.send(response);
        }
    }
}
