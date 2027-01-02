//! Controls for the default bound of one Beam listing,
//! pinned without waiting it out.

/// Import the bound under test.
use super::LIST_TIMEOUT_MS;

/// The default bound stays today's sixty seconds,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:46`.
#[test]
fn the_default_listing_bound_is_todays_sixty_seconds() {
    assert_eq!(LIST_TIMEOUT_MS, 60_000);
}
