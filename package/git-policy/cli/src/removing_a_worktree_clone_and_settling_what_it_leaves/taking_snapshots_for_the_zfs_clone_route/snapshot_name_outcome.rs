//! What:
//!  What one snapshot destruction request proves for one submitted name.
//! Why:
//!  In OpenZFS 2.4.4 the checks precede every deletion.
//!  In 2.4.5 each name has
//!  its own sync task and the loop returns at the first error
//!  (`module/zfs/dsl_destroy.c`,
//!  `dsl_destroy_snapshots_nvl`).
//!  Both can return exactly the same error list for different live inventories.
//!  Only the removal plan's live identity check can record an object as intact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type NameOutcome = { kind: 'destroyed' | 'refused' | 'unknown'; errno?: number; said?: string };
//! ```

/// What one submitted name became.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NameOutcome {
    /// The request returned success,
    /// so this name is destroyed or was already absent.
    Destroyed,
    /// The request named this snapshot as one it refused.
    Refused {
        /// The kernel's error number for this name.
        errno: i32,
    },
    /// The request's effect cannot be attributed to this name.
    Unknown {
        /// Why it cannot be attributed.
        said: String,
    },
}

/// One submitted name with what the request did to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubmittedName {
    /// The snapshot name exactly as the request submitted it.
    pub name: String,
    /// What the request did to it.
    pub outcome: NameOutcome,
}
