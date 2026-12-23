//! What:
//!     The Windows host value that holds this person's saved state.
//! Why:
//!     The same command dispatcher runs on Windows against this host and on Linux against a fake,
//!     while its trait methods live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class WindowsHost implements Environment { ... }
//! ```

/// What:
///     `crate::saved::PersonState` is this person's saved list and last change.
/// Why:
///     The host keeps the saved state in memory and writes it through host_state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PersonState } from '../saved.ts';
/// ```
use crate::saved::PersonState;
/// What:
///     `crate::win::elevation` owns the raised part still waiting after setup.
/// Why:
///     The host keeps that session so the next confirmed change can use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as elevation from './elevation.ts';
/// ```
use crate::win::elevation;
/// What:
///     `crate::win::host_state::load_person_state` reads the state file this person saved.
/// Why:
///     Every command starts from the list and last change this person saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadPersonState } from './host_state.ts';
/// ```
use crate::win::host_state::load_person_state;

/// What:
///     `mod environment` declares the `Environment` trait implementation for `WindowsHost`.
/// Why:
///     The large trait implementation lives in its own file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `win/host/environment.rs` beside `win/host.rs`.
/// ```
mod environment;

/// What:
///     `WindowsHost` holds this person's saved state and answers Windows calls for the commands.
/// Why:
///     One value implements the environment trait for the whole Windows program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WindowsHost implements Environment { state: PersonState; ruleCounter: number; }
/// ```
pub struct WindowsHost {
    /// The saved per-person state loaded at start.
    pub(super) state: PersonState,
    /// A counter that keeps fresh answer ids unique within this process.
    pub(super) rule_counter: u64,
    /// The raised part still running after setup,
    /// waiting for the change confirmed next.
    pub(super) setup_session: Option<elevation::RaisedSetup>,
}

/// What:
///     `new_host` loads this person's saved state.
/// Why:
///     Every command starts from the list and last change this person saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static new(): WindowsHost
/// ```
impl WindowsHost {
    /// What:
    ///     `new` builds the Windows host with this person's saved state.
    /// Why:
    ///     The program entry point needs one value implementing the environment trait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): WindowsHost { return new WindowsHost(loadPersonState()); }
    /// ```
    pub fn new() -> Self {
        return Self {
            state: load_person_state(),
            rule_counter: 0,
            setup_session: None,
        };
    }
}

/// What:
///     `Default for WindowsHost` builds the host with this person's saved state.
/// Why:
///     Callers that need a fresh host can use the standard default.
impl Default for WindowsHost {
    /// What:
    ///     `default` calls `new`.
    /// Why:
    ///     There is one way to build the host.
    fn default() -> Self {
        return Self::new();
    }
}
