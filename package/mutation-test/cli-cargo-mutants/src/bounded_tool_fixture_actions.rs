//! What:
//!  Executors for the inert helper modes of `bounded_tool_fixture`.
//!  They write chosen bytes,
//!  spawn a sleeping descendant,
//!  write fixture artifacts,
//!  ignore `SIGTERM` for the stuck-child control and run one fixture call as an owner.
//! Why:
//!  The binary only parses modes with clap and dispatches here,
//!  keeping each file small while tests reach real process behavior without a shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runMode(mode) { ... }
//! ```

/// Import the fixture directory and runner under test.
use crate::bounded_tool_fixture_directory::BoundedToolFixture;
/// Import the reaper child loop.
use crate::bounded_tool_process_group::run_reaper_from_stdin;
/// Import the fixture runner and its owned request record.
use crate::bounded_tool_run_fixture::{
    FixtureProgramRequest,
    run_in_fixture,
};
/// Import the signal type for self-signalling.
use rustix::process::Signal;
/// Import owned arguments for fixture calls.
use std::ffi::OsString;
/// Import filesystem calls for fixture artifacts and pid files.
use std::fs;
/// Import standard streams for exact writes and stdin reads.
use std::io::{
    Read,
    Write,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process spawning for descendant modes.
use std::process::Command;
/// Import thread sleep and durations.
use std::thread;
/// Import the duration type of the stalled-child and ceiling modes.
use std::time::Duration;

// What: The C library's `signal` function for the stuck-child mode that ignores `SIGTERM`.
// Why:  The standard library exposes no signal disposition call and the helper needs one inert mode.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', () => {});
// ```
unsafe extern "C" {
    /// Set one signal disposition and return the previous value.
    fn signal(
        signal_number: i32,
        handler: usize,
    ) -> usize;
}

/// What:
///  Writes bytes to standard output and flushes them.
/// Why:
///  `process::exit` skips buffered flushes,
///  so each mode flushes before returning its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
pub fn write_stdout(bytes: &[u8]) -> i32 {
    let mut stream = std::io::stdout();
    if stream.write_all(bytes).is_err() {
        return 1;
    }
    if stream.flush().is_err() {
        return 1;
    }
    return 0;
}

/// What:
///  Writes bytes to standard error and flushes them.
/// Why:
///  Captured standard error must contain the exact bytes before the process exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(text);
/// ```
pub fn write_stderr(bytes: &[u8]) -> i32 {
    let mut stream = std::io::stderr();
    if stream.write_all(bytes).is_err() {
        return 1;
    }
    if stream.flush().is_err() {
        return 1;
    }
    return 0;
}

/// What:
///  Maps a Node-style signal name to a rustix signal value.
/// Why:
///  Captured rows name `SIGKILL`,
///  while the kernel call takes a signal constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, name);
/// ```
pub fn signal_named(name: &str) -> Option<Signal> {
    let short: &str = name.strip_prefix("SIG").unwrap_or(name);
    return match short {
        "HUP" => Some(Signal::HUP),
        "INT" => Some(Signal::INT),
        "QUIT" => Some(Signal::QUIT),
        "ILL" => Some(Signal::ILL),
        "TRAP" => Some(Signal::TRAP),
        "ABRT" => Some(Signal::ABORT),
        "BUS" => Some(Signal::BUS),
        "FPE" => Some(Signal::FPE),
        "KILL" => Some(Signal::KILL),
        "USR1" => Some(Signal::USR1),
        "SEGV" => Some(Signal::SEGV),
        "USR2" => Some(Signal::USR2),
        "PIPE" => Some(Signal::PIPE),
        "ALRM" => Some(Signal::ALARM),
        "TERM" => Some(Signal::TERM),
        _ => None,
    };
}

/// What:
///  Spawns this helper in `sleep` mode and records the descendant's pid.
/// Why:
///  Ceiling and group cleanup controls observe that a real descendant ends with its leader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(process.execPath, [self, 'sleep', '3000'], { stdio: inheritOutput ? 'inherit' : 'ignore' });
/// fs.writeFileSync(join(process.env.FAKE_DIR, 'descendant.pid'), String(child.pid));
/// ```
pub fn spawn_sleeping_descendant(inherit_output: bool) -> Result<std::process::Child, i32> {
    let executable: PathBuf = match std::env::current_exe() {
        Ok(path) => path,
        Err(_) => return Err(125),
    };
    let fixture_directory: String = match std::env::var("FAKE_DIR") {
        Ok(value) => value,
        Err(_) => return Err(125),
    };
    let mut command: Command = Command::new(executable);
    command.arg("sleep").arg("3000");
    command.stdin(std::process::Stdio::null());
    if !inherit_output {
        command.stdout(std::process::Stdio::null());
        command.stderr(std::process::Stdio::null());
    }
    let child: std::process::Child = match command.spawn() {
        Ok(started) => started,
        Err(_) => return Err(125),
    };
    let pid_path: PathBuf = Path::new(fixture_directory.as_str()).join("descendant.pid");
    if fs::write(pid_path, format!("{}", child.id())).is_err() {
        return Err(125);
    }
    return Ok(child);
}

/// What:
///  Copies all standard input to standard output.
/// Why:
///  The stdin-bytes control needs a program that answers with exactly what it received.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(fs.readFileSync(0));
/// ```
pub fn echo_stdin() -> i32 {
    let mut bytes: Vec<u8> = Vec::new();
    if std::io::stdin().read_to_end(&mut bytes).is_err() {
        return 125;
    }
    return write_stdout(bytes.as_slice());
}

/// What:
///  Writes the current working directory to standard output.
/// Why:
///  The working-directory control observes where the child started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(process.cwd());
/// ```
pub fn print_cwd() -> i32 {
    let current: PathBuf = match std::env::current_dir() {
        Ok(path) => path,
        Err(_) => return 125,
    };
    return write_stdout(current.to_string_lossy().as_bytes());
}

/// What:
///  Writes a fixed prefix and a chosen count of `a` bytes to standard output.
/// Why:
///  The capture-bound control needs a stream larger than the retained tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write('HEAD'); process.stdout.write('a'.repeat(count));
/// ```
pub fn large_output(count: u64) -> i32 {
    let mut stream = std::io::stdout();
    if stream.write_all(b"HEAD").is_err() {
        return 125;
    }
    let chunk: [u8; 8192] = [b'a'; 8192];
    let mut left: u64 = count;
    while left > 0 {
        let take: usize = usize::try_from(left.min(chunk.len() as u64)).unwrap_or(0);
        if stream.write_all(&chunk[..take]).is_err() {
            return 125;
        }
        left -= take as u64;
    }
    if stream.flush().is_err() {
        return 125;
    }
    return 0;
}

/// What:
///  Spawns a descendant holding inherited output,
///  writes one output word and exits at once.
/// Why:
///  The lingering-stream control proves a surviving holder does not hold the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(self, ['sleep', '3000']); writeFileSync(pidFile, child.pid); process.stdout.write('parent'); process.exit(0);
/// ```
pub fn linger_output() -> i32 {
    let child: std::process::Child = match spawn_sleeping_descendant(true) {
        Ok(started) => started,
        Err(code) => return code,
    };
    let _pid: u32 = child.id();
    return write_stdout(b"parent");
}

/// What:
///  Writes text,
///  records this process's id and ignores `SIGTERM` while sleeping.
/// Why:
///  The deadline control needs a child that ignores the polite stop until `SIGKILL`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', () => {}); writeFileSync(pidFile, process.pid); process.stdout.write(text); await sleep(30000);
/// ```
pub fn write_stuck(text: &str) -> i32 {
    let fixture_directory: String = match std::env::var("FAKE_DIR") {
        Ok(value) => value,
        Err(_) => return 125,
    };
    let pid_path: PathBuf = Path::new(fixture_directory.as_str()).join("self.pid");
    if fs::write(pid_path, format!("{}", std::process::id())).is_err() {
        return 125;
    }
    let written: i32 = write_stdout(text.as_bytes());
    if written != 0 {
        return written;
    }
    // SAFETY: the constant is SIGTERM and SIG_IGN is the portable ignore disposition value this process asks the C library for.
    let _previous: usize = unsafe { signal(15, 1) };
    thread::sleep(Duration::from_millis(30_000));
    return 0;
}

/// What:
///  Writes the fixture call log,
///  two containerfiles and one evidence file.
/// Why:
///  Fixture artifact reading needs one real tree to read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(FAKE_DIR, 'calls.log'), 'a\u0001b\u0002c\u0002'); writeFileSync(join(cwd, 'target', 'evidence.txt'), 'proof');
/// ```
pub fn write_artifacts() -> i32 {
    let fixture_directory: String = match std::env::var("FAKE_DIR") {
        Ok(value) => value,
        Err(_) => return 125,
    };
    let directory: PathBuf = PathBuf::from(fixture_directory);
    let calls: &[u8] = b"a\x01b\x02c\x02";
    if fs::write(directory.join("calls.log"), calls).is_err() {
        return 125;
    }
    if fs::write(directory.join("containerfile.2"), b"container two\n").is_err() {
        return 125;
    }
    if fs::write(directory.join("containerfile.10"), b"container ten\n").is_err() {
        return 125;
    }
    let current: PathBuf = match std::env::current_dir() {
        Ok(path) => path,
        Err(_) => return 125,
    };
    let target: PathBuf = current.join("target");
    if fs::create_dir_all(target.as_path()).is_err() {
        return 125;
    }
    if fs::write(target.join("evidence.txt"), b"proof").is_err() {
        return 125;
    }
    return 0;
}

/// What:
///  Runs one fixture call as the owner process for the reaper control.
/// Why:
///  Killing this owner with `SIGKILL` leaves its reaper to kill the watched group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write('ready\n'); await runInFixture({ fake, program, programArguments });
/// ```
pub fn run_owner_fixture(
    directory: PathBuf,
    program: PathBuf,
    arguments: Vec<String>,
) -> i32 {
    let opened: BoundedToolFixture = match BoundedToolFixture::from_directory(directory) {
        Ok(value) => value,
        Err(_) => return 125,
    };
    let owned_arguments: Vec<OsString> = arguments.into_iter().map(OsString::from).collect();
    let extra_environment = std::collections::BTreeMap::<String, String>::new();
    let ready: i32 = write_stdout(b"ready\n");
    if ready != 0 {
        return ready;
    }
    let request = FixtureProgramRequest {
        fixture: &opened,
        program: program.as_path(),
        arguments: owned_arguments.as_slice(),
        working_directory: None,
        extra_environment: &extra_environment,
        ceiling: None,
    };
    return match run_in_fixture(request) {
        Ok(_run) => 0,
        Err(_error) => 1,
    };
}

/// What:
///  Runs the reaper child loop and maps its result to an exit code.
/// Why:
///  The detached reaper process reads group lines until its input closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runReaperFromStdin();
/// ```
pub fn run_reaper_mode() -> i32 {
    return match run_reaper_from_stdin() {
        Ok(()) => 0,
        Err(_error) => 1,
    };
}
