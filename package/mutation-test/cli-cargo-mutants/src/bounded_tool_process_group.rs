//! What:
//!  Process-group end and fixture-reaper support for programs run in fixtures.
//!  A reaper child keeps the live group numbers and kills every remaining group when its input closes.
//! Why:
//!  A fixture program that outlives the test process or starts a background helper
//!  must not keep running after the leader ends or the test process is killed with `SIGKILL`.
//!  The TypeScript fixtures use `killGroup`,
//!  `watchGroup` and a detached Node reaper,
//!  and the port keeps that contract without a Node script.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { killGroup, watchGroup, unwatchGroup } from './fixture-process-group.ts';
//! ```

/// Import the standard input reader for the reaper child.
use std::io::BufRead;
/// Import line writing for the reaper's standard input.
use std::io::Write;
/// Import path types for locating the reaper executable.
use std::path::{
    Path,
    PathBuf,
};
/// Import process start and stdin ownership for the reaper.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the Unix process-group method for the reaper child.
use std::os::unix::process::CommandExt;
/// Import the global cell and lock for the one reaper.
use std::sync::{
    Mutex,
    MutexGuard,
    OnceLock,
};
/// Import the set of watched groups for the reaper loop.
use std::collections::HashSet;
/// Import process ids,
/// signals and process-group signals.
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
};
/// Import the missing-process error number.
use rustix::io::Errno;
/// Import structured diagnostics for a reaper that cannot run.
use tracing::warn;

/// What:
///  Environment variable naming the reaper executable for callers that need to choose it.
/// Why:
///  Tests and owners can point the library at a reaper without relying on sibling discovery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.BOUNDED_TOOL_REAPER_PROGRAM;
/// ```
const REAPER_PROGRAM_VARIABLE: &str = "BOUNDED_TOOL_REAPER_PROGRAM";

/// What:
///  The name of the helper binary that carries the reaper mode.
/// Why:
///  Discovery looks for the native fixture helper beside test executables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureHelper = 'bounded_tool_fixture';
/// ```
const REAPER_PROGRAM_NAME: &str = "bounded_tool_fixture";

/// What:
///  One started reaper process and whether a start was already tried and failed.
/// Why:
///  One reaper per process serves every watched group,
///  and a host that refused the start is named once instead of on every group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watchers = new Map<'reaper', ChildProcess>();
/// ```
struct ReaperState {
    /// The running reaper child while its pipe stays open.
    child: Option<Child>,
    /// Whether the one start attempt failed.
    failed: bool,
}

/// What:
///  The process-wide reaper state,
///  built on first use.
/// Why:
///  A fixture program may watch groups before any test finishes,
///  and the reaper outlives the test process until its pipe closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watchers = new Map();
/// ```
static REAPER: OnceLock<Mutex<ReaperState>> = OnceLock::new();

/// What:
///  Locks the reaper state,
///  recovering the value after a poisoned lock.
/// Why:
///  A panicking test must not turn every later group watch into a second panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchers.get('reaper');
/// ```
fn reaper_state() -> MutexGuard<'static, ReaperState> {
    let state: &'static Mutex<ReaperState> = REAPER.get_or_init(|| {
        return Mutex::new(ReaperState {
            child: None,
            failed: false,
        });
    });
    return match state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// What:
///  Finds the executable that can run the reaper mode.
/// Why:
///  The helper is the current executable in the helper binary,
///  a sibling of the test binary under Cargo,
///  or named by an explicit environment override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new URL('fixture-reaper.ts', import.meta.url).pathname;
/// ```
fn reaper_program() -> Option<PathBuf> {
    if let Some(overridden) = std::env::var_os(REAPER_PROGRAM_VARIABLE) {
        return Some(PathBuf::from(overridden));
    }
    let current: PathBuf = std::env::current_exe().ok()?;
    if current.file_name().and_then(|name| {
        return name.to_str();
    }) == Some(REAPER_PROGRAM_NAME)
    {
        return Some(current);
    }
    let parent: &Path = current.parent()?;
    let candidates: [PathBuf; 3] = [
        parent.join(REAPER_PROGRAM_NAME),
        parent
            .parent()
            .map(|folder| {
                return folder.join(REAPER_PROGRAM_NAME);
            })
            .unwrap_or_else(|| {
                return parent.join(REAPER_PROGRAM_NAME);
            }),
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("debug")
            .join(REAPER_PROGRAM_NAME),
    ];
    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    return None;
}

/// What:
///  Starts one detached reaper child with a pipe for `add` and `remove` lines.
/// Why:
///  The reaper must sit outside the test process's group so a signal to that group
///  cannot end it before it kills its live groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(process.execPath, ['fixture-reaper.ts'], { detached: true, stdio: ['pipe', 'inherit', 'inherit'] });
/// ```
fn spawn_reaper(program: &Path) -> std::io::Result<Child> {
    let mut command: Command = Command::new(program);
    command
        .arg("reaper")
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    let _grouped: &mut Command = command.process_group(0);
    return command.spawn();
}

/// What:
///  Starts the one reaper when it is needed,
///  logging a refusal once with the ways to raise the limit.
/// Why:
///  A host at its process limit can refuse the reaper;
///  fixture groups are still killed when their program ends,
///  and the diagnostic explains the one missing protection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reaper.once('error', (error) => console.error(`The fixture watcher could not run: ${String(error)}`));
/// ```
fn ensure_reaper(state: &mut ReaperState) {
    if state.child.is_some() || state.failed {
        return;
    }
    let program: PathBuf = match reaper_program() {
        Some(found) => found,
        None => {
            state.failed = true;
            warn!(
                tag = "boundedToolReaper",
                message = "The fixture watcher could not run, so fixture programs are not killed if this process is: no bounded_tool_fixture executable was found."
            );
            return;
        }
    };
    match spawn_reaper(program.as_path()) {
        Ok(child) => {
            state.child = Some(child);
        }
        Err(error) => {
            state.failed = true;
            let hint: &str = if crate::claim_identity_process_limits::mentions_process_limit(
                error.to_string().as_str(),
            ) {
                " The process limit was reached: raise the limit (systemd TasksMax=) or lower the number of test files that run at once."
            } else {
                ""
            };
            warn!(
                tag = "boundedToolReaper",
                message = format!(
                    "The fixture watcher could not run, so fixture programs are not killed if this process is: {error}.{hint}"
                )
                .as_str()
            );
        }
    }
}

/// What:
///  Sends one line to the reaper,
///  starting it on first use.
/// Why:
///  A group is added when a program starts and removed when its leader and group are ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reaper.stdin?.write(`${line}\n`);
/// ```
fn tell_reaper(line: &str) {
    let mut state: MutexGuard<'static, ReaperState> = reaper_state();
    ensure_reaper(&mut state);
    let mut pipe_failed: Option<String> = None;
    if let Some(child) = state.child.as_mut()
        && let Some(stdin) = child.stdin.as_mut()
        && let Err(error) = writeln!(stdin, "{line}")
    {
        pipe_failed = Some(error.to_string());
    }
    if let Some(message) = pipe_failed {
        warn!(
            tag = "boundedToolReaper",
            message = format!("The fixture watcher's pipe failed: {message}").as_str()
        );
    }
}

/// What:
///  Kills every process in one process group with `SIGKILL`.
///  Returns true when a group was there,
///  false when it had already ended.
/// Why:
///  A group that is already gone is the wanted state;
///  other refusals are logged and still reported false to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(-group, 'SIGKILL'); return true; } catch (error) { ... return false; }
/// ```
pub fn kill_group(group: u32) -> bool {
    let raw: i32 = match i32::try_from(group) {
        Ok(value) => value,
        Err(_) => return false,
    };
    let Some(pid) = Pid::from_raw(raw) else {
        return false;
    };
    match kill_process_group(pid, Signal::KILL) {
        Ok(()) => return true,
        Err(Errno::SRCH) => return false,
        Err(error) => {
            warn!(
                tag = "boundedToolReaper",
                message = format!("Could not kill process group {group}: {error}").as_str()
            );
            return false;
        }
    }
}

/// What:
///  Registers one process group with the reaper.
/// Why:
///  If the test process is killed without warning,
///  the reaper kills the group when the test process's pipe closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tellReaper(`add ${group}`);
/// ```
pub fn watch_group(group: u32) {
    tell_reaper(format!("add {group}").as_str());
}

/// What:
///  Retires one ended process group from the reaper.
/// Why:
///  A later reaper sweep must not signal a number that a new process may have reused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tellReaper(`remove ${group}`);
/// ```
pub fn unwatch_group(group: u32) {
    tell_reaper(format!("remove {group}").as_str());
}

/// What:
///  The reaper child's body:
///  reads `add <id>` and `remove <id>` until its input closes,
///  then kills every live group.
/// Why:
///  The kernel closes the pipe however the test process dies,
///  so cleanup needs no handler in that process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for await (const line of lines) { add or remove } for (const g of live) killGroup(g);
/// ```
pub fn run_reaper_from_stdin() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut live: HashSet<u32> = HashSet::<u32>::new();
    for line in stdin.lock().lines() {
        let text: String = match line {
            Ok(value) => value,
            Err(_) => break,
        };
        let mut parts = text.split_whitespace();
        let word: Option<&str> = parts.next();
        let number_text: Option<&str> = parts.next();
        let parsed_number: Option<u32> = number_text.and_then(|candidate| {
            return candidate.parse::<u32>().ok();
        });
        let number: u32 = match parsed_number {
            Some(value) => value,
            None => continue,
        };
        match word {
            Some("add") => {
                let _inserted: bool = live.insert(number);
            }
            Some("remove") => {
                let _removed: bool = live.remove(&number);
            }
            _ => {}
        }
    }
    for group in live {
        let _killed: bool = kill_group(group);
    }
    return Ok(());
}
