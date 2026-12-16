//! The settings that decide what Git does to index extensions.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_extension_settings.rs`:
//!   in-process index update:
//!   the configuration that decides the extensions and the decline cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // settings_that_decide_how_the_index_is_read/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process index update:
/// the configuration that decides the extensions and the decline cases.
#[cfg(unix)]
pub mod index_extension_settings;
