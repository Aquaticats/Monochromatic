//! What:
//!     Sending one request to the wfwc service through the shared Windows pipe client.
//! Why:
//!     Looking reads the read channel without a permission window,
//!     and every confirmed change goes to the changing channel as data.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sendRead(request: Request): ReadAnswer<Reply>
//! export function sendChangeWithProgress(request: Request, onProgress: (found: number) => void): ChangeAnswer
//! ```

/// What:
///     `crate::environment::{ ChangeAnswer, ReadAnswer }` are the command-side answer kinds.
/// Why:
///     The pipe client maps replies to the commands' plain answer values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ReadAnswer,
};
/// What:
///     `wfwc_service_messages::{ Reply, Request, call_change_with_progress, call_read_with_still_working }`
///     are the shared Windows client calls and message values.
/// Why:
///     The client checks the pipe owner and sends versioned frames under the time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request, callChangeWithProgress, callReadWithStillWorking } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    ClientError,
    FrameError,
    Reply,
    Request,
    call_change_with_progress,
    call_read_with_still_working,
};

/// What:
///     `send_read` sends one read request on the read channel.
/// Why:
///     Looking needs no permission window and reads only from the read pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendRead(request: Request): ReadAnswer<Reply>
/// ```
pub fn send_read(request: &Request) -> ReadAnswer<Reply> {
    // What: `shown` lets the still-working line appear once for this request.
    // Why: Repeated still-working frames keep the client waiting without repeating the line.
    let mut shown: bool = false;
    // `match` maps transport failure to no answer and a service refusal to a refusal.
    match call_read_with_still_working(request.clone(), || {
        if shown {
            return;
        }
        shown = true;
        crate::win::console::write_still_working();
    }) {
        Ok(Reply::Refused {
            reason,
        }) => return ReadAnswer::Refused(reason),
        Ok(other) => return ReadAnswer::Value(other),
        Err(_) => return ReadAnswer::NoAnswer,
    }
}

/// What:
///     `read_from_service` asks the service and takes what was asked for out of its reply.
///     `pick` gets the reply and returns `None` when it is of another kind,
///     which counts as no answer.
///     `T` stands for whatever `pick` takes out.
/// Why:
///     Every question has its own kind of reply,
///     and a refusal or no answer means the same for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFromService<T>(request: Request, pick: (reply: Reply) => T | undefined): ReadAnswer<T>
/// ```
pub fn read_from_service<T>(
    request: &Request,
    pick: impl FnOnce(Reply) -> Option<T>,
) -> ReadAnswer<T> {
    return match send_read(request) {
        // `map_or` gives the first value for `None` and otherwise wraps what was picked.
        ReadAnswer::Value(reply) => pick(reply).map_or(ReadAnswer::NoAnswer, ReadAnswer::Value),
        ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
        ReadAnswer::NoAnswer => ReadAnswer::NoAnswer,
    };
}

/// What:
///     `change_answer_from_reply` maps one service reply to the command-side change answer.
/// Why:
///     Every changing command shows one screen for each mapped answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeAnswerFromReply(reply: Reply): ChangeAnswer
/// ```
pub fn change_answer_from_reply(reply: Reply) -> ChangeAnswer {
    // `match` maps every reply variant to its change answer kind.
    match reply {
        Reply::Changed {
            undo_remaining_seconds,
            conflicts,
            ..
        } => {
            return ChangeAnswer::Changed {
                undo_remaining_seconds,
                conflicts,
            };
        }
        Reply::NotAsSeen {
            detail,
        } => {
            return ChangeAnswer::NotAsSeen {
                detail,
            };
        }
        Reply::Refused {
            reason,
        } => {
            return ChangeAnswer::Refused {
                reason,
            };
        }
        Reply::ServiceState {
            ..
        } => {
            return ChangeAnswer::Changed {
                undo_remaining_seconds: 0,
                conflicts: Vec::new(),
            };
        }
        Reply::Undone => return ChangeAnswer::Undone,
        Reply::NothingToUndo => return ChangeAnswer::NothingToUndo,
        Reply::UndoTooLate => return ChangeAnswer::UndoTooLate,
        _ => {
            return ChangeAnswer::Refused {
                reason: "the service sent an answer this command does not expect".to_string(),
            };
        }
    }
}

/// What:
///     `send_change_with_progress` sends one changing request and reports folder search progress.
/// Why:
///     A large folder search announces itself with counts while the service keeps working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendChangeWithProgress(request: Request, onProgress: (found: number) => void): ChangeAnswer
/// ```
pub fn send_change_with_progress(
    request: &Request,
    on_progress: &mut dyn FnMut(u32),
) -> ChangeAnswer {
    // What: `shown` lets the still-working line appear once for this change.
    // Why: Repeated still-working frames keep the client waiting without repeating the line.
    let mut shown: bool = false;
    // `match` maps a missing service or a refused change to its change answer.
    match call_change_with_progress(request.clone(), on_progress, || {
        if shown {
            return;
        }
        shown = true;
        crate::win::console::write_still_working();
    }) {
        Ok(reply) => return change_answer_from_reply(reply),
        Err(ClientError::TimedOut) => {
            return ChangeAnswer::OutcomeUnknown {
                message: "The service did not answer within the time limit. It may have changed something, so check with wfwc rules and wfwc.".to_string(),
            };
        }
        Err(ClientError::Frame(FrameError::Io(_))) => {
            return ChangeAnswer::OutcomeUnknown {
                message: "The connection to the service ended before its answer arrived. It may have changed something, so check with wfwc rules and wfwc.".to_string(),
            };
        }
        Err(_) => return ChangeAnswer::NoAnswer,
    }
}

/// What:
///     `send_change` sends one changing request without a progress caller.
/// Why:
///     Changes that cannot search a folder need no progress screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendChange(request: Request): ChangeAnswer
/// ```
pub fn send_change(request: &Request) -> ChangeAnswer {
    return send_change_with_progress(request, &mut |_found| {});
}
