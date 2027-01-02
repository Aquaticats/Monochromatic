//! What:
//!  The enhancement of the base's own start:
//!  where this session has a service manager of its own,
//!  the server is started as a transient scope of that manager,
//!  so it gets a cgroup of its own and is neither killed with,
//!  nor charged to,
//!  the command that happened to start it.
//! Why:
//!  The base needs no manager at all (`server_start_as_a_process_of_its_own.rs`),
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
//!  and asking it would put this run's server in the account's manager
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
//! const server = { program, arguments, log, manager: managerOfThisSession(named, runtimeDir, busAddress) };
//! const manager = managerThatAnswers(server);
//! if (manager) startThroughTheManager(manager, server) else startAsAProcessOfItsOwn(server);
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
///  the probe is ended by an instant,
///  and the manager's words are the same `OsString` arguments the base's own start uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs'; import { posix } from 'node:path';
/// ```
use std::ffi::OsString;
/// What:
///  `Path` and `PathBuf` are borrowed and owned file paths.
use std::path::{
    Path,
    PathBuf,
};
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
/// What:
///  `Duration` is a span of time and `Instant` is a reading of a clock that only moves forward.
use std::time::{
    Duration,
    Instant,
};

/// Import the retried start of a child.
/// What:
///     `RetryStart` adds `spawn_retrying` to a command:
///     a start the system refuses for lack of processes is tried again.
///     It stands in this library's folder of retried starts.
/// Why:
///     A refused fork is no answer from the manager,
///     so the probe rides the shortage out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnRetrying } from '../a_start_that_is_tried_again_and_output_that_outlives_the_command/start_retry.js';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// Import what a start is handed.
/// What:
///     `BackgroundServer` is the program,
///     its arguments,
///     its log and the manager's client program a caller may name.
/// Why:
///     The scope is the base's own words wrapped in the manager's,
///     so the words are read from this value and never respelled here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from './server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// Import the two ways of making one argument.
/// What:
///     `argument` makes a path into an argument,
///     and `text_argument` a written word.
/// Why:
///     The manager's own words come before the server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { argument, textArgument } from './server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::{
    argument,
    text_argument,
};
/// Import the plain start.
/// What:
///     `start_as_a_process_of_its_own` starts one program as a process that outlives the command.
/// Why:
///     The manager's client is detached exactly as the server itself is
///     (its own session,
///     no standard input,
///     its output in the server's log).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAsAProcessOfItsOwn } from './server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::start_as_a_process_of_its_own;

/// What:
///  The manager's own client program,
///  as the account's session has it on `PATH`.
/// Why:
///  The manager is asked through the manager's own program,
///  never through a bus client of this library,
///  which is Bazel's shape and the one the first caller kept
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
///  and it is the most the enhancement's absence costs one start:
///  a server that already answers is not started again,
///  so later commands pay nothing.
///  A manager re-reading its units answers after the reload,
///  which was measured at 139,770 ms on 2026-11-12
///  (`doc/planning/cli-git-commit-service-without-a-service-manager.md`,
///  on the branch this rebuild is surveyed from),
///  and the D-Bus client's own default is 25 s (`BUS_DEFAULT_TIMEOUT` in systemd's source),
///  so a command may not pay either,
///  and a probe that outlasts this bound is a manager this command does without.
///  Measured on 2026-12-04 in the user manager of this round's rented machine,
///  by `keep/manager-arms-in-the-guests-own-user-manager.sh`:
///  twenty probe runs answered in 6 to 7 ms,
///  and the control arm of one `/bin/true` took 1 ms.
///  Two seconds is 285 times the slowest of those probes and far below both numbers above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_WAIT = 2_000;
/// ```
pub const PROBE_WAIT: Duration = Duration::from_secs(2);

/// What:
///  The extra second a caller gives a start through the manager,
///  beyond its own wait for the server to answer.
/// Why:
///  The manager's call is between the server's word and the server's bind,
///  so a scope whose leader was reported is waited for one second longer than the plain start is,
///  and a scope that makes nothing answer costs that one second and never a failed command.
///  A scope that reported no leader at all is waited for nothing:
///  its server may still come up late,
///  and the base's own start binds first,
///  which the control of the start proves.
///  Measured on 2026-12-04 in that same user manager,
///  by twenty interleaved pairs:
///  a scope's start of `/bin/sleep 0.05` took 57 to 76 ms,
///  and the direct start beside it 52 to 53 ms,
///  so the manager's own cost was 17 ms at the median and 24 ms at its slowest.
///  One second is 42 times that slowest cost and 13 times the whole scoped start;
///  the first caller's own wait for its server is already 9.6 times the slowest of 52 cold starts
///  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_START_EXTRA = 1_000;
/// ```
pub const SCOPE_START_EXTRA: Duration = Duration::from_secs(1);

/// What:
///  The manager's program this command may ask,
///  or nothing when this session has no manager of its own to ask.
/// Why:
///  `systemd-run --user` finds its manager by the session bus,
///  so a bus that belongs to another directory is another session's manager:
///  asking it would put this run's server in the account's manager and its cgroup,
///  which is what a private runtime directory must never cause (issue 6293).
///  A folder a caller fell back to (`~/.run`) is no session either:
///  no manager runs with it,
///  and asking would reach whatever bus the account happens to have.
///  A manager whose program is not on `PATH` is one this command cannot ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// managerOfThisSession(named, runtimeDir, busAddress) // undefined when the bus is not ours or systemd-run is not there
/// ```
pub fn manager_of_this_session(
    named_runtime_dir: Option<&Path>,
    runtime_dir: &Path,
    bus_address: Option<&str>,
) -> Option<PathBuf> {
    // What: `named_runtime_dir?` takes the directory the environment named, and a function that returns nothing answers nothing when it is absent.
    // Why: a session that named no runtime directory has no bus of its own to find a manager by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = namedRuntimeDir; if (named === undefined) return undefined;
    // ```
    let named: &Path = named_runtime_dir?;
    // What: `named != runtime_dir` compares the directory the environment named with the one the start will use, and answers no manager when they differ.
    // Why: the fallback folder is no session, so a bus that sits in it would reach a manager this command does not belong to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named !== runtimeDir) return undefined;
    // ```
    if named != runtime_dir {
        return None;
    }
    // What: `bus_is_ours` asks whether the inherited bus resolves to a socket inside that directory.
    // Why: that is the one fact that says the manager is this session's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!busIsOurs(runtimeDir, busAddress)) return undefined;
    // ```
    if !bus_is_ours(runtime_dir, bus_address) {
        return None;
    }
    // What: `find_on_path` answers the manager's program, or nothing, and is this function's tail.
    // Why: without the program there is nothing to ask, and the base's start runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return findOnPath(PROGRAM);
    // ```
    return find_on_path(PROGRAM);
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
    // What: `let Some(spelled) = address else { }` reads the address, and the `else` answers "not ours" because nothing names a bus.
    // Why: a command with no bus address has no bus to find a manager by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spelled = address; if (spelled === undefined) return false;
    // ```
    let Some(spelled) = address else {
        return false;
    };
    // What: the loop reads one address of the `;`-separated list at a time, in the order the environment gave them.
    // Why: a session may name several addresses, and the first one that names a path is the fact this asks about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const one of spelled.split(';')) { ... }
    // ```
    for one in spelled.split(';') {
        // What: `strip_prefix("unix:path=")` reads the part of one address that names a file, and `continue` skips an address that names none.
        // Why: only a path can be compared with the runtime directory, and an abstract or a `runtime=yes` address is never proven ours.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = one.startsWith('unix:path=') ? one.slice('unix:path='.length) : undefined; if (rest === undefined) continue;
        // ```
        let Some(rest) = one.strip_prefix("unix:path=") else {
            continue;
        };
        // What: `split(',').next()` reads the socket's path and drops the options the address may carry after it (`guid` and the like), and `unwrap_or(rest)` keeps the whole text when there is no comma.
        // Why: the path is the fact, and an option after it is not part of a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = rest.split(',')[0] ?? rest;
        // ```
        let text: &str = rest.split(',').next().unwrap_or(rest);
        // What: `Path::new(text).parent()` reads the directory the socket sits in, and `continue` skips an address with no directory.
        // Why: an address at the file system's root has no directory to compare, so it is never this session's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = dirname(text); if (directory === undefined) continue;
        // ```
        let Some(directory) = Path::new(text).parent() else {
            continue;
        };
        // What: the first address that names a path decides, with `==` against the runtime directory, and is this function's tail.
        // Why: a second address of the list is only read when the first named none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return directory === runtimeDir;
        // ```
        return directory == runtime_dir;
    }
    // What: `false` is the answer when no address of the list named a path.
    // Why: an abstract-only bus is never proven to be this session's, so the base's start runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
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
///  The manager a start of this server may go through:
///  the one the caller named in `server.manager`,
///  when it answers the probe within its bound,
///  and nothing when the caller named none or the named one does not answer.
///  `Option<&Path>` is a borrowed path that may be absent,
///  which TypeScript writes `string | undefined`.
/// Why:
///  It is the one question a caller asks before `start_through_the_manager`:
///  a caller that gets nothing starts the server with `start_as_a_process_of_its_own`,
///  with no message,
///  which is the whole of "a manager is asked where there is one".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const managerThatAnswers = (server) => server.manager !== undefined && probe(server.manager) ? server.manager : undefined;
/// ```
pub fn manager_that_answers(server: &BackgroundServer) -> Option<&Path> {
    // What: `as_deref()` views the owned path that may be absent as a borrowed one, and `?` answers nothing when it is.
    // Why:  a caller that knows of no manager is answered at once and no program is started to ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = server.manager; if (manager === undefined) return undefined;
    // ```
    let manager: &Path = server.manager.as_deref()?;
    if !probe(manager) {
        return None;
    }
    // What: `Some(manager)` is the present answer of an `Option`, and is this function's tail.
    // Why:  the caller hands this path to `start_through_the_manager`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return manager;
    // ```
    return Some(manager);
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
    // What: `probe_with` is the probe with how an ended child is dealt with given by the caller, and the tail hands in the production one.
    // Why: a control hands in a way that never returns, which is the state a child in an uninterruptible call is in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return probeWith(program, endAndReapOffThePath);
    // ```
    return probe_with(program, Box::new(end_and_reap_off_the_path));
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
    // What: `Command::new(program)` is the manager's own client, and `mut` allows its words to be added before it starts.
    // Why: the probe is the manager's program and no client of this crate's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand(program);
    // ```
    let mut command: std::process::Command = std::process::Command::new(program);
    // What: `.args([...])` gives the manager's own words: `--user` for this account's manager, `--scope` for a transient scope, `--quiet` so a scope reports no line, `--` before the command, and `/bin/true` as the command.
    // Why: that is the probe Bazel runs, and `/bin/true` ends at once whether or not the scope can be made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['--user', '--scope', '--quiet', '--', '/bin/true']);
    // ```
    command
        .args(["--user", "--scope", "--quiet", "--", "/bin/true"])
        // What: the three streams are the null device.
        // Why: the probe's answer is its exit status, and nothing of the manager's own chatter belongs on this command's streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.stdin('ignore').stdout('ignore').stderr('ignore');
        // ```
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // What: `spawn_retrying` starts the child and takes it, and the `let Ok(...) else { }` answers "no manager" when the start itself fails.
    // Why: a start the system refused started nothing, so the base's start runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let child; try { child = spawnRetrying(command); } catch { return false; }
    // ```
    let Ok(mut child) = command.spawn_retrying() else {
        return false;
    };
    // What: `Instant::now() + PROBE_WAIT` is the moment the probe is over.
    // Why: a wait needs a moment it ends at, never a count of tries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + PROBE_WAIT;
    // ```
    let deadline: Instant = Instant::now() + PROBE_WAIT;
    // What: the loop waits for the child to end, or for the moment to pass.
    // Why: a probe that ends at once answers at once, and one that does not is waited for until its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // What: `try_wait()` asks whether the child has ended, and the match reads its three answers.
        // Why: an ended child's exit status is the manager's answer, and a child still running is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = child.tryWait();
        // ```
        match child.try_wait() {
            // What: `Ok(Some(status))` is an ended child, and `status.success()` is this function's tail for it.
            // Why: an exit status of zero is the manager's yes, and every other status is its no.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'ended': return status === 0;
            // ```
            Ok(Some(status)) => return status.success(),
            // What: `Ok(None)` past the deadline is a manager still thinking, so the child is handed to a thread that ends and reaps it, and the answer is "no manager".
            // Why: a signal cannot end a child inside an uninterruptible call, and waiting for such a child here would hold the command for as long as that took.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'running' && Date.now() >= deadline: thread(() => endAndReap(child)); return false;
            // ```
            Ok(None) if Instant::now() >= deadline => {
                std::thread::spawn(move || {
                    end_and_reap(child);
                });
                return false;
            }
            // What: `Ok(None)` before the deadline pauses a moment and asks again.
            // Why:  the event is the child's own exit. This library's bounded wait for a child (`wait_within`) ends the
            //       child on the thread that waits, which is what this probe must not do, so the pause stands. It is on the
            //       caller's own thread, it covers no work of its own, and the whole wait ends at `PROBE_WAIT` (2 s), which
            //       the control `a_probe_that_does_not_answer_in_time_is_no_manager` shows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'running': sleep(10); continue;
            // ```
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            // What: `Err(_unreadable)` is a child whose state cannot be read, and the answer is "no manager".
            // Why: nothing of the manager's answer is known then, and the base's start is what runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'error': return false;
            // ```
            Err(_unreadable) => return false,
        }
    }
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
///  the proof of which process a scope's server is belongs to the caller
///  (a caller reads a note its server writes,
///  as the first caller does in `service_server_pid_note_of_an_instance.rs`).
///  `program` is the manager's client,
///  as `manager_that_answers` handed it back.
///
/// # Errors
///
/// What `start_as_a_process_of_its_own` refuses:
/// the null device or the log cannot be opened,
/// the log is not a regular file,
/// a word holds a zero byte,
/// or the system refuses the pipe,
/// the fork or the wait for the middle process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startThroughTheManager(program, server) // startAsAProcessOfItsOwn({ program, arguments: ['--user', '--scope', '--quiet', '--', server.program, ...server.arguments], log: server.log })
/// ```
pub fn start_through_the_manager(
    program: &Path,
    server: &BackgroundServer,
) -> std::io::Result<Option<i32>> {
    // What: the list begins with the manager's own words and then the server's program.
    // Why: everything after `--` is the manager's command, and its first word is the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = [text('--user'), text('--scope'), text('--quiet'), text('--'), argument(server.program)];
    // ```
    let mut arguments: Vec<OsString> = vec![
        text_argument("--user"),
        text_argument("--scope"),
        text_argument("--quiet"),
        text_argument("--"),
        argument(server.program.as_path()),
    ];
    // What: `extend` adds the server's own arguments after its program, and `.iter().cloned()` hands over a copy of each.
    // Why: the scope's child is exactly the process the plain start would have started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(...server.arguments);
    // ```
    arguments.extend(server.arguments.iter().cloned());
    // What: a second `BackgroundServer` names the manager's client as the program, with all the words, and the server's
    //       log. `to_path_buf()` copies the borrowed path into an owned one, and `.clone()` copies the log's path.
    //       `start_as_a_process_of_its_own` starts it and takes the reported number, which is the tail.
    // Why: the manager's client outlives the command the way the server does, and its output goes where the server's does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startAsAProcessOfItsOwn({ program, arguments: words, log: server.log });
    // ```
    let client: BackgroundServer = BackgroundServer {
        program: program.to_path_buf(),
        arguments,
        log: server.log.clone(),
        manager: None,
    };
    return start_as_a_process_of_its_own(&client);
}

/// Controls of the enhancement stay out of the release executable.
#[cfg(test)]
#[path = "server_start_through_the_service_manager_tests.rs"]
mod tests;
