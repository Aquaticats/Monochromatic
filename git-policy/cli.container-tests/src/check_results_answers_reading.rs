//! What:
//!  Reads one gate's check answers back from the folder its log path names,
//!  through the check result module prefix.
//! Why:
//!  The gate verdict sidecar already owns the reader and its refusal rules,
//!  and this module is the typed integration point for check result consumers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { readGateCheckAnswers } from './native-check-answers-reading.ts';
//! ```

/// What:
///  Re-exports the reader that returns the started run and its answers.
/// Why:
///  a caller asks this module for the gate checks without choosing the sibling implementation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { readGateCheckAnswers } from './native-check-answers-reading.ts';
/// ```
pub use crate::gate_verdict_check_answer_read::read_gate_check_answers;
/// What:
///  Re-exports the answer record types read from the gate's folder.
/// Why:
///  callers match the not-started answer and inspect the started run and its answers map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AnswersEnd, CheckAnswer, GateCheckAnswers, NamedCheck } from './native-check-answers.ts';
/// ```
pub use crate::gate_verdict_check_answer_types::{
    AnswersEnd,
    CheckAnswer,
    GateCheckAnswers,
    NamedCheck,
};
/// What:
///  Re-exports the refusal type malformed records raise.
/// Why:
///  a record that is there and cannot be read is refused with this type and a sentence naming the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
pub use crate::gate_verdict_error::NativeGateError;
