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
