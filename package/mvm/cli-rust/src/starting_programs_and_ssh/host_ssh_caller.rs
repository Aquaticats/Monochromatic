//! What:
//!     Holds one command's SSH caller:
//!     its settings,
//!     collected warnings,
//!     cached address plans and reach answers.
//! Why:
//!     Every host file reads and changes these shared caches,
//!     and an address plan and reach outcome each need a file of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-command-run.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
///working folder and streams.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     Each host call runs programs and writes warnings for the caller it serves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the SSH settings.
/// What:
///     `SshSettings` holds the ssh program and its bounds,
///     and `load` reads them from the environment.
///     Their sibling is today's separate reader functions.
/// Why:
///     One host caller carries the loaded settings to every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostSshCommand, hostCommandTimeoutMs } from './backend/hosts/ssh-command.ts';
/// ```
use super::settings::SshSettings;

/// Import the logger warning line watched by tests.
/// What:
///     `warning_line_for` formats one warning with today's level,
///     ISO moment and message.
///     Its sibling is the logger's own sink.
/// Why:
///     Warnings the host layer logs keep today's stream and suppression variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tagged } from '@monochromatic-dev/logger-core/ts';
/// ```
use crate::reading_words_and_printing::warning_line_of_logger::warning_line_for;

/// Import the hash map of cached plans and reaches.
/// What:
///     `HashMap` looks up values by key in constant expected time.
///     Its sibling `BTreeMap` keeps keys ordered.
/// Why:
///     One call reuses the alias plan and reach across its several host commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAN_BY_ALIAS = new Map();
/// ```
use std::collections::HashMap;
/// Import the set of sockets that stay without a kept connection.
/// What:
///     `HashSet` holds one entry per socket path.
///     Its sibling `Vec` would scan each lookup.
/// Why:
///     After an opener left no socket this process stops trying to open one for that socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_KEPT_CONNECTION_SOCKETS = new Set();
/// ```
use std::collections::HashSet;

/// One alias's host address plan from `ssh -G`.
/// What:
///     `HostPlan` holds the configured host name,
/// port and host key alias.
///     Its sibling is today's `HostAddressPlan` type.
/// Why:
///     The reach probe asks the address of this host name and hands the answering address to ssh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostAddressPlan = { hostKeyAlias: string; hostname: string; port: number };
/// ```
#[derive(Clone)]
pub(crate) struct HostPlan {
    /// Configured `HostKeyAlias`,
    /// or empty when none.
    pub(crate) host_key_alias: String,
    /// Host name `ssh -G` printed.
    pub(crate) hostname: String,
    /// Port `ssh -G` printed,
    /// or OpenSSH's default.
    pub(crate) port: u16,
}

/// What reaching one alias came to.
/// What:
///     `Answered` carries the address and the ssh options for it,
/// `NoneAnswered` means no address answered before the deadline,
///     and `AsBefore` means ssh keeps the alias unchanged.
///     Its sibling is today's `HostReach` type.
/// Why:
///     A direct call names the host as asleep only when no address answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostReach = { kind: 'answered'; address: string; options: string[] } | { kind: 'none-answered' } | { kind: 'as-before' };
/// ```
#[derive(Clone)]
pub(crate) enum HostReach {
    /// An address answered,
    /// with the ssh options that hand it to ssh.
    Answered {
        /// Address that stood.
        address: String,
        /// OpenSSH options naming the address and the host key alias.
        options: Vec<String>,
    },
    /// No address of the name answered before the deadline.
    NoneAnswered,
    /// The alias goes to ssh as it is today.
    AsBefore,
}

/// One command on a host with its cached aliases,
/// warnings and socket facts.
/// What:
///     `HostSsh` holds the loaded settings,
///     warnings collected for stderr,
///     sockets known to lack a kept connection,
///     and the alias plans and reaches asked so far.
///     Its sibling is the set of module-level maps in today's host layer.
/// Why:
///     One listing makes several host commands against one alias and must reuse the same plan,
///     reach and warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const l = tagged({ tag: 'mvm' });
/// ```
pub(crate) struct HostSsh {
    /// Who asked for this command,
    /// whose environment,
    /// home and streams every host call uses.
    pub(crate) who: WhoAsked,
    /// Loaded SSH program and bounds.
    pub(crate) settings: SshSettings,
    /// Warning lines to print on standard error with today's stamp.
    pub(crate) warnings: Vec<String>,
    /// Sockets whose opener left no socket behind.
    pub(crate) no_kept: HashSet<String>,
    /// Plan learned from `ssh -G` for each alias,
    /// or none for one that goes as before.
    pub(crate) plans: HashMap<String, Option<HostPlan>>,
    /// Reach learned for each alias.
    pub(crate) reaches: HashMap<String, HostReach>,
    /// Whether a user scope can be made,
    /// once asked.
    pub(crate) scope_can_be_made: Option<bool>,
}

/// Build one host caller from its settings.
/// What:
///     `pub(crate) fn new(settings: SshSettings) -> HostSsh` starts empty caches and warnings.
///     Its sibling is today's module-level caches.
/// Why:
///     A command line owns one caller,
/// so two commands in two processes never share a cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newHostSsh(settings) { return { settings, warnings: [], noKept: new Set(), plans: new Map(), reaches: new Map() }; }
/// ```
impl HostSsh {
    /// Start one host caller for who asked.
    pub(crate) fn new_for(
        who: &WhoAsked,
        settings: SshSettings,
    ) -> HostSsh {
        return HostSsh {
            who: who.clone(),
            settings,
            warnings: Vec::new(),
            no_kept: HashSet::new(),
            plans: HashMap::new(),
            reaches: HashMap::new(),
            scope_can_be_made: Option::None,
        };
    }

    /// Append one logger warning when the logger does not suppress it.
    /// What:
    ///     `pub(crate) fn warn(&mut self, prefix: &str, message: &str)` uses today's warning format.
    ///     Its sibling is `tagged(...).warn` in today's program.
    /// Why:
    ///     Warnings stay on standard error and keep today's words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tagged({ tag: 'mvm', l }).warn(message);
    /// ```
    pub(crate) fn warn(
        &mut self,
        prefix: &str,
        message: &str,
    ) {
        if let Some(line) = warning_line_for(&self.who, prefix, message) {
            self.warnings.push(line);
        }
    }

    /// Take every warning collected so far.
    /// What:
    ///     `pub(crate) fn take_warnings(&mut self) -> String` joins the warning lines in order.
    ///     Its sibling is today's logger flushing its sink.
    /// Why:
    ///     The dispatcher prints them before the answer's own error or side lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const warnings = collected.join('');
    /// ```
    pub(crate) fn take_warnings(&mut self) -> String {
        // What: every warning line collected, separated by the newline each already carries.
        // Why:  the answer prepends them to its standard error.
        let joined: String = self.warnings.concat();
        self.warnings.clear();
        return joined;
    }
}
