//! What:
//! `async-prompt init` without a shell name,
//! its `--every-shell` and `--no-shell` modes,
//! and the hook text or its explanation for one shell.
//! Why:
//! Nobody pastes a line into a start file by hand any more,
//! and the rules about start files live in the package every tool uses.
//! This folder uses only `making_text_safe_for_a_shell_and_a_terminal` and `naming_the_program`,
//! and the links in its `uses` folder say so.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `offering_to_every_shell.rs`:
//!   what `async-prompt` hands to the package that writes start files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // putting_the_hook_into_every_shell/index.ts
//! export * from './offering_to_every_shell';
//! ```

/// Says what `async-prompt` hands the package that writes start files.
pub mod offering_to_every_shell;
