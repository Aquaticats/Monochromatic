//! What:
//!     The list of decisions as the service hands it out,
//!     with what the stored decision itself does not say:
//!     how long it still lasts,
//!     how many programs it covers and whether a person made it.
//! Why:
//!     Only the service knows the programs in a folder and the time it counts from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { AnswerView, AnswersView, DecidedBy, Remaining };
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn a value into JSON text and back.
///     `serde` is the usual library for that in Rust,
///     and the two names above a type make the code for it while the program is built.
/// Why:
///     The list goes from the service to the command through a pipe,
///     which carries text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `JSON.stringify(view)` and `JSON.parse(text)`.
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `wfwc_rule_core::Rule` is one stored decision.
/// Why:
///     The list carries it whole,
///     so changing one can name exactly what the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Rule;

/// What:
///     `Remaining` says how long one stored answer still lasts.
///     Its sibling is the stored expiry alone,
///     which would make a caller subtract times itself.
/// Why:
///     The answers list shows how long is left for answers that end at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Remaining = { kind: 'seconds'; seconds: number } | { kind: 'until_restart' } | { kind: 'forever' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Remaining {
    /// The answer ends after this many whole seconds.
    Seconds {
        /// Positive whole seconds remaining;
        /// `u64` holds a long lifetime without a sign.
        seconds: u64,
    },
    /// The answer lasts until Windows restarts.
    UntilRestart,
    /// The answer never ends by itself.
    Forever,
}

/// What:
///     `DecidedBy` says who produced one stored answer:
///     a person,
///     or the pop-up countdown when nobody answered.
///     Its sibling is a bare bool,
///     which would not name the two cases at a call site.
/// Why:
///     The answers list says plainly which answers came from nobody answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecidedBy = 'person' | 'countdown';
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecidedBy {
    /// A person or a command made the answer.
    #[default]
    Person,
    /// The pop-up countdown applied a block because nobody answered.
    Countdown,
}

/// What:
///     `AnswerView` is one stored answer with how long it still lasts
///     and how many programs a folder answer covers.
/// Why:
///     `wfwc rules` shows the answer,
///     its remaining life and a folder's program count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerView = { rule: Rule; remaining: Remaining; folder_program_count: number | null; folder_new_today: number; decided_by: DecidedBy };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnswerView {
    /// The stored answer.
    pub rule: Rule,
    /// How long the answer still lasts.
    pub remaining: Remaining,
    /// How many programs a folder answer covers,
    /// or `None` for other answers.
    pub folder_program_count: Option<u32>,
    /// How many of the programs in that folder appeared today,
    /// and zero for an answer that is not about a folder.
    #[serde(default)]
    pub folder_new_today: u32,
    /// Who produced the answer,
    /// a person or the pop-up countdown.
    #[serde(default)]
    pub decided_by: DecidedBy,
}

/// What:
///     `AnswersView` is every stored answer at one clock moment.
/// Why:
///     The caller sees the remaining times against the time the service used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswersView = { now_unix_seconds: number; current_boot_id: number; answers: AnswerView[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnswersView {
    /// The Unix time in seconds the service used for remaining times.
    pub now_unix_seconds: i64,
    /// The BootId the service used for `UntilRestart` answers.
    pub current_boot_id: u32,
    /// Every stored answer in list order.
    pub answers: Vec<AnswerView>,
}
