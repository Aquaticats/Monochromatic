//! The question `chromapm cache-folders` and the reading of its answer.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `cache_folder_question.rs`:
//!   the folders chromapm names for one environment and folder,
//!   with their owner and kind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_chromapm_for_cache_folders/index.ts: one `export * from './file'` per module below.
//! ```
/// The question `chromapm cache-folders` and the reading of its answer.
pub(crate) mod cache_folder_question;
