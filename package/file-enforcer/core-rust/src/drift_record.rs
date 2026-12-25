//! What:
//!  What one drifted path is,
//!  why it differs,
//!  and the event that reports it.
//! Why:
//!  `drift.rs` computes the list,
//!  and every reader of the list needs this shape,
//!  so it stands apart from the comparing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Drift = { path: string; rule: string; reason: DriftReason; actual?: Uint8Array; expected?: Uint8Array };
//! ```

/// Imports `Event` from `crate::event`.
use crate::event::Event;
/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// What:
///  Why one path differs from its planned state.
/// Why:
///  Consumers branch on the reason (a mode change is repaired differently from a content change).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DriftReason = 'missing' | 'content' | 'mode' | 'extra' | 'extra-directory' | 'replace-link';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DriftReason {
    /// The file is planned but absent.
    Missing,
    /// The file exists with other content.
    Content,
    /// Content matches but the permission bits differ.
    Mode,
    /// The file exists but a rule wants it removed.
    Extra,
    /// The directory exists but a rule wants it removed.
    ExtraDirectory,
    /// A link or special file stands where a regular file is planned;
    /// publishing replaces it.
    ReplaceLink,
}

/// What:
///   The name of a drift reason as it appears in events.
/// Why:
///   Output names are kebab-case strings that scripts match on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// driftReasonName(reason: DriftReason): string
/// ```
impl DriftReason {
    /// What:
    ///  The kebab-case name of the reason,
    ///  such as `missing` or `extra-directory`.
    ///  `&'static str` is text baked into the program (TS:
    /// a string literal type).
    /// Why:
    ///  Events carry it as the `reason` member and scripts match on it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): 'missing' | 'content' | 'mode' | 'extra' | 'extra-directory' | 'replace-link'
    /// ```
    pub fn name(&self) -> &'static str {
        match self {
            DriftReason::Missing => return "missing",
            DriftReason::Content => return "content",
            DriftReason::Mode => return "mode",
            DriftReason::Extra => return "extra",
            DriftReason::ExtraDirectory => return "extra-directory",
            DriftReason::ReplaceLink => return "replace-link",
        }
    }
}

/// What:
///  One path whose real state differs from the plan.
/// Why:
///  The unit `check` reports and `write` repairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Drift = { path: string; rule: string; reason: DriftReason; actual?: Uint8Array; expected?: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Drift {
    /// Repo-relative path.
    pub path: String,
    /// Id of the rule that owns the planned state.
    pub rule: String,
    /// Why it differs.
    pub reason: DriftReason,
    /// Current bytes,
    /// when the file exists.
    pub actual: Option<Vec<u8>>,
    /// Planned bytes,
    /// when the file will exist.
    pub expected: Option<Vec<u8>>,
}

/// What:
///   The event form of a drift.
/// Why:
///   `check` prints one event per drift and `write` reports the same facts as it publishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drift.toEvent(): Event
/// ```
impl Drift {
    /// What:
    ///  Render the drift as a `drift` event.
    /// Why:
    ///  `check` prints one event per drifted path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toEvent(): Event
    /// ```
    pub fn to_event(&self) -> Event {
        let message = format!(
            "{} differs from what rule {} generates ({})",
            self.path,
            self.rule,
            self.reason.name()
        );
        let mut event = Event::new("drift", &format!("drift-{}", self.reason.name()), &message);
        event.set_field("path", Value::String(self.path.clone()));
        event.set_field("rule", Value::String(self.rule.clone()));
        event.set_field("reason", Value::String(self.reason.name().to_string()));
        event.hint = Some("run `file-enforcer write` to regenerate it".to_string());
        return event;
    }
}
