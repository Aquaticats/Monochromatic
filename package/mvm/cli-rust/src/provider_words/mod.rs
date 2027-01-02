//! What:
//!     Holds the provider words the Rust program dispatches to a provider folder.
//! Why:
//!     The dispatcher and its tests need one list of provider folders,
//!     and the library index may hold only module declarations.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `backend_words.rs`:
//!   The provider words in the dispatcher's order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/registry.ts
//! ```

/// Holds the provider words in the dispatcher's order.
mod backend_words;

/// Re-export the provider words under one name.
pub use backend_words::BACKEND_WORDS;
