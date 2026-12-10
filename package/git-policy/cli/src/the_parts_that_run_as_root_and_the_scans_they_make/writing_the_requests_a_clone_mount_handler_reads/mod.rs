//! Writes the wrapper's side of the requests a clone-mount handler reads from a clone's own properties:
//! the property payload one intent,
//! to mount or to unmount,
//! is written as,
//! the payload an intent and a forced removal's own values are written as together,
//! the payload one nudge is written as,
//! and the sends on the clone,
//! each one only after the compatibility gate passes.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `clone_mount_intent_write.rs`:
//!   the wrapper's request and nudge payloads and the gated writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const intent = readIntent(clone.properties, clone.name);
//! const receipt = receipts.read(datasetGuid);
//! const ready = readReadiness(boot, pool, checkout);
//! ```
/// The wrapper's intent and nudge writes behind the gate.
pub mod clone_mount_intent_write;

/// The wrapper's payloads and its gated writer.
pub use clone_mount_intent_write::{
    CloneIntentWriter,
    IntentWriteRefusal,
    intent_property,
    nudge_property,
};
