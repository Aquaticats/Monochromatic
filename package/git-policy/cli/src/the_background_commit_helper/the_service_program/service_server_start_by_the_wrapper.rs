//! What:
//!  Makes a worktree's commit service exist when nothing answers at its address:
//!  one command starts it,
//!  and every other command of the same worktree waits for the one that is starting it.
//! Why:
//!   Without a service manager the first command that needs the service starts it,
//!  and two commands that both find nothing must not both start one:
//!  the loser would exit on an address that is already bound,
//!  after writing its own log and paying its own start.
//!  The coordination is one exclusive publication,
//!  which the kernel grants to exactly one process:
//!  the starter marker is made whole in a private file and published with one `link`,
//!  so a command that reads it always reads a name and never half of one,
//!  and it names its owner by process birth identity,
//!  so a marker a killed command left is recognised as nobody's and taken over,
//!  and no lock is taken and no command ever waits on a lock.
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
//!  (`service_server_start_through_the_manager.rs`),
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

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::plain_file::read_plain_text;
/// `ClientFailure` is the failure a person reads for a start that sent no greeting.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::{
    current_birth_identity,
    process_birth_identity,
};
use crate::asking_the_commit_service_to_save_a_commit::service_client_listen_and_ask_to_retire::START_WAIT;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_worktree;
/// `ServiceHost` is what one command knows about this worktree's service,
/// and what a start is handed.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::naming_the_service_of_one_worktree::service_host_of_a_worktree::ServiceHost;
use crate::the_background_commit_helper::the_service_program::service_server_earlier_release_units::retire_the_earlier_release;
#[cfg(test)]
#[cfg(test)]
use crate::the_background_commit_helper::the_service_program::service_server_socket_binding::Bind;
#[cfg(test)]
use crate::the_background_commit_helper::the_service_program::service_server_start_greeting::waits_for_a_greeting;
use crate::the_background_commit_helper::the_service_program::service_server_start_greeting::{
    Waited,
    accepts,
    answered,
    waits_for_a_greeting_of,
};
use crate::the_background_commit_helper::the_service_program::service_server_start_spawns_a_detached_process::{
    Detached,
    spawn,
};
use crate::the_background_commit_helper::the_service_program::service_server_start_through_the_manager::{
    SCOPE_START_EXTRA,
    probe,
    start as start_through_the_manager,
};
use crate::the_background_commit_helper::the_service_program::service_server_start_what_a_start_needs::{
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
    return start_through_the_manager(program, server);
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
    crate::the_background_commit_helper::the_service_program::the_program_link_a_service_unit_runs::point_it_at_this_release(server);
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
    // What: Where this session has a manager of its own and it answers a probe within its bound, the server is started as a transient scope of that manager.
    // Why:  The scope gives the server a cgroup of its own, so a kill under memory pressure in the command's own cgroup cannot end it
    //       (`doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`), and every failure of the ask falls
    //       through to the base's own start below, once, with no message a person reads.
    if let Some(manager) = server.manager.as_deref()
        && probe(manager)
    {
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
                crate::the_background_commit_helper::the_service_program::service_ended_through_a_pinned_handle::end_the_service_the_note_names(
                    server.directory().as_path(),
                    server.instance.as_str(),
                );
        }
    }
    let deadline: Instant = Instant::now() + wait;
    let mut attempt: usize = 0;
    loop {
        let detached: Detached = Detached {
            program: server.program.clone(),
            arguments: server.arguments(),
            log: log.clone(),
        };
        let launched: Option<i32> = match spawn(&detached) {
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
) -> String {
    return format!(
        "the commit service of this worktree was started and sent no greeting within {} seconds, so this command was not \
         served. The program this command starts for the worktree's service is {}, and a program that cannot open the \
         files it needs to load never reaches its first line: a limit on open files is what refuses it. This command's \
         limit on open files is {}, which `ulimit -n` prints and raises when it is given another number. Its output is in \
         {}; if it says nothing, remove that file and the address beside it and run the command again",
        START_WAIT.as_secs(),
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
    let server: ServerToStart = host.server();
    return match start(&server) {
        StartAttempt::Greeted | StartAttempt::AnotherCommandStartsIt => Ok(()),
        StartAttempt::DidNotGreet(log) => Err(ClientFailure::CouldNotStart(not_greeted(
            server.program.as_path(),
            log.as_path(),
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

/// What:
///  How many detached starts one command makes when the service it started ends before it greets.
/// Why:
///   A second service killed in the same command is a state a third start does not change,
///  and a loop that started one for ever would be a command that never ends;
///  two cover a service killed while the replacement started,
///  which is what a service manager's restart used to do.
const STARTS_PER_COMMAND: usize = 2;
/// What:
///  The right of one command to start one worktree's service,
///  held as a file only the kernel can publish once,
///  whole.
/// Why:
///   The file's content names its owner by process birth identity,
///  so a marker whose owner is gone is nobody's,
///  and taking it needs no lock and no wait.
///  It is published complete and never written through its own name:
///  a marker that appears empty to a second command is one that command reads as nobody's,
///  and removes while the first is still starting.
///  It is also removed only by the command whose own text it holds,
///  for the same reason.
///
/// `take` gives nothing when another live command holds the marker,
///  and an error when the marker could not be created at all.
struct StarterMarker {
    /// The file to remove when this command's start is over.
    path: PathBuf,
    /// What:
    ///  The exact text this command published into it.
    /// Why:
    ///  The marker is removed only while it still holds this text,
    ///  so a start that ends never removes a marker another command holds.
    content: String,
}

/// Distinguishes the private files one process publishes markers through at the same instant.
static MARKER_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A name beside `path` that no other publication can have:
/// the marker's own name,
/// this process,
/// the clock and a counter.
fn a_private_name_beside(path: &Path) -> PathBuf {
    let unique: u64 = MARKER_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos: u128 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            return elapsed.as_nanos();
        })
        .unwrap_or(0);
    let name: String = format!(
        ".{}.{}.{nanos}.{unique}",
        path.file_name()
            .map(std::ffi::OsStr::to_string_lossy)
            .unwrap_or_default(),
        std::process::id()
    );
    return path.with_file_name(name);
}

/// What:
///  Makes the marker whole in a private file and publishes it under its own name with one `link`,
///  which the kernel grants to one process.
/// Why:
///   A reader then sees a marker that names its owner or no marker at all,
///  never a marker that names nobody because its owner has not written yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(private, content); link(private, path); rm(private) // AlreadyExists when another command holds the marker
/// ```
fn publish_a_whole_marker(
    path: &Path,
    content: &str,
    before_the_publish: &mut dyn FnMut(),
) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let private: PathBuf = a_private_name_beside(path);
    let written: std::io::Result<()> = (|| {
        let mut file: std::fs::File = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&private)?;
        return file.write_all(content.as_bytes());
    })();
    if let Err(error) = written {
        let _removed: std::io::Result<()> = std::fs::remove_file(&private);
        return Err(error);
    }
    // The call a control may hold a second command at, between the marker's making and its publication.
    before_the_publish();
    let linked: std::io::Result<()> = std::fs::hard_link(&private, path);
    let _removed: std::io::Result<()> = std::fs::remove_file(&private);
    return linked;
}

/// What one attempt to take a marker another command left ended in.
/// Why:
///  A marker that names nobody is taken away and the publication tried again;
///  one that names a live command is that command's,
/// and this one stops.
enum Taken {
    /// The marker named nobody,
    /// and it is gone now.
    NobodyIsNamed,
    /// The marker named a live command and was put back for it.
    ACommandIsNamed,
    /// The marker went between this command's look and its own move of it.
    ItWentAlready,
}

/// What:
///  Moves a marker away and asks,
///  of the file this command now holds alone,
///  whether it names a live command.
/// Why:
///   Asking about the path and then removing the path are two steps:
///  another command may have published its own whole marker between them,
///  and removing that one takes the right to start from a live command.
///  Renaming the marker away is the one step that says which file this command is asking about,
///  and a marker that turns out to name a live command is put back where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rename(path, grave) ?? return 'it went already'; if (alive(grave)) { link(grave, path); return 'a live command names it' } rm(grave); return 'nobody'
/// ```
fn take_away_a_marker_that_names_nobody(path: &Path) -> Taken {
    let grave: PathBuf = a_private_name_beside(path);
    if std::fs::rename(path, &grave).is_err() {
        return Taken::ItWentAlready;
    }
    if holder_is_alive(&grave) {
        // What: The marker this command moved names a live command, so it goes back where it was.
        // Why:  A publication that lands between the move and this restore means the path holds another command's whole marker
        //       by then, and that one names its own live owner: the moved marker is then dropped rather than taking its place.
        let _restored: std::io::Result<()> = std::fs::hard_link(&grave, path);
        let _removed: std::io::Result<()> = std::fs::remove_file(&grave);
        return Taken::ACommandIsNamed;
    }
    let _removed: std::io::Result<()> = std::fs::remove_file(&grave);
    return Taken::NobodyIsNamed;
}

impl StarterMarker {
    /// What:
    ///  Takes the marker,
    ///  or nothing when another live command holds it.
    /// Why:
    ///   Three rounds are enough for the takeover:
    ///  each one either publishes this command's marker or takes away a dead command's,
    ///  and a live one ends the attempt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(path) // { path } | undefined
    /// ```
    fn take(path: &Path) -> std::io::Result<Option<Self>> {
        return Self::take_seamed(path, &mut do_nothing);
    }

    /// `take` with a call where a control may let a second command act between one marker's making and its publication.
    fn take_seamed(
        path: &Path,
        before_the_publish: &mut dyn FnMut(),
    ) -> std::io::Result<Option<Self>> {
        // A platform that cannot name a process's birth cannot hold a marker another command may trust.
        let Ok(identity) = current_birth_identity() else {
            return Err(std::io::Error::other(
                "this platform cannot name a process's birth, so no starter marker can be trusted",
            ));
        };
        let content: String = format!("{} {identity}\n", std::process::id());
        for _round in 0..3 {
            match publish_a_whole_marker(path, content.as_str(), before_the_publish) {
                Ok(()) => {
                    return Ok(Some(Self {
                        path: path.to_path_buf(),
                        content,
                    }));
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                // A folder that is not there, or one this account may not write, is a start that cannot happen, never another
                // command's start.
                Err(refused) => return Err(refused),
            }
            match take_away_a_marker_that_names_nobody(path) {
                Taken::NobodyIsNamed | Taken::ItWentAlready => {}
                Taken::ACommandIsNamed => return Ok(None),
            }
        }
        return Ok(None);
    }
}

impl Drop for StarterMarker {
    fn drop(&mut self) {
        // What: The marker goes only while it still holds this command's own text.
        // Why:  Removed by its path alone, a finishing start removed the marker another command had published by then, and a
        //       third command then took that empty place: two starts beside one worktree.
        if matches!(read_plain_text(self.path.as_path()), Ok(current) if current == self.content) {
            let _removed: std::io::Result<()> = std::fs::remove_file(&self.path);
        }
    }
}

/// The call `take` makes between a marker's making and its publication:
/// none.
fn do_nothing() {}

/// What:
///  Whether the marker's owner is still a process with that birth identity.
/// Why:
///  A marker that cannot be read or parsed names nobody,
///  so it is nobody's and the next start takes it;
///  a marker that is a named pipe is no marker either,
///  and the read answers at once rather than waiting for a writer.
fn holder_is_alive(path: &Path) -> bool {
    let Some(text) = read_plain_text(path).ok() else {
        return false;
    };
    let Some((number, identity)) = text.trim_end().split_once(' ') else {
        return false;
    };
    let Ok(pid) = number.parse::<i64>() else {
        return false;
    };
    return matches!(process_birth_identity(pid), Ok(Some(held)) if held == identity);
}

/// Controls of the start stay out of the release executable.
#[cfg(test)]
#[path = "service_server_start_by_the_wrapper_tests.rs"]
mod tests;
