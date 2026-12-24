//! What:
//!  The controls that no commit service a fixture's command started is alive once the fixture has ended.
//! Why:
//!  A wrapped command that finds no service starts one as a program of its own,
//!  detached from the command:
//!  it is no child of the test process,
//!  and its working folder is `/`.
//!  The two older ends of a fixture see neither such program:
//!  `FixtureService` kills only the children it started,
//!  and `end_processes_working_in` looks only at working folders.
//!  Each control here reads the process table by its own rule,
//!  the arguments that name the fixture,
//!  so it does not agree with the code it checks by construction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! commitAndLetItStartAService(fixture);
//! drop(fixture);
//! expect(processesNaming(fixture.root)).toEqual([]);
//! ```

/// Import the three helpers that make and remove a fixture,
/// from this test program's own support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, remove } from './binary_support_fixture_directories';
/// ```
use crate::support_fixture_directories::{
    fixture,
    remove,
};

/// The type of a fixture,
/// from this test program's own support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixture } from './binary_support_fixture_service';
/// ```
use crate::support_fixture_service::Fixture;

/// The environment every wrapped command of a control runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hermetic, wrapperFirstPath } from './binary_support';
/// ```
use crate::support::{
    hermetic,
    wrapper_first_path,
};

/// Running a command to its end,
/// and native Git in a new repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observe } from './binary_support_observation';
/// import { git, repository } from './binary_support_running_a_command_and_reading_the_answer';
/// ```
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};

/// What:
///     `Path` is a borrowed view of a file path and `PathBuf` an owned one,
///     from the standard library.
/// Why:
///     The controls name fixture folders,
///     which are paths and need not be valid text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     The ids of the processes one of whose arguments is a path inside `root`.
/// Why:
///     A commit service names its journal and socket on its command line,
///     and the fixture is where they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesNaming(root: string): number[];
/// ```
fn processes_naming(root: &Path) -> Vec<i32> {
    // What:     `Vec::new()` is an empty growable array of `i32`, the signed 32-bit integer the kernel uses for a
    //           process id (not `u32`, because `kill` takes the signed one). `mut` says it is changed below.
    // Why:      The ids found are collected here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: number[] = [];
    // ```
    let mut found: Vec<i32> = Vec::new();
    // What:     `read_dir("/proc")` lists the process table as folders; `.expect` fails the test when it cannot,
    //           and `.flatten()` skips the entries that could not be read.
    // Why:      A listing that silently read nothing would make the control pass for no reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync('/proc')) {
    // ```
    for entry in std::fs::read_dir("/proc")
        .expect("the process table")
        .flatten()
    {
        // What:     `let Some(..) = .. else { continue; }` takes the number out when the folder name is one,
        //           and otherwise goes to the next entry.
        // Why:      `/proc` also holds folders that are no process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = Number(entry.name); if (Number.isNaN(pid)) continue;
        // ```
        let Some(pid) = entry.file_name().to_str().and_then(|name| {
            return name.parse::<i32>().ok();
        }) else {
            continue;
        };
        // What:     `cmdline` holds the arguments with a zero byte after each; `unwrap_or_default` gives an empty
        //           list of bytes for a process that ended meanwhile.
        // Why:      The arguments are what names the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = tryRead(`/proc/${pid}/cmdline`) ?? Buffer.alloc(0);
        // ```
        let bytes: Vec<u8> = std::fs::read(entry.path().join("cmdline")).unwrap_or_default();
        // What:     `split` cuts the bytes at each zero, `|byte| ...` being a closure like `(byte) => ...` and
        //           `*byte` the value behind the reference; `from_bytes` views one argument as a path.
        // Why:      `starts_with` of a path compares whole names, so a folder with a longer name does not count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.toString().split('\0').some((argument) => isInside(argument, root))) found.push(pid);
        // ```
        let names_the_fixture: bool = bytes.split(|byte| return *byte == 0).any(|argument| {
            use std::os::unix::ffi::OsStrExt as _;
            return Path::new(std::ffi::OsStr::from_bytes(argument)).starts_with(root);
        });
        if names_the_fixture {
            found.push(pid);
        }
    }
    // What:     A last expression with no `;` is what the function returns.
    // Why:      The caller judges the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found;
    // ```
    return found;
}

/// What:
///     A value that kills the processes naming one folder when it goes out of scope.
/// Why:
///     A control that fails must still leave nothing running,
///     and `Drop` runs on a failed assertion too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using ender = { [Symbol.dispose]: () => killAll(processesNaming(root)) };
/// ```
struct EndsWhatIsLeft(PathBuf);

/// What:
///     `impl Drop for` is the code that runs when a value of the type goes out of scope.
/// Why:
///     See the type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for EndsWhatIsLeft {
    /// What:
    ///     Kill every process naming the folder;
    ///     `&mut self` lends the value for changing.
    /// Why:
    ///     These processes were started by this control's own commit and by nothing else.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const pid of processesNaming(this.root)) process.kill(pid, 'SIGKILL');
    /// ```
    fn drop(&mut self) {
        for pid in processes_naming(self.0.as_path()) {
            // What:     `unsafe` marks a call into the C library, which the compiler cannot check.
            // Why:      `kill` with `SIGKILL` ends the process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.kill(pid, 'SIGKILL');
            // ```
            unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
}

/// What:
///     Make a repository in `held` and commit in it through the wrapper with a runtime folder where no service listens.
/// Why:
///     The wrapper then starts a commit service of its own,
///     detached,
///     which is the service in question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitSoThatAServiceStarts(held: Fixture): void;
/// ```
fn commit_so_that_a_service_starts(held: &Fixture) {
    // What:     `&` lends the fixture and the folder name to the helper without giving them away.
    // Why:      The repository is where the commit is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repo = repository(held, 'repo');
    // ```
    let repo: PathBuf = repository(held, "repo".as_ref());
    std::fs::write(repo.join("file.txt"), b"content\n").expect("file.txt");
    git(held, repo.as_path(), &["add", "--", "file.txt"]);
    let runtime: PathBuf = held.root.join("runtime");
    std::fs::create_dir(runtime.as_path()).expect("the fixture's runtime folder");
    // What:     `Command::new` builds a program start; `timeout` ends the wrapper after a minute.
    // Why:      A control may not wait without a bound. `bounded_for` is not used, because it also starts the
    //           fixture's own service, and this control is about the one the command starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('/usr/bin/timeout', ['--signal=KILL', '60', join(held.root, 'bin/git')]);
    // ```
    let mut command: std::process::Command = std::process::Command::new("/usr/bin/timeout");
    command
        .args(["--signal=KILL", "60"])
        .arg(held.root.join("bin/git"));
    hermetic(&mut command, held, wrapper_first_path(held).as_os_str());
    command
        .env("XDG_RUNTIME_DIR", runtime)
        .current_dir(repo.as_path())
        .args(["commit", "--quiet", "--message=work", "--", "file.txt"]);
    let ran: Observed = observe(&mut command, b"");
    assert_eq!(
        ran.code,
        Some(0),
        "the commit lands: {}",
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
    // What:     `assert!` fails the test when its first argument is false.
    // Why:      This is the positive control: with no service alive here, the checks after it would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(processesNaming(held.root).length).toBeGreaterThan(0);
    // ```
    assert!(
        !processes_naming(held.root.as_path()).is_empty(),
        "the commit started a service that is alive"
    );
}

/// What:
///     `#[test]` marks a function the test runner runs.
/// Why:
///     A fixture that is only dropped,
///     as one is when its control panics,
///     leaves nothing running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a fixture that ends leaves no service its command started', () => { ... });
/// ```
#[test]
fn a_fixture_that_ends_leaves_no_service_its_command_started() {
    let held: Fixture = fixture("ends-a-started-service");
    // What:     `.clone()` makes a second, independent copy of the path.
    // Why:      The path is still needed after the fixture itself is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = held.root;
    // ```
    let root: PathBuf = held.root.clone();
    let _ends: EndsWhatIsLeft = EndsWhatIsLeft(root.clone());
    commit_so_that_a_service_starts(&held);
    // What:     `drop` ends the value now, which runs the fixture's `Drop`.
    // Why:      This is the end of a fixture that reached no `remove`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // held[Symbol.dispose]();
    // ```
    drop(held);
    assert_eq!(
        processes_naming(root.as_path()),
        Vec::<i32>::new(),
        "no process of the ended fixture is alive"
    );
}

/// What:
///     A test that removes its fixture and looks at once,
///     while the fixture value still lives.
/// Why:
///     `remove` deletes the folder,
///     and a service alive at that moment can write into the tree being deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a removed fixture leaves no service its command started', () => { ... });
/// ```
#[test]
fn a_removed_fixture_leaves_no_service_its_command_started() {
    let held: Fixture = fixture("removes-a-started-service");
    let _ends: EndsWhatIsLeft = EndsWhatIsLeft(held.root.clone());
    commit_so_that_a_service_starts(&held);
    remove(&held);
    assert_eq!(
        processes_naming(held.root.as_path()),
        Vec::<i32>::new(),
        "no process of the removed fixture is alive"
    );
}
