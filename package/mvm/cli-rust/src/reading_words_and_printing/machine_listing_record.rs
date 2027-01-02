//! What:
//!     Holds one machine listing row and the prefix mvm gives every machine name.
//! Why:
//!     Every provider's listing builds these same rows and checks the same prefix.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Machine = { name: string; state: string; vcpus?: number; memoryGiB?: number };
//! ```

/// Prefix mvm gives every machine name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
pub(crate) const VM_PREFIX: &str = "mvm-";

/// One mvm-owned Beam machine as the listing displays it.
/// What:
///     `Machine` holds the unprefixed name,
///     Beam's lower-cased state and the optional sizes read from its spec.
///     Its sibling is the TypeScript `VmInfo`,
/// which also carries fields Beam does not fill.
/// Why:
///     One machine record answers one printed row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { name: string; state: string; vcpus?: number; memoryGiB?: number };
/// ```
pub(crate) struct Machine {
    /// Full name before the mvm prefix is removed.
    pub(crate) full_name: String,
    /// State the backend reports,
    /// lower-cased.
    pub(crate) status: String,
    /// Region the machine stands in,
    /// or nothing when the backend lists none.
    pub(crate) region: Option<String>,
    /// RFC 3339 moment the backend says it will remove the machine,
    /// or nothing when it sets none.
    pub(crate) terminates_at: Option<String>,
    /// Virtual CPUs the machine has,
    /// or nothing when the backend states none.
    pub(crate) vcpus: Option<f64>,
    /// Memory in gibibytes,
    /// or nothing when the backend states none.
    pub(crate) memory_gib: Option<f64>,
    /// Why Beam says the machine is in its state,
    /// read from `stop_reason`,
    /// `crash_reason` or `error`,
    /// or nothing when none is text.
    pub(crate) reason: Option<String>,
    /// Saved template the machine booted from,
    /// read from the record or its spec,
    /// or nothing when the record names none.
    pub(crate) template_name: Option<String>,
    /// Provider holding the machine,
    /// printed after the state when known.
    pub(crate) provider: Option<String>,
    /// Who made the machine,
    /// printed when the backend records it.
    pub(crate) owner: Option<String>,
    /// Provider identifier printed only when another row shares the name.
    pub(crate) identifier: Option<String>,
}
