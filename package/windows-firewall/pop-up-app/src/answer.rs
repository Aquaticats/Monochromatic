//! What:
//!     The answer a pop-up hands back to the service on standard output.
//! Why:
//!     The service applies firewall rules from these plain values and never reads the window's internals.
//! 
//! In TS you'd write (pseudocode):
//! ```ts
//! type Answer = { decision: 'allow' | 'block'; duration: DurationOption; scope: Scope; answered_by: AnsweredBy };
//! ```

/// Import the serde trait that lets a Rust value be turned into JSON text.
/// What:
///     `serde::Serialize` is the serialization half of the `serde` library,
/// the standard Rust data-format framework that generates JSON writers from a type's definition.
/// Why:
///     The service reads one compact JSON line,
/// so the answer types derive it instead of building JSON strings by hand.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serialize } from './json-writer';
/// ```
use serde::Serialize;

/// Import the serde trait that lets a Rust value be read from JSON text.
/// What:
///     `serde::Deserialize` is the reading half of the same framework;
/// tests use it to parse the printed answer back into the typed value.
/// Why:
///     A round-trip test proves the printed JSON has every field the service expects under the documented names.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deserialize } from './json-reader';
/// ```
use serde::Deserialize;

/// Import the connection protocol shared with the question.
/// What:
///     `crate::question::Protocol` is TCP or UDP as the question reported it.
/// Why:
///     A port-scoped answer carries the same protocol so the service can build the rule.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Protocol } from './question';
/// ```
use crate::question::Protocol;

/// What:
///     `enum Decision` is the final choice the service applies:
///     let the program through or keep it blocked.
/// Why:
///     Allow and Block are the only two outcomes a question can resolve to.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decision = 'allow' | 'block';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// What:
    ///     `Decision::Allow` is the "Allow" button's outcome.
    /// Why:
    ///     The service needs a word that distinguishes letting traffic through from blocking it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'allow'
    /// ```
    Allow,
    /// The blocked outcome,
    /// written as `"block"`.
    Block,
}

/// What:
///     `enum DurationOption` lists every period an answer can last,
///     in the order the time list shows them.
/// Why:
///     The list,
///     the snapshot stored in each answer and the labels all come from this one enum so they cannot disagree.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type DurationOption = '30-seconds' | '5-minutes' | '15-minutes' | '30-minutes' | '1-hour' | '12-hours' | 'until-restart' | 'forever';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DurationOption {
    /// What:
    ///     `DurationOption::Seconds30` is the first entry of the time list,
    ///     serialized as `"30-seconds"`.
    /// Why:
    ///     It must match the thirty-second countdown and the rule lifetime the service creates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '30-seconds'
    /// ```
    #[serde(rename = "30-seconds")]
    Seconds30,
    /// The five-minute period,
    /// serialized as `"5-minutes"`.
    #[serde(rename = "5-minutes")]
    Minutes5,
    /// The fifteen-minute period,
    /// serialized as `"15-minutes"`.
    #[serde(rename = "15-minutes")]
    Minutes15,
    /// The thirty-minute period,
    /// serialized as `"30-minutes"`.
    #[serde(rename = "30-minutes")]
    Minutes30,
    /// The one-hour period,
    /// serialized as `"1-hour"`.
    #[serde(rename = "1-hour")]
    Hour1,
    /// The twelve-hour period,
    /// serialized as `"12-hours"`.
    #[serde(rename = "12-hours")]
    Hours12,
    /// The period that ends when the PC restarts,
    /// serialized as `"until-restart"`.
    #[serde(rename = "until-restart")]
    UntilRestart,
    /// What:
    ///     `DurationOption::Forever` is the period that never ends.
    /// Why:
    ///     It is the last entry of the time list and must serialize with its documented lowercase name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'forever'
    /// ```
    #[serde(rename = "forever")]
    Forever,
}

/// What:
///     `impl DurationOption` holds the list order,
///     labels and JSON names for the time choices.
/// Why:
///     Both the time list widget and the answer builder call these methods,
///     so the shown period and the answered period stay identical.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace DurationOption { export const all = [...]; export function label(d: DurationOption): string; }
/// ```
impl DurationOption {
    /// What:
    ///     `DurationOption::ALL` is the fixed array of choices in display order,
    ///     starting with thirty seconds and ending with forever.
    /// Why:
    ///     The time list iterates this constant,
    ///     which keeps the order in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ALL: readonly DurationOption[] = ['30-seconds', ...];
    /// ```
    pub const ALL: [DurationOption; 8] = [
        DurationOption::Seconds30,
        DurationOption::Minutes5,
        DurationOption::Minutes15,
        DurationOption::Minutes30,
        DurationOption::Hour1,
        DurationOption::Hours12,
        DurationOption::UntilRestart,
        DurationOption::Forever,
    ];

    /// What:
    ///     `fn label(self) -> &'static str` returns the words shown for one period in the choice button and list.
    /// Why:
    ///     The owner fixed the wording ("until the PC restarts",
    ///     not "until restart"),
    ///     so every screen reads the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function label(d: DurationOption): string
    /// ```
    pub fn label(self) -> &'static str {
        // What: Match the period and return the exact words the screen shows.
        // Why: The label is a static string so it needs no allocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (self) { case '30-seconds': return '30 seconds'; ... }
        // ```
        let text = match self {
            DurationOption::Seconds30 => "30 seconds",
            DurationOption::Minutes5 => "5 minutes",
            DurationOption::Minutes15 => "15 minutes",
            DurationOption::Minutes30 => "30 minutes",
            DurationOption::Hour1 => "1 hour",
            DurationOption::Hours12 => "12 hours",
            DurationOption::UntilRestart => "until the PC restarts",
            DurationOption::Forever => "forever",
        };
        // What: Hand the chosen static text back to the caller.
        // Why: The window and tests read this one label function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return text;
    }
}

/// What:
///     `enum Scope` says what a firewall rule covers:
///     the program alone,
///     the program on one port,
///     or the program to one address.
/// Why:
///     The service must know whether to create a program rule or a narrower rule.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scope = { kind: 'program' } | { kind: 'program-port'; port: number; protocol: Protocol } | { kind: 'program-address'; address: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Scope {
    /// What:
    ///     `Scope::Program` covers this program and nothing narrower,
    ///     serialized as `{ "kind": "program" }`.
    /// Why:
    ///     It is the default choice in the pop-up and the broadest answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'program' }
    /// ```
    Program,
    /// What:
    ///     `Scope::ProgramPort` narrows the rule to one port and protocol,
    ///     serialized as `{ "kind": "program-port", "port": N, "protocol": "tcp" }`.
    /// Why:
    ///     A firewall port rule needs both the port number and the transport protocol.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // { kind: 'program-port', port: number, protocol: Protocol }
    /// ```
    ProgramPort {
        /// The port number the person chose to narrow the answer to.
        port: u16,
        /// The transport protocol used on that port.
        protocol: Protocol,
    },
    /// The program to one address,
    /// serialized as `{ "kind": "program-address", "address": ... }`.
    ProgramAddress {
        /// The address text the question carried for an outgoing connection.
        address: String,
    },
}

/// What:
///     `enum AnsweredBy` records who produced the answer:
///     a hardware click,
///     the countdown (including closing the window),
///     or a click that needs Windows' permission window.
/// Why:
///     The service must not treat a remote or injected click as the person's answer,
///     and it must ask Windows for permission when the mark asks it.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnsweredBy = 'person' | 'countdown' | 'needs_permission';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnsweredBy {
    /// What:
    ///     `AnsweredBy::Person` marks a click Windows called HARDWARE,
    ///     serialized as `"person"`.
    /// Why:
    ///     Only that click is a real person's act and may be applied directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'person'
    /// ```
    Person,
    /// The thirty-second countdown's end or closing the window,
    /// serialized as `"countdown"`.
    Countdown,
    /// A click on Allow or Block that was not HARDWARE,
    /// serialized as `"needs_permission"`.
    NeedsPermission,
}

/// What:
///     `struct Answer` is the complete single-line JSON value printed on standard
///     output when the window resolves its question.
/// Why:
///     It bundles the decision,
///     lifetime,
///     scope and author in the one shape the service reads.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { decision: Decision; duration: DurationOption; scope: Scope; answered_by: AnsweredBy };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// What:
    ///     `decision: Decision` holds allow or block,
    ///     the button the answer came from.
    /// Why:
    ///     The service reads the firewall rule's action from this field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // decision: Decision
    /// ```
    pub decision: Decision,
    /// The chosen lifetime,
    /// carried into the rule's expiry.
    pub duration: DurationOption,
    /// What the rule covers:
    /// the program,
    /// this port or this address.
    pub scope: Scope,
    /// Who gave the answer:
    /// the person,
    /// the countdown or the permission mark.
    pub answered_by: AnsweredBy,
}

/// What:
///     `fn to_json(answer: &Answer) -> String` writes one compact JSON line with no trailing newline.
/// Why:
///     Standard output carries exactly one line,
///     so the caller appends the newline
///     and the tests compare the compact text.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function toJson(answer: Answer): string
/// ```
pub fn to_json(answer: &Answer) -> String {
    // What: Ask serde_json to serialize the answer into compact JSON text.
    // Why: serde_json derives every field name from the serde attributes above.
    // Gotcha: The returned String has no newline; the caller writes the newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(answer);
    // ```
    let text = serde_json::to_string(answer).expect("an answer always serializes");
    // What: Return the compact JSON text.
    // Why: The caller writes it to standard output as the one answer line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// What:
///     `mod tests;` pulls in the sidecar test file for this module.
/// Why:
///     The repository keeps unit tests in `*_tests.rs` records beside the code.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './answer.test';
/// ```
#[cfg(test)]
#[path = "answer_tests.rs"]
mod tests;
