//! What:
//! Holds the hook that bash sources at startup.
//! Why:
//! Each shell keeps its hook in a folder of its own,
//! so a later piece can fill one shell's hook without touching another's.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hook_text_for_bash.rs`:
//!   the hook file's text built into the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hook_for_bash/index.ts
//! export * from './hook_text_for_bash';
//! ```

/// The hook text for bash and the file it is read from.
pub mod hook_text_for_bash;
