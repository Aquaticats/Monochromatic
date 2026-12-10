//! Holds the six paths one ZFS compatibility check reads,
//! the device,
//! the module's version and source version,
//! its build ID note and the kernel's and the module's type information,
//! and the loaded module's identity as each of those files reports it,
//! so a module that unloaded or was replaced between two reads is noticed rather than compared half from one module and half from another.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `gate_paths.rs`:
//!   the device,
//!   identity and type-information paths one check reads.
//! - `module_identity.rs`:
//!   the loaded module's identity and each file's own facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = beforeRequests(); // { compatible } | { refusal }
//! if (verdict.refusal) return reportRefusal(verdict.refusal);
//! ```
/// The device,
/// identity and type-information paths one check reads.
pub mod gate_paths;

/// The loaded module's identity and each file's own facts.
pub mod module_identity;

/// The paths one check reads,
/// the live set and a test's own.
pub use gate_paths::GatePaths;

/// The identity one check compares and reports.
pub use module_identity::{
    FileFacts,
    ModuleIdentity,
};
