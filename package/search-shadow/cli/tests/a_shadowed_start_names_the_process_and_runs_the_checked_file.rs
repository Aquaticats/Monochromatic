//! What:
//! End-to-end tests of the name the kernel gives the real tool's process,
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
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-shadowed-start-names-the-process.test.ts
//! test('the kernel names the process after the tool', () => { ... })
//! ```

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
/// which is what a process being replaced reads as.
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

/// Waits until the process has finished being replaced by the real tool:
/// its argument list is there to read again and its name is no longer empty.
/// A start replaces this process's own image,
/// and `/proc/<pid>/cmdline` reads empty for the instant that replacement takes.
fn wait_until_the_real_tool_runs(process: u32) -> (String, Vec<String>) {
    let mut name: String = String::new();
    for _attempt in 0..600 {
        let fields: Vec<String> = command_line_or_nothing(process);
        if !fields.is_empty() {
            name = process_name(process).unwrap_or_default();
            if !name.is_empty() {
                return (name, fields);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return (name, Vec::new());
}

/// What:
/// `fn make_world() -> (tempfile::TempDir, String)` builds the two folders every test needs:
/// the shadow's links and the real tools,
/// and answers PATH for them.
/// Why:
/// A start is judged by what a person's shell would do,
/// so the arrangement is a PATH whose first folder holds the shadow links.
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
    // What: one link per tool these tests drive, each naming the one shadow program.
    for name in ["rg", "grep"] {
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join(name))
            .expect("make the shadow link");
    }
    // What: the real tools are compiled copies, because a descriptor start and a name are only asked of
    // compiled programs: a script is started by its path and has none of this.
    // `sleep` stands for `rg` (it stays alive long enough to be read) and `grep` stands for `grep`.
    through_a_child_process::copy_program(&PathBuf::from("/usr/bin/sleep"), &real_directory.join("rg"));
    through_a_child_process::copy_program(&PathBuf::from("/usr/bin/grep"), &real_directory.join("grep"));
    let path_variable: String = format!(
        "{}:{}:/usr/bin:/bin",
        shadow_directory.display(),
        real_directory.display()
    );
    return (root, path_variable);
}

/// Starts a program with a chosen `argv[0]`,
/// exactly as a shell passes the word the person typed,
/// and with the given PATH.
fn start_named(
    program: &Path,
    argv0: &str,
    arguments: &[&str],
    path_variable: &str,
) -> Child {
    use std::os::unix::process::CommandExt;
    let mut command: Command = Command::new(program);
    // What: `arg0` sets the first element of the argument list, which a shell sets to the word it was
    // given rather than to the path it resolved.
    command.arg0(argv0);
    command.args(arguments);
    command.env_clear();
    command.env("PATH", path_variable);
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
) -> Output {
    let child: Child = start_named(program, argv0, arguments, path_variable);
    return child.wait_with_output().expect("wait for the program");
}

/// What:
/// `#[test]` marks the next function as a test case.
/// Why:
/// The runner finds the tests by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the kernel names a shadowed start after the tool, not after the descriptor', () => { ... })
/// ```
#[test]
fn the_kernel_names_a_shadowed_start_after_the_tool() {
    let (root, path_variable) = make_world();
    let mut child: Child = start_named(
        &root.path().join("shadow").join("rg"),
        "rg",
        &["30"],
        &path_variable,
    );
    let process: u32 = child.id();
    let (name, fields): (String, Vec<String>) = wait_until_the_real_tool_runs(process);

    assert_eq!(
        name, "rg",
        "the shadowed start's process name was {name:?}, not the tool's name"
    );
    assert_eq!(
        fields.first().map(String::as_str),
        Some("rg"),
        "the process's first argument was {fields:?}, not the word the caller typed"
    );
    let _ = child.kill();
    let _ = child.wait();
}

/// The control for the test above:
/// the very same program started through its descriptor,
/// as every release up to 0.2.3-alpha.3 started it,
/// shows the descriptor's number instead of the tool's name.
/// A change back to the descriptor start turns the test above red and this control green.
#[test]
fn a_start_through_the_descriptor_shows_the_descriptor_number_instead() {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    let (root, path_variable) = make_world();
    let real: PathBuf = root.path().join("real").join("rg");
    let opened: fs::File = fs::File::open(&real).expect("open the real tool");
    let mut command: Command = Command::new(format!(
        "/proc/self/fd/{}",
        opened.as_raw_fd()
    ));
    command.arg0("rg");
    command.arg("30");
    command.env_clear();
    command.env("PATH", &path_variable);
    command.stdin(Stdio::null());
    let mut child: Child = command.spawn().expect("start through the descriptor");
    let process: u32 = child.id();
    let mut name: String = String::new();
    for _attempt in 0..600 {
        name = process_name(process).unwrap_or_default();
        if name != "a_shadowed_start" && !name.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let number: String = opened.as_raw_fd().to_string();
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
    );
    let shadowed: Output = run_named(
        &root.path().join("shadow").join("grep"),
        "grep",
        &["needle", "no-such-file"],
        &path_variable,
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
    );
    let shadowed: Output = run_named(
        &root.path().join("shadow").join("grep"),
        "grep",
        &["--version"],
        &path_variable,
    );
    let shadowed_text: String = String::from_utf8_lossy(&shadowed.stdout).to_string();
    let direct_text: String = String::from_utf8_lossy(&direct.stdout).to_string();
    // What: the announcement adds exactly one line after the real tool's own output, so the real tool's
    // output must be there byte for byte and the line after it must be the only addition.
    let added: &str = match shadowed_text.strip_prefix(&direct_text) {
        Some(found) => found,
        None => "",
    };
    assert!(
        !added.is_empty(),
        "the real tool's own version output is not the start of the shadowed run's output:\n{shadowed_text}"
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
    assert_ne!(shadowed_text, direct_text, "no announcement line was added");
}
