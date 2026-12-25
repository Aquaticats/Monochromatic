//! What:
//! Holds the user and host values that Starship would show together.
//! Why:
//! The prompt has one place that asks for these known-at-once values,
//! and each side keeps its own Starship condition.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type UserAndHost = { user?: string; host?: string };
//! function readUserAndHost(machine: MachineThePromptRunsOn): UserAndHost;
//! ```

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root and the environment variables.
/// Why:
/// Both the user and host readers take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the user-name reader.
/// What:
/// `read_user_shown` returns the user name only under Starship's conditions.
/// Why:
/// This file only combines the two answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readUserShown } from './reading_the_user.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_user::read_user_shown;

/// Import the host-name reader.
/// What:
/// `read_host_shown` returns the host name only over SSH and trimmed at the first dot.
/// Why:
/// This file only combines the two answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostShown } from './reading_the_host.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_host::read_host_shown;

/// What:
/// The user and host strings Starship shows in its default configuration.
/// Why:
/// Either side can be absent on its own,
/// so each field is an `Option`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UserAndHost = { user: string | undefined; host: string | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserAndHost {
    /// The user name when Starship's username condition holds.
    pub user: Option<String>,
    /// The trimmed host name when Starship's default SSH condition holds.
    pub host: Option<String>,
}

/// What:
/// Reads both sides of the user-and-host segment.
/// Why:
/// The prompt asks for it as one piece of known-at-once state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readUserAndHost(machine: MachineThePromptRunsOn): UserAndHost {
///   return { user: readUserShown(machine), host: readHostShown(machine) };
/// }
/// ```
pub fn read_user_and_host(machine: &MachineThePromptRunsOn) -> UserAndHost {
    // What:
    // `read_user_shown` is called with the shared machine view.
    // Why:
    // The user keeps its own root and environment for tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const user = readUserShown(machine);
    // ```
    let user: Option<String> = read_user_shown(machine);
    // What:
    // `read_host_shown` reads the host from the same machine view.
    // Why:
    // The host keeps its own root and environment for tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = readHostShown(machine);
    // ```
    let host: Option<String> = read_host_shown(machine);
    // What:
    // The struct literal builds the combined answer and returns it.
    // Why:
    // Callers receive both values in one shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { user, host };
    // ```
    return UserAndHost {
        user,
        host,
    };
}
