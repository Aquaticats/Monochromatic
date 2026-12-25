//! What:
//!  The file names of the records an unfinished ZFS add's settling adds to the record folder:
//!  what the fill's clean removes,
//!  who tries to settle the add,
//!  and the word a removal leaves for a try.
//! Why:
//!  Several folders name these files,
//!  and each name is made in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const name = attemptName(slot);
//! ```

/// The suffix of the record of what the fill's clean takes from the clone.
pub(crate) const CLEAN_REMOVES_SUFFIX: &str = ".clean-removes";

/// The suffix of the record of who tries to settle an unfinished add,
/// and what came of it.
pub(crate) const ATTEMPT_SUFFIX: &str = ".attempt";

/// The suffix of the word a removal leaves for a running try to let go.
pub(crate) const GIVE_WAY_SUFFIX: &str = ".give-way";

/// The record name of what one slot's clean takes.
pub(crate) fn clean_removes_name(slot: &str) -> String {
    return format!("{slot}{CLEAN_REMOVES_SUFFIX}");
}

/// The slot whose record of a try a file name is,
/// or nothing for another file.
pub(crate) fn slot_of_an_attempt(name: &str) -> Option<&str> {
    return name.strip_suffix(ATTEMPT_SUFFIX);
}

/// The attempt record name for one slot.
pub(crate) fn attempt_name(slot: &str) -> String {
    return format!("{slot}{ATTEMPT_SUFFIX}");
}

/// The give-way word's name for one slot.
pub(crate) fn give_way_name(slot: &str) -> String {
    return format!("{slot}{GIVE_WAY_SUFFIX}");
}
