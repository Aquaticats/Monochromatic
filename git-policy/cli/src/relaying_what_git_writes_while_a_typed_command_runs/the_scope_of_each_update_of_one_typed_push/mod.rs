//! Reads,
//! for one push a person typed,
//! the commits and trees each update of it would publish,
//! bounded by what that update's own destination already has and read side by side in the order Git negotiated them,
//! with the destination's branches the upload plan of the same push reads and the sentence a refused probe needs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `manual_push_lifecycle.rs`:
//!   the manual-push candidate scope of one push:
//!   the commits and trees the destination lacks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_scope_of_each_update_of_one_typed_push/index.ts: one `export * from './file'` per module below.
//! ```
/// The manual-push candidate scope of one push:
/// the commits and trees the destination lacks.
pub mod manual_push_lifecycle;
