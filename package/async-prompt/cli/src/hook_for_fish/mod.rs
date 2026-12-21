//! What:
//! Holds the hook that fish sources at startup.
//! Why:
//! Each shell keeps its hook in a folder of its own,
//! so a later piece can fill fish's hook without touching another shell's.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hook_text_for_fish.rs`:
//!   the hook file's text built into the program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hook_for_fish/index.ts
//! export * from './hook_text_for_fish';
//! ```

/// The hook text for fish and the file it is read from.
pub mod hook_text_for_fish;
