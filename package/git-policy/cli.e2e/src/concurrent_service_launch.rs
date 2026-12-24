//! What:
//!  Argument,
//!  environment and process construction for one launched scenario service.
//! Why:
//!  The TypeScript fixture starts the wrapper in service mode with six option pairs,
//!  captures its standard error and arms a fault variable;
//!  Rust uses the shared program supervisor for the start,
//!  output capture and process pin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { spawnService } from './service-launch-fixture.ts';
//! ```

/// Import the scenario service configuration and constants.
/// What:
///     `ScenarioServiceConfig` holds the wrapper,
/// Git path and complete environment,
///     and `SERVICE_MODE_WORDS` and `FAULT_VARIABLE` name the shipped service mode and fault switch.
/// Why:
///     One spawn builds its arguments and environment from those values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAULT_VARIABLE, SERVICE_MODE_WORDS } from './service-launch-fixture.ts';
/// ```
use crate::concurrent_service_model::{
    FAULT_VARIABLE,
    SERVICE_MODE_WORDS,
    ScenarioServiceConfig,
};

/// Import the shared process output capture.
/// What:
///     `Capture` keeps a child's streams in two anonymous files so the parent can snapshot stderr at any time.
/// Why:
///     The service log must be readable while the process runs and after it exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // child.stderr piped into an accumulating string
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;

/// Import the shared start retry and child adoption.
/// What:
///     `spawn_retrying_without_blocking` retries a start refused for lack of processes,
///     and `adopt` takes ownership of the started child so it is awaited and reaped safely.
/// Why:
///     Program control goes through the shared supervisor rather than a bare blocking wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(program, args, options);
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::spawn_retrying_without_blocking;
/// What:
///  `OwnedChild` is a running child together with the pidfd that says when it exits,
///  so the start's result owns the child and can await it.
///  Its sibling `adopt` below wraps a freshly started child into that owner.
///  The crate is the repository's one process supervisor.
/// Why:
///  `spawn_service` below starts the service through the shared supervisor and keeps its child as an owned value,
///  so it is awaited and reaped safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owned: ChildProcess = child;
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::OwnedChild;
/// What:
///  `adopt` takes ownership of an already started child and gives back the `OwnedChild`
///  that awaits and reaps it.
///  Its sibling `adopt_with` in the same module injects a failure after the start for the invariant's controls.
/// Why:
///  once the service start succeeds,
///  the child must belong to one owner so no later step reports a failed start the retry could repeat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owned = adopt(child);
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;

/// Import the shared process identity and pidfd signalling types.
/// What:
///     `MemberRead` reads a process record and `PinnedMember` holds a pidfd for one proven process.
/// Why:
///     A pin taken at the start lets later stall,
/// resume,
/// term and kill calls reach this child and never a reused process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pin = pinAtStart(child.pid);
/// ```
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    MemberRead,
    member_read,
};
/// What:
///  `Pinned` says what pinning a process number proved:
///  `Held` with its pidfd,
///  `Gone` or `Unproven`,
///  and `PinnedMember` is the pidfd plus the proven process behind it,
///  through which a later signal reaches exactly that process.
///  Its sibling `MemberRead` above reads one process record to prove identity.
/// Why:
///  `pin_started_process` below answers `Pinned` for the started service child,
///  and `PinnedMember` is what a proven pin hands on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pin = pinAtStart(child.pid);
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    Pinned,
    PinnedMember,
};

/// Import the owned environment map type.
/// What:
///     `BTreeMap<String, String>` is the sorted map of complete child variables.
/// Why:
///     A fault adds or replaces one variable in a cloned map without touching the caller's map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = fault === undefined ? process.env : { ...process.env, [FAULT_VARIABLE]: fault };
/// ```
use std::collections::BTreeMap;

/// Import standard process construction and standard streams.
/// What:
///     `Command` holds the program and arguments,
///     and `Stdio::null` discards unused streams.
/// Why:
///     Standard input and output are ignored while standard error is captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { stdio: ['ignore', 'ignore', 'pipe'] });
/// ```
use std::process::{
    Command,
    Stdio,
};

/// Import a borrowed path view and an owned path buffer.
/// What:
///     `Path` borrows a path (siblings `PathBuf` owns and `String` is UTF-8 text).
/// Why:
///     The argument builder borrows journal,
/// Git and socket paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnService({ socket, journal, instance, fault })
/// ```
use std::path::Path;

/// Import shared reference counting for the capture kept with the spawned process.
/// What:
///     `Arc<Capture>` shares one capture between the process record and the waiter.
/// Why:
///     The log reader snapshots stderr while the supervisor owns and reaps the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // one child.stderr listener appends to the service log
/// ```
use std::sync::Arc;

/// What:
///  The complete argument vector after the wrapper executable path.
/// Why:
///  The fixture passes three mode words then six option words in a fixed order,
///  and controls compare the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...SERVICE_MODE_WORDS, '--journal', journal, '--git', git, '--path', socket, '--instance', instance]
/// ```
pub fn service_arguments(
    journal: &Path,
    git: &Path,
    socket: &Path,
    instance: &str,
) -> Vec<String> {
    let mut arguments: Vec<String> = Vec::new();
    for word in SERVICE_MODE_WORDS {
        arguments.push((*word).to_owned());
    }
    for (flag, value) in [
        ("--journal", journal.to_string_lossy().into_owned()),
        ("--git", git.to_string_lossy().into_owned()),
        ("--path", socket.to_string_lossy().into_owned()),
        ("--instance", instance.to_owned()),
    ] {
        arguments.push(flag.to_owned());
        arguments.push(value);
    }
    return arguments;
}

/// What:
///  A complete child environment with the armed fault variable when one is given.
/// Why:
///  With no fault the TypeScript fixture passes its inherited environment unchanged;
///  with a fault it sets the fault variable and keeps every other entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fault === undefined ? { ...env } : { ...env, [FAULT_VARIABLE]: fault }
/// ```
pub fn service_environment(
    environment: &BTreeMap<String, String>,
    fault: Option<&str>,
) -> BTreeMap<String, String> {
    let mut complete: BTreeMap<String, String> = environment.clone();
    if let Some(point) = fault {
        complete.insert(FAULT_VARIABLE.to_owned(), point.to_owned());
    }
    return complete;
}

/// What:
///  Pin the just-started child by its process record and pidfd.
/// Why:
///  Every later signal must reach this child and never a process that reused its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(child.pid, 'SIGSTOP');
/// ```
fn pin_started_process(pid: u32) -> Pinned {
    // What: `i32::try_from(pid)` converts the unsigned process number to the signed type `/proc` reads.
    // Why:  A number that does not fit no process record and nothing is pinned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = Number(pid);
    // ```
    let raw: i32 = match i32::try_from(pid) {
        Ok(value) => value,
        Err(_) => return Pinned::Unproven,
    };
    let member = match member_read(raw) {
        MemberRead::Found {
            member,
            ..
        } => member,
        // What: `MemberRead::Gone` and `MemberRead::Unreadable` both give `Pinned::Unproven`.
        // Why:  Neither answer proves which process the number names, so no signal may be sent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'unproven' };
        // ```
        _ => return Pinned::Unproven,
    };
    // What: `PinnedMember::open(&member)` borrows the tree member and returns a held pin or its reason.
    // Why:  The pin reads the start time around pidfd creation and signals only that proven process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return PinnedMember.open(member);
    // ```
    return PinnedMember::open(&member);
}

/// What:
///  One launched service process with its capture,
///  pin and owning await handle.
/// Why:
///  The service record and its background exit task need these values together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Started = { child: ChildProcess; log: string; ended: Promise<void> };
/// ```
pub(crate) struct StartedService {
    /// The child's process number.
    pub pid: u32,
    /// The pidfd pin that reaches this child for good.
    pub pin: Pinned,
    /// The anonymous-file capture of standard error.
    pub capture: Arc<Capture>,
    /// The owned child the background exit task waits for and reaps.
    pub child: OwnedChild,
}

/// What:
///  Start one service process with the shared supervisor and capture its standard error.
/// Why:
///  Each bind,
///  restart and recovery starts a fresh process with the socket,
///  journal,
///  instance and fault of the scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawnService({ socket, journal, instance, fault });
/// ```
///
/// # Errors
///  Returns a message when the capture files cannot be made or the program cannot be started.
pub(crate) async fn spawn_service(
    config: &ScenarioServiceConfig,
    socket: &Path,
    journal: &Path,
    instance: &str,
    fault: Option<&str>,
) -> Result<StartedService, String> {
    let capture: Arc<Capture> = match Capture::new() {
        Ok(created) => Arc::new(created),
        Err(error) => return Err(format!("cannot capture the service log: {error}")),
    };
    // What: `capture.stdio()` creates two new standard streams from the anonymous output files.
    // Why:  The child writes standard error into the capture while standard output is discarded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [_, stderr] = capture.stdio();
    // ```
    let (_, standard_error) = match capture.stdio() {
        Ok(streams) => streams,
        Err(error) => return Err(format!("cannot open the service log streams: {error}")),
    };
    let mut command: Command = Command::new(&config.wrapper_binary);
    // What: `command.args` appends each argument without invoking a shell.
    // Why:  The launch helper receives a literal vector and no untrusted shell text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(program, args, { stdio: ['ignore', 'ignore', 'pipe'], env });
    // ```
    let arguments: Vec<String> = service_arguments(journal, &config.git_path, socket, instance);
    command.args(&arguments);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(standard_error)
        .env_clear();
    let environment: BTreeMap<String, String> = service_environment(&config.environment, fault);
    for (name, value) in &environment {
        command.env(name, value);
    }
    // What: `spawn_retrying_without_blocking(&mut command).await` returns the started standard-library child.
    // Why:  The shared supervisor retries a refused start and leaves the child owned here once started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = spawn(program, args, options);
    // ```
    let child = match spawn_retrying_without_blocking(&mut command).await {
        Ok(started) => started,
        Err(error) => {
            return Err(format!(
                "cannot start the service {}: {error}",
                config.wrapper_binary.display()
            ));
        }
    };
    let pid: u32 = child.id();
    let pin: Pinned = pin_started_process(pid);
    // What: `adopt(child)` wraps the standard-library child in the shared owner that awaits it through a pidfd.
    // Why:  The background task waits and reaps the child without blocking a thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = waitForExit(child);
    // ```
    let owned: OwnedChild = adopt(child);
    // What: `StartedService` moves the process id, pidfd pin, capture and owned child into one record.
    // Why:  Returning all four values keeps the process ownership explicit for the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pid: started.pid, logCapture: capture, child: ended };
    // ```
    return Ok(StartedService {
        pid,
        pin,
        capture,
        child: owned,
    });
}
