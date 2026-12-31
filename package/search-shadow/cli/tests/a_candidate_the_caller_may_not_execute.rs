//! What:
//! End-to-end tests of the PATH lookup when a candidate is a program the caller may not execute.
//! Each test builds a disposable `PATH` of shadow links,
//! a candidate the caller cannot use and a program behind it,
//! starts the built `search-shadow` under the name `grep`,
//! and compares what ran with running the program directly.
//! Why:
//! The unit tests prove which candidate the lookup answers.
//! Only a real process shows what a person meets:
//! a shell and `execvp` pass such a candidate over and run the next one,
//! where the shadow used to commit to it and end the search with status 126 (issue 6774).
//! The fixture's `HOME`,
//! `XDG_RUNTIME_DIR` and `PATH` are its own,
//! so no run reaches the session it was started from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-candidate-the-caller-may-not-execute.integration.test.ts
//! const output = spawnSync(join(shadow, 'grep'), ['needle', 'a.txt'], { env: { HOME, XDG_RUNTIME_DIR, PATH } });
//! assert.deepEqual(output.stdout, spawnSync(real, ['needle', 'a.txt'], ...).stdout);
//! ```

use monochromatic_empty_home as _;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// What:
/// `use std::fs;` imports the file-system module (make the fixture's folders and set a candidate's mode).
/// Why:
/// Every fixture here is a file in a temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Imports the trait that adds `uid()` to file metadata (needed to ask whether this caller is root)
/// and the trait that adds `from_mode` to permissions (needed to give a candidate a mode the owner cannot use).
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};

/// Imports the borrowed and the owned path types of the fixture.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the types a run is held by:
/// the command that starts it,
/// its collected output and how its standard input is attached.
use std::process::{
    Command,
    Output,
    Stdio,
};

/// The built shadow.
const SHADOW_EXECUTABLE: &str = env!("CARGO_BIN_EXE_search-shadow");

/// The search the fixture answers:
/// a pattern and one file beside it.
const ARGUMENTS: [&str; 2] = ["needle", "a.txt"];

/// What:
/// `struct World { ... }` declares a record type holding one fixture:
/// the folder that keeps it alive,
/// the folder of shadow links,
/// the folder of the candidate the caller cannot use,
/// the folder of the program behind it,
/// and the three folders a run is given as its own.
/// Why:
/// Every test starts from the same arrangement and names one part of it;
/// one type keeps the paths in one place instead of a tuple of seven.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type World = { root: string; shadow: string; cannotRun: string; real: string; working: string; home: string; runtime: string };
/// ```
struct World {
    /// The temporary folder everything else is under,
    /// deleted when the test ends.
    /// Its name starts with an underscore because no test reads it:
    /// it is here to keep the folders named below alive.
    _root: tempfile::TempDir,
    /// The folder whose links are first on `PATH`,
    /// as the toolchain puts them.
    shadow_folder: PathBuf,
    /// The folder holding the candidate the caller cannot use.
    cannot_run_folder: PathBuf,
    /// The folder holding the program a run must end at.
    real_folder: PathBuf,
    /// The working directory of a run,
    /// holding `a.txt`.
    working_folder: PathBuf,
    /// The `HOME` a run is given.
    home_folder: PathBuf,
    /// The `XDG_RUNTIME_DIR` a run is given.
    runtime_folder: PathBuf,
}

/// What:
/// `impl World { ... }` adds the two things every test asks of a fixture:
/// how to make one and how to start a program in it.
/// Why:
/// The arrangement is the same in every test and differs only in the candidate written between making and running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class World { static make(): World; run(program: string, args: string[]): SpawnSyncReturns<Buffer>; }
/// ```
impl World {
    /// What:
    /// `fn make() -> World` builds the fixture:
    /// the folders,
    /// a link to the shadow named `grep`,
    /// the input file,
    /// and the home and runtime folders of its own.
    /// Why:
    /// A run must see its own `HOME`,
    /// `XDG_RUNTIME_DIR` and `PATH`,
    /// and nothing else of the session's environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static make() { for (const folder of [...]) fs.mkdirSync(folder); fs.symlinkSync(SHADOW_EXECUTABLE, join(shadow, 'grep')); }
    /// ```
    fn make() -> World {
        let root: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a scratch directory");
        let world: World = World {
            shadow_folder: root.path().join("shadow"),
            cannot_run_folder: root.path().join("cannot-run"),
            real_folder: root.path().join("real"),
            working_folder: root.path().join("work"),
            home_folder: root.path().join("home"),
            runtime_folder: root.path().join("runtime"),
            _root: root,
        };
        for folder in [
            &world.shadow_folder,
            &world.cannot_run_folder,
            &world.real_folder,
            &world.working_folder,
            &world.home_folder,
            &world.runtime_folder,
        ] {
            fs::create_dir_all(folder).expect("make a folder of the fixture");
        }
        std::os::unix::fs::symlink(SHADOW_EXECUTABLE, world.shadow_folder.join("grep"))
            .expect("make the shadow link");
        fs::write(
            world.working_folder.join("a.txt"),
            "alpha needle here\nalpha nothing here\n",
        )
        .expect("write the file a search reads");
        return world;
    }

    /// What:
    /// `fn path_variable(&self) -> String` builds the run's `PATH`:
    /// the shadow links,
    /// the candidate the caller cannot use,
    /// then the program behind it.
    /// Why:
    /// That order is the one a person meets a shadow in,
    /// and it makes the candidate the first answer a lookup could give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pathVariable() { return [this.shadow, this.cannotRun, this.real].join(':'); }
    /// ```
    fn path_variable(&self) -> String {
        let folders: [String; 3] = [
            self.shadow_folder.display().to_string(),
            self.cannot_run_folder.display().to_string(),
            self.real_folder.display().to_string(),
        ];
        return folders.join(":");
    }

    /// What:
    /// `fn run(&self, program: &Path, arguments: &[&str]) -> Output` starts a program in the fixture and collects
    /// its output:
    /// its own working directory,
    /// this fixture's `HOME`,
    /// `XDG_RUNTIME_DIR` and `PATH`,
    /// and nothing else of the session's environment.
    /// Why:
    /// The same call starts the shadow link and,
    /// for the comparison,
    /// the program behind it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(program, args) { return spawnSync(program, args, { cwd: this.working, env: { HOME: this.home, XDG_RUNTIME_DIR: this.runtime, PATH: this.pathVariable() }, stdio: ['ignore', 'pipe', 'pipe'] }); }
    /// ```
    fn run(
        &self,
        program: &Path,
        arguments: &[&str],
    ) -> Output {
        let mut command: Command = Command::new(program);
        command.args(arguments);
        command.current_dir(&self.working_folder);
        // What:     `env_clear()` drops every variable the test run was started with, the session bus address included,
        // so this run sees only the three set below.
        // Why:      A fixture's own `HOME` and `XDG_RUNTIME_DIR` do not by themselves keep a program off the session's
        // bus, and the shadow is exactly the kind of program a session bus must not hear from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // spawnSync takes the whole environment, so an empty env object is this.
        // ```
        command.env_clear();
        command.env("HOME", &self.home_folder);
        command.env("XDG_RUNTIME_DIR", &self.runtime_folder);
        command.env("PATH", self.path_variable());
        // What:     `Stdio::null()` attaches the run's standard input to nothing.
        // Why:      A pipe there would make the search look like a piped search to the shadow's policies.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // stdio[0] = 'ignore'
        // ```
        command.stdin(Stdio::null());
        return command.output().expect("run the program");
    }
}

/// What:
///     `fn the_caller_is_root() -> bool` declares a helper that answers whether this process runs as root.
/// Why:
///     Root may execute any file that carries at least one execute bit,
///     so the modes these tests use deny no caller at all when the tests run as root.
///     They fail with a sentence naming the repair rather than assert something root would rightly contradict,
///     because a suite that passes without the check reports a rule nothing tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCallerIsRoot(): boolean { return process.geteuid() === 0; }
/// ```
fn the_caller_is_root() -> bool {
    // What:     `/proc/self` is a link to this process's own folder in `/proc`, and the kernel gives that folder the
    // owner of the process's effective user; `.uid()` reads that owner number, which is 0 for root.
    // Why:      One `stat` answers the question, with no extra library call and no spawned command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = fs.statSync('/proc/self').uid;
    // ```
    let owner: u32 = fs::metadata("/proc/self").expect("read /proc/self").uid();
    // What:     `owner == 0` is the tail expression, so it is the answer.
    // Why:      Only root owns files as user 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owner === 0;
    // ```
    return owner == 0;
}

/// What:
/// `fn write_candidate(world, folder, marker) -> PathBuf` writes a stand-in for the real tool into one folder of the
/// fixture:
/// a shell script that prints `marker` and the arguments it was given,
/// made executable by a child process.
/// Why:
/// The marker says which program answered,
/// so the output of a run names the program that ran.
/// A child process writes it because a file this process holds open for writing must not be inherited by another
/// test thread's child,
/// or the start is refused with `Text file busy` (issue 6527).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCandidate(folder: string, marker: string): string { const path = join(folder, 'grep'); writeProgram(path, `#!/bin/sh\nprintf '${marker} %s\\n' "$*"\n`); return path; }
/// ```
fn write_candidate(
    folder: &Path,
    marker: &str,
) -> PathBuf {
    let path: PathBuf = folder.join("grep");
    let body: String = format!("#!/bin/sh\nprintf '{marker} %s\\n' \"$*\"\n");
    crate::through_a_child_process::write_program(&path, body.as_bytes());
    return path;
}

/// What:
///     `fn runs_the_tool_behind_a_candidate_the_caller_may_not_execute()` is a test:
///     the first candidate may not be executed by the caller,
///     and the search must end at the program behind it,
///     byte for byte as running that program does.
/// Why:
///     This is the state issue 6774 measured:
///     a copy of `grep` whose mode is `011` behind the shadow ended the search with
///     `search-shadow: could not start ...: Permission denied (os error 13)` and status 126,
///     where `bash` and `env` ran the next `grep` and printed the match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the tool behind a candidate the caller may not execute', () => { ... });
/// ```
#[test]
fn runs_the_tool_behind_a_candidate_the_caller_may_not_execute() {
    if the_caller_is_root() {
        // What:     `panic!` is the failure this test reports when its fixture cannot deny anything.
        // Why:      A suite run as root has to say that the rule went untested, not pass as if it held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('run the suite as a user that is not root');
        // ```
        panic!(
            "root may execute a file with any execute bit, so the mode-011 fixture this test needs denies root nothing: run the suite as a user that is not root"
        );
    }
    let world: World = World::make();
    let cannot_run: PathBuf = write_candidate(&world.cannot_run_folder, "CANNOT RUN");
    // Mode 011: the group and other users may execute it, the owner may not.
    fs::set_permissions(&cannot_run, fs::Permissions::from_mode(0o011))
        .expect("give the candidate a mode its owner cannot use");
    let real: PathBuf = write_candidate(&world.real_folder, "REAL");

    // What:     `Command::new(&cannot_run).output()` tries to start the candidate itself and answers `Err` when the
    // system refuses; `is_err()` is the yes-or-no form of that.
    // Why:      The fixture must be a program this caller really cannot run, or the test says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.throws(() => spawnSync(cannotRun, ARGUMENTS));
    // ```
    let refused_start: bool = Command::new(&cannot_run)
        .args(ARGUMENTS)
        .stdin(Stdio::null())
        .output()
        .is_err();
    assert!(
        refused_start,
        "the fixture did not refuse this caller: {}",
        cannot_run.display()
    );

    let through_shadow: Output = world.run(&world.shadow_folder.join("grep"), &ARGUMENTS);
    let directly: Output = world.run(&real, &ARGUMENTS);

    assert!(
        through_shadow.stderr.is_empty(),
        "the shadow said something: {}",
        String::from_utf8_lossy(&through_shadow.stderr)
    );
    assert_eq!(
        through_shadow.stdout,
        directly.stdout,
        "the shadow's output is not the program's own: {}",
        String::from_utf8_lossy(&through_shadow.stdout)
    );
    assert_eq!(
        through_shadow.status.code(),
        directly.status.code(),
        "the shadow's status is not the program's own"
    );
}

/// What:
///     `fn runs_the_first_candidate_the_caller_may_execute()` is the control of the test above:
///     the first candidate may be executed,
///     and the search must end at it rather than at the program behind it.
/// Why:
///     A lookup that skipped every candidate it could not read,
///     or every candidate behind a shadow,
///     would pass the test above and break this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs the first candidate the caller may execute', () => { ... });
/// ```
#[test]
fn runs_the_first_candidate_the_caller_may_execute() {
    let world: World = World::make();
    let first: PathBuf = write_candidate(&world.cannot_run_folder, "FIRST");
    let real: PathBuf = write_candidate(&world.real_folder, "REAL");

    let through_shadow: Output = world.run(&world.shadow_folder.join("grep"), &ARGUMENTS);
    let the_first_program: Output = world.run(&first, &ARGUMENTS);
    let the_program_behind: Output = world.run(&real, &ARGUMENTS);

    assert_eq!(
        through_shadow.stdout,
        the_first_program.stdout,
        "the shadow did not run the first candidate: {}",
        String::from_utf8_lossy(&through_shadow.stdout)
    );
    assert_ne!(
        the_first_program.stdout, the_program_behind.stdout,
        "the two programs answer the same way, so this test cannot tell them apart"
    );
}

/// What:
///     `fn skips_a_candidate_that_is_a_shadow()` is the guard of the two tests above:
///     a candidate that is a shadow is still skipped without being started,
///     and the program behind it runs.
/// Why:
///     The choice became a test of the caller's right to execute the file,
///     and that test must never become the only test:
///     a copy of the shadow is executable by the caller and must still be passed over,
///     or the shadow starts itself forever (the rule in "Never starts a shadow").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('still skips a candidate that is a shadow', () => { ... });
/// ```
#[test]
fn skips_a_candidate_that_is_a_shadow() {
    let world: World = World::make();
    // A copy of the shadow, under the tool's name and executable by the caller: only the identity text tells it apart.
    crate::through_a_child_process::copy_program(
        Path::new(SHADOW_EXECUTABLE),
        &world.cannot_run_folder.join("grep"),
    );
    let real: PathBuf = write_candidate(&world.real_folder, "REAL");

    let through_shadow: Output = world.run(&world.shadow_folder.join("grep"), &ARGUMENTS);
    let directly: Output = world.run(&real, &ARGUMENTS);

    assert!(
        through_shadow.stderr.is_empty(),
        "the shadow said something: {}",
        String::from_utf8_lossy(&through_shadow.stderr)
    );
    assert_eq!(
        through_shadow.stdout,
        directly.stdout,
        "the shadow did not run the program behind the copy of itself: {}",
        String::from_utf8_lossy(&through_shadow.stdout)
    );
}

/// What:
///     `fn ends_at_a_candidate_whose_interpreter_is_missing()` is the decision test of the interpreter case:
///     the candidate may be executed,
///     its interpreter is not there,
///     and the search ends there with status 126 rather than at the program behind it.
/// Why:
///     This pins what the lookup decides and not what it prints.
///     Measured 2026-11-30 in this round's own fixture:
///     `bash` stops on such a candidate the same way,
///     with status 126 and a line of its own naming the missing interpreter,
///     where `env` passes the candidate over and runs the next program of that name.
///     A shadow that tried the next candidate would have to start this one first to learn it cannot start,
///     and starting a search tool runs its search.
///     The words of the line are another round's (`issue 6781`),
///     so this test reads the status and the output and never the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends at a candidate whose interpreter is missing', () => { ... });
/// ```
#[test]
fn ends_at_a_candidate_whose_interpreter_is_missing() {
    let world: World = World::make();
    // A program the caller may execute, whose first line names an interpreter no machine has.
    let body: &str = "#!/nonexistent/interpreter\nprintf 'NEVER RUNS %s\\n' \"$*\"\n";
    crate::through_a_child_process::write_program(
        &world.cannot_run_folder.join("grep"),
        body.as_bytes(),
    );
    let real: PathBuf = write_candidate(&world.real_folder, "REAL");

    let through_shadow: Output = world.run(&world.shadow_folder.join("grep"), &ARGUMENTS);
    let directly: Output = world.run(&real, &ARGUMENTS);

    assert_eq!(
        through_shadow.status.code(),
        Some(126),
        "the shadow did not end with the system's cannot-start status: {}",
        String::from_utf8_lossy(&through_shadow.stderr)
    );
    assert!(
        through_shadow.stdout.is_empty(),
        "the shadow ran something: {}",
        String::from_utf8_lossy(&through_shadow.stdout)
    );
    assert_eq!(
        directly.status.code(),
        Some(0),
        "the fixture's program behind the candidate does not run"
    );
}

/// What:
///     `fn ends_at_a_candidate_whose_loader_is_missing()` is the decision test of the loader case,
///     the other half of the interpreter case above.
/// Why:
///     The README's paragraph on a candidate that will not start names the interpreter and the loader together,
///     and only the interpreter had a test.
///     The system's answer differs between them:
///     a missing loader is `NotFound` too,
///     where `bash` gives 127 and `env` runs the next program,
///     and the shadow ends at the candidate with 126 either way,
///     with the refused-start parts naming the program it chose.
///     Measured 2026-11-30 in this round's fixture with bash 5.3.20 and coreutils 9.12's `env`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ends at a candidate whose loader is missing', () => { ... });
/// ```
#[test]
fn ends_at_a_candidate_whose_loader_is_missing() {
    let world: World = World::make();
    // What:     `std::env::current_exe()` names this test's own program, which is a compiled program with a loader
    // like any other; `fs::read` copies its bytes.
    // Why:      A program the kernel cannot load without its loader is the fixture, and no smaller one can be built
    // by hand without a linker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = fs.readFileSync(process.execPath);
    // ```
    let compiled: Vec<u8> =
        fs::read(std::env::current_exe().expect("name this test's own program"))
            .expect("read this test's own program");
    let without_its_loader: Vec<u8> = with_a_missing_loader(compiled);
    crate::through_a_child_process::write_program(
        &world.cannot_run_folder.join("grep"),
        &without_its_loader,
    );
    let real: PathBuf = write_candidate(&world.real_folder, "REAL");

    let through_shadow: Output = world.run(&world.shadow_folder.join("grep"), &ARGUMENTS);
    let directly: Output = world.run(&real, &ARGUMENTS);
    let stderr: String = String::from_utf8_lossy(&through_shadow.stderr).to_string();

    assert_eq!(
        through_shadow.status.code(),
        Some(126),
        "the shadow did not end with the system's cannot-start status: {stderr}"
    );
    assert!(
        through_shadow.stdout.is_empty(),
        "the shadow ran something: {}",
        String::from_utf8_lossy(&through_shadow.stdout)
    );
    // The refused-start parts are what a person reads, and this is the mode a search runs in:
    // the announcement's child start is the other one.
    assert!(
        stderr.contains("could not start"),
        "the shadow printed no refused-start part: {stderr}"
    );
    assert!(
        stderr.contains(&world.cannot_run_folder.join("grep").display().to_string()),
        "the refused-start parts name no program: {stderr}"
    );
    assert_eq!(
        directly.status.code(),
        Some(0),
        "the fixture's program behind the candidate does not run"
    );
}

/// What:
/// `fn with_a_missing_loader(program: Vec<u8>) -> Vec<u8>` answers the bytes of an ELF program whose interpreter
/// names a path that does not exist.
/// It reads the ELF header and its program headers,
/// finds the entry that names the interpreter (`PT_INTERP`),
/// and overwrites that text with a path no machine has,
/// padded with NUL bytes to the length the header records.
/// Why:
/// The kernel loads such a file as far as its interpreter and then fails with `NotFound`,
/// which is the case the README's paragraph names and the one `bash` answers with 127.
/// `Vec<u8>` is the owned byte list (its borrowed sibling is `&[u8]`),
/// and it is the type an ELF file is read into.
/// Gotcha:
/// An ELF64 header and a little-endian file are the two shapes this reads;
/// anything else stops the test with a sentence instead of reading the wrong bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withAMissingLoader(program: Buffer): Buffer { /* find PT_INTERP, overwrite its string */ }
/// ```
fn with_a_missing_loader(mut program: Vec<u8>) -> Vec<u8> {
    // What:     `PT_INTERP` is the program-header type that names the program the kernel starts first;
    // `u32` is the 32-bit unsigned integer the header stores it in (its siblings are `u64`, too wide for the field,
    // and `i32`, which is signed).
    // Why:      The header is a list of these, and the interpreter's is the one to rewrite.
    const PT_INTERP: u32 = 3;
    // What:     `e_ident[4]` is the ELF class byte (1 for 32-bit and 2 for 64-bit) and `e_ident[5]` the data byte
    // (1 for little-endian and 2 for big-endian).
    // Why:      The offsets below differ between the two classes, so the class has to be read first.
    let class: u8 = program[4];
    assert!(
        program[5] == 1,
        "this test needs a little-endian program and this test's own program is not one"
    );
    // What:     A tuple of three numbers: where the program headers start (`e_phoff`), how long each is
    // (`e_phentsize`) and how many there are (`e_phnum`).
    // Why:      Walking them needs all three.
    let (header_start, header_size, header_count): (usize, usize, usize) = if class == 2 {
        (
            u64::from_le_bytes(program[0x20..0x28].try_into().expect("eight bytes")) as usize,
            u16::from_le_bytes(program[0x36..0x38].try_into().expect("two bytes")) as usize,
            u16::from_le_bytes(program[0x38..0x3a].try_into().expect("two bytes")) as usize,
        )
    } else if class == 1 {
        (
            u32::from_le_bytes(program[0x1c..0x20].try_into().expect("four bytes")) as usize,
            u16::from_le_bytes(program[0x2a..0x2c].try_into().expect("two bytes")) as usize,
            u16::from_le_bytes(program[0x2c..0x2e].try_into().expect("two bytes")) as usize,
        )
    } else {
        panic!("this test needs an ELF program and this test's own program has class {class}");
    };
    for index in 0..header_count {
        let at: usize = header_start + index * header_size;
        // What:     `p_type` is the first field of a program header; the `if` above reads it as a little-endian
        // `u32` from the four bytes at `at`.
        // Why:      Only the `PT_INTERP` entry names the loader.
        let kind: u32 = u32::from_le_bytes(program[at..at + 4].try_into().expect("four bytes"));
        if kind != PT_INTERP {
            continue;
        }
        // What:     `p_offset` and `p_filesz` say where the entry's bytes sit in the file and how many there are.
        // Why:      The interpreter's text is one of those runs of bytes, and its length is the room a
        // replacement has.
        let (text_start, text_length): (usize, usize) = if class == 2 {
            (
                u64::from_le_bytes(program[at + 8..at + 16].try_into().expect("eight bytes"))
                    as usize,
                u64::from_le_bytes(program[at + 32..at + 40].try_into().expect("eight bytes"))
                    as usize,
            )
        } else {
            (
                u32::from_le_bytes(program[at + 4..at + 8].try_into().expect("four bytes"))
                    as usize,
                u32::from_le_bytes(program[at + 16..at + 20].try_into().expect("four bytes"))
                    as usize,
            )
        };
        // What:     The path written in place of the real loader: a NUL-terminated string of no machine.
        // Why:      Its length has to fit the room the header records, which the assert below keeps true.
        let replacement: &[u8] = b"/nonexistent/loader";
        assert!(
            replacement.len() < text_length,
            "this test needs room in the interpreter's field and the field holds only {text_length} bytes"
        );
        // What:     `[start..start + length].fill(0)` writes a NUL byte over every byte of the old path, and the
        // `copy_from_slice` then writes the new path at the start of that run.
        // Why:      The kernel reads the field as a NUL-terminated string, so the path has to end where the new text
        // ends and nothing of the old one may follow it.
        program[text_start..text_start + text_length].fill(0);
        program[text_start..text_start + replacement.len()].copy_from_slice(replacement);
        return program;
    }
    panic!(
        "this test needs a compiled program with an interpreter and this test's own program has none"
    );
}
