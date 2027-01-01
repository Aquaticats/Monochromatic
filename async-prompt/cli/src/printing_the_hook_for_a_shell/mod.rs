//! What:
//! Chooses the hook text `async-prompt init` prints for one shell.
//! Why:
//! Each shell's hook is kept in its own folder,
//! and this is the one place that maps a shell name to that hook.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hook_text_for_each_shell.rs`:
//!   the hook text for each shell in the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printing_the_hook_for_a_shell/index.ts
//! export * from './hook_text_for_each_shell';
//! ```

/// Picks the hook text for the shell a person named.
pub mod hook_text_for_each_shell;
