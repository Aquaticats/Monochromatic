//! What:
//!  The settings of one client run (how it reaches the service,
//! how long it waits,
//! what it keeps fresh) and the watch it can keep on the service manager's answer about the unit.
//! Why:
//!  Reaching the service and submitting a request both read these;
//! keeping them in a file that uses neither lets both use it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ClientConfig = { activation: Activation; startWait: number; keepFresh?: FreshScratch; managerWatch?: ManagerWatch; ... }
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::Platform;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use std::time::Duration;
/// How long a start takes before the client says it is starting the service.
pub const START_NOTICE_GRACE: Duration = Duration::from_secs(1);

/// How many times a request is sent again after the connection broke before the client says it cannot be sure.
pub const RECONNECTS: usize = 5;

/// The pause between connection tries while the service starts.
pub(crate) const CONNECT_PAUSE: Duration = Duration::from_millis(25);

/// Who can start a replacement when the service the client asked to retire leaves its socket.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Activation {
    /// The manager owns the socket and starts the service on demand.
    Managed,
    /// This command can start its own worktree's service through the host selected for the initial start.
    ByWrapper(std::sync::Arc<ServiceHost>),
    /// This platform cannot start the service on demand.
    Unsupported(Platform),
}

impl Activation {
    /// What:
    ///  Retain the start information only when this command has a host for the worktree.
    /// Why:
    ///  The first start can meet an earlier release.
    ///  Only the client reading its greeting knows it must retire.
    ///  A command with only an address has no authority to choose a program to run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return host === undefined ? managed : byWrapper(host);
    /// ```
    pub(crate) fn for_host(host: Option<&ServiceHost>) -> Self {
        return match host {
            Some(known) => Self::ByWrapper(std::sync::Arc::new(known.clone())),
            None => Self::Managed,
        };
    }
}

/// What the client needs to reach the service.
#[derive(Clone, Debug)]
pub struct ClientConfig {
    /// Where the service listens.
    pub address: Bind,
    /// What this command can do when a retired service gives up its address.
    pub activation: Activation,
    /// Whether this command itself started the service of this address,
    /// so the address nothing listens on any more is the end of the service it started.
    /// A service another command started leaves the bound in place.
    pub started_by_this_command: bool,
    /// Longest wait for a start when `start_watch` is absent;
    /// with a watch the wait ends only when the manager says the start failed,
    /// and this is the wait for an older service to retire.
    pub start_wait: Duration,
    /// How long the service may send nothing,
    /// heartbeats included,
    /// before the client treats it as stopped.
    /// There is no limit on how long a request waits while the service keeps sending.
    pub heartbeat_silence: Duration,
    /// How to ask the service manager whether the service failed to start;
    /// absent where the client cannot ask.
    pub start_watch: Option<ManagerWatch>,
    /// A scratch directory of this command to keep from being swept as stale while the command waits.
    pub keep_fresh: Option<FreshScratch>,
    /// The longest the client waits for the service's answer;
    /// then it withdraws the request (`wait_ceilings.rs`).
    pub answer_ceiling: Duration,
    /// The longest the client waits for the service to answer the withdrawal.
    pub withdraw_ceiling: Duration,
    /// How long the request may wait before the client says where the commit stands:
    /// the place the service reported,
    /// or that the service has not started on it (`wait_ceilings.rs`,
    /// `WAITING_NOTICE_AFTER`).
    pub waiting_notice_after: Duration,
    /// How much longer a client whose own request is inside the service's branch write waits,
    /// after its answer ceiling,
    /// for that write to end before it reports that the result is not known (`wait_ceilings.rs`,
    /// `SHORT_EXTRA_WAIT`).
    pub extra_wait: Duration,
    /// The longest a start is waited for when the service manager can be asked.
    pub start_ceiling: Duration,
}

/// What:
///  `the_scope_of(config)` is the socket this client reaches,
///  which is the scope its steps are recorded under,
///  and nothing when the address is an abstract name or an inherited socket.
/// Why:
///   A control of a fixture owns that socket and no other,
///   so the steps of the client reach its answer alone;
///   the scope is read here because this file is where the address is known,
///  and the ledger itself uses no other file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theScopeOf(config) // config.address.kind === 'path' ? config.address.path : undefined
/// ```
pub(crate) fn the_scope_of(config: &ClientConfig) -> Option<&std::path::Path> {
    // What: The path of a socket address, or nothing for the two addresses that have none.
    // Why:  A step is recorded under the path a control computed from the folder it made, so the scope must be that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return config.address.kind === 'path' ? config.address.path : undefined;
    // ```
    return match &config.address {
        Bind::Path(path) => Some(path.as_path()),
        Bind::Abstract(_) | Bind::Inherited => None,
    };
}

/// What:
///  A scratch directory a waiting command keeps fresh,
/// and how often.
/// Why:
///   The scratch sweep removes entries by age,
/// which says nothing about whether the command that made the entry still runs;
/// a waiter that is alive says so by touching its directory,
/// one that died stops and the sweep collects the directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FreshScratch = { path: string; every: number };
/// ```
#[derive(Clone, Debug)]
pub struct FreshScratch {
    /// The directory.
    pub path: std::path::PathBuf,
    /// How often its modification time is renewed while the command waits.
    pub every: Duration,
}

/// What:
///  What the service manager answered about the unit a client asks after,
/// with the two ways of having no state kept apart.
/// Why:
///   A unit that stopped is unloaded by the manager,
/// and `GetUnit` then answers `NoSuchUnit` rather than `inactive`
///  (`systemd_dbus.rs`,
/// the `GetUnit` of an instance nothing holds).
/// A start is what loads the unit again,
/// so a client that read
///  "it holds no such unit" as "the manager cannot be asked" never asked for the one call that repairs it:
/// on 2026-11-14T20:51-05:00
///  a merge's hand-off ended with "the commit service did not start" for the four merges of one worktree after a service
///  retired and stopped its own socket,
/// and nothing was ever started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagerAnswer = { kind: 'state', text: string } | { kind: 'not-held' } | { kind: 'unreachable' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManagerAnswer {
    /// The unit's `ActiveState` (`active`,
    /// `activating`,
    /// `inactive`,
    /// `failed`,
    /// ...).
    State(String),
    /// The manager answered that it holds no such unit,
    /// which is the state of a unit that stopped and was unloaded,
    /// and a start loads it again.
    NotHeld,
    /// The manager could not be asked at all (no bus at the path this command was given,
    /// or the exchange failed),
    /// which leaves the wait to the start wait.
    Unreachable,
}

impl ManagerAnswer {
    /// The state text the manager answered,
    /// or nothing where it answered something else.
    pub fn state(&self) -> Option<&str> {
        return match self {
            Self::State(text) => Some(text.as_str()),
            Self::NotHeld | Self::Unreachable => None,
        };
    }
}

/// What:
///  How the client asks the service manager whether the service unit has failed.
/// Why:
///   A service that is starting sends nothing,
/// so the wait for its first greeting has no heartbeat to listen for.
/// The manager knows whether the start failed,
/// which is the one thing that ends that wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagerWatch = { bus: string; unit: string; socketUnit: string; every: number; state: (bus, unit) => ManagerAnswer; start: (bus, unit) => boolean; reset: (bus, unit) => boolean };
/// ```
#[derive(Clone, Debug)]
pub struct ManagerWatch {
    /// The session bus of the account.
    pub bus: std::path::PathBuf,
    /// The service unit of the worktree.
    pub unit: String,
    /// The socket unit of the worktree,
    /// which the service unit requires:
    /// a start of the service starts it too,
    /// so a failed state is forgotten for both together.
    pub socket_unit: String,
    /// How often the manager is asked while the greeting has not come.
    pub every: Duration,
    /// The unit's `ActiveState` now (`active`,
    /// `activating`,
    /// `inactive`,
    /// `failed`,
    /// ...),
    /// or the manager's word that it holds no such unit,
    /// or that it could not be asked,
    /// which leaves the wait to the start wait.
    pub state: fn(&std::path::Path, &str) -> ManagerAnswer,
    /// Asks the manager to start the unit;
    /// whether the manager took the request.
    pub start: fn(&std::path::Path, &str) -> bool,
    /// Asks the manager to forget that the unit failed,
    /// so a start is not refused as repeated too quickly;
    /// whether the manager took the request.
    pub reset: fn(&std::path::Path, &str) -> bool,
}
