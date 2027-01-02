//! What:
//!  Tests for reading a process status to see whether the thread limit is bound.
//! Why:
//!  A root process or one holding either bypassing capability ignores the thread limit,
//!  so the check must fail the state instead of passing a server it could not bring into that state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('statusShowsPrivilegesThatBypassTheThreadLimit', () => { ... });
//! ```

/// What:
///  The capability that exempts a process from the thread limit.
///  Its sibling is `CAPABILITY_SYS_RESOURCE`.
/// Why:
///  A status showing this bit is not bound by the thread limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CAPABILITY_SYS_ADMIN } from './limits_of_the_running_server';
/// ```
use super::CAPABILITY_SYS_ADMIN;
/// What:
///  The capability that exempts a process from the thread limit.
///  Its sibling is `CAPABILITY_SYS_ADMIN`.
/// Why:
///  A status showing this bit is not bound by the thread limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CAPABILITY_SYS_RESOURCE } from './limits_of_the_running_server';
/// ```
use super::CAPABILITY_SYS_RESOURCE;
/// What:
///  The limit below which a few descriptor numbers are free,
///  under test.
/// Why:
///  The tests give it a table of open descriptors directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { limitLeavingFreePlaces } from './limits_of_the_running_server';
/// ```
use super::limit_leaving_free_places;
/// What:
///  The status parser under test.
///  Its siblings are the two capability constants above.
/// Why:
///  The tests give it crafted `/proc` status text directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statusShowsPrivilegesThatBypassTheThreadLimit } from './limits_of_the_running_server';
/// ```
use super::status_shows_privileges_that_bypass_the_thread_limit;
/// What:
///  A set of numbers kept in order.
/// Why:
///  A table of open descriptors is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::BTreeSet;

/// What:
///  Shows that root's effective user and either capability bypass the thread limit.
///  Its sibling is the ordinary-user test below.
/// Why:
///  A privileged server would start threads past the limit and pass wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads root and either bypassing capability as unbound', () => { ... });
/// ```
#[test]
fn an_administrator_status_bypasses_the_thread_limit() {
    let root_status = "Uid:\t0\t0\t0\t0\nCapEff:\t0000000000000000\n";
    assert!(
        status_shows_privileges_that_bypass_the_thread_limit(root_status),
        "a root process is not bound by the thread limit"
    );
    let capable_status = format!(
        "Uid:\t1000\t1000\t1000\t1000\nCapEff:\t{:016x}\n",
        (1u64 << CAPABILITY_SYS_ADMIN) | (1u64 << CAPABILITY_SYS_RESOURCE)
    );
    assert!(
        status_shows_privileges_that_bypass_the_thread_limit(capable_status.as_str()),
        "a process with either bypassing capability is not bound by the thread limit"
    );
}

/// What:
///  Shows that an ordinary account's status is bound by the thread limit.
///  Its sibling is the administrator test above.
/// Why:
///  Every ordinary test server must reach the thread state rather than fail as an administrator's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reads an ordinary user as bound', () => { ... });
/// ```
#[test]
fn an_ordinary_user_status_is_bound_by_the_thread_limit() {
    let status = "Uid:\t1000\t1000\t1000\t1000\nCapEff:\t0000000000000000\n";
    assert!(
        !status_shows_privileges_that_bypass_the_thread_limit(status),
        "an ordinary account is bound by the thread limit"
    );
}

/// What:
///  Shows that one inherited descriptor with a high number widens the room of the server by nothing.
/// Why:
///  On a runner whose programs inherit such a descriptor the check had far more places to fill than its bound allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves the same few places with a gap in the table', () => { ... });
/// ```
#[test]
fn a_gap_in_the_table_leaves_the_same_few_places() {
    let places: usize = 4;
    let low: u64 = 6;
    let without_a_gap: BTreeSet<u64> = (0..low).collect();
    let mut with_a_gap: BTreeSet<u64> = without_a_gap.clone();
    with_a_gap.insert(low * 100);
    for open in [&without_a_gap, &with_a_gap] {
        let limit: u64 = limit_leaving_free_places(open, places);
        let free: usize = (0..limit)
            .filter(|number| return !open.contains(number))
            .count();
        assert_eq!(free, places, "free places below the limit {limit}");
        assert_eq!(limit, low + places as u64);
    }
}
