//! What:
//!     Holds the size floors and marks every size listing reads.
//! Why:
//!     The gcloud and beam size listings write the same floor defaults and marks once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The shared size floors and their default numbers.
//! ```

/// Fewest virtual CPUs a request gets when the caller wrote no number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_FLOOR_VCPUS = 4;
/// ```
pub(crate) const DEFAULT_FLOOR_VCPUS: f64 = 4.0;

/// Least memory in gibibytes a request gets when the caller wrote no number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_FLOOR_MEMORY_GIB = 8;
/// ```
pub(crate) const DEFAULT_FLOOR_MEMORY_GIB: f64 = 8.0;

/// Memory each requested virtual CPU asks for when the caller named no memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_GIB_PER_VCPU = 2;
/// ```
pub(crate) const MEMORY_GIB_PER_VCPU: f64 = 2.0;

/// What follows the row of the size a create would take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEN_MARK = '  <- the one a create would take';
/// ```
pub(crate) const TAKEN_MARK: &str = "  <- the one a create would take";

/// What stands in the first column of a row that is not taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_TAKEN_MARK = '  ';
/// ```
pub(crate) const NOT_TAKEN_MARK: &str = "  ";

/// The floors in effect for one listing.
/// What:
///     `Floors` holds the vCPU,
///memory and disk floors the caller wrote or the default gave,
///     and whether the default set them.
///     Its sibling is the bare request before the default fills it.
/// Why:
///     The filter and the header both read these numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizeFloors = { request: { vcpus?: number; memoryGiB?: number; diskGiB?: number }; fromDefault: boolean };
/// ```
pub(crate) struct Floors {
    /// Virtual CPU floor,
    /// absent when none applies.
    pub(crate) vcpus: Option<f64>,
    /// Memory floor in gibibytes,
    /// absent when none applies.
    pub(crate) memory_gib: Option<f64>,
    /// Disk floor in gibibytes,
    /// absent when none applies.
    pub(crate) disk_gib: Option<f64>,
    /// Whether the caller wrote neither vCPUs nor memory,
    /// so the default set the floors.
    pub(crate) from_default: bool,
}
