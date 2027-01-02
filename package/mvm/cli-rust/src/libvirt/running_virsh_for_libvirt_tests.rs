//! Controls for the default bound of one virsh call,
//! pinned without waiting it out.

/// Import the bound under test.
use super::VIRSH_DEADLINE_MS;

/// The default bound stays today's two minutes,
/// copied from `VIRSH_DEADLINE_MS` in `package/mvm/cli/src/virsh.ts:52`.
#[test]
fn the_default_virsh_bound_is_todays_two_minutes() {
    assert_eq!(VIRSH_DEADLINE_MS, 120_000);
}
