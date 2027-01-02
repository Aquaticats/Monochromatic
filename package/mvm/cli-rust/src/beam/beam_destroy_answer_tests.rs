//! Controls for the default bound of one Beam delete,
//! pinned without waiting it out.

/// Import the bound under test.
use super::RM_TIMEOUT_MS;

/// The default bound stays today's two minutes,
/// copied from `RM_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:54`.
#[test]
fn the_default_delete_bound_is_todays_two_minutes() {
    assert_eq!(RM_TIMEOUT_MS, 120_000);
}
