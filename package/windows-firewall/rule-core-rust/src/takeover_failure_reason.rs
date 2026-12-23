//! What:
//!     The why of a failed take-over step,
//!     sent from the service to the console as structured data and turned into one plain sentence.
//! Why:
//!     A failure names the file or service it is about,
//!     says what closing an open program does,
//!     and leaves unforeseen Windows text visible instead of hiding it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type TakeoverFailureReason =
//!   | { kind: 'file_in_use'; path: string; programs: string[] }
//!   | { kind: 'service_start'; service: string; message: string }
//!   | { kind: 'shutdown' }
//!   | { kind: 'other'; message: string };
//! ```

/// What:
///     `Deserialize` and `Serialize` carry the reason through the service's ending JSON line.
/// Why:
///     The service writes the reason and the console reads it without parsing error prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `TakeoverFailureReason` is the plain kind of why a forward take-over step failed.
///     Its sibling is a bare error string,
///     which cannot tell an open file from an unforeseen Windows failure.
/// Why:
///     Screens write one actionable sentence for each kind and name the file or service it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverFailureReason =
///   | { kind: 'file_in_use'; path: string; programs: string[] }
///   | { kind: 'service_start'; service: string; message: string }
///   | { kind: 'shutdown' }
///   | { kind: 'other'; message: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TakeoverFailureReason {
    /// A needed file is open in another program.
    FileInUse {
        /// The full path of the file that could not be replaced or removed.
        path: String,
        /// The programs Windows' restart manager named as holding the file,
        /// empty when Windows named none.
        programs: Vec<String>,
    },
    /// Starting the background service failed.
    ServiceStart {
        /// The service name a person can find in Windows.
        service: String,
        /// What Windows said when the service did not start.
        message: String,
    },
    /// Windows is shutting down,
    /// so the take-over kept its saved step.
    Shutdown,
    /// A failure with no named kind,
    /// showing Windows' own message.
    Other {
        /// What Windows or a step said.
        message: String,
    },
}

/// What:
///     `person_text` writes the actionable sentence for one failure reason.
/// Why:
///     Every screen and command prints reason text from rule-core and never writes its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personText(reason: TakeoverFailureReason): string
/// ```
impl TakeoverFailureReason {
    /// What:
    ///     `person_text` turns this reason into the plain words shown under `Why:`.
    /// Why:
    ///     The person learns which file or service is concerned and what to do next.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// personText(): string {
    ///   if (this.kind === 'file_in_use') {
    ///     const names = joinNames(this.programs);
    ///     return this.programs.length === 0
    ///       ? `${this.path} is open in another program. Close the program that has it open, then try again.`
    ///       : `${this.path} is open in ${names}. Close ${names}, then try again.`;
    ///   }
    ///   if (this.kind === 'service_start') return `The background service ${this.service} could not be started: ${this.message}`;
    ///   if (this.kind === 'shutdown') return 'Windows is shutting down, so taking over stopped at its saved step and nothing was put back.';
    ///   return this.message;
    /// }
    /// ```
    pub fn person_text(&self) -> String {
        // `match` writes the sentence for each reason kind.
        return match self {
            TakeoverFailureReason::FileInUse {
                path,
                programs,
            } => {
                if programs.is_empty() {
                    // `format!` names the file and says closing its holder helps when Windows named none.
                    format!(
                        "{path} is open in another program. Close the program that has it open, then try again."
                    )
                } else {
                    // `names` joins the program names in speech.
                    let names: String = join_program_names(programs);
                    // `format!` names the file and the programs holding it.
                    format!("{path} is open in {names}. Close {names}, then try again.")
                }
            }
            TakeoverFailureReason::ServiceStart {
                service,
                message,
            } => {
                // `format!` names the Windows service and what Windows said.
                format!("The background service {service} could not be started: {message}")
            }
            TakeoverFailureReason::Shutdown => {
                // The shutdown sentence names the saved step and that nothing was put back.
                return "Windows is shutting down, so taking over stopped at its saved step and nothing was put back.".to_string();
            }
            TakeoverFailureReason::Other {
                message,
            } => {
                // `message.clone()` keeps the unforeseen Windows text as the only sentence.
                message.clone()
            }
        };
    }
}

/// What:
///     `join_program_names` joins one or more program names into speech.
/// Why:
///     One program reads alone and several read with commas and `and`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinProgramNames(names: string[]): string {
///   if (names.length === 1) return names[0];
///   return names.slice(0, -1).join(', ') + ' and ' + names[names.length - 1];
/// }
/// ```
fn join_program_names(names: &[String]) -> String {
    if names.len() == 1 {
        // `names[0]` is safe because this branch has exactly one entry.
        return names[0].clone();
    }
    let mut head: Vec<String> = Vec::new();
    for name in &names[..names.len() - 1] {
        head.push(name.clone());
    }
    // `join(", ")` and `format!` add the comma list and the last `and` name.
    return format!("{} and {}", head.join(", "), names[names.len() - 1]);
}

/// What:
///     `mod tests` declares the reason sentence controls.
/// Why:
///     Every reason kind's sentence is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_failure_reason_tests.rs` beside `takeover_failure_reason.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_failure_reason_tests.rs"]
mod tests;
