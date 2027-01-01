//! What:
//!  What tells a fixture that its service is at work and that it is ready:
//! the counters that move while a service starts,
//! and the socket that answers only once a service serves.
//! Why:
//!  A service reads its configuration,
//! writes its log and binds its socket before it listens,
//! so the work it does separates starting from stopped,
//! and a socket that still answers belongs to a service that is there,
//! which may be the one the fixture started or one a command started itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const signs = SignsOfWork.of(pid); signs.changed(pid); // true when the service moved since the last call
//! const serving = (socket: string) => connect(socket).then(readLine).then((line) => line.length > 0).catch(() => false)
//! ```

use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::{
    Reached,
    ask_to_retire,
    reach,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use std::path::PathBuf;

/// How long the fixture's service may show no sign of work before the fixture fails the control,
/// so a service that never listens still ends the control instead of holding it.
/// Why not a bound on the whole wait:
///   A service that starts on a loaded host is working,
/// and how long that takes is the host's;
/// what says it is over is the service showing nothing,
/// which is the evidence every other wait in this crate uses (`run_progress`).
pub(crate) const SERVICE_QUIET_WINDOW: std::time::Duration = std::time::Duration::from_secs(120);

/// What:
///  The counters that show a starting service is at work:
///  its processor ticks and the bytes it has read and written.
/// Why:
///   A service reads its configuration,
/// writes its log and binds its socket before it listens,
/// so the fixture tells a service
///  that is starting from one that has stopped,
/// and ends the wait on the second alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signs = SignsOfWork.of(pid); signs.changed(pid); // true when the service moved since the last call
/// ```
pub(crate) struct SignsOfWork {
    /// The processor ticks read last.
    ticks: u64,
    /// The bytes read and written read last.
    bytes: u64,
}

impl SignsOfWork {
    /// The signs of the service `pid` now.
    pub(crate) fn of(pid: u32) -> SignsOfWork {
        let (ticks, bytes): (u64, u64) = SignsOfWork::read(pid);
        return SignsOfWork {
            ticks,
            bytes,
        };
    }

    /// The counters of the service `pid`,
    /// zero where they cannot be read.
    fn read(pid: u32) -> (u64, u64) {
        let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        // The fields after the process name: state, then the user and system times, which only grow.
        let ticks: u64 = stat
            .rfind(')')
            .and_then(|close| {
                return stat.get(close + 2..);
            })
            .and_then(|after_name| {
                let fields: Vec<&str> = after_name.split(' ').collect();
                let user: u64 = fields.get(11)?.parse().ok()?;
                let system: u64 = fields.get(12)?.parse().ok()?;
                return Some(user.saturating_add(system));
            })
            .unwrap_or(0);
        let io: String = std::fs::read_to_string(format!("/proc/{pid}/io")).unwrap_or_default();
        let mut bytes: u64 = 0;
        for line in io.lines() {
            let value: &str = match line.strip_prefix("rchar: ").or_else(|| {
                return line.strip_prefix("wchar: ");
            }) {
                Some(count) => count,
                None => continue,
            };
            bytes = bytes.saturating_add(value.trim().parse::<u64>().unwrap_or(0));
        }
        return (ticks, bytes);
    }

    /// Whether the service moved since the last call,
    /// and takes the signs read now.
    pub(crate) fn changed(
        &mut self,
        pid: u32,
    ) -> bool {
        let (ticks, bytes): (u64, u64) = SignsOfWork::read(pid);
        let moved: bool = ticks != self.ticks || bytes != self.bytes;
        self.ticks = ticks;
        self.bytes = bytes;
        return moved;
    }
}

/// What:
///  Whether the service that listens at `address` is serving:
/// it answers a connection with its greeting.
/// Why:
///   The kernel accepts a connection as soon as the service listens,
/// before the service has recovered its journal and started the threads that answer,
/// so an accepted connection says nothing about the service's state.
/// A control that changes the
///  service right after the fixture started it (a lowered process limit) met a service that had not started its work thread and
///  ended it at once with status 4.
///  The address is a socket file or an abstract name,
///  and the client's own connect is what reaches either (`service_client_listen_and_ask_to_retire.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serving = (address) => connect(address).then(readLine).then((line) => line.length > 0).catch(() => false)
/// ```
pub fn service_is_serving(address: &Bind) -> bool {
    use std::io::BufRead;
    let Reached::Ours(stream) = reach(address) else {
        return false;
    };
    // A service greets as soon as it has started its threads; a read that gets nothing within this bound is asked again by the
    //  caller's loop, which has its own bound.
    let _timeout = stream.set_read_timeout(Some(GREETING_READ));
    let mut line: String = String::new();
    // An empty read is a connection that ended without a greeting: the service went away as it was starting.
    return std::io::BufReader::new(stream)
        .read_line(&mut line)
        .is_ok_and(|read| {
            return read > 0;
        });
}

/// How long one readiness check waits for the greeting.
/// A service answers within milliseconds once its threads run,
/// so a second is far past it;
/// a longer start (a loaded host) is covered by the repeated checks of the caller,
/// not by a longer read.
const GREETING_READ: std::time::Duration = std::time::Duration::from_secs(1);

/// How long a greeting must go on before the service answering is taken as serving the worktree.
/// Why `GREETING_READ`:
///  a traced service dies a moment after its tracer and its address answers in between,
///  so a first greeting is not yet a service that stays;
///  a service that is serving greets again after the time one greeting read may spend.
pub const A_SERVING_SERVICE_IS_TAKEN_AFTER: std::time::Duration = GREETING_READ;

/// How long a fixture waits for an ended service's socket to stop answering before it says the service is still there.
pub const SOCKET_RELEASE_PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// How long a fixture waits between two looks at an address while it waits for that address to fall silent.
/// Why so short:
///  A look is one connect,
///  which answers at once whether a service is there or not,
///  and the wait ends on the look that finds nothing.
const ADDRESS_LOOK_PAUSE: std::time::Duration = std::time::Duration::from_millis(5);

/// How long the fixture waits between two asks that a service answering at an address end.
/// Why not on every look:
///  A service that accepts the ask ends itself,
///  so the first ask is the one that does the work;
///  the space between asks only keeps a service that does not accept one from being asked a thousand times inside the
///  patience.
const RETIRE_ASK_EVERY: std::time::Duration = std::time::Duration::from_secs(1);

/// What:
///  Waits until nothing answers at `address`,
///  or until the service answering there has greeted for `A_SERVING_SERVICE_IS_TAKEN_AFTER`:
///  false when the address fell silent first,
///  true when a service stays and serves there.
/// Why:
///   Ending a service that runs under a tracer reaps the tracer,
/// and the traced service dies a moment later,
/// so its address can still answer after the fixture counts the service as ended.
/// A new service cannot take such an address,
/// and a readiness poll
///  that connects to it reports a service that is not the new one.
/// An abstract name is gone with the process that held it,
/// so a service that ended there is answered at once (measured:
///  the name is not in the table of unix sockets once its listener is dropped).
///  A service a command started itself answers there for its idle exit's hours,
///  and greets again after the bound,
///  so the two are told apart by whether the greeting goes on.
///
/// # Panics
/// When something still answers after `patience`,
/// which is a service that neither ends nor serves.
pub fn wait_until_nothing_listens_or_a_service_serves(
    address: &Bind,
    patience: std::time::Duration,
) -> bool {
    let began: std::time::Instant = std::time::Instant::now();
    let mut greeting_since: Option<std::time::Instant> = None;
    let mut next_greeting_look: std::time::Instant = std::time::Instant::now();
    loop {
        match reach(address) {
            Reached::Nothing => return false,
            Reached::Ours(_) | Reached::OtherAccount => {}
        }
        let now: std::time::Instant = std::time::Instant::now();
        if let Some(since) = greeting_since {
            if since.elapsed() >= A_SERVING_SERVICE_IS_TAKEN_AFTER && now >= next_greeting_look {
                if service_is_serving(address) {
                    return true;
                }
                greeting_since = None;
                next_greeting_look = std::time::Instant::now() + A_SERVING_SERVICE_IS_TAKEN_AFTER;
            }
        } else if now >= next_greeting_look && service_is_serving(address) {
            greeting_since = Some(std::time::Instant::now());
            next_greeting_look = std::time::Instant::now() + A_SERVING_SERVICE_IS_TAKEN_AFTER;
        }
        assert!(
            began.elapsed() < patience,
            "something still answers at {} although the fixture ended its service",
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::address_text(address)
        );
        std::thread::sleep(ADDRESS_LOOK_PAUSE);
    }
}

/// What:
///  Ends whatever service answers at `address`,
///  whoever started it,
///  and returns once nothing answers there any more.
/// Why:
///   A fixture's own service is not the only one that can answer at the worktree's address:
///  since every path of this program starts the service itself (issue 6386's rebuild),
///  a command that meets no service starts one with no limit of the fixture's on it,
///  and that service answers here for its idle exit's hours.
///  A fixture whose stop waited for silence alone would spend its patience on a service it did not start and then say
///  its own end failed.
///  The program is asked to retire the service,
///  which is the way this program ends a service
///  (`service_client_listen_and_ask_to_retire.rs`),
///  so no signal is sent to a process this fixture did not start.
///  What the fixture started and what a command started are one kind of thing here:
///  both listen under the fixture's own runtime directory,
///  so a stop that leaves one of them listening leaves a service of this fixture's tree behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endWhatAnswers(address) // return once nothing answers there, asking the service there to retire once a second
/// ```
///
/// # Panics
/// When something still answers after `SOCKET_RELEASE_PATIENCE`,
/// which is a service that did not accept the ask.
pub fn end_what_answers(address: &Bind) {
    let began: std::time::Instant = std::time::Instant::now();
    let mut asked: Option<std::time::Instant> = None;
    let mut asks: u32 = 0;
    loop {
        match reach(address) {
            Reached::Nothing => return,
            Reached::Ours(_) | Reached::OtherAccount => {}
        }
        let ask_now: bool = asked.is_none_or(|last| {
            return last.elapsed() >= RETIRE_ASK_EVERY;
        });
        assert!(
            began.elapsed() < SOCKET_RELEASE_PATIENCE,
            "something still answers at {} although the fixture ended its service and asked the service there to retire {asks} times",
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::address_text(address)
        );
        if ask_now {
            asked = Some(std::time::Instant::now());
            asks += 1;
            ask_to_retire(address);
        }
        std::thread::sleep(ADDRESS_LOOK_PAUSE);
    }
}

/// What:
///  Asks every commit service a control of this guest left running to retire,
///  whichever form its address has,
///  and waits up to the look interval until none answers,
///  failing with the address that still answers.
/// Why:
///  A service left by another control keeps that control's environment and claims this control's asks;
///  a long runtime folder gives its service an abstract name with no socket file to find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retireTheServicesOfTheGuest(runtimeFolders, instance);
/// ```
///
/// # Panics
/// When a service still answers after the look interval.
pub fn retire_the_services_of_this_guest(
    runtime_folders: &[PathBuf],
    _instance: &str,
) {
    let mut addresses: Vec<Bind> = Vec::new();
    for runtime in runtime_folders {
        let socket_dir: PathBuf =
            runtime.join(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY);
        let Ok(listing) = std::fs::read_dir(socket_dir.as_path()) else {
            continue;
        };
        for entry in listing.flatten() {
            if entry.path().extension().is_some_and(|found| {
                return found == "sock";
            }) {
                addresses.push(Bind::Path(entry.path()));
            }
        }
    }
    for address in &addresses {
        ask_to_retire(address);
    }
    let started: std::time::Instant = std::time::Instant::now();
    let bound: std::time::Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER;
    while started.elapsed() < bound
        && addresses.iter().any(|address| {
            return git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::the_address_is_there(address);
        })
    {
        std::thread::sleep(ADDRESS_LOOK_PAUSE);
    }
    let answering: Vec<String> = addresses
        .iter()
        .filter(|address| {
            return git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::the_address_is_there(address);
        })
        .map(|address| {
            return git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::address_text(address);
        })
        .collect();
    assert!(
        answering.is_empty(),
        "the commit services of this guest did not retire; still answering at {}",
        answering.join(", ")
    );
}
