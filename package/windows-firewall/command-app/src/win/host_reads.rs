//! What:
//!     The read-channel calls of the Windows `Environment` host.
//! Why:
//!     Keeping these pipe reads in a sibling file leaves `host.rs` under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serviceState(): ReadAnswer<ServiceStateView>;
//! export function serviceStopped(): ReadAnswer<StoppedView>;
//! export function serviceAnswers(): ReadAnswer<AnswersView>;
//! export function serviceTakeoverKept(): ReadAnswer<TakeoverKeptView>;
//! export function serviceResolve(word: string, lastShown: RefusedProgram[]): ReadAnswer<ResolvedWord>;
//! ```

/// What:
///     `crate::environment::ReadAnswer` is the read-channel answer shape.
/// Why:
///     Every read returns a value,
///     a refusal or no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer } from '../environment.ts';
/// ```
use crate::environment::ReadAnswer;
/// What:
///     `crate::win::pipe_client::send_read` sends one read request to the service.
/// Why:
///     All read-channel calls use one pipe sender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendRead } from './pipe_client.ts';
/// ```
use crate::win::pipe_client::send_read;
/// What:
///     `wfwc_rule_core::ResolvedWord` and `wfwc_rule_core::RefusedProgram` are the word lookup values.
/// Why:
///     Resolving a typed word sends the last refused list and returns the match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusedProgram, ResolvedWord } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    RefusedProgram,
    ResolvedWord,
};
/// What:
///     `wfwc_service_messages::{ AnswersView, Reply, Request, ServiceStateView, StoppedView, TakeoverKeptView }`
///     are the request and reply shapes.
/// Why:
///     Each read maps one service reply into the command's plain view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswersView, Reply, Request, ServiceStateView, StoppedView, TakeoverKeptView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswersView,
    Reply,
    Request,
    ServiceStateView,
    StoppedView,
    TakeoverKeptView,
};

/// What:
///     `service_state` reads the service and recording state.
/// Why:
///     The host maps the reply into the service state view or its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceState(): ReadAnswer<ServiceStateView>
/// ```
pub fn service_state() -> ReadAnswer<ServiceStateView> {
    let answer = send_read(&Request::ReadState);
    // `match` maps the service reply to the state view or its failure.
    return match answer {
        ReadAnswer::Value(Reply::ServiceState {
            state,
        }) => ReadAnswer::Value(state),
        ReadAnswer::Value(Reply::Refused {
            reason,
        }) => ReadAnswer::Refused(reason),
        ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
        _ => ReadAnswer::NoAnswer,
    };
}

/// What:
///     `service_stopped` reads today's stopped list.
/// Why:
///     The host maps the reply into the stopped list or its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceStopped(): ReadAnswer<StoppedView>
/// ```
pub fn service_stopped() -> ReadAnswer<StoppedView> {
    let answer = send_read(&Request::ReadStopped);
    // `match` maps the service reply to the stopped list or its failure.
    return match answer {
        ReadAnswer::Value(Reply::Stopped {
            list,
        }) => ReadAnswer::Value(list),
        ReadAnswer::Value(Reply::Refused {
            reason,
        }) => ReadAnswer::Refused(reason),
        ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
        _ => ReadAnswer::NoAnswer,
    };
}

/// What:
///     `service_answers` reads the stored answers.
/// Why:
///     The host maps the reply into the answers view or its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceAnswers(): ReadAnswer<AnswersView>
/// ```
pub fn service_answers() -> ReadAnswer<AnswersView> {
    let answer = send_read(&Request::ReadAnswers);
    // `match` maps the service reply to the answers view or its failure.
    return match answer {
        ReadAnswer::Value(Reply::Answers {
            list,
        }) => ReadAnswer::Value(list),
        ReadAnswer::Value(Reply::Refused {
            reason,
        }) => ReadAnswer::Refused(reason),
        ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
        _ => ReadAnswer::NoAnswer,
    };
}

/// What:
///     `service_takeover_kept` reads the older rules and folders the take-over left alone.
/// Why:
///     The host maps the reply into the kept view or its failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceTakeoverKept(): ReadAnswer<TakeoverKeptView>
/// ```
pub fn service_takeover_kept() -> ReadAnswer<TakeoverKeptView> {
    let answer = send_read(&Request::ReadTakeoverKept);
    // `match` maps the service reply to the kept view or its failure.
    return match answer {
        ReadAnswer::Value(Reply::TakeoverKept {
            list,
        }) => ReadAnswer::Value(list),
        ReadAnswer::Value(Reply::Refused {
            reason,
        }) => ReadAnswer::Refused(reason),
        ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
        _ => ReadAnswer::NoAnswer,
    };
}

/// What:
///     `service_resolve` resolves one typed word through the service.
/// Why:
///     The host sends the word with the last refused list and returns the match or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceResolve(word: string, lastShown: RefusedProgram[]): ReadAnswer<ResolvedWord>
/// ```
pub fn service_resolve(
    word: &str,
    last_shown: Vec<RefusedProgram>,
) -> ReadAnswer<ResolvedWord> {
    let request: Request = Request::ResolveWord {
        word: word.to_string(),
        last_shown,
    };
    let answer = send_read(&request);
    // `match` maps the service reply to the resolved word or its failure.
    return match answer {
        ReadAnswer::Value(Reply::Resolved {
            resolved,
        }) => ReadAnswer::Value(resolved),
        ReadAnswer::Value(Reply::Refused {
            reason,
        }) => ReadAnswer::Refused(reason),
        ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
        _ => ReadAnswer::NoAnswer,
    };
}
