//! What:
//!  Makes a worktree's commit service exist when nothing answers at its address:
//!  one command starts it,
//!  and every other command of the same worktree waits for the one that is starting it.
//! Why:
//!   Without a service manager the first command that needs the service starts it,
//!  and two commands that both find nothing must not both start one:
//!  the loser would exit on an address that is already bound,
//!  after writing its own log and paying its own start.
//!  The right to start is one marker this folder keeps beside this file
//!  (`service_server_start_by_the_wrapper_the_marker.rs`):
//!  it is published whole and once,
//!  the command that holds it is the one that starts the service,
//!  and a marker a killed command left is recognised as nobody's and taken over.
//!  The address itself stays the ownership:
//!  a leaked marker costs a duplicated start and never two servers,
//!  because binding an address is one process's at a time,
//!  so only one bind succeeds.
//!  The wait for the greeting has its own bound,
//!  so a service that starts and dies is reported rather than waited for,
//!  and the three endings this file answers are turned into one command's own answer in one place
//!  (`start_the_server_of`),
//!  so every command that needs the service reports a start that sent no greeting the same way.
//!  Where this session has a service manager of its own,
//!  the server is started as a transient scope of it
//!  (`server_start_through_the_service_manager.rs` of the program library),
//!  and that is an enhancement of this base and never a condition of it:
//!  a manager that is absent,
//!  slow,
//!  refusing or in error costs a command nothing,
//!  and every failure of the ask falls through to the plain start below,
//!  once,
//!  with no message.
//!  The base is whole with no manager,
//!  which `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md` records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! start(server); // greeted | another-command-starts-it | did-not-greet(log)
//! ```

/// `ClientFailure` is the failure a person reads for a start that sent no greeting.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::START_WAIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_worktree;
/// `ServiceHost` is what one command knows about this worktree's service,
/// and what a start is handed.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_earlier_release_units::retire_the_earlier_release;
#[cfg(test)]
#[cfg(test)]
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// `StarterMarker` is the right to start this worktree's service,
/// held while this command starts it,
/// and `STARTS_PER_COMMAND` is how many starts one command makes.
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper_the_marker::{
    STARTS_PER_COMMAND,
    StarterMarker,
};
#[cfg(test)]
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::waits_for_a_greeting;
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::{
    Waited,
    accepts,
    answered,
    waits_for_a_greeting_of,
};
/// `BackgroundServer` is what the program library's start of a server is handed,
/// and `start_as_a_process_of_its_own` is its plain start,
/// which needs no service manager.
use monochromatic_starting_and_watching_programs::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::{
    BackgroundServer,
    start_as_a_process_of_its_own,
};
/// The enhancement of that start:
/// the manager that answers,
/// the start through it,
/// and the second its greeting is given beyond the plain start's.
use monochromatic_starting_and_watching_programs::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::{
    SCOPE_START_EXTRA,
    manager_that_answers,
    start_through_the_manager,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_what_a_start_needs::{
    ServerToStart,
    StartAttempt,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What one call to `start` came to.
/// What:
///  Starts the service unless it answers or another command is starting it.
/// Why:
///   A caller connects,
///  calls this when nothing accepted the connection,
///  and connects again:
///  each answer says which of those to do next,
///  and a marker that cannot be taken is not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// start(server) // greeted | another-command-starts-it | did-not-greet(log)
/// ```
pub fn start(server: &ServerToStart) -> StartAttempt {
    return start_within(server, START_WAIT);
}

/// What:
///  `start` waiting no longer than `wait` for a greeting.
/// Why:
///   A caller with a bound shorter than the commit's start wait gives it here,
///   so its own bound caps the start instead of being set after it,
///   and the whole of one start is this function:
///   the address asked first,
///   the folder made private,
///   the marker taken,
///   the note written and the server spawned,
///   each step and its reason written where it happens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startWithin(server, 2000) // the hand-over's own bound, not START_WAIT
/// ```
pub(crate) fn start_within(
    server: &ServerToStart,
    wait: Duration,
) -> StartAttempt {
    return start_seamed(server, wait, &mut ask_the_manager);
}

/// What:
///  The manager's own start,
///  as this start and a control hand it in:
///  the number the middle process reported for the manager's program,
///  when it reported one.
/// Why:
///  It is the one call the enhancement adds to the start,
///  and a control gives a scope that reports no number or starts its server late without a manager being installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// askTheManager(program, server) // the manager's start, or its refusal
/// ```
fn ask_the_manager(
    program: &Path,
    server: &ServerToStart,
) -> std::io::Result<Option<i32>> {
    return start_through_the_manager(program, &server.background_server());
}

/// What:
///  `start_within` with the manager's own start given by the caller.
/// Why:
///  A control hands in a scope that answers nothing,
///  one that reports no number and starts its server late,
///  and one whose service the worktree's own note proves,
///  so the ending and the fallback are the ones this file ships and never a stand-in of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startSeamed(server, wait, managerStart) // StartAttempt
/// ```
pub(crate) fn start_seamed(
    server: &ServerToStart,
    wait: Duration,
    manager_start: &mut dyn FnMut(&Path, &ServerToStart) -> std::io::Result<Option<i32>>,
) -> StartAttempt {
    // What: The per-user link a commit service unit's `ExecStart=` names is pointed at this release's program before
    //       anything asks a manager to start such a unit.
    // Why:  The units an earlier release left name that link and never a release, so that an upgrade writes no text a
    //       manager read (`service_instance.rs`'s `PROGRAM_LINK`, `doc/planning/git-wrapper-reload-remedy.md`), and the
    //       layer that pointed it on every start is deleted with the unit writer. A toolchain update then leaves the link
    //       naming the release folder it deleted, every start of that unit ends `status=203/EXEC` until its start limit,
    //       and the first commit that needed the service was refused after its ten-second wait
    //       (`doc/troubleshooting/git-wrapper-leftover-commit-service-unit-names-a-dangling-program-link.md`). The first
    //       connection below is what asks the manager to start that unit, so this is the last moment the link can be
    //       repaired, and a commit never fails, which is not a rule about running it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pointItAtThisRelease(server);
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::the_program_link_a_service_unit_runs::point_it_at_this_release(server);
    // What: What an earlier release left of this worktree goes before the address is looked at, and the socket unit that may hold it is stopped.
    // Why:  A loaded socket unit of an earlier release holds this address: the connect below would read it as another command's
    //       start, and this command would wait out its whole bound for a service that is the program an upgrade deleted.
    //       A machine where no earlier release left a file pays a few file questions and starts no child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retired = retireTheEarlierRelease(server);
    // ```
    let _retired: Vec<PathBuf> = retire_the_earlier_release(server);
    // What: Whether anything holds the address is asked before the greeting is: one connect costs the connect and no read.
    // Why:  A service that takes the connection and says nothing spends a second of `GREETING_READ`, and the caller waits for
    //       a service that is there either way.
    if accepts(&server.address) {
        return StartAttempt::AnotherCommandStartsIt;
    }
    if make_the_folder_private(server.directory().as_path()).is_err() {
        return StartAttempt::DidNotGreet(server.log());
    }
    let starter: StarterMarker = match StarterMarker::take(server.starter_marker().as_path()) {
        Ok(Some(taken)) => taken,
        Ok(None) => return StartAttempt::AnotherCommandStartsIt,
        Err(_refused) => return StartAttempt::DidNotGreet(server.log()),
    };
    let _held = starter;
    // What: The command that held the marker before this one may have made the service exist between the two looks.
    // Why:  A server started beside a live one cannot bind, so this command would spend its wait to learn what it can see now.
    if accepts(&server.address) {
        return StartAttempt::AnotherCommandStartsIt;
    }
    let log: PathBuf = server.log();
    // What: The note that names the worktree of this instance is written before a server is started.
    // Why:  The service reads the note to learn whose service it is; a service that finds none answers `Unmapped` and never
    //       asks whether its worktree is still there. A note that cannot be written only means the sweep of a removed
    //       worktree cannot tell these files apart, which the note's own writer logs and never fails a commit for.
    note_worktree(
        server.runtime_dir.as_path(),
        server.instance.as_str(),
        server.git_dir.as_path(),
    );
    // What: This start as the program library takes it: the program, the service's words, the log and the manager.
    // Why:  The question of the manager and the plain start below are both asked of this one value.
    let background: BackgroundServer = server.background_server();
    // What: Where this session has a manager of its own and it answers a probe within its bound, the server is started as a transient scope of that manager.
    // Why:  The scope gives the server a cgroup of its own, so a kill under memory pressure in the command's own cgroup cannot end it
    //       (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`), and every failure of the ask falls
    //       through to the base's own start below, once, with no message a person reads.
    if let Some(manager) = manager_that_answers(&background) {
        // What: The scope is asked for in the manager's own words, and a manager that refuses that ask made no scope.
        // Why:  `systemd-run` exits nonzero when it could not create the scope, and its exit status is the whole answer:
        //       a refusal here is "no enhancement" and never an error of the commit.
        let (scope_asked, leader): (bool, Option<i32>) = match manager_start(manager, server) {
            Ok(number) => (true, number),
            Err(_refused) => (false, None),
        };
        // What: A scope whose middle process reported a number is waited for the base's own wait plus `SCOPE_START_EXTRA`; one that reported none is waited for nothing.
        // Why:  The number is evidence that the manager's program is running, so the greeting has something to come from; a scope that reported none may
        //       still start a server, and the base's start is what must not be held back by it: a server that comes up later finds the address taken and exits
        //       with its reason in the log (`service_server_socket_binding.rs`).
        let greeted: bool = match leader {
            Some(_reported) => {
                let deadline: Instant = Instant::now() + wait + SCOPE_START_EXTRA;
                matches!(
                    waits_for_a_greeting_of(&server.address, deadline, None),
                    Waited::Greeted
                )
            }
            None => false,
        };
        if greeted {
            return StartAttempt::Greeted;
        }
        if scope_asked {
            // What: A service that answers is not ended, whatever the scope's wait came to.
            // Why:  One that greeted after the bound is a service other commands may be waiting on, and ending it takes their service away.
            if answered(&server.address) {
                return StartAttempt::Greeted;
            }
            // What: A scope that made nothing answer is ended through the note this worktree's service writes, and the base's start is what this command does instead.
            // Why:  The ending is round A3's own (`service_ended_through_a_pinned_handle.rs`) and no second one: the note's birth identity is what proves the
            //       process is this worktree's service, and the signal goes through a descriptor made for that process. The number the middle process
            //       reported names the manager's client and never the server, so it proves nothing about what to end; this command holds the starter marker
            //       from above, so no other command of this worktree is starting a service, and its own base start has not begun yet.
            let _ended: bool =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_ended_through_a_pinned_handle::end_the_service_the_note_names(
                    server.directory().as_path(),
                    server.instance.as_str(),
                );
        }
    }
    let deadline: Instant = Instant::now() + wait;
    let mut attempt: usize = 0;
    loop {
        // What: The library's plain start forks and runs the program it is handed, which here is this wrapper's own.
        // Why:  It is the one start the owner's answer of 2026-12-02 excepts from the rule that the wrapper never starts
        //       itself: the commit service is a mode of this program
        //       (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
        //       "Issue 6386: the commit server is the one exception to the rule on a program starting itself").
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const launched = startAsAProcessOfItsOwn(background);
        // ```
        let launched: Option<i32> = match start_as_a_process_of_its_own(&background) {
            Ok(number) => number,
            Err(_cannot_spawn) => return StartAttempt::DidNotGreet(log),
        };
        match waits_for_a_greeting_of(&server.address, deadline, launched) {
            Waited::Greeted => return StartAttempt::Greeted,
            // What: A start that did not greet, while the address still takes a connection, is a service that was already
            //       there and is leaving: the server this command started could not bind and exited, and the caller keeps
            //       waiting.
            // Why:  Failing here would fail a commit whose service is about to be free, and the caller's own ceiling bounds
            //       the wait.
            Waited::NotYet if accepts(&server.address) => {
                return StartAttempt::AnotherCommandStartsIt;
            }
            Waited::NotYet => return StartAttempt::DidNotGreet(log),
            Waited::Ended => {
                attempt += 1;
                if attempt >= STARTS_PER_COMMAND {
                    // What: Every start this command made ended before it greeted, so the start is reported.
                    // Why:  Nothing else can be starting this worktree's server: a command that is starting one holds the
                    //       marker, and one whose server came up holds the address, which is checked above. A third start
                    //       of a program that ended twice changes nothing, and a command that waited here would spend its
                    //       whole bound to learn what the two ends already said.
                    return StartAttempt::DidNotGreet(log);
                }
                // The service this command spawned is gone before it greeted: one more start, inside the same bound, and the
                //  caller keeps the deadline it started with.
            }
        }
    }
}

/// What:
///  The words for a start that sent no greeting,
///  which name the program this command starts for the worktree's service,
///  the number of open files this command gives it,
///  and the file the service's output went to.
/// Why:
///   A person whose command failed this way has one thing to read,
///  and a message that named nothing about the service is what sent them looking for a service that does not exist.
///  A program that cannot open the files it needs to load never reaches its first line,
///  so the words name the two facts that would refuse it:
///  the program this command starts,
///  which the person can run themselves,
///  and the limit on open files the service inherits from this command.
///  Removing the address beside the log is the remedy for a socket file a killed service left,
///  because a service binds over a stale file and refuses a directory.
///  The words name one command,
///  the shell's own `ulimit -n`,
///  which prints the limit they give a number for and raises that limit when it is given another,
///  and no command of this program's,
///  because every command that needs a service reports the one start the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notGreeted({ program: '/usr/local/bin/git', log: '/run/user/1000/monochromatic-git-policy-cli/3f9a.log' })
/// // 'the commit service was started and sent no greeting within 10 seconds, so this command was not served. ...'
/// ```
fn not_greeted(
    program: &Path,
    log: &Path,
    wait: Duration,
) -> String {
    return format!(
        "the commit service of this worktree was started and sent no greeting within {} seconds, so this command was not \
         served. The program this command starts for the worktree's service is {}, and a program that cannot open the \
         files it needs to load never reaches its first line: a limit on open files is what refuses it. This command's \
         limit on open files is {}, which `ulimit -n` prints and raises when it is given another number. Its output is in \
         {}; if it says nothing, remove that file and the address beside it and run the command again",
        wait.as_secs_f64(),
        program.display(),
        // What: `getrlimit` reads the two bounds this process holds on one resource, and `.current` is the soft one, which
        //       is the bound a new open is refused by; `None` there means the account sets no bound at all, and `unlimited`
        //       is the word a person reads then.
        // Why:  the service this command starts inherits this bound, so it is the number a person would have to raise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = process.getrlimit('nofile').soft ?? 'unlimited';
        // ```
        match rustix::process::getrlimit(rustix::process::Resource::Nofile).current {
            Some(number) => number.to_string(),
            None => String::from("unlimited"),
        },
        log.display()
    );
}

/// What:
///  Starts the server of the service host a route handed back,
///  and reports a start that does not greet,
///  naming the program this command starts for the worktree's service,
///  the limit on open files this command holds and the file its output went to.
/// Why:
///   Two of the start's three endings mean the service is there and none of them is the command's failure,
///  and the third is the one failure a person reads,
///  so the step every command that needs this worktree's service asks for is this one,
///  and it names the host a route gave rather than five separate facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (start(host.server())) { case 'greeted': case 'another-command-starts-it': return; case 'did-not-greet': throw couldNotStart({ program: host.server().program, log }) }
/// ```
pub(crate) fn start_the_server_of(host: &ServiceHost) -> Result<(), ClientFailure> {
    return start_the_server_within(host, START_WAIT);
}

/// What:
///  Start the service of this worktree with the caller's wait for the greeting.
/// Why:
///  A wake after a durable handover has its own wait.
///  Replacing an earlier release uses the same starter and marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return startWithin(host.server(), wait);
/// ```
pub(super) fn start_the_server_within(
    host: &ServiceHost,
    wait: Duration,
) -> Result<(), ClientFailure> {
    let server: ServerToStart = host.server();
    return match start_within(&server, wait) {
        StartAttempt::Greeted | StartAttempt::AnotherCommandStartsIt => Ok(()),
        StartAttempt::DidNotGreet(log) => Err(ClientFailure::CouldNotStart(not_greeted(
            server.program.as_path(),
            log.as_path(),
            wait,
        ))),
    };
}

/// What:
///  The folder the address and the marker live in is made,
///  private to this account.
/// Why:
///  A marker cannot be created in a folder that is not there,
///  and a start that could not even take its marker must not be reported as another command's start.
///  A folder this program makes is 0700,
///  and one that was there is set to 0700 as well:
///  the socket beside it carries a review credential and the log beside it can name branches and paths.
///
/// # Errors
///
/// The folder could not be made private.
fn make_the_folder_private(folder: &Path) -> std::io::Result<()> {
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all(folder)?;
    return crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::protect_path(
        folder,
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::PRIVATE_DIRECTORY_MODE,
    );
}

/// Controls of the start stay out of the release executable.
#[cfg(test)]
#[path = "service_server_start_by_the_wrapper_tests.rs"]
mod tests;
