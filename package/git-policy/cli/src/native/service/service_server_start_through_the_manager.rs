//! What:
//!  The enhancement of the base's own start:
//!  where this session has a service manager of its own,
//!  the worktree's server is started as a transient scope of that manager,
//!  so it gets a cgroup of its own and is neither killed with,
//!  nor charged to,
//!  the command that happened to start it.
//! Why:
//!  The base needs no manager at all (`service_server_start_by_the_wrapper.rs`),
//!  so everything here is added on top of it and never under it:
//!  a manager that is absent,
//!  slow,
//!  refusing,
//!  in error,
//!  or not this session's own leaves the base's plain start exactly as it was,
//!  within the bounds below,
//!  and says nothing a person has to act on.
//!  A manager is asked where there is one
//!  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:180`);
//!  what this file does is that enhancement and nothing more.
//!
//!  The shape is Bazel's (`src/main/tools/daemonize.cc`):
//!  `systemd-run --user --scope -- /bin/true` as a probe whose answer decides,
//!  then `systemd-run --user --scope -- <the base's own words>`,
//!  and the plain start in every other case.
//!  Nothing here writes a unit file and nothing asks for a reload:
//!  the scope is a transient unit,
//!  which the manager's own documentation
//!  (`/usr/share/man/man5/org.freedesktop.systemd1.5.gz` at systemd 262.2,
//!  `StartTransientUnit()`,
//!  lines 1486 to 1487)
//!  says "will be released as soon as it is not running or referenced anymore or the system is rebooted".
//!  That document does not say that nothing is written anywhere,
//!  and neither does this file.
//!  What it does say is that no unit file is written,
//!  because a transient unit is not one,
//!  and that no reload is asked for,
//!  because there is no file for a reload to read.
//!
//!  The gate is why a manager of another directory is never asked:
//!  `systemd-run --user` finds its manager through the session bus,
//!  so a bus that belongs to another directory is another session's manager,
//!  and asking it would put this run's service in the account's manager
//!  (issue 6293:
//!  a command given a runtime directory of its own must leave nothing in the account's manager).
//!  A manager that is busy re-reading its units answers late or not at all
//!  (systemd defers `Reload()`'s reply until the reload ends,
//!  `src/core/dbus-manager.c` in systemd at `92e51dd8a5`,
//!  and one reload on this machine took 139,770 ms),
//!  which is why the probe's bound is what a command pays at most:
//!  a probe that has not answered by then is a manager that is not there for this command.
//!
//!  A person reads nothing of this file:
//!  there is no message for a manager that is there,
//!  for one that is absent,
//!  for one that answers late,
//!  and for one that refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manager = managerOfThisSession(host); // undefined: the base starts the server
//! if (manager && probe(manager)) startThroughTheManager(manager, server) else spawnDetached(server);
//! ```

/// What:
///  `Path` is a borrowed file path,
///  and `PathBuf` owns one;
///  `OsString` is an owned argument a program receives as raw bytes;
///  `Duration` is a span of time,
///  `Instant` is a reading of a clock that only moves forward.
/// Why:
///  The gate compares paths it borrowed and hands back the one it found,
///  the two bounds are durations,
///  the probe and the scope's greeting are ended by instants,
///  and the manager's words are the same `OsString` arguments the base's own start uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs'; import { posix } from 'node:path';
/// ```
use std::ffi::OsString;
/// What:
///  `Child` is a program this command started and has not yet reaped.
/// Why:
///  The probe is such a child for the length of one `/bin/true`,
///  and a child the bound ended is handed to a thread of its own as this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  `ServerToStart` is the whole of what the base's start is handed,
///  `Detached` is one program started as a process that outlives the command,
///  `spawn` takes that program's number,
///  and `argument` and `text_argument` keep a path and a word apart.
/// Why:
///  The scope is the base's own words wrapped in the manager's,
///  so the words are read from the base and never respelled here,
///  and the manager's program is detached exactly as the base's server is
///  (its own session,
///  no standard input,
///  its output in the instance's log).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServerToStart } from './service_server_start_what_a_start_needs.js';
/// import { Detached, spawn, argument, textArgument } from './service_server_start_spawns_a_detached_process.js';
/// ```
use crate::service_server_start_spawns_a_detached_process::{
    Detached,
    argument,
    spawn,
    text_argument,
};
use crate::service_server_start_what_a_start_needs::ServerToStart;

/// What:
///  The manager's own client program,
///  as the account's session has it on `PATH`.
/// Why:
///  The wrapper asks the manager through the manager's own program,
///  never through a bus client of its own,
///  which is Bazel's shape and the one this branch kept
///  (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
///  `:180` to `:187`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM = 'systemd-run';
/// ```
const PROGRAM: &str = "systemd-run";

/// What:
///  The most a probe may take before the manager is treated as not there for this command.
/// Why:
///  It is the number Bazel adopted and the plan records,
///  and it is the most the enhancement's absence costs a first commit in a worktree:
///  nothing on any later one,
///  because a service that answers is never started again.
///  A manager re-reading its units answers after the reload,
///  which was measured at 139,770 ms on 2026-11-12,
///  and a commit may not pay that,
///  so a probe that outlasts this bound is a manager this command does without.
///  Measured on the service-manager container of this round on 2026-12-04:
///  `MEASUREMENT: PROBE`
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_WAIT = 2_000;
/// ```
pub(crate) const PROBE_WAIT: Duration = Duration::from_secs(2);

/// What:
///  The extra second a scope's own start is given beyond the base's own wait for a greeting.
/// Why:
///  The manager's call is between the server's word and the server's bind,
///  so a scope whose leader was reported is waited for one second longer than the base waits,
///  and a scope that makes nothing answer costs that one second and never a commit.
///  A scope that reported no leader at all is waited for nothing:
///  its server may still come up late,
///  and the base's own start binds first,
///  which the control below proves.
///  Measured on the service-manager container of this round on 2026-12-04:
///  `MEASUREMENT: SCOPE_EXTRA`
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_START_EXTRA = 1_000;
/// ```
pub(crate) const SCOPE_START_EXTRA: Duration = Duration::from_secs(1);

/// What:
///  The manager's program this command may ask,
///  or nothing when this session has no manager of its own to ask.
/// Why:
///  `systemd-run --user` finds its manager by the session bus,
///  so a bus that belongs to another directory is another session's manager:
///  asking it would put this run's service in the account's manager and its cgroup,
///  which is what a private runtime directory must never cause (issue 6293).
///  A folder this program fell back to (`~/.run`) is no session either:
///  no manager runs with it,
///  and asking would reach whatever bus the account happens to have.
///  A manager whose program is not on `PATH` is one this command cannot ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// managerOfThisSession(named, runtimeDir, busAddress) // undefined when the bus is not ours or systemd-run is not there
/// ```
pub(crate) fn manager_of_this_session(
    named_runtime_dir: Option<&Path>,
    runtime_dir: &Path,
    bus_address: Option<&str>,
) -> Option<PathBuf> {
    // What: no manager is asked until the change that follows decides for this session.
    // Why:  the control of this gate is red before that change, which is the state this file is committed in.
    let _unread: (Option<&Path>, &Path, Option<&str>) =
        (named_runtime_dir, runtime_dir, bus_address);
    return None;
}

/// What:
///  Whether the session bus this command inherited is the one inside `runtime_dir`.
/// Why:
///  The address is the fact:
///  the socket's directory is the runtime directory of the session it belongs to,
///  so `/run/user/1000/bus` is the bus of the session whose runtime directory is `/run/user/1000`.
///  An abstract address has no directory to check,
///  so it is never proven ours;
///  a list of addresses is read in order,
///  and the first one that names a path decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// busIsOurs(runtimeDir, address) // address.split(';').some((a) => a.startsWith('unix:path=') && dirname(path) === runtimeDir)
/// ```
pub(crate) fn bus_is_ours(
    runtime_dir: &Path,
    address: Option<&str>,
) -> bool {
    // What: nothing is proven ours until the change that follows reads the address.
    // Why:  the control of this gate is red before that change, which is the state this file is committed in.
    let _unread: (&Path, Option<&str>) = (runtime_dir, address);
    return false;
}

/// What:
///  The program of this name on `PATH`,
///  as this command has it.
/// Why:
///  The manager's client is found the way a person's shell finds it,
///  so a machine where `systemd-run` is not installed is a machine whose base start runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// findOnPath(name) // PATH.split(':').map((d) => join(d, name)).find(isFile)
/// ```
fn find_on_path(name: &str) -> Option<PathBuf> {
    // What: `var_os("PATH")` reads the search path as raw bytes, and `?` answers nothing when the command has none.
    // Why: a command with no search path has no program to find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = process.env.PATH; if (path === undefined) return undefined;
    // ```
    let path: OsString = std::env::var_os("PATH")?;
    // What: the loop reads one directory of the search path at a time.
    // Why: the manager's client may sit in any of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of path.split(':')) { ... }
    // ```
    for directory in std::env::split_paths(path.as_os_str()) {
        // What: `join(name)` builds the candidate's path in that directory.
        // Why: that is the program a shell would run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = join(directory, name);
        // ```
        let candidate: PathBuf = directory.join(name);
        // What: `is_file()` asks whether the candidate is a file, and the first one that is is this function's tail.
        // Why: a directory named like the program is not a program to start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (statSync(candidate).isFile()) return candidate;
        // ```
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    // What: `None` is the answer when no directory holds such a file.
    // Why: there is no manager's client to ask, so the base's start runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  Whether the manager answers at all within `PROBE_WAIT`.
/// Why:
///  This is Bazel's probe (`systemd-run --user --scope -- /bin/true`):
///  the manager's own program decides whether a scope can be made,
///  and a refusal,
///  a missing manager,
///  a bus that is not there
///  and a busy manager all answer the same way,
///  in time.
///  The probe is not detached:
///  it is a child of this command for the length of one `true`,
///  so its own exit status is what answers,
///  and a probe still running at the bound is ended and reaped by a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probe(program) // exit 0 before PROBE_WAIT
/// ```
pub(crate) fn probe(program: &Path) -> bool {
    // What: every manager is answered for until the change that follows runs the probe.
    // Why:  the controls of the probe's bound and of the scope are red before that change, which is the state this file is committed in.
    let _unprobed: &Path = program;
    return true;
}

/// What:
///  What is done with a child the bound of the probe ended,
///  on a thread of its own.
/// Why:
///  A child inside an uninterruptible read or write cannot be ended by a signal until that call returns,
///  and a wait for it on this path would wait for as long as that took.
///  So the ending and the reaping happen off the command's path,
///  which goes on without the child's answer.
///  A thread that waits for ever is the price of a child that cannot be ended;
///  it holds no lock and no descriptor of the command's,
///  and it dies with the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endAndReapOffThePath(child) { child.kill(); child.wait(); }
/// ```
fn end_and_reap_off_the_path(mut probe_child: Child) {
    // What: `kill()` asks the kernel to end the child, and the discard says the answer is not read.
    // Why: a child that is already gone answers an error, and that is the same state as an ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill();
    // ```
    let _ended: std::io::Result<()> = probe_child.kill();
    // What: `wait()` collects the child's end, so the kernel keeps no unwatched entry of it.
    // Why: a child nobody reaps is a zombie for the life of this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _reaped: std::io::Result<std::process::ExitStatus> = probe_child.wait();
}

/// What:
///  The probe,
///  with how a child the bound ended is dealt with given by the caller.
/// Why:
///  The control of this file hands in a way that never returns,
///  which is the state a probe child in an uninterruptible call is in,
///  and asserts that the probe still answers within its bound;
///  a wait on this path would fail it.
///  A fork the system refuses for lack of processes is no answer from the manager,
///  so the program is started through the retry that shortage rides out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeWith(program, endAndReap) // endAndReap runs on a thread of its own after the bound
/// ```
fn probe_with(
    program: &Path,
    end_and_reap: Box<dyn FnOnce(Child) + Send>,
) -> bool {
    // What: no probe is run, and no child is ended, until the change that follows asks the manager.
    // Why:  the control of a probe child that cannot be reaped is red before that change, which is the state this file is committed in.
    let _unasked: (&Path, Box<dyn FnOnce(Child) + Send>) = (program, end_and_reap);
    return false;
}

/// What:
///  Starts the server as a transient scope of the manager,
///  and gives the number the middle process reported for the manager's program when it reported one.
/// Why:
///  `systemd-run --user --scope -- <program> <words>` runs the command as its own child in the caller's
///  environment and returns when that command ends (`systemd-run(1)`),
///  so the base's detaching
///  (a session of its own,
///  no standard input,
///  one log) applies to `systemd-run`,
///  and the server runs inside the scope the manager made.
///  The words after `--` are the base's own,
///  so the service a manager starts is the service the base starts.
///  The number is evidence that a leader was reported and nothing else:
///  it is never signalled,
///  because a number read now and used seconds later is not proof of what it names by then;
///  the proof a scope's service is this worktree's is the note the service itself writes
///  (`service_server_pid_note_of_an_instance.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// start(program, server) // spawnDetached({ program, arguments: ['--user', '--scope', '--quiet', '--', server.program, ...server.arguments()], log: server.log() })
/// ```
pub(crate) fn start(
    program: &Path,
    server: &ServerToStart,
) -> std::io::Result<Option<i32>> {
    // What: the manager is asked for nothing until the change that follows writes its words.
    // Why:  the control of those words is red before that change, which is the state this file is committed in.
    let _unasked: (&Path, &ServerToStart) = (program, server);
    return Err(std::io::Error::other(
        "the manager's start comes in the change that follows",
    ));
}

/// Controls of the enhancement stay out of the release executable.
#[cfg(test)]
#[path = "service_server_start_through_the_manager_tests.rs"]
mod tests;
