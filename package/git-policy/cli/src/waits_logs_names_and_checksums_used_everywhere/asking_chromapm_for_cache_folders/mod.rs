//! The question `chromapm cache-folders` and the reading of its answer.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `asking_chromapm_for_cache_folders.rs`:
//!   the folders chromapm names for one environment and folder,
//!   with their owner and kind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_chromapm_for_cache_folders/index.ts: one `export * from './file'` per module below.
//! ```
/// The question `chromapm cache-folders` and the reading of its answer.
// The folder and its one file carry the same name, which the placement data decided
// (`doc/the-folder-and-its-file-carry-the-same-name-and-clippys-module-inception-rule-2026-12-10.md`).
#[allow(clippy::module_inception)]
pub(crate) mod asking_chromapm_for_cache_folders;
