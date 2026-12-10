//! Turns a repository layout already read from files into the shapes the wrapper's own callers hold:
//! where the repository is,
//! which sequencer state it is in,
//! and the paths and object format one invocation records.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repo_read_adapter.rs`:
//!   in-process repository reads:
//!   the layout turned into the shapes the wrapper's existing queries answer with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // turning_a_read_layout_into_the_shapes_callers_hold/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process repository reads:
/// the layout turned into the shapes the wrapper's existing queries answer with.
pub mod repo_read_adapter;
