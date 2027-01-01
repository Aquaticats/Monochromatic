//! Controls for choosing the one signed-in session that may show a pop-up.

/// What:
///     `super::*` brings the session choice of `popup_session.rs` into this test file,
///     private names included:
///     `choose_popup_session`,
///     `SessionRow`,
///     `SessionChoice` and `group_grants_administrator`.
/// Why:
///     The controls build session rows and check which single signed-in session
///     `choose_popup_session` picks for the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as popupSession from './popup_session.ts';
/// ```
use super::*;

/// Builds the ordinary active console session of an administrator without raised rights.
fn active_admin() -> SessionRow {
    return SessionRow {
        id: 1,
        active: true,
        locked: false,
        console: true,
        has_user: true,
        is_admin: true,
    };
}

/// The active console session of an administrator who works without raised rights is eligible.
#[test]
fn active_console_administrator_is_eligible() {
    let rows: [SessionRow; 1] = [active_admin()];
    assert_eq!(
        choose_popup_session(&rows),
        SessionChoice::Eligible {
            session_id: 1
        }
    );
}

/// Nobody signed in means no window.
#[test]
fn nobody_signed_in_has_no_window() {
    let rows: [SessionRow; 1] = [SessionRow {
        id: 1,
        active: false,
        locked: false,
        console: true,
        has_user: false,
        is_admin: false,
    }];
    assert_eq!(choose_popup_session(&rows), SessionChoice::NoActiveSession);
    assert_eq!(choose_popup_session(&[]), SessionChoice::NoActiveSession);
}

/// A locked screen means no window.
#[test]
fn locked_screen_has_no_window() {
    let mut row: SessionRow = active_admin();
    row.locked = true;
    assert_eq!(choose_popup_session(&[row]), SessionChoice::Locked);
}

/// An ordinary user at the screen gets no window even when another administrator is signed in elsewhere.
#[test]
fn ordinary_user_at_screen_gets_no_window() {
    let mut user: SessionRow = active_admin();
    user.is_admin = false;
    let mut other: SessionRow = active_admin();
    other.id = 2;
    other.active = false;
    assert_eq!(
        choose_popup_session(&[user, other]),
        SessionChoice::NotAdministrator
    );
}

/// A remote desktop session is chosen only when it is the active one;
/// the disconnected console session gets no window.
#[test]
fn remote_desktop_is_chosen_only_when_active() {
    let mut console: SessionRow = active_admin();
    console.id = 1;
    console.console = true;
    console.active = false;
    let mut remote: SessionRow = active_admin();
    remote.id = 2;
    remote.console = false;
    remote.active = true;
    assert_eq!(
        choose_popup_session(&[console, remote]),
        SessionChoice::Eligible {
            session_id: 2
        }
    );
    let mut console_back: SessionRow = console;
    console_back.active = true;
    let mut remote_idle: SessionRow = remote;
    remote_idle.active = false;
    assert_eq!(
        choose_popup_session(&[console_back, remote_idle]),
        SessionChoice::Eligible {
            session_id: 1
        }
    );
}

/// Two active sessions of the same kind cannot say who is at the PC,
/// so no window opens.
#[test]
fn two_active_sessions_choose_nobody() {
    let first: SessionRow = active_admin();
    let mut second: SessionRow = active_admin();
    second.id = 2;
    assert_eq!(
        choose_popup_session(&[first, second]),
        SessionChoice::NoActiveSession
    );
}

/// An active session with no signed-in user is no active session.
#[test]
fn active_session_without_user_has_no_window() {
    let mut row: SessionRow = active_admin();
    row.has_user = false;
    assert_eq!(choose_popup_session(&[row]), SessionChoice::NoActiveSession);
}

/// An enabled Administrators group grants membership,
/// while a deny-only filtered group and a disabled group do not.
#[test]
fn group_attributes_decide_administrator_membership() {
    assert!(group_grants_administrator(true, GROUP_ENABLED));
    assert!(group_grants_administrator(true, 0xf));
    assert!(!group_grants_administrator(true, GROUP_USE_FOR_DENY_ONLY));
    assert!(!group_grants_administrator(true, 0x2));
    assert!(!group_grants_administrator(false, 0xf));
}
