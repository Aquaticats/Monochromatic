//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// Command-line splitting and whole-number reading for the gate verdict command.
pub mod gate_verdict_arguments;
/// Naming rules for one gate's answer folder,
/// unit,
/// file names and check labels.
pub mod gate_verdict_check_answer_names;
/// Reading one gate's answer records back from the folder its log path names.
pub mod gate_verdict_check_answer_read;
/// The records one gate's TypeScript checks leave beside its log.
pub mod gate_verdict_check_answer_types;
/// Writing one gate's answer records atomically beside its log.
pub mod gate_verdict_check_answer_write;
/// The status lines one gate's verdict prints about the checks beside it.
pub mod gate_verdict_check_lines;
/// Exported constants and bounds of the gate verdict readers.
pub mod gate_verdict_constants;
/// The one refusal type the gate verdict readers and command answer with.
pub mod gate_verdict_error;
/// Gate log lines reduced to the verdict lines a person reads.
pub mod gate_verdict_lines;
/// Reading a gate's log file,
/// where an absent file is empty text.
pub mod gate_verdict_log;
/// Asking systemd whether one user unit still runs.
pub mod gate_verdict_unit_running;
/// Bounded polling for a gate log's verdict.
pub mod gate_verdict_wait;
