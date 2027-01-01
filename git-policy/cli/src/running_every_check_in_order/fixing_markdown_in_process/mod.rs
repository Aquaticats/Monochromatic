//! What:
//!  The `markdown/autofix` policy and its in-process linter.
//! Why:
//!  The linter runs on a guarded thread and has its own configuration,
//!  so it stays apart from the other policies.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `markdown_exclude.rs`:
//!   the gitignore-syntax `exclude` patterns of `markdown/autofix`,
//!   matched as the linter matches them.
//! - `markdown_linter_config.rs`:
//!   the one-rule linter configuration document.
//! - `markdown_linter_guard.rs`:
//!   a job on a thread of its own with a deadline and panic containment.
//! - `markdown_linter_output.rs`:
//!   what one in-process linter run produced:
//!   the fixed source and the findings left,
//!   or why it is unusable.
//! - `markdown_linter_failure_reasons.rs`:
//!   the abandoned-candidate reason and the sentences of every guard failure.
//! - `policy_markdown_candidates.rs`:
//!   the per-candidate eligibility,
//!   findings,
//!   correction and unchecked note.
//! - `policy_markdown.rs`:
//!   the `markdown/autofix` policy over candidates,
//!   behind its linter interface.
//! - `markdown_linter_worker_count.rs`:
//!   how many workers a parallel batch uses.
//! - `markdown_linter_engine.rs`:
//!   the guarded runs,
//!   parallel batch and configuration cache of the linter.
//! - `markdown_linter.rs`:
//!   the executable's linter for that policy:
//!   `monochromatic-lint` linked in-process,
//!   guarded by a deadline,
//!   once per candidate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // markdown/index.ts: one `export * from './file'` per module below.
//! ```

/// What one in-process linter run produced:
///  the fixed source and the findings left,
///  or why it is unusable.
pub mod markdown_linter_output;

/// The one-rule linter configuration document and its repository configuration cache.
pub mod markdown_linter_config;

/// The abandoned-candidate reason and the sentences of every guard failure.
mod markdown_linter_failure_reasons;

/// The gitignore-syntax `exclude` patterns of `markdown/autofix`,
///  matched as the linter matches them.
pub mod markdown_exclude;

/// The per-candidate eligibility,
/// findings,
/// correction and unchecked note.
mod policy_markdown_candidates;

/// The `markdown/autofix` policy over candidates,
///  behind its linter interface.
pub mod policy_markdown;

/// The guarded runs,
/// parallel batch and configuration cache of the linter.
mod markdown_linter_engine;
/// How many workers a parallel batch of candidates uses.
mod markdown_linter_worker_count;

/// The executable's linter for that policy:
///  `monochromatic-lint` linked in-process,
///  guarded by a deadline,
///  once per candidate.
pub mod markdown_linter;

/// A job on a thread of its own with a deadline and panic containment.
pub mod markdown_linter_guard;
