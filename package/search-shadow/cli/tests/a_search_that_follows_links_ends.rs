//! What:
//! Process-level tests of a shadowed search that follows links:
//! the built shadow is started through a symlink named `grep` over a small folder whose links make a circle,
//! and over a link whose target lies outside the walked folder.
//! Why:
//! Issue 6999's `grep -R` never ended on links in circles and read one file over and over through longer paths;
//! only a real run shows that the shadow's rewritten walk ends,
//! reads each file once,
//! and still searches a file that only a link reaches.
//! Every fixture has its own `PATH` and `HOME`,
//! so nothing of this machine's shadow links takes part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-search-that-follows-links-ends.integration.test.ts
//! const result = spawnBounded(path.join(shadowDirectory, 'grep'), ['-R', '-l', 'needle', 'root'], env);
//! expect(result.timedOut).toBe(false);
//! ```

use monochromatic_empty_home as _;

/// Imports the file-system module,
/// used to make the folder tree,
/// links and capture files.
use std::fs;

/// Imports the owned operating-system text type the process argument list holds.
use std::ffi::OsString;

/// Imports the borrowed path type for the helpers.
use std::path::Path;

/// Imports `PathBuf` for the owned paths kept in the test.
use std::path::PathBuf;

/// Imports `Command` (start the shadow),
/// `Stdio` (capture files) and `ExitStatus` (how it ended).
use std::process::{
    Command,
    Stdio,
};

/// Imports `Duration` and `Instant` for the test's own deadline.
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");` is the built binary under test.
/// Why:
/// The test must run the real shadow,
/// not a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHADOW_EXECUTABLE = path.resolve('target/release/search-shadow');
/// ```
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// What:
/// `const DEADLINE: Duration = Duration::from_secs(5);` is how long one search may take before the test calls it a
/// walk that does not end.
/// Why:
/// Without a guard a regression would hang the whole suite;
/// the fixed search takes about forty milliseconds,
/// so five seconds is over a hundred times it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEADLINE = 5_000;
/// ```
const DEADLINE: Duration = Duration::from_secs(5);

/// What:
/// `struct RunResult` is what one run gave the test:
/// whether the deadline ended it,
/// its exit code,
/// and its two streams.
/// Why:
/// A timed-out run has no useful status to assert on,
/// and separating that flag keeps the failure message clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunResult = { timedOut: boolean; code: number | null; stdout: string; stderr: string };
/// ```
struct RunResult {
    /// Whether the test killed the child because it did not end inside its deadline.
    timed_out: bool,
    /// The exit code,
    /// or nothing for a child a signal ended.
    code: Option<i32>,
    /// Everything the search wrote on standard output.
    stdout: String,
    /// Everything the search wrote on standard error.
    stderr: String,
}

/// What:
/// `fn os_words(words: &[&str]) -> Vec<OsString>` turns borrowed text into the owned argument list a process takes.
/// Why:
/// The cases read better as short literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const osWords = (words: string[]): string[] => [...words];
/// ```
fn os_words(words: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for word in words {
        owned.push(OsString::from(*word));
    }
    return owned;
}

/// What:
/// `struct World` holds the scratch folder,
/// the shadow link folder and the `PATH` one test runs with.
/// Why:
/// Each case needs a folder of its own and a `PATH` that starts with the shadow and then the real `/usr/bin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { scratch: TempDir; path: string; shadowDir: string; home: string };
/// ```
struct World {
    /// The temporary folder that holds the fixture and is removed when the test ends.
    scratch: tempfile::TempDir,
    /// The folder holding the `grep` symlink to the built shadow.
    shadow_directory: PathBuf,
    /// The `PATH` value handed to the child.
    path_variable: String,
    /// The `HOME` value handed to the child,
    /// so no test reads the account's own folder.
    home: PathBuf,
}

/// What:
/// `fn make_world() -> World` builds a scratch folder with a `shadow/grep` link to the built binary and a `PATH`
/// that puts that link before `/usr/bin:/bin`.
/// Why:
/// Every case needs the same environment and a folder of its own under the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeWorld(): World { const scratch = mkdtempSync(join(targetTmp, 'follow-')); ... }
/// ```
fn make_world() -> World {
    let scratch: tempfile::TempDir =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
    let shadow_directory: PathBuf = scratch.path().join("shadow");
    let home: PathBuf = scratch.path().join("home");
    fs::create_dir(&shadow_directory).expect("make the shadow folder");
    fs::create_dir(&home).expect("make the home folder");
    std::os::unix::fs::symlink(SHADOW_EXECUTABLE, shadow_directory.join("grep"))
        .expect("make the shadow grep link");
    let path_variable: String = format!("{}:/usr/bin:/bin", shadow_directory.display());
    return World {
        scratch,
        shadow_directory,
        path_variable,
        home,
    };
}

/// What:
/// `fn run_bounded(world, arguments) -> RunResult` runs the shadow's `grep` link in the scratch folder and answers
/// whether it ended before the deadline and what it printed.
/// Why:
/// A regression to a following walk that does not end must fail the test instead of hanging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runBounded(world: World, args: string[]): RunResult { ... poll tryWait until DEADLINE ... }
/// ```
fn run_bounded(
    world: &World,
    arguments: &[OsString],
) -> RunResult {
    let stdout_path: PathBuf = world.scratch.path().join("stdout.txt");
    let stderr_path: PathBuf = world.scratch.path().join("stderr.txt");
    let stdout_file: fs::File = fs::File::create(&stdout_path).expect("open the stdout capture");
    let stderr_file: fs::File = fs::File::create(&stderr_path).expect("open the stderr capture");
    let mut command: Command = Command::new(world.shadow_directory.join("grep"));
    command.args(arguments);
    command.current_dir(world.scratch.path());
    command.env_clear();
    command.env("PATH", &world.path_variable);
    command.env("HOME", &world.home);
    command.stdin(Stdio::null());
    command.stdout(Stdio::from(stdout_file));
    command.stderr(Stdio::from(stderr_file));
    let mut child = command.spawn().expect("start the shadowed grep");
    let started: Instant = Instant::now();
    let mut timed_out: bool = false;
    let mut code: Option<i32> = None;
    loop {
        match child.try_wait().expect("ask whether the child ended") {
            Some(status) => {
                // What:     `status.code()` is the exit code, or `None` when a signal ended the child.
                // Why:      The test compares it against the command's own success.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // code = status.code;
                // ```
                code = status.code();
                break;
            }
            None => {
                if started.elapsed() >= DEADLINE {
                    // What:     The deadline ran out, so the test kills the child it started.
                    // Why:      A following walk that never ends must fail instead of hanging the suite.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // timedOut = true; child.kill('SIGKILL'); child.wait();
                    // ```
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
    let stdout: String = fs::read_to_string(&stdout_path).expect("read the stdout capture");
    let stderr: String = fs::read_to_string(&stderr_path).expect("read the stderr capture");
    return RunResult {
        timed_out,
        code,
        stdout,
        stderr,
    };
}

/// What:
/// `fn make_ring_fixture(scratch: &Path) -> (PathBuf, Vec<String>)` builds a folder whose twenty-four subfolders
/// are tied into a ring by two links each and one link reaching an outside file,
/// and answers the root and the expected answer paths.
/// Why:
/// Two links per folder make the circle branch,
/// so a walk that follows links opens hundreds of times more paths than files,
/// while every real file and the outside file must appear exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeRingFixture(scratch: string): [string, string[]] { ... }
/// ```
fn make_ring_fixture(scratch: &Path) -> (PathBuf, Vec<String>) {
    let root: PathBuf = scratch.join("root");
    let outside: PathBuf = scratch.join("outside");
    fs::create_dir_all(&root).expect("make the ring root");
    fs::create_dir_all(&outside).expect("make the outside folder");
    let mut expected: Vec<String> = Vec::new();
    let count: usize = 24;
    for index in 0..count {
        let folder: PathBuf = root.join(format!("d{index}"));
        fs::create_dir_all(&folder).expect("make a ring folder");
        fs::write(folder.join("file.txt"), "needle\n").expect("write a ring file");
        expected.push(format!("root/d{index}/file.txt"));
    }
    for index in 0..count {
        let next: usize = (index + 1) % count;
        let next_again: usize = (index + 2) % count;
        std::os::unix::fs::symlink(format!("../d{next}"), root.join(format!("d{index}/next")))
            .expect("make the first ring link");
        std::os::unix::fs::symlink(
            format!("../d{next_again}"),
            root.join(format!("d{index}/next2")),
        )
        .expect("make the second ring link");
    }
    fs::write(outside.join("only.txt"), "needle outside\n").expect("write the outside file");
    std::os::unix::fs::symlink("../outside/only.txt", root.join("link_to_outside.txt"))
        .expect("make the outside link");
    expected.push("root/link_to_outside.txt".to_string());
    expected.sort();
    return (root, expected);
}

/// A `grep -R` over a ring of links ends quickly and lists every real file and the outside file once.
#[test]
fn a_following_search_over_a_link_circle_ends_and_reads_each_file_once() {
    let world: World = make_world();
    let (_root, expected): (PathBuf, Vec<String>) = make_ring_fixture(world.scratch.path());

    let result: RunResult = run_bounded(&world, &os_words(&["-R", "-l", "needle", "root"]));

    assert!(
        !result.timed_out,
        "the search went round the link circle and did not end: {}",
        result.stderr
    );
    assert_eq!(result.code, Some(0), "stderr: {}", result.stderr);
    let mut lines: Vec<String> = result
        .stdout
        .lines()
        .map(|line| {
            return line.to_string();
        })
        .collect();
    lines.sort();
    assert_eq!(
        lines, expected,
        "every file must be listed once and the outside link's file must be searched: stderr: {}",
        result.stderr
    );
}

/// A file that only a link reaches is still searched.
#[test]
fn a_following_search_still_searches_a_file_only_a_link_reaches() {
    let world: World = make_world();
    let root: PathBuf = world.scratch.path().join("root");
    let outside: PathBuf = world.scratch.path().join("outside");
    fs::create_dir_all(&root).expect("make root");
    fs::create_dir_all(&outside).expect("make outside");
    fs::write(root.join("plain.txt"), "plain\n").expect("write plain");
    fs::write(outside.join("only.txt"), "onlyby\n").expect("write outside");
    std::os::unix::fs::symlink("../outside/only.txt", root.join("link_to_outside.txt"))
        .expect("make the outside link");

    let result: RunResult = run_bounded(&world, &os_words(&["-R", "-l", "onlyby", "root"]));

    assert!(!result.timed_out, "stderr: {}", result.stderr);
    assert_eq!(result.code, Some(0), "stderr: {}", result.stderr);
    assert_eq!(
        result.stdout.trim(),
        "root/link_to_outside.txt",
        "the file that only the link reaches must be searched: stderr: {}",
        result.stderr
    );
}
