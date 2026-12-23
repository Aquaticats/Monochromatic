//! What:
//!     Remembering which troubles are active so each is logged once when it begins and once when it ends.
//! Why:
//!     A trouble that lasts all day must not write an event log line every second.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Troubles { observe(key: string, message?: string): TroubleAction[] }
//! ```

/// What:
///     `std::collections::BTreeMap` keeps active trouble keys in stable order.
/// Why:
///     Each named trouble remembers its first message while it lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map().
/// ```
use std::collections::BTreeMap;

/// What:
///     `TroubleAction` is one event log line the runtime should write.
/// Why:
///     Beginnings and endings are logged once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TroubleAction = { kind: 'began'; text: string } | { kind: 'ended'; key: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TroubleAction {
    /// A trouble began with this plain message.
    Began(
        /// The message to log.
        String,
    ),
    /// A trouble ended;
    /// its key names what recovered.
    Ended(
        /// The trouble key that recovered.
        String,
    ),
}

/// What:
///     `Troubles` holds the active troubles keyed by a short name.
/// Why:
///     Runtime failures and recoveries pass through one place that logs only changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Troubles { active: Map<string, string> }
/// ```
#[derive(Default)]
pub struct Troubles {
    /// Active trouble messages by key.
    active: BTreeMap<String, String>,
}

/// The observe operation of `Troubles`.
impl Troubles {
    /// What:
    ///     `observe` records a trouble or its recovery and returns the lines to log.
    /// Why:
    ///     Repeated failures return no line,
    ///     and a recovery returns one ending line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// observe(key: string, trouble: string | null): TroubleAction[]
    /// ```
    pub fn observe(
        &mut self,
        key: &str,
        trouble: Option<&str>,
    ) -> Vec<TroubleAction> {
        let mut lines: Vec<TroubleAction> = Vec::new();
        match trouble {
            Some(message) => {
                if !self.active.contains_key(key) {
                    self.active.insert(key.to_string(), message.to_string());
                    lines.push(TroubleAction::Began(format!("{key}: {message}")));
                }
            }
            None => {
                if self.active.remove(key).is_some() {
                    lines.push(TroubleAction::Ended(key.to_string()));
                }
            }
        }
        return lines;
    }
}

/// What:
///     `mod tests` declares the sidecar trouble controls.
/// Why:
///     The begin-once and end-once rule is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `trouble_tests.rs` beside `trouble.rs`.
/// ```
#[cfg(test)]
#[path = "trouble_tests.rs"]
mod tests;
