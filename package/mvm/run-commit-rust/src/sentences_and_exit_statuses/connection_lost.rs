//! What:
//!     What streaming one guest command line came to,
//!     telling a command's own
//!     exit status from a connection to the machine that went away.
//! Why:
//!     A transport's own failure status is not the guest command's status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // connection-lost.ts: GuestCommandOutcome and guestCommandOutcomeOf
//! ```

/// Import the reason a machine is gone,
/// which a lost-connection outcome may
/// carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RunCommitMachineGoneReason } from './machine-gone.ts';
/// ```
use super::machine_gone::RunCommitMachineGoneReason;
/// Import the transport's connection-lost status number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONNECTION_LOST_EXIT_STATUS } from './statuses.ts';
/// ```
use super::statuses::CONNECTION_LOST_EXIT_STATUS;

/// What:
///     What streaming one guest command line came to.
/// Why:
///     A caller must tell a command's own exit status from a lost connection,
///     which can carry its own status,
///     reason and detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestCommandOutcome =
///   | { kind: 'exited'; code: number }
///   | { kind: 'connection-lost'; code?: number; goneReason?: RunCommitMachineGoneReason; detail: string }
///   | { kind: 'never-started'; detail: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuestCommandOutcome {
    /// What:
    ///     The guest command answered its own exit status.
    /// Why:
    ///     The run returns that status and keeps what the command produced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'exited', code }
    /// ```
    Exited {
        /// The guest command's own exit status.
        code: i32,
    },
    /// What:
    ///     The connection ended before the guest command answered.
    /// Why:
    ///     The run ends with the loss status and needs to know what the
    ///     transport said.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'connection-lost', code?, goneReason?, detail }
    /// ```
    ConnectionLost {
        /// The transport's own status for this loss,
        /// when it named one.
        code: Option<i32>,
        /// Why the provider said the machine is gone,
        /// when it said.
        gone_reason: Option<RunCommitMachineGoneReason>,
        /// Words naming what the transport said.
        detail: String,
    },
    /// What:
    ///     The sending never got the command's own status answered:
    ///     the client could not start,
    ///     the deadline stopped it,
    ///     writing the output failed,
    ///     or Beam refused the output and no status file stood.
    /// Why:
    ///     A caller must tell a command that never answered from one that
    ///     ended,
    ///     and from a connection that broke,
    ///     without naming any provider.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'never-started', detail }
    /// ```
    NeverStarted {
        /// The sentence naming why no status was answered.
        detail: String,
    },
}

/// What:
///     Classifies one transport exit status as the command's own exit or a
///     lost connection.
/// Why:
///     The transport's `255` is never the guest command's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestCommandOutcomeOf({ code, detail = 'the connection to the machine went away' }): GuestCommandOutcome
/// ```
pub fn guest_command_outcome_of(
    code: i32,
    detail: Option<&str>,
) -> GuestCommandOutcome {
    if code == CONNECTION_LOST_EXIT_STATUS {
        return GuestCommandOutcome::ConnectionLost {
            code: None,
            gone_reason: None,
            detail: String::from(detail.unwrap_or("the connection to the machine went away")),
        };
    }
    return GuestCommandOutcome::Exited {
        code,
    };
}
