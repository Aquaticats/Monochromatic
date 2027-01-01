//! What:
//!     Choosing which signed-in session may show a pop-up window.
//! Why:
//!     Only the person at the screen who may administer the PC gets a window;
//!     nobody signed in,
//!     a locked screen and an ordinary user get none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SessionRow = { id: number; active: boolean; locked: boolean; console: boolean; has_user: boolean; is_admin: boolean };
//! type SessionChoice = { kind: 'eligible'; session_id: number } | { kind: 'no_active_session' }
//!   | { kind: 'locked' } | { kind: 'not_administrator' };
//! function choosePopupSession(rows: SessionRow[]): SessionChoice
//! ```

/// What:
///     `SessionRow` is what Windows reported about one signed-in session.
/// Why:
///     The choice is pure and tested from these plain facts instead of Windows names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SessionRow = { id: number; active: boolean; locked: boolean; console: boolean; has_user: boolean; is_admin: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionRow {
    /// The Windows session identifier;
    /// `u32` matches the WTS session id width.
    pub id: u32,
    /// Whether Windows calls the session active at the screen.
    pub active: bool,
    /// Whether the session's screen is locked.
    pub locked: bool,
    /// Whether the session sits at this PC's own screen rather than remote desktop.
    pub console: bool,
    /// Whether a user is signed in to the session.
    pub has_user: bool,
    /// Whether Windows says the signed-in user may administer this PC.
    pub is_admin: bool,
}

/// What:
///     `SessionChoice` is the decision for one enumeration of sessions.
///     Its sibling is a bare session number,
///     which would not say why no window may open.
/// Why:
///     Every refusal reason is a plain value the runtime reports and tests check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SessionChoice = { kind: 'eligible'; session_id: number } | { kind: 'no_active_session' }
///   | { kind: 'locked' } | { kind: 'not_administrator' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionChoice {
    /// This session has the person who may see a window.
    Eligible {
        /// The chosen Windows session identifier.
        session_id: u32,
    },
    /// Nobody is signed in at an active session.
    NoActiveSession,
    /// The active session's screen is locked.
    Locked,
    /// The active session's user may not administer this PC.
    NotAdministrator,
}

/// What:
///     `GROUP_ENABLED` is the token-group attribute bit for groups enabled in the token.
/// Why:
///     Only an enabled group grants its membership to the signed-in user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUP_ENABLED = 0x4;
/// ```
pub const GROUP_ENABLED: u32 = 0x4;
/// What:
///     `GROUP_USE_FOR_DENY_ONLY` is the token-group attribute bit for a deny-only group.
/// Why:
///     A filtered administrator token keeps the Administrators group only deny-only,
///     and its linked token has the group enabled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUP_USE_FOR_DENY_ONLY = 0x10;
/// ```
pub const GROUP_USE_FOR_DENY_ONLY: u32 = 0x10;

/// What:
///     `group_grants_administrator` says whether one token group makes its holder an administrator.
/// Why:
///     A deny-only Administrators group does not count,
///     and Windows reports that distinction as group attributes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupGrantsAdministrator(sidMatches: boolean, attributes: number): boolean
/// ```
pub fn group_grants_administrator(
    sid_matches: bool,
    attributes: u32,
) -> bool {
    return sid_matches
        && (attributes & GROUP_ENABLED) != 0
        && (attributes & GROUP_USE_FOR_DENY_ONLY) == 0;
}

/// What:
///     `choose_popup_session` picks the one active session and checks its person.
/// Why:
///     Several signed-in people never put a window in front of the wrong person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choosePopupSession(rows: SessionRow[]): SessionChoice
/// ```
pub fn choose_popup_session(rows: &[SessionRow]) -> SessionChoice {
    let mut chosen: Option<SessionRow> = None;
    for row in rows {
        if !row.active {
            continue;
        }
        match chosen {
            None => chosen = Some(*row),
            Some(current) if row.console && !current.console => chosen = Some(*row),
            Some(current) if row.console == current.console => {
                // Two active sessions at the same screen kind cannot say which person is at the PC.
                return SessionChoice::NoActiveSession;
            }
            Some(_) => {}
        }
    }
    let Some(session) = chosen else {
        return SessionChoice::NoActiveSession;
    };
    if !session.has_user {
        return SessionChoice::NoActiveSession;
    }
    if session.locked {
        return SessionChoice::Locked;
    }
    if !session.is_admin {
        return SessionChoice::NotAdministrator;
    }
    return SessionChoice::Eligible {
        session_id: session.id,
    };
}

/// What:
///     `mod tests` declares the sidecar test file `popup_session_tests.rs` beside `popup_session.rs`,
///     where the session-choice controls live.
/// Why:
///     The session-choice checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `popup_session_tests.rs` beside `popup_session.rs`.
/// ```
#[cfg(test)]
#[path = "popup_session_tests.rs"]
mod tests;
