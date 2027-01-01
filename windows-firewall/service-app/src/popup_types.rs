//! What:
//!     The plain transient values the service keeps while a pop-up question is open:
//!     the program file's stamp,
//!     a quiet key,
//!     a question waiting for Windows' permission window and the apply outcome.
//! Why:
//!     The pop-up flow decisions take and return these plain values so every branch runs on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PopupFileStamp = { real_path: WindowsPath; size: number; modified_seconds: number; signer: string | null };
//! type QuestionKey = { program: WindowsPath; direction: Direction; port: number; protocol: RefusalProtocol };
//! type QuietQuestion = { key: QuestionKey; until_unix_seconds: number };
//! type PendingPermission = { number: number; event: UndecidedEvent; signer: string | null;
//!   stamp: PopupFileStamp; answer: PopupAnswer; expires_at_unix_seconds: number };
//! type PopupApplyOutcome = { change: ChangeOutcome; needs_permission: boolean };
//! ```

/// What:
///     `crate::changes_types::ChangeOutcome` is the reply and plan one change produced.
/// Why:
///     The pop-up apply outcome wraps the same change outcome every change returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome } from './changes_types';
/// ```
use crate::changes_types::ChangeOutcome;
/// What:
///     `crate::popup_answer::PopupAnswer` is the checked answer waiting for permission.
/// Why:
///     The pending permission keeps the decision the window returned until Windows says yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupAnswer } from './popup_answer';
/// ```
use crate::popup_answer::PopupAnswer;
/// What:
///     `wfwc_rule_core::Direction` says whether traffic leaves or arrives at this PC.
/// Why:
///     The quiet key names the direction of the refused attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Direction;
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive Windows path value.
/// Why:
///     The stamp's real path and the quiet key's program path compare as Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::{ RefusalProtocol, UndecidedEvent }` are the refused connection values.
/// Why:
///     The quiet key and pending permission carry the refused event's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalProtocol, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    RefusalProtocol,
    UndecidedEvent,
};

/// What:
///     `PopupFileStamp` is what the service observed about the asked program file
///     when the question was made:
///     its real path,
///     byte size,
///     modification time in Unix seconds and checked signer.
/// Why:
///     Looking at the file again before applying compares these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupFileStamp = { real_path: WindowsPath; size: number; modified_seconds: number; signer: string | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PopupFileStamp {
    /// The real path links resolve to;
    /// `WindowsPath` compares without regard to letter case.
    pub real_path: WindowsPath,
    /// The file's byte size when the question was made;
    /// `u64` matches file lengths.
    pub size: u64,
    /// The file's modification time in Unix seconds;
    /// `i64` can name times before 1970.
    pub modified_seconds: i64,
    /// The checked signer the window showed,
    /// or `None` when unsigned.
    pub signer: Option<String>,
}

/// What:
///     `QuestionKey` names one refused destination for which a question recently failed.
/// Why:
///     A failure quietens the same program and destination without hiding another port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuestionKey = { program: WindowsPath; direction: Direction; port: number; protocol: RefusalProtocol };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuestionKey {
    /// The refused program file path.
    pub program: WindowsPath,
    /// Whether the refused traffic left or arrived at this PC.
    pub direction: Direction,
    /// The port the question would have asked about.
    pub port: u16,
    /// The transport protocol of the refusal.
    pub protocol: RefusalProtocol,
}

/// What:
///     `question_key` names one refused event's program,
///     direction,
///     port and protocol.
/// Why:
///     Quiet rows and failure marks compare destinations by this one key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function questionKey(event: UndecidedEvent): QuestionKey
/// ```
pub fn question_key(event: &UndecidedEvent) -> QuestionKey {
    return QuestionKey {
        program: event.program.clone(),
        direction: event.direction,
        port: event.port,
        protocol: event.protocol,
    };
}

/// What:
///     `QuietQuestion` is one quiet key and the time until which it asks nothing.
/// Why:
///     A failed window must not start an endless row of windows for the same refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuietQuestion = { key: QuestionKey; until_unix_seconds: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuietQuestion {
    /// The program and destination that recently failed.
    pub key: QuestionKey,
    /// The Unix time in seconds after which it may ask again.
    pub until_unix_seconds: i64,
}

/// What:
///     `PendingPermission` is the pop-up answer waiting for Windows' permission window.
/// Why:
///     Nothing is applied until the elevated command confirms this question number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingPermission = { number: number; event: UndecidedEvent; signer: string | null;
///   stamp: PopupFileStamp; answer: PopupAnswer; expires_at_unix_seconds: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PendingPermission {
    /// The question number the permission command receives.
    pub number: u64,
    /// The refused event the question asked about.
    pub event: UndecidedEvent,
    /// The checked signer the window showed.
    pub signer: Option<String>,
    /// The file stamp from when the question was made.
    pub stamp: PopupFileStamp,
    /// The checked answer the window returned.
    pub answer: PopupAnswer,
    /// The Unix time in seconds after which the waiting ends without an answer;
    /// `i64` matches the clock used for every expiry.
    pub expires_at_unix_seconds: i64,
}

/// What:
///     `PopupApplyOutcome` is what applying one pop-up answer returned:
///     the change outcome and whether Windows' permission window must decide.
/// Why:
///     The runtime starts the permission command only when this flag says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupApplyOutcome = { change: ChangeOutcome; needs_permission: boolean };
/// ```
#[derive(Clone, Debug)]
pub struct PopupApplyOutcome {
    /// The reply and plan the change produced,
    /// or a refusal with no plan.
    pub change: ChangeOutcome,
    /// Whether the answer waits for Windows' permission window instead of applying now.
    pub needs_permission: bool,
    /// Whether a rule of Windows or another program was found blocking the asked connection,
    /// so no decision is stored and the question closes without trouble.
    pub superseded_by_rule: bool,
}
