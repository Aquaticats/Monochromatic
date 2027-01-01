//! What:
//! Holds the hook that zsh sources at startup.
//! Why:
//! Each shell keeps its hook in a folder of its own,
//! so a later piece can fill zsh's hook without touching another shell's.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hook_text_for_zsh.rs`:
//!   the hook file's text built into the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hook_for_zsh/index.ts
//! export * from './hook_text_for_zsh';
//! ```

/// The hook text for zsh and the file it is read from.
pub mod hook_text_for_zsh;
