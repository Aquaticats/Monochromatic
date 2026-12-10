//! The spellings of the escape hatches that several files share.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spellings_that_switch_the_wrapper_off/index.ts: one `export * from './file'` per module below.
//! ```
/// Spellings of the wrapper-only escape hatches shared by several modules.
pub mod escape_hatch_spellings;
