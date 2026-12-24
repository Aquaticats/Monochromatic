//! What a `WM_DEVICECHANGE` message means for the watched volume.
//! Kept apart from the window so that a test on any system can check it.

/// `DBT_DEVICEARRIVAL` of Microsoft's `dbt.h`.
pub(crate) const ARRIVAL: usize = 0x8000;
/// `DBT_DEVICEQUERYREMOVE`:
/// permission to remove is asked.
pub(crate) const QUERY_REMOVE: usize = 0x8001;
/// `DBT_DEVICEQUERYREMOVEFAILED`:
/// the removal was called off.
pub(crate) const QUERY_REMOVE_FAILED: usize = 0x8002;
/// `DBT_DEVICEREMOVEPENDING`:
/// it is about to go and cannot be refused.
pub(crate) const REMOVE_PENDING: usize = 0x8003;
/// `DBT_DEVICEREMOVECOMPLETE`:
/// it is gone.
pub(crate) const REMOVE_COMPLETE: usize = 0x8004;

/// What:
///     An `enum` of names,
///     like a TypeScript union of string literals.
///     `#[derive(..)]` lets two values be compared and printed.
/// Why:
///     The window does one of these four things.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// Let go of the handle,
    /// ask the caller,
    /// grant.
    Asked,
    /// Take the handle again.
    CalledOff,
    /// The volume is gone.
    Gone,
    /// Some volume came or went:
    /// see where the watched one is.
    Look,
}

/// `on_registered_handle` is true for a message about the handle this crate registered,
/// false for the announcement every top-level window gets when any volume comes or goes.
/// What:
///     `match` on a pair picks the first pattern that fits;
/// `_` fits anything,
/// `|` means "or".
/// Why:
///     The same event number means different things for the two.
pub(crate) fn change_of(
    event: usize,
    on_registered_handle: bool,
) -> Option<Change> {
    return match (on_registered_handle, event) {
        (true, QUERY_REMOVE) => Some(Change::Asked),
        (true, QUERY_REMOVE_FAILED) => Some(Change::CalledOff),
        (true, REMOVE_PENDING | REMOVE_COMPLETE) => Some(Change::Gone),
        (false, ARRIVAL | REMOVE_COMPLETE) => Some(Change::Look),
        _ => None,
    };
}
