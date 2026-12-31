//! What:
//! End-to-end tests of the name the kernel gives the process that runs the real tool,
//! and of the name that tool's own messages print.
//! Why:
//! A shadowed start is a start of the real tool by another program,
//! and two things a person reads about that process come from the start itself:
//! the name the kernel shows in a process list (`/proc/<pid>/comm`),
//! which `pgrep`,
//! `pkill` and `killall` match,
//! and the name the tool prints in its own messages (`argv[0]`).
//! Both were wrong before this release.
//! The process showed the number of the descriptor it was started through,
//! and the tool named its own full path:
//! issue 6779,
//! and finding M1 of `doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md`.
//!
//! The shadow starts the tool in one of two routes,
//! and the name must be right in both:
//! a replacing start (`execve`,
//! every run whose standard output is a terminal),
//! where one process becomes the tool,
//! and a capped start (a child,
//! every run whose standard output is not a terminal),
//! where the shadow stays and the tool is its child.
//! The control for the capped route read the shadow's own name from its first release
//! (finding M8 of `doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`):
//! it took the number of the process it had started,
//! which a capped start never replaces,
//! so it held the name of the shadow and not the name of the tool.
//! Here the capped route reads the tool's own process out of the kernel's list of the shadow's children,
//! the replacing route waits until the process runs the tool's own file,
//! and the shadow is started through a link whose name is not the tool's,
//! so a test that read the shadow reads a name the tool does not have.
//!
//! The three readings a process list shows arrive in this order while one program replaces another:
//! the executable link first,
//! the process's name a moment later,
//! and the argument area last,
//! so an empty command line beside the tool's own executable is one instant of a start and not a broken one
//! (issue 6826;
//! `doc/troubleshooting/proc-cmdline-is-empty-while-a-replaced-process-puts-its-arguments-in-place.md`).
//! Each test here therefore waits for the reading it asserts,
//! with a bound of its own and a failure that says which reading never came and what the last reading was.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-shadowed-start-names-the-process.test.ts
//! test('the kernel names the process that runs the tool after the tool', () => { ... })
//! test('the replacing start names the process after the tool', () => { ... })
//! ```

use monochromatic_empty_home as _;

/// The writer and the copier of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// Imports `fs` to read `/proc`,
/// make folders and links.
use std::fs;

/// Imports `Path` and `PathBuf`,
/// the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Command` (start a program),
/// `Output` (a finished run),
/// and `Stdio` (where its standard streams go).
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// Imports the duration type the poll below waits in.
use std::time::Duration;

/// The freshly built shadow program's path,
/// pasted in by Cargo for this test binary.
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// The word a person types to run the shadowed tool in these tests,
/// which is also the name the kernel must give the process that runs it.
const TOOL_NAME: &str = "rg";

/// The name of a second link to the same shadow,
/// which is no tool's name,
/// so the shadow's own process name and the tool's process name differ.
const SHADOW_LINK_NAME: &str = "a-shadow-of-rg";

/// What:
/// `const POLLS_AT_MOST: u32 = 600;` is how many times a wait here reads a process's `/proc` entry before it gives up.
/// Its siblings would be an unbounded loop,
/// or a bound expressed as a deadline alone.
/// Why:
/// A bound is what keeps a start that never names its process from hanging the suite,
/// and a count of polls says the same thing on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLLS_AT_MOST = 600;
/// ```
const POLLS_AT_MOST: u32 = 600;

/// What:
/// `const POLL_INTERVAL: Duration = Duration::from_millis(5);` is the span between two polls,
/// so `POLLS_AT_MOST` polls take three seconds.
/// The sibling would be a bare number at each polling loop.
/// Why:
/// A start takes microseconds and a slow machine still finishes one well inside three seconds,
/// and sleeping between polls leaves the processor to the process being read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 5;
/// ```
const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// Reads `/proc/<process>/comm`:
/// the name the kernel gave the process.
fn process_name(process: u32) -> Option<String> {
    let path: PathBuf = PathBuf::from(format!("/proc/{process}/comm"));
    let text: String = fs::read_to_string(path).ok()?;
    return Some(text.trim_end_matches('\n').to_string());
}

/// Reads the fields of `/proc/<process>/cmdline`:
/// the argument list the process was started with,
/// each field separated by a NUL byte in the file.
/// An unreadable file answers no fields,
/// and so does a process whose new argument area is not in place yet (`wait_until_the_command_line_names`).
fn command_line_or_nothing(process: u32) -> Vec<String> {
    let path: PathBuf = PathBuf::from(format!("/proc/{process}/cmdline"));
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(found) => found,
        Err(_) => {
            return Vec::new();
        }
    };
    let mut fields: Vec<String> = Vec::new();
    for field in bytes.split(|byte| return *byte == 0) {
        if field.is_empty() {
            continue;
        }
        fields.push(String::from_utf8_lossy(field).to_string());
    }
    return fields;
}

/// What:
/// `fn running_file(process: u32) -> Option<PathBuf>` answers which file a process is running,
/// read from `/proc/<process>/exe`,
/// which the kernel keeps as a link to that file.
/// Why:
/// The two names a start gives can be the same before and after a replacement
/// (a shadow started through a link named after the tool shows the tool's name already),
/// so a test that read only the name could pass without the replacement ever happening.
/// The file the process runs is what tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runningFile(pid: number): string | undefined { try { return readlinkSync(`/proc/${pid}/exe`) } catch { return undefined } }
/// ```
fn running_file(process: u32) -> Option<PathBuf> {
    let path: PathBuf = PathBuf::from(format!("/proc/{process}/exe"));
    // What: `.ok()?` turns the read's `Result` into `Option`, dropping the error, and `?` leaves the function with
    // `None` when the file could not be read (the process has ended).
    // Why: a process that is gone is an answer this poll can meet, not a failure to report.
    let target: PathBuf = fs::read_link(path).ok()?;
    return Some(target);
}

/// What:
/// `fn children_of(process: u32) -> Vec<u32>` answers the numbers of the processes one process started,
/// read from `/proc/<process>/task/<process>/children`,
/// which the kernel keeps as a list of numbers separated by spaces.
/// Why:
/// In the capped route the tool is the shadow's child,
/// so this is how a test names the process that runs the tool,
/// without asking the name it is testing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function childrenOf(pid: number): number[] { try { return readFileSync(`/proc/${pid}/task/${pid}/children`, 'utf8').split(' ').filter(Boolean).map(Number) } catch { return [] } }
/// ```
fn children_of(process: u32) -> Vec<u32> {
    let path: PathBuf = PathBuf::from(format!("/proc/{process}/task/{process}/children"));
    let text: String = match fs::read_to_string(path) {
        Ok(found) => found,
        Err(_) => {
            return Vec::new();
        }
    };
    let mut numbers: Vec<u32> = Vec::new();
    for word in text.split_whitespace() {
        // What: `word.parse::<u32>()` reads the text as an unsigned 32-bit number and answers `Ok(number)` or
        // `Err(...)`; `if let Ok(number)` runs the block only for the number.
        // Why: a child's number is what a process list holds, and a word that is not one is skipped rather than
        // ending the test.
        if let Ok(number) = word.parse::<u32>() {
            numbers.push(number);
        }
    }
    return numbers;
}

/// What:
/// `fn wait_until_the_process_runs_the_real_tool(process: u32, real: &Path) -> bool` waits until the process is
/// running the file at `real`,
/// and answers whether it ever was.
/// Why:
/// A replacing start swaps the running program in one instant,
/// and `/proc/<pid>/exe` names the program that is running now,
/// so this is the one read that says the replacement happened.
/// The bound is `POLLS_AT_MOST` polls `POLL_INTERVAL` apart,
/// which is longer than a start takes and still ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilRunsRealTool(pid: number, real: string): boolean { for (let i = 0; i < POLLS_AT_MOST; i += 1) { if (runningFile(pid) === real) return true; sleep(POLL_INTERVAL_MS) } return false }
/// ```
fn wait_until_the_process_runs_the_real_tool(
    process: u32,
    real: &Path,
) -> bool {
    for _attempt in 0..POLLS_AT_MOST {
        // What: `if let Some(running) = running_file(process) && running == real` runs the block when the process
        // runs a file and that file is the real tool's.
        // Why: the two answers are one question, "is this process the tool now".
        if let Some(running) = running_file(process)
            && running == real
        {
            return true;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    return false;
}

/// What:
/// `fn wait_until_the_process_is_named(process: u32, name: &str) -> String` waits until `/proc/<process>/comm`
/// answers `name`,
/// and answers the name it settled on.
/// Why:
/// The kernel gives a process its new name a moment after it gives it the new executable
/// (`fs/exec.c:1284-1301`),
/// and a reader of `/proc/<pid>/comm` is not held out of a replacement (`fs/proc/base.c:1731-1740`),
/// so one reading can meet the shadow's name beside the tool's executable.
/// Waiting past that name is not a weaker control:
/// a name that never becomes the tool's ends the wait,
/// and the caller's failure message names the last reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilTheProcessIsNamed(pid: number, name: string): string { let last = ''; for (let i = 0; i < POLLS_AT_MOST; i += 1) { last = processName(pid) ?? ''; if (last === name) return last; sleep(POLL_INTERVAL_MS) } return last }
/// ```
fn wait_until_the_process_is_named(
    process: u32,
    name: &str,
) -> String {
    let mut last: String = String::new();
    for _attempt in 0..POLLS_AT_MOST {
        // What: `process_name(process).unwrap_or_default()` reads the name, and reads an unreadable file as an
        // empty text, which is what a process in the instant of being replaced answers.
        // Why: the loop must go on for any name that is not the answer asked for, the absent one included.
        last = process_name(process).unwrap_or_default();
        if last == name {
            return last;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    return last;
}

/// What:
/// `fn wait_until_the_command_line_names(process: u32, word: &str) -> Vec<String>` reads
/// `/proc/<process>/cmdline` until its first field is `word`,
/// and answers the fields of that reading;
/// a command line that never began with that word answers the fields of the last reading.
/// Why:
/// A process that is being replaced has its new executable and its new name before its argument area is in place,
/// and until then `/proc/<pid>/cmdline` reads as an empty file (`fs/proc/base.c:290-302`):
/// the reading issue 6826 met once in a whole run of this suite.
/// An empty reading,
/// or one whose field is still being put in place,
/// is that instant and not a verdict;
/// the wait ends with the word that is there,
/// so a shadow that hands the tool another word still fails,
/// after `POLLS_AT_MOST` readings,
/// with that word in the failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilTheCommandLineNames(pid: number, word: string): string[] { let last: string[] = []; for (let i = 0; i < POLLS_AT_MOST; i += 1) { last = commandLineOrNothing(pid); if (last[0] === word) return last; sleep(POLL_INTERVAL_MS) } return last }
/// ```
fn wait_until_the_command_line_names(
    process: u32,
    word: &str,
) -> Vec<String> {
    let mut last: Vec<String> = Vec::new();
    for _attempt in 0..POLLS_AT_MOST {
        last = command_line_or_nothing(process);
        // What: `last.first().map(String::as_str) == Some(word)` asks whether the reading held a first field and
        // that field is the word expected.
        // Why: a word still being assembled is another reading rather than a verdict, and a word that is there
        // but different is what the caller fails on.
        if last.first().map(String::as_str) == Some(word) {
            return last;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    return last;
}

/// What:
/// `fn the_tool_process_of(parent: u32, real: &Path) -> Option<u32>` answers the number of the process the shadow
/// started to run the tool,
/// waiting until one of its children is running the real tool's file.
/// Why:
/// The capped route's tool is a child,
/// and this is the only way to name it that does not trust the name under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theToolProcessOf(parent: number, real: string): number | undefined { for (let i = 0; i < POLLS_AT_MOST; i += 1) { for (const child of childrenOf(parent)) { if (runningFile(child) === real) return child } sleep(POLL_INTERVAL_MS) } return undefined }
/// ```
fn the_tool_process_of(
    parent: u32,
    real: &Path,
) -> Option<u32> {
    for _attempt in 0..POLLS_AT_MOST {
        for child in children_of(parent) {
            if wait_until_the_process_runs_the_real_tool(child, real) {
                // What: `Some(child)` wraps the number of the child that is running the tool.
                // Why: the caller needs the number to read the name and to stop that process.
                return Some(child);
            }
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    // What: `None` is the absent case of `Option`, meaning no child ever ran the real tool.
    // Why: the caller asserts on it instead of reading the name of a process that is not there.
    return None;
}

/// What:
/// `fn stop(process: u32)` ends one process this test started,
/// with `SIGKILL`,
/// the signal no program can handle.
/// Why:
/// A capped start leaves two processes (the shadow and the tool it runs),
/// and a test that ended only one would leave the other in the process table for as long as its stand-in sleeps.
/// The number is the one the kernel gave this test for its own descendant,
/// from `/proc/<pid>/task/<pid>/children`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node cannot signal a process portably; the nearest idea is process.kill(pid, 'SIGKILL').
/// ```
fn stop(process: u32) {
    // What: `libc::kill(process as i32, libc::SIGKILL)` asks the kernel to end that process; `process as i32` reads
    // the unsigned number as the signed one the call takes.
    // Why: the test's stand-in waits, and ends only by a signal or by its own clock.
    unsafe {
        libc::kill(process as i32, libc::SIGKILL);
    }
}

/// What:
/// `fn compile_a_waiting_program(folder: &Path, target: &Path)` writes the source of a program that waits thirty
/// seconds whatever its name and arguments,
/// and compiles it with `rustc` into `target`.
/// `&Path` is a borrowed file path (sibling:
/// `PathBuf`,
/// owned).
/// Why:
/// The tests need a compiled program they can name after the tool.
/// A copy of `sleep` is not one everywhere:
/// on Ubuntu 26.04 `sleep` is the uutils multi-call program,
/// which picks what to run by the name it is started under,
/// so a copy named `rg` ends at once with `unknown program`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileAWaitingProgram(folder: string, target: string): void {
///   writeFileSync(join(folder, 'waiting.rs'), WAITING_PROGRAM);
///   execFileSync(join(dirname(CARGO), 'rustc'), ['-o', target, join(folder, 'waiting.rs')]);
/// }
/// ```
fn compile_a_waiting_program(
    folder: &Path,
    target: &Path,
) {
    // `folder.join(...)` names the source file inside the test's own folder.
    let source: PathBuf = folder.join("waiting.rs");
    // `fs::write` writes the whole program text to that file; `.expect` fails the test if it cannot.
    fs::write(
        &source,
        "fn main() { std::thread::sleep(std::time::Duration::from_secs(30)); }\n",
    )
    .expect("write the waiting program's source");
    // What:     `env!("CARGO")` pastes in, while this test is compiled, the path of the `cargo` that compiles it;
    //           `with_file_name("rustc")` names the compiler beside it.
    // Why:      The compiler that built the tests is there wherever they run, on `PATH` or not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiler = join(dirname(process.env.CARGO), 'rustc');
    // ```
    let compiler: PathBuf = Path::new(env!("CARGO")).with_file_name("rustc");
    // `Command::new(compiler)` starts it in a child process; `.status()` waits and answers how it ended.
    let compiled: bool = Command::new(compiler)
        .arg("-o")
        .arg(target)
        .arg(&source)
        .status()
        .expect("start the compiler")
        .success();
    // `assert!` fails the test when the compiler refused.
    assert!(compiled, "the waiting program did not compile");
}

/// What:
/// `fn make_world() -> (tempfile::TempDir, String)` builds the folders every test needs:
/// the shadow's links,
/// the real tools,
/// and a temporary folder of their own,
/// and answers PATH for them.
/// Why:
/// A start is judged by what a person's shell would do,
/// so the arrangement is a PATH whose first folder holds the shadow links,
/// and a temporary folder of its own keeps the shadow's start-name folders out of the account's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): { root: string; pathVariable: string }
/// ```
fn make_world() -> (tempfile::TempDir, String) {
    let root: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let shadow_directory: PathBuf = root.path().join("shadow");
    let real_directory: PathBuf = root.path().join("real");
    fs::create_dir(&shadow_directory).expect("make the shadow directory");
    fs::create_dir(&real_directory).expect("make the real directory");
    fs::create_dir(root.path().join("tmp")).expect("make the temporary directory");
    // What: one link per tool these tests drive, each naming the one shadow program.
    for name in [TOOL_NAME, "grep"] {
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(name))
            .expect("make the shadow link");
    }
    // What: one more link to the same shadow, whose name is no tool's, so the shadow's own process name differs from
    // the tool's and a test that read the wrong process reads a name it does not expect.
    std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(SHADOW_LINK_NAME))
        .expect("make the second shadow link");
    // What: the real tools are compiled programs, because a descriptor start and a name are only asked of
    // compiled programs: a script is started by its path and has none of this.
    // A waiting program compiled here stands for `rg` (it stays alive long enough to be read)
    // and a copy of `grep` stands for `grep`.
    compile_a_waiting_program(root.path(), &real_directory.join(TOOL_NAME));
    through_a_child_process::copy_program(
        &PathBuf::from("/usr/bin/grep"),
        &real_directory.join("grep"),
    );
    let path_variable: String = format!(
        "{}:{}:/usr/bin:/bin",
        shadow_directory.display(),
        real_directory.display()
    );
    return (root, path_variable);
}

/// What:
/// `fn the_real_tool_in(root: &Path) -> PathBuf` answers the real tool's own path in this test's world,
/// with every link in it resolved,
/// which is the form `/proc/<pid>/exe` answers in.
/// Why:
/// The comparison between what a process runs and the tool's file must be made on the same spelling of the path,
/// and a scratch folder under a link would otherwise never match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRealToolIn = (root: string): string => realpathSync(join(root, 'real', TOOL_NAME));
/// ```
fn the_real_tool_in(root: &Path) -> PathBuf {
    let spelled: PathBuf = root.join("real").join(TOOL_NAME);
    return fs::canonicalize(spelled).expect("resolve the real tool's path");
}

/// Starts a program with a chosen `argv[0]`,
/// exactly as a shell passes the word the person typed,
/// and with the given PATH and temporary folder.
fn start_named(
    program: &Path,
    argv0: &str,
    arguments: &[&str],
    path_variable: &str,
    temporary: &Path,
) -> Child {
    use std::os::unix::process::CommandExt;
    let mut command: Command = Command::new(program);
    // What: `arg0` sets the first element of the argument list, which a shell sets to the word it was
    // given rather than to the path it resolved.
    command.arg0(argv0);
    command.args(arguments);
    command.env_clear();
    command.env("PATH", path_variable);
    // What: `TMPDIR` is where the shadow makes the folder whose link names the start, so this test's folders stay
    // under its own scratch folder instead of the account's temporary folder.
    command.env("TMPDIR", temporary);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    return command.spawn().expect("start the program");
}

/// Runs a program to its end with a chosen `argv[0]`.
fn run_named(
    program: &Path,
    argv0: &str,
    arguments: &[&str],
    path_variable: &str,
    temporary: &Path,
) -> Output {
    let child: Child = start_named(program, argv0, arguments, path_variable, temporary);
    return child.wait_with_output().expect("wait for the program");
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the kernel names the process that runs the tool after the tool', () => { ... })
/// ```
#[test]
fn the_kernel_names_the_process_that_runs_the_tool_after_the_tool() {
    let (root, path_variable) = make_world();
    let real: PathBuf = the_real_tool_in(root.path());
    // What: the shadow is started through the link whose name is no tool's, and told the tool's word as its first
    // argument, which is what a shell does with the word a person typed.
    // Why: the shadow's own process name is then `a-shadow-of-rg`, so this test cannot pass by reading the shadow.
    let mut child: Child = start_named(
        &root.path().join("shadow").join(SHADOW_LINK_NAME),
        TOOL_NAME,
        &["30"],
        &path_variable,
        &root.path().join("tmp"),
    );
    let shadow: u32 = child.id();
    // What: the tool's own process, found in the kernel's list of the shadow's children and known by the file it
    // runs rather than by the name under test.
    // Why: a piped standard output is the capped route, where the shadow stays and the tool is its child.
    let found: Option<u32> = the_tool_process_of(shadow, &real);
    assert!(
        found.is_some(),
        "no child of the shadow ever ran the real tool at {}",
        real.display()
    );
    // What: `.expect(...)` takes the number out of `Some` and ends the test with the message in the absent case,
    // which the assertion above has already ruled out.
    let tool: u32 = found.expect("the tool's process number");
    assert_ne!(
        tool, shadow,
        "the process read was the shadow itself, so the name below is the shadow's"
    );

    let name: String = wait_until_the_process_is_named(tool, TOOL_NAME);
    assert_eq!(
        name, TOOL_NAME,
        "the tool's process was never named {TOOL_NAME:?} in {POLLS_AT_MOST} readings {POLL_INTERVAL:?} apart; \
         the last name read was {name:?}"
    );
    let fields: Vec<String> = wait_until_the_command_line_names(tool, TOOL_NAME);
    assert_eq!(
        fields.first().map(String::as_str),
        Some(TOOL_NAME),
        "the tool's command line never began with {TOOL_NAME:?} in {POLLS_AT_MOST} readings \
         {POLL_INTERVAL:?} apart, an empty reading being the instant a start is still putting its arguments in \
         place; the last reading was {fields:?}"
    );

    // What: the tool is stopped before the shadow, because a shadow that is gone leaves its child running.
    // Why: this test's stand-in sleeps, so an unstopped child would outlive the test.
    stop(tool);
    let _ = child.kill();
    let _ = child.wait();
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// Every run whose standard output is a terminal replaces the shadow's process with the tool,
/// and no test held the name of that start
/// (finding M8 of `doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`).
/// Changing that start back to the descriptor leaves every other test green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the replacing start names the process after the tool', () => { ... })
/// ```
#[test]
fn the_replacing_start_names_the_process_after_the_tool() {
    // What: `Command::new("script").arg("--version")` asks whether util-linux `script` is on this machine, which is
    // how a test gives a child a terminal; without it the case cannot be shown at all, and it says so by returning.
    // Why: a terminal is the one thing this route turns on, and there is no other way to make one here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (spawnSync('script', ['--version']).error) return;
    // ```
    if Command::new("script")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_err()
    {
        return;
    }
    let (root, path_variable) = make_world();
    let real: PathBuf = the_real_tool_in(root.path());
    let shadow_link: PathBuf = root.path().join("shadow").join(TOOL_NAME);

    // What: `script --quiet --return --command ... /dev/null` runs one command with a pseudo-terminal on its
    // standard streams and hands its status back; `SHADOW_RG` carries the link's path so the command is one word.
    // Why: the shadow decides between replacing and capping by asking whether its standard output is a terminal.
    let mut command: Command = Command::new("script");
    command.arg("--quiet");
    command.arg("--return");
    command.arg("--command");
    command.arg("exec \"$SHADOW_RG\" 30");
    command.arg("/dev/null");
    command.env_clear();
    command.env("PATH", &path_variable);
    command.env("TMPDIR", root.path().join("tmp"));
    command.env("SHADOW_RG", &shadow_link);
    command.stdin(Stdio::null());
    command.stdout(Stdio::null());
    command.stderr(Stdio::null());
    let mut behind: Child = command.spawn().expect("run the shadow behind a terminal");
    let script_process: u32 = behind.id();

    // What: the process behind `script` is the shell, which becomes the shadow, which becomes the tool in the
    // replacement this test is about, so its number stays the same through both.
    // Why: the test must read the process that runs the tool, and this is it.
    let mut process: u32 = 0;
    for _attempt in 0..POLLS_AT_MOST {
        let found: Vec<u32> = children_of(script_process);
        if !found.is_empty() {
            // What: `found[0]` is the first child's number, which is the shell `script` started.
            // Why: `script` starts one child and nothing else.
            process = found[0];
            break;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
    assert_ne!(process, 0, "`script` started no child to read");

    // What: the replacement has happened when the process runs the real tool's file.
    // Why: the name below is the name the replacement gives, so it is read only after the replacement.
    assert!(
        wait_until_the_process_runs_the_real_tool(process, &real),
        "the process behind the terminal never ran the real tool at {}",
        real.display()
    );
    // What: the name and the command line are each read until that reading itself is there, because the kernel
    // sets a replaced process's executable link first, its name a moment later, and its argument area last.
    // Why: one reading of the command line, made in the instant the new executable appeared, met an empty file
    // once in a whole run of this suite (issue 6826).
    let name: String = wait_until_the_process_is_named(process, TOOL_NAME);
    assert_eq!(
        name, TOOL_NAME,
        "the replaced process was never named {TOOL_NAME:?} in {POLLS_AT_MOST} readings {POLL_INTERVAL:?} \
         apart; the last name read was {name:?}"
    );
    let fields: Vec<String> = wait_until_the_command_line_names(process, TOOL_NAME);
    assert_eq!(
        fields.first().map(String::as_str),
        Some(TOOL_NAME),
        "the replaced process's command line never began with {TOOL_NAME:?} in {POLLS_AT_MOST} readings \
         {POLL_INTERVAL:?} apart, an empty reading being the instant a replacement is still putting its \
         arguments in place; the last reading was {fields:?}"
    );

    stop(process);
    let _ = behind.kill();
    let _ = behind.wait();
}

/// The control for the two tests above:
/// the very same program started through its descriptor,
/// as every release up to 0.2.3-alpha.3 started it,
/// shows the descriptor's number instead of the tool's name.
/// A change back to the descriptor start turns both tests above red and this control green.
#[test]
fn a_start_through_the_descriptor_shows_the_descriptor_number_instead() {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    let (root, path_variable) = make_world();
    let real: PathBuf = root.path().join("real").join(TOOL_NAME);
    let opened: fs::File = fs::File::open(&real).expect("open the real tool");
    let mut command: Command = Command::new(format!("/proc/self/fd/{}", opened.as_raw_fd()));
    command.arg0(TOOL_NAME);
    command.arg("30");
    command.env_clear();
    command.env("PATH", &path_variable);
    command.env("TMPDIR", root.path().join("tmp"));
    command.stdin(Stdio::null());
    let mut child: Child = command.spawn().expect("start through the descriptor");
    let process: u32 = child.id();
    let number: String = opened.as_raw_fd().to_string();
    // What: the name is read until it is the descriptor's number, through the same wait the two tests above use.
    // Why: between the fork and the replacement the child still carries the name of this test's own thread, cut
    // to the fifteen characters `/proc/<pid>/comm` holds. The loop this replaces compared the name with a literal
    // of sixteen characters, which no reading can equal, so it took that first name as its answer once in a whole
    // run of this suite on 2026-12-07.
    let name: String = wait_until_the_process_is_named(process, &number);
    assert_eq!(
        name, number,
        "a descriptor start named the process {name:?}, where this control expects the descriptor's number {number:?}"
    );
    let _ = child.kill();
    let _ = child.wait();
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// This is issue 6779's own reproduction:
/// `grep needle no-such-file` prints `grep:` when the person types `grep`,
/// and printed the real tool's path through every release before this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a shadowed grep names the program the way the person typed it', () => { ... })
/// ```
#[test]
fn a_shadowed_grep_names_the_program_the_way_the_person_typed_it() {
    let (root, path_variable) = make_world();
    let direct: Output = run_named(
        &root.path().join("real").join("grep"),
        "grep",
        &["needle", "no-such-file"],
        &path_variable,
        &root.path().join("tmp"),
    );
    let shadowed: Output = run_named(
        &root.path().join("shadow").join("grep"),
        "grep",
        &["needle", "no-such-file"],
        &path_variable,
        &root.path().join("tmp"),
    );

    assert_eq!(shadowed.status.code(), direct.status.code());
    assert_eq!(
        String::from_utf8_lossy(&shadowed.stderr),
        String::from_utf8_lossy(&direct.stderr),
        "the shadowed run's message differs from a direct run's"
    );
    assert_eq!(
        String::from_utf8_lossy(&shadowed.stdout),
        String::from_utf8_lossy(&direct.stdout)
    );
    assert!(
        String::from_utf8_lossy(&shadowed.stderr).starts_with("grep: "),
        "the message does not begin with the word the caller typed: {:?}",
        String::from_utf8_lossy(&shadowed.stderr)
    );
}

/// The control for the test above:
/// a start whose `argv[0]` is the real tool's path,
/// as every release up to 0.2.3-alpha.3 started it,
/// prints that path where the word typed belongs.
/// A change that stopped naming the start after the caller turns the test above red and this control green.
#[test]
fn a_start_given_the_full_path_names_that_path_in_the_tools_message() {
    let (root, path_variable) = make_world();
    let real: PathBuf = root.path().join("real").join("grep");
    let full_path: String = real.display().to_string();
    let started: Output = run_named(
        &real,
        &full_path,
        &["needle", "no-such-file"],
        &path_variable,
        &root.path().join("tmp"),
    );
    let message: String = String::from_utf8_lossy(&started.stderr).to_string();
    assert!(
        message.starts_with(&format!("{full_path}: ")),
        "a start given its full path did not name that path: {message:?}"
    );
    assert!(
        !message.starts_with("grep: "),
        "the control cannot show the difference: {message:?}"
    );
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The reporter of issue 6779 typed the tool's word and read the path;
/// this is the same fact asked of a tool whose own message carries the name,
/// through the shadow's announcement path,
/// so a start that keeps the caller's word is checked where a person quoted it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the tools own version line is unchanged through the shadow', () => { ... })
/// ```
#[test]
fn a_shadowed_grep_version_line_is_the_real_tools_and_the_callers_word() {
    let (root, path_variable) = make_world();
    let direct: Output = run_named(
        &root.path().join("real").join("grep"),
        "grep",
        &["--version"],
        &path_variable,
        &root.path().join("tmp"),
    );
    let shadowed: Output = run_named(
        &root.path().join("shadow").join("grep"),
        "grep",
        &["--version"],
        &path_variable,
        &root.path().join("tmp"),
    );
    let shadowed_out: String = String::from_utf8_lossy(&shadowed.stdout).to_string();
    let direct_out: String = String::from_utf8_lossy(&direct.stdout).to_string();
    // What: the real tool's standard output reaches the caller byte for byte, with nothing appended.
    // Why: programs that parse `grep --version` read standard output alone.
    assert_eq!(
        shadowed_out, direct_out,
        "the real tool's own version output changed:\n{shadowed_out}"
    );
    let shadowed_err: String = String::from_utf8_lossy(&shadowed.stderr).to_string();
    let direct_err: String = String::from_utf8_lossy(&direct.stderr).to_string();
    // What: the announcement adds exactly one line on standard error after the real tool's own messages.
    // Why: the shadow still tells the person it is there, and standard error reaches that person too.
    let added: &str = shadowed_err.strip_prefix(&direct_err).unwrap_or_default();
    assert!(
        !added.is_empty(),
        "the real tool's own standard error is not the start of the shadowed run's:\n{shadowed_err}"
    );
    let added_lines: Vec<&str> = added.lines().collect();
    assert_eq!(
        added_lines.len(),
        1,
        "the announcement added more than one line: {added:?}"
    );
    assert!(
        added_lines[0].starts_with("search-shadow "),
        "the added line does not name the shadow: {:?}",
        added_lines[0]
    );
    assert_ne!(shadowed_err, direct_err, "no announcement line was added");
}
