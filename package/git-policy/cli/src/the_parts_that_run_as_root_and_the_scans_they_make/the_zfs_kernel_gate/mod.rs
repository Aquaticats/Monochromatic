//! The start-time ZFS compatibility gate the root-run handler runs before its first ioctl.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `gate_target.rs`:
//!   the target allowlist the managed route is qualified for.
//! - `gate_verdict.rs`:
//!   the check,
//!   its one retry and the per-process cache.
//! - `gate_words.rs`:
//!   the words the caller and `doctor` print.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = beforeRequests(); // { compatible } | { refusal }
//! if (verdict.refusal) return reportRefusal(verdict.refusal);
//! ```
/// The target allowlist the managed route is qualified for.
pub mod gate_target;

/// The check,
/// its one retry and the per-process cache.
pub mod gate_verdict;

/// The words the caller and `doctor` print.
pub mod gate_words;

/// The target allowlist and the target check.
#[cfg(test)]
#[path = "gate_target_tests.rs"]
mod gate_target_tests;

/// The check,
/// its retry and its cache.
#[cfg(test)]
#[path = "gate_verdict_tests.rs"]
mod gate_verdict_tests;

/// The words the caller and `doctor` print.
#[cfg(test)]
#[path = "gate_words_tests.rs"]
mod gate_words_tests;

/// The identity read and its comparison.
#[cfg(test)]
#[path = "module_identity_tests.rs"]
mod module_identity_tests;

/// The qualified targets and the target check.
pub use gate_target::{
    QUALIFIED_TARGETS,
    target_refusal,
};

/// The check,
/// its verdict and the process's one answer.
pub use gate_verdict::{
    BeforeRequests,
    Facts,
    LiveGate,
    Verdict,
    before_requests,
    check,
};

/// The lines a person reads.
pub use gate_words::{
    TESTED_MODULE_VERSION,
    compatible_line,
    refusal_line,
    verdict_line,
};
