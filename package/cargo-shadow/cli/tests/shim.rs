//! Integration tests:
//! the built binary started as `cargo` and as `cargo-shadow`,
//! against a fake cargo on PATH.

use monochromatic_empty_home as _;

mod paths_of_a_replayed_build;

/// What:
/// `use std::os::unix::ffi::OsStringExt;` imports the trait that adds `OsString::from_vec`,
/// which builds an operating-system string from raw bytes.
/// Why:
/// The control of issue 6802 spells a `PATH` entry whose last byte is `0xFF`,
/// which no text type can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const entry: Buffer = Buffer.from([0x23, 0xff]);
/// ```
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
    symlink,
};

/// What:
/// `use std::os::fd::AsRawFd;` imports the trait that reads an open file's descriptor number.
/// Why:
/// The claim the retry controls hold is locked by that number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A file handle's fd.
/// ```
use std::os::fd::AsRawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
};
use std::sync::mpsc::Receiver;
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use cargo_shadow::constants::EXEC_FAILED_EXIT_CODE;` imports the status every refused start ends with.
/// Why:
/// The control asserts that status and reads the same number inside the line the shadow printed,
/// so a crate that returned another number would fail here rather than pass on a copied literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXEC_FAILED_EXIT_CODE } from 'cargo-shadow/constants';
/// ```
use cargo_shadow::constants::EXEC_FAILED_EXIT_CODE;

use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// What the fake cargo prints first,
/// so the tests can tell its output from the shadow's.
const FAKE_MARKER: &str = "fake-cargo-ran";

/// An exit code no default maps to,
/// so a pass-through is visible.
const DISTINCT_EXIT_CODE: i32 = 9;

/// What:
/// `const THE_LINES_OF_A_REFUSED_START: usize = 3;` is how many lines a refused start prints:
/// the cause,
/// what to do about it,
/// and what the exit status means
/// (`usize` is the unsigned integer wide enough to hold a count on this platform;
/// the siblings `u32` and `u16` hold three too,
/// and `usize` is what a list's length answers).
/// Why:
/// A control that counted two lines would pass on the state this crate printed a line short of,
/// which is what a person met before the repair was printed at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINES_OF_A_REFUSED_START = 3;
/// ```
const THE_LINES_OF_A_REFUSED_START: usize = 3;

/// The crate root inside the catalog repository.
const CRATE_DIR: &str = "package/x/y";

/// The fake cargo:
/// `update --locked` passes on a lock whose first line says satisfied;
/// a plain `update` fixes it;
/// `metadata` prints an empty package list;
/// anything else logs its arguments and prints the marker.
/// Every call is logged.
const FAKE_CARGO: &str = "#!/bin/sh\n\
check_lock() { lock=Cargo.lock; [ -f \"$lock\" ] || lock=package/x/y/Cargo.lock; IFS= read -r first < \"$lock\"; [ \"$first\" = \"# satisfied\" ]; }\n\
echo \"$@\" >> \"$FAKE_CARGO_LOG\"\n\
if [ \"$1\" = update ]; then\n\
  case \" $* \" in\n\
    *\" --locked \"*) if ! check_lock; then exit 1; fi ;;\n\
  esac\n\
  printf '# satisfied\\nversion = 4\\n' > Cargo.lock\n\
  exit 0\n\
fi\n\
if [ \"$1\" = metadata ]; then\n\
  printf '{\"workspace_root\":\"%s\",\"packages\":[]}' \"$PWD\"\n\
  exit 0\n\
fi\n\
case \" $* \" in\n\
  *\" --locked \"*|*\" --frozen \"*) if ! check_lock; then echo 'error: the lock file needs to be updated but --locked was passed' >&2; exit 101; fi ;;\n\
esac\n\
if [ -n \"$FAKE_PRINT_BUILD_DIR\" ]; then echo \"build-dir=${CARGO_BUILD_BUILD_DIR-unset}\"; fi\n\
echo \"fake-cargo-ran $@\"\n\
exit \"${FAKE_CARGO_EXIT:-0}\"\n";

/// One test world:
/// the shadow linked as `cargo`,
/// a fake real cargo,
/// and a catalog repository to run in.
struct World {
    _guard: tempfile::TempDir,
    shadow_directory: PathBuf,
    fake_directory: PathBuf,
    repository: PathBuf,
    log: PathBuf,
}

fn make_world() -> World {
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
    let shadow_directory: PathBuf = guard.path().join("shadow");
    let fake_directory: PathBuf = guard.path().join("fake");
    let repository: PathBuf = guard.path().join("repository");
    for directory in [
        &shadow_directory,
        &fake_directory,
        &repository.join(CRATE_DIR),
    ] {
        std::fs::create_dir_all(directory).expect("make a directory");
    }
    symlink(built_executable(), shadow_directory.join("cargo")).expect("link the shadow as cargo");
    let fake: PathBuf = fake_directory.join("cargo");
    std::fs::write(&fake, FAKE_CARGO).expect("write the fake cargo");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
    std::fs::write(
        repository.join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    std::fs::write(
        repository.join(CRATE_DIR).join("Cargo.toml"),
        "[package]\nname = \"y\"\nversion = \"0.1.0\"\n\n[workspace]\n",
    )
    .expect("manifest");
    let log: PathBuf = guard.path().join("fake-cargo.log");
    return World {
        _guard: guard,
        shadow_directory,
        fake_directory,
        repository,
        log,
    };
}

/// The shadow started as `cargo`,
/// with a `CARGO_HOME` that holds no configuration,
/// so no test run keys a build folder in the user's real build base (`src/lean_keyed_folder.rs`).
fn shadow_command(world: &World) -> Command {
    let mut command: Command = Command::new(world.shadow_directory.join("cargo"));
    command.env("CARGO_HOME", world.shadow_directory.join("cargo-home"));
    return command;
}

fn write_lock(
    world: &World,
    text: &str,
) {
    std::fs::write(world.repository.join(CRATE_DIR).join("Cargo.lock"), text)
        .expect("write the lock");
}

fn read_lock(world: &World) -> String {
    return std::fs::read_to_string(world.repository.join(CRATE_DIR).join("Cargo.lock"))
        .expect("read the lock");
}

fn log_lines(world: &World) -> Vec<String> {
    return std::fs::read_to_string(&world.log)
        .unwrap_or_default()
        .lines()
        .map(|line| {
            return line.to_string();
        })
        .collect();
}

fn path_of(directories: &[&Path]) -> String {
    return directories
        .iter()
        .map(|directory| {
            return directory.to_string_lossy().to_string();
        })
        .collect::<Vec<String>>()
        .join(":");
}

/// Runs the shadow as `cargo` in the crate root with the given CI value.
fn run_shadow(
    world: &World,
    arguments: &[&str],
    ci: &str,
    fake_exit: i32,
) -> Output {
    let path: String = path_of(&[&world.shadow_directory, &world.fake_directory]);
    return shadow_command(world)
        .args(arguments)
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path)
        .env("CI", ci)
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", fake_exit.to_string())
        .output()
        .expect("start the shadow");
}

const SATISFIED: &str = "# satisfied\nversion = 4\n";
const STALE: &str = "# stale\nversion = 4\n";

#[test]
fn a_command_that_resolves_nothing_goes_straight_to_cargo_with_its_own_output_and_status() {
    let world = make_world();
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["fmt", "--check"], "", DISTINCT_EXIT_CODE);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} fmt --check")
    );
    assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE));
    assert_eq!(
        read_lock(&world),
        STALE,
        "a pass-through must not touch the lock"
    );
    assert_eq!(log_lines(&world), vec!["fmt --check".to_string()]);
}

#[test]
fn a_stale_lock_is_updated_before_a_resolving_command_which_then_gets_locked() {
    let world = make_world();
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["check", "--workspace", "-q"], "", 0);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} check --workspace -q --locked")
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(read_lock(&world), SATISFIED);
    let last: Option<String> = log_lines(&world).last().cloned();
    assert_eq!(
        last,
        Some("check --workspace -q --locked".to_string()),
        "the command must not resolve again after the step wrote the lockfile"
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains(CRATE_DIR));
}

#[test]
fn a_missing_lock_is_written_under_the_policy_before_metadata_and_a_build() {
    let lines: [&[&str]; 2] = [
        &["metadata", "--offline", "--format-version", "1"],
        &["build"],
    ];
    for arguments in lines {
        let world = make_world();
        let output = run_shadow(&world, arguments, "", 0);
        let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
        assert_eq!(output.status.code(), Some(0), "{arguments:?}: {stderr}");
        assert_eq!(
            read_lock(&world),
            SATISFIED,
            "{arguments:?}: the missing lock was not written by the step"
        );
        let expected: String = format!("{} --locked", arguments.join(" "));
        assert_eq!(
            log_lines(&world).last().cloned(),
            Some(expected),
            "{arguments:?}: the command was not started with --locked: {:?}",
            log_lines(&world)
        );
    }
}

#[test]
fn in_ci_a_stale_lock_warns_naming_it_then_cargo_runs_with_locked_and_stops_on_its_own_lock_error()
{
    let world = make_world();
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["check"], "true", 0);

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(101), "{stderr}");
    assert!(stderr.contains(CRATE_DIR), "{stderr}");
    assert!(stderr.contains("warning"), "{stderr}");
    assert!(
        stderr.contains("--locked"),
        "the warning must say that --locked was added: {stderr}"
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains(FAKE_MARKER));
    assert_eq!(
        log_lines(&world).last().cloned(),
        Some("check --locked".to_string())
    );
    assert_eq!(read_lock(&world), STALE);
}

#[test]
fn the_users_own_locked_or_frozen_option_is_not_added_twice_and_the_failure_is_cargos() {
    for option in ["--locked", "--frozen"] {
        let world = make_world();
        write_lock(&world, STALE);

        let output = run_shadow(&world, &["check", option], "", 0);

        let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
        assert_eq!(output.status.code(), Some(101), "{option}: {stderr}");
        assert!(stderr.contains(CRATE_DIR), "{option}: {stderr}");
        assert_eq!(
            log_lines(&world).last().cloned(),
            Some(format!("check {option}")),
            "{option}"
        );
        assert_eq!(read_lock(&world), STALE, "{option}");
    }
}

/// What:
/// `const RELATIVE_PATH_ENTRY: &str = "bin"` is the `PATH` entry the control below searches the real cargo on,
/// spelled relative to the folder the shadow is run in.
/// Why:
/// `find_real_cargo` keeps the entry's own spelling (`src/real_binary.rs`),
/// so the program it answers is a relative path,
/// and the install step then starts that path from the folder the command named with `-C`
/// (`src/bounded_run_start.rs`:
/// `program_resolves`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELATIVE_PATH_ENTRY = 'bin';
/// ```
const RELATIVE_PATH_ENTRY: &str = "bin";

/// What:
/// `const ANOTHER_CRATE_DIR: &str = "package/z/w"` is a second crate root of the control's repository,
/// below the same `rust-catalog.toml`,
/// and it is the folder the control's command moves to with `-C`.
/// Why:
/// The state the control builds needs one folder the shadow looks the real cargo up in
/// and a different folder the install step starts it from,
/// and `-C` is the one thing a cargo command line does that moves that second folder (`README.md`).
/// It is no copy of any program's output:
/// it names a folder this test makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_CRATE_DIR = 'package/z/w';
/// ```
const ANOTHER_CRATE_DIR: &str = "package/z/w";

#[test]
fn a_build_whose_install_step_cannot_start_cargo_warns_and_runs_the_command_with_locked() {
    // What: The stand-in real cargo sits in the crate root the shadow is run in, named by the relative
    // `PATH` entry `bin`, and the command moves the step to another crate root with `-C`.
    // Why: That is the state Medium 2 of the alpha.37 and alpha.38 read found the texts of
    // (package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.37-and-alpha.38-of-2026-12-07.md):
    // the install step's own start fails, and the decided answer is pnpm's, recorded in
    // doc/planning/cargo-shadow-update.md ("warns and runs the command anyway, with `--locked` added once"):
    // the shadow prints the step's text, warns, and runs the person's command with `--locked`,
    // so the run ends with a status of that command's own and never with the step's `1`.
    let world = make_world();
    write_lock(&world, SATISFIED);
    // What: `std::fs::create_dir_all(&entry)` makes the folder the relative entry names, inside the crate root
    // the shadow is run in, and `entry.join("cargo")` is the stand-in the step cannot find from the other one.
    // Why: `FAKE_CARGO` is the stand-in the other controls of this file use, so the command's own run is read the
    // same way here; it prints `FAKE_MARKER` and ends with `FAKE_CARGO_EXIT`.
    let entry: PathBuf = world.repository.join(CRATE_DIR).join(RELATIVE_PATH_ENTRY);
    std::fs::create_dir_all(&entry).expect("make the folder the entry names");
    let standin: PathBuf = entry.join("cargo");
    std::fs::write(&standin, FAKE_CARGO).expect("write the stand-in");
    std::fs::set_permissions(&standin, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
    // What: `another` is the second crate root, with its own manifest and its own up-to-date lockfile.
    // Why: The install step only calls cargo for a crate that has a lockfile, so this folder needs one for the
    // step to be reached at all; nothing reads this lock, because the stand-in never starts from here.
    let another: PathBuf = world.repository.join(ANOTHER_CRATE_DIR);
    std::fs::create_dir_all(&another).expect("make the second crate root");
    std::fs::write(
        another.join("Cargo.toml"),
        "[package]\nname = \"w\"\nversion = \"0.1.0\"\n\n[workspace]\n",
    )
    .expect("manifest of the second crate");
    std::fs::write(another.join("Cargo.lock"), SATISFIED).expect("lock of the second crate");
    // What: `another_text` is that folder spelled as the command line carries it, and `-C` takes an absolute path
    // here because a relative one would be read from the folder the shadow stands in, which is the first crate root.
    // Why: The step has to work in the second crate root and the stand-in's own `Cargo.lock` check runs in the first,
    // so both folders are named without a walk between them.
    let another_text: String = another.to_string_lossy().to_string();
    // What: The list the shadow searches holds the shadow's own folder, then the relative entry, then the
    // folders a shell would still find.
    // Why: The program the step chose has to be found in the folder the shadow runs in and not from the folder
    // the step starts it in, and that is what a relative entry spells.
    let path: String = format!(
        "{}:{RELATIVE_PATH_ENTRY}:/usr/bin:/bin",
        world.shadow_directory.display()
    );

    // What: The command is `cargo -C package/z/w build`, run from `package/x/y`, with the stand-in ending at
    // `DISTINCT_EXIT_CODE` so a status of the step's own is told apart from the command's.
    // Why: `build` is the command the brief names, and it is one of `INSTALL_STEP_VERBS` (`src/verb.rs`).
    let output: Output = shadow_command(&world)
        .args(["-C", &another_text, "build"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", DISTINCT_EXIT_CODE.to_string())
        .output()
        .expect("start the shadow");

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    // What: `could not start bin/cargo` is the runner's own first words for a program it could not start
    // (`src/cargo_run.rs`: `"could not start {}: {error}"`), around the sentence `program_resolves` answers
    // (`src/bounded_run_start.rs`: `was not found (os error 2)`).
    // Why: The control has to show the state it builds is the step's own start failure, not another failure of
    // the step.
    assert!(
        stderr.contains(&format!("could not start {RELATIVE_PATH_ENTRY}/cargo")),
        "the step's own start failure did not print the program it could not start: {stderr}"
    );
    // What: `the install step did not complete` is the warning's own words (`src/shim.rs`), and the warning is
    // printed only where the command is then run.
    // Why: A step whose failure stopped the command prints `cargo-shadow: the command was not run` instead
    // (`src/shim.rs`), which the assertion below reads as the state this control rejects.
    assert!(
        stderr.contains("the install step did not complete"),
        "the shadow did not warn that the step failed and the command runs anyway: {stderr}"
    );
    assert!(
        !stderr.contains("the command was not run"),
        "the failed step stopped the command, where the decided answer runs it: {stderr}"
    );
    // What: The stand-in's log holds the arguments of every run, so one line is one run of the person's command.
    // Why: The line proves both halves of the decided answer: the command ran, and `--locked` was added to it
    // once, at the end of the line (`src/shadow_step.rs`: `with_locked`).
    assert_eq!(
        log_lines(&world),
        vec![format!("-C {another_text} build --locked")],
        "the person's command did not run exactly once with --locked added"
    );
    // What: `INSTALL_FAILED_EXIT_CODE` is the `1` the README and the module doc gave this state, and
    // `DISTINCT_EXIT_CODE` is the status the stand-in answered.
    // Why: The decided answer leaves the run's status to the command, so the `1` would be the stop the texts
    // claim and nothing else.
    assert_ne!(
        output.status.code(),
        Some(cargo_shadow::constants::INSTALL_FAILED_EXIT_CODE),
        "the run ended with the install step's own failure status: {stderr}"
    );
    assert_eq!(
        output.status.code(),
        Some(DISTINCT_EXIT_CODE),
        "the run did not end with the status of the command it ran: {stderr}"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} -C {another_text} build --locked"),
        "the command the shadow ran is not the one the person typed plus --locked: {stderr}"
    );
    assert_eq!(
        read_lock(&world),
        SATISFIED,
        "a step that could not start cargo wrote the lockfile it was checking"
    );
}

#[test]
fn locked_goes_before_a_double_dash_so_it_stays_cargos_option_and_not_the_programs() {
    let world = make_world();
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["run", "--", "--flag"], "true", 0);

    assert_eq!(output.status.code(), Some(101));
    assert_eq!(
        log_lines(&world).last().cloned(),
        Some("run --locked -- --flag".to_string())
    );
}

#[test]
fn an_up_to_date_workspace_is_checked_on_the_first_call_and_the_second_starts_no_check_at_all() {
    let world = make_world();
    write_lock(&world, SATISFIED);

    run_shadow(&world, &["check"], "", 0);
    let after_first: usize = log_lines(&world).len();
    let second = run_shadow(&world, &["check"], "", 0);
    let after_second: usize = log_lines(&world).len();

    assert_eq!(second.status.code(), Some(0));
    assert_eq!(
        after_second,
        after_first + 1,
        "the second call may only run the user's own command: {:?}",
        log_lines(&world)
    );
}

#[test]
fn outside_a_catalog_repository_even_a_resolving_command_goes_straight_through() {
    let world = make_world();
    std::fs::remove_file(world.repository.join("rust-catalog.toml")).expect("remove the marker");
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["check"], "true", 0);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(log_lines(&world), vec!["check".to_string()]);
}

#[test]
fn a_literal_dependency_written_by_add_is_warned_about_after_cargo_succeeds_and_the_status_stays_cargos()
 {
    let world = make_world();
    write_lock(&world, SATISFIED);
    std::fs::write(
        world.repository.join(CRATE_DIR).join("Cargo.toml"),
        "[package]\nname = \"y\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n\n[workspace]\n",
    )
    .expect("manifest");

    let output = run_shadow(&world, &["add", "serde"], "", 0);

    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("serde"));
    assert!(String::from_utf8_lossy(&output.stderr).contains("workspace catalog"));
    let failed = run_shadow(&world, &["add", "serde"], "", DISTINCT_EXIT_CODE);
    assert_eq!(failed.status.code(), Some(DISTINCT_EXIT_CODE));
    assert!(
        !String::from_utf8_lossy(&failed.stderr).contains("workspace catalog"),
        "no warning after a failed add"
    );
}

#[test]
fn version_prints_cargos_own_stdout_and_the_notice_on_stderr() {
    let world = make_world();

    for word in ["--version", "-V"] {
        // What: `Command::new` builds a start of the fake cargo itself, without the shadow in front of it.
        // Why: The test compares the shadow's standard output against this same tool's output byte for byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const direct = spawnSync(join(world.fakeDirectory, 'cargo'), [word], { cwd: join(world.repository, CRATE_DIR), env: { FAKE_CARGO_LOG: world.log, FAKE_CARGO_EXIT: '0' } });
        // ```
        let direct = Command::new(world.fake_directory.join("cargo"))
            .arg(word)
            .current_dir(world.repository.join(CRATE_DIR))
            .env("FAKE_CARGO_LOG", &world.log)
            .env("FAKE_CARGO_EXIT", "0")
            .output()
            .expect("run the fake cargo directly");
        let shadowed = run_shadow(&world, &[word], "", 0);
        // What: `assert_eq!` on the two byte vectors compares standard output exactly.
        // Why: The shadow must leave standard output byte for byte as the real tool wrote it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(shadowed.stdout.equals(direct.stdout)).toBe(true);
        // ```
        assert_eq!(shadowed.stdout, direct.stdout, "word {word}");
        // What: `String::from_utf8_lossy` borrows the standard error bytes as text.
        // Why: The notice is text and belongs on standard error, not on standard output.
        assert_eq!(
            String::from_utf8_lossy(&shadowed.stderr),
            format!(
                "cargo-shadow {}, shadowing cargo at {}\n",
                env!("CARGO_PKG_VERSION"),
                world.fake_directory.join("cargo").display()
            ),
            "word {word}"
        );
    }
}

#[test]
fn help_prints_cargos_own_stdout_and_a_section_naming_the_wrapper_on_stderr() {
    let world = make_world();

    for word in ["--help", "-h", "help"] {
        // What: `Command::new` starts the fake cargo with no shadow in front of it for the same word.
        // Why: Standard output must equal what the real tool prints for that help request.
        let direct = Command::new(world.fake_directory.join("cargo"))
            .arg(word)
            .current_dir(world.repository.join(CRATE_DIR))
            .env("FAKE_CARGO_LOG", &world.log)
            .env("FAKE_CARGO_EXIT", "0")
            .output()
            .expect("run the fake cargo directly");
        let shadowed = run_shadow(&world, &[word], "", 0);
        assert_eq!(shadowed.stdout, direct.stdout, "word {word}");
        assert_eq!(
            String::from_utf8_lossy(&shadowed.stderr),
            cargo_shadow::shadow_notice::help_section(&world.fake_directory.join("cargo")),
            "word {word}"
        );
    }
}

#[test]
fn started_under_its_own_name_it_is_not_a_shadow_and_answers_help_and_version() {
    let world = make_world();
    let own: PathBuf = world.shadow_directory.join("cargo-shadow");
    symlink(built_executable(), &own).expect("link under its own name");

    let version = Command::new(&own).arg("--version").output().expect("start");
    let help = Command::new(&own).arg("--help").output().expect("start");

    assert!(String::from_utf8_lossy(&version.stdout).starts_with("cargo-shadow "));
    assert_eq!(version.status.code(), Some(0));
    assert_eq!(help.status.code(), Some(0));
    assert!(!String::from_utf8_lossy(&help.stdout).contains(FAKE_MARKER));
}

#[test]
fn a_missing_real_cargo_is_reported_with_the_not_found_code() {
    let world = make_world();
    let path: String = path_of(&[&world.shadow_directory]);

    let output = shadow_command(&world)
        .arg("fmt")
        .current_dir(&world.repository)
        .env("PATH", path)
        .output()
        .expect("start the shadow");

    assert_eq!(output.status.code(), Some(127));
}

/// What:
/// `const THE_INTERPRETER_THAT_IS_NOT_THERE: &str = "/nonexistent-interpreter-for-the-control";` is the path the
/// fixture `cargo` names as its interpreter,
/// and the word the repair part of the print has to name.
/// Why:
/// One constant is what the fixture's first line holds and what the control expects to read,
/// so a change of either is a change of both.
/// It is made up for this control and names no program this machine has:
/// it is a fixture,
/// not a stand-in for another program's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_INTERPRETER_THAT_IS_NOT_THERE = '/nonexistent-interpreter-for-the-control';
/// ```
const THE_INTERPRETER_THAT_IS_NOT_THERE: &str = "/nonexistent-interpreter-for-the-control";

/// What:
/// `fn a_cargo_naming_an_interpreter_that_is_not_there() -> String` is the whole file such a `cargo` on `PATH` holds:
/// a first line naming an interpreter nothing answers on,
/// so `execve` answers `No such file or directory` for the interpreter and not for this file.
/// Why:
/// The state under test is a start that does not happen,
/// so the file has to be one the kernel refuses and the shadow's own check accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aCargoNamingAnInterpreterThatIsNotThere = (): string => `#!${THE_INTERPRETER_THAT_IS_NOT_THERE}\n`;
/// ```
fn a_cargo_naming_an_interpreter_that_is_not_there() -> String {
    // What:     `format!` builds the first line from the one constant, and its newline ends that line.
    // Why:      The kernel reads the first line as the interpreter's path, and the control reads the same constant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `#!${THE_INTERPRETER_THAT_IS_NOT_THERE}\n`;
    // ```
    return format!("#!{THE_INTERPRETER_THAT_IS_NOT_THERE}\n");
}

/// What:
/// `fn write_a_cargo_the_kernel_will_not_start(world: &World)` puts that file where the search looks,
/// in place of the fake cargo,
/// with the execute bits a start needs.
/// Why:
/// The search chooses the first `cargo` on `PATH` that is no shadow,
/// so the refused file is the one the lookup picks and the start then cannot make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeACargoTheKernelWillNotStart(world: World): void {
///   const fake = path.join(world.fakeDirectory, 'cargo');
///   fs.writeFileSync(fake, aCargoNamingAnInterpreterThatIsNotThere());
///   fs.chmodSync(fake, 0o755);
/// }
/// ```
fn write_a_cargo_the_kernel_will_not_start(world: &World) {
    // What:     `world.fake_directory.join("cargo")` is the file the lookup finds: the name `cargo`, in the folder
    //           behind the shadow on `PATH`.
    // Why:      Replacing the fake cargo keeps the rest of the world as every other control makes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fake: string = path.join(world.fakeDirectory, 'cargo');
    // ```
    let fake: PathBuf = world.fake_directory.join("cargo");
    std::fs::write(&fake, a_cargo_naming_an_interpreter_that_is_not_there())
        .expect("write the cargo the kernel will not start");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
}

/// What:
/// `const THE_LOADER_PATH_OF_THIS_MACHINES_TRUE: &[u8] = b"/lib64/ld-linux-x86-64.so.2\x00";` is the loader path this
/// machine's `/bin/true` is built to need,
/// with the closing zero the binary keeps it with.
/// Why:
/// A compiled program whose loader is not there is one of the states `README.md` lists under "A start that did not
/// happen",
/// and replacing that path inside a copy of `/bin/true` is how a control reaches it without root.
/// The bytes are a copy of what this machine's `/bin/true` holds
/// (measured 2026-12-07T19:43:24-05:00:
/// `readelf --program-headers /bin/true` printed the line
/// `[Requesting program interpreter: /lib64/ld-linux-x86-64.so.2]`),
/// and the writer below fails loudly on a machine whose `/bin/true` names another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LOADER_PATH_OF_THIS_MACHINES_TRUE = Buffer.from('/lib64/ld-linux-x86-64.so.2\0', 'latin1');
/// ```
const THE_LOADER_PATH_OF_THIS_MACHINES_TRUE: &[u8] = b"/lib64/ld-linux-x86-64.so.2\x00";

/// What:
/// `const A_LOADER_PATH_NOTHING_ANSWERS_ON: &[u8] = b"/lib64/ld-linux-x86-64.so.3\x00";` is that same path with its last
/// digit changed,
/// so it is exactly as long as the run it replaces and stands in no file system.
/// Why:
/// The copy has to stay a valid program of the same shape,
/// and only the loader path inside it may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOADER_PATH_NOTHING_ANSWERS_ON = Buffer.from('/lib64/ld-linux-x86-64.so.3\0', 'latin1');
/// ```
const A_LOADER_PATH_NOTHING_ANSWERS_ON: &[u8] = b"/lib64/ld-linux-x86-64.so.3\x00";

/// What:
/// `fn write_a_cargo_whose_loader_is_not_there(world: &World, mode: u32)` puts a copy of this machine's `/bin/true` where
/// the search looks,
/// with the loader path inside it replaced by one nothing answers on,
/// and gives it `mode`.
/// Why:
/// The kernel refuses that start with `No such file or directory` for the loader and not for this file,
/// which is the state whose repair has to say the loader;
/// the mode decides whether the print may read the file to find that out.
/// A program this account may not read is the other state that needs the mode,
/// because the print cannot name the loader and has to say so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeACargoWhoseLoaderIsNotThere(world: World, mode: number): void {
///   const bytes = readFileSync('/bin/true');
///   const at = bytes.indexOf(THE_LOADER_PATH_OF_THIS_MACHINES_TRUE);
///   bytes.set(A_LOADER_PATH_NOTHING_ANSWERS_ON, at);
///   writeFileSync(path.join(world.fakeDirectory, 'cargo'), bytes);
///   chmodSync(path.join(world.fakeDirectory, 'cargo'), mode);
/// }
/// ```
fn write_a_cargo_whose_loader_is_not_there(
    world: &World,
    mode: u32,
) {
    // What:     `std::fs::read("/bin/true")` is a compiled program of this machine as bytes, and `mut` says the run of
    //           bytes below is changed in place.
    // Why:      The loader path inside a compiled program is bytes, and patching it is what makes the kernel find
    //           nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes: Buffer = readFileSync('/bin/true');
    // ```
    let mut bytes: Vec<u8> =
        std::fs::read("/bin/true").expect("read a compiled program of this machine");
    // What:     `bytes.windows(len)` walks every run of that many bytes; `.position(...)` answers the index of the first
    //           run equal to the loader path, or `None` when no run matches.
    // Why:      The loader path may start anywhere in the program, and this is where the patch lands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at: number | undefined = bytes.indexOf(THE_LOADER_PATH_OF_THIS_MACHINES_TRUE);
    // ```
    let at: Option<usize> = bytes
        .windows(THE_LOADER_PATH_OF_THIS_MACHINES_TRUE.len())
        .position(|run| {
            return run == THE_LOADER_PATH_OF_THIS_MACHINES_TRUE;
        });
    // What:     `.expect(...)` takes the index out of the present case and fails the control with that sentence in the
    //           absent case.
    // Why:      Every assertion below rests on the program holding the loader path, so a machine that differs has to say
    //           so rather than let the control pass for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start: number = expectFound(at, '/bin/true is built for another loader path on this machine');
    // ```
    let start: usize = at.expect(
        "/bin/true is built for another loader path on this machine, so this control cannot reach its case",
    );
    // What:     `start + A_LOADER_PATH_NOTHING_ANSWERS_ON.len()` is the index just past that run, and the two constants are
    //           the same length, so the ranges line up.
    // Why:      Only the same number of bytes may be written in place of the run, or the program would move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end: number = start + A_LOADER_PATH_NOTHING_ANSWERS_ON.length;
    // ```
    let end: usize = start + A_LOADER_PATH_NOTHING_ANSWERS_ON.len();
    // What:     `bytes[start..end].copy_from_slice(...)` overwrites that run with the path nothing answers on.
    // Why:      The copy stays a valid program of the same shape, and only the loader it needs changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.set(A_LOADER_PATH_NOTHING_ANSWERS_ON, start);
    // ```
    bytes[start..end].copy_from_slice(A_LOADER_PATH_NOTHING_ANSWERS_ON);
    // What:     The file the lookup finds, beside the shadow on `PATH`, which is where the fake cargo stands.
    // Why:      A compiled program whose loader is gone has to be the `cargo` the search chooses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fake: string = path.join(world.fakeDirectory, 'cargo');
    // ```
    let fake: PathBuf = world.fake_directory.join("cargo");
    std::fs::write(&fake, bytes).expect("write the cargo whose loader is not there");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(mode))
        .expect("give it the mode this control meets the start with");
}

/// What:
/// `fn the_what_to_do_part_of_a_script_whose_interpreter_is_not_there() -> String` is the second line the shadow prints
/// for the fixture `cargo` whose first line names an interpreter nothing answers on,
/// spelt out here as a person meets it.
/// Why:
/// The control compares the whole line the built program wrote,
/// so a word that changed in the crate shows up here rather than passing on a fragment,
/// and the sentence has to name the interpreter,
/// because that is the file a person has to put there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAScriptWhoseInterpreterIsNotThere = (): string => `cargo-shadow: what to do: the file exists and is executable, and the first line it holds names the interpreter ${THE_INTERPRETER_THAT_IS_NOT_THERE}, ...`;
/// ```
fn the_what_to_do_part_of_a_script_whose_interpreter_is_not_there() -> String {
    // What:     `format!` builds the line from the interpreter's own constant and the words the crate prints.
    // Why:      A literal copy of the path would pass on a crate that named another file than the fixture names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: what to do: the file exists and is executable, and the first line it holds names the interpreter ${THE_INTERPRETER_THAT_IS_NOT_THERE}, which is not there: name an interpreter that is there on that line, or replace the file with a program this machine can run, then run the command again`;
    // ```
    return format!(
        "cargo-shadow: what to do: the file exists and is executable, and the first line it holds names the interpreter {THE_INTERPRETER_THAT_IS_NOT_THERE}, which is not there: name an interpreter that is there on that line, or replace the file with a program this machine can run, then run the command again"
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_compiled_program_whose_loader_is_not_there() -> String` is the second line the shadow
/// prints for a compiled `cargo` the kernel cannot find the loader of,
/// spelt out here as a person meets it.
/// Why:
/// A missing loader and a missing interpreter answer the kernel with the same words,
/// so the sentence about the loader is the only part that tells a person which of the two files is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfACompiledProgramWhoseLoaderIsNotThere = (): string => 'cargo-shadow: what to do: the file exists and is executable and is a compiled program, ...';
/// ```
fn the_what_to_do_part_of_a_compiled_program_whose_loader_is_not_there() -> String {
    // What:     `format!` puts the loader path the fixture wrote into the program into the sentence twice:
    //           once for what is missing and once for the install.
    // Why:      The sentence names the loader by the path the program itself carries,
    //           because that is the file a person has to install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: what to do: the file exists and is executable and is a compiled program, and the loader it names is ${loader}, which is not there: use a build of the program made for this machine, or install ${loader}, then run the command again`;
    // ```
    let loader: &str = std::str::from_utf8(&A_LOADER_PATH_NOTHING_ANSWERS_ON[..A_LOADER_PATH_NOTHING_ANSWERS_ON.len() - 1])
        .expect("the loader path nothing answers on is text");
    return format!(
        "cargo-shadow: what to do: the file exists and is executable and is a compiled program, and the loader it names is {loader}, which is not there: use a build of the program made for this machine, or install {loader}, then run the command again"
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_program_this_program_may_not_read(program: &Path) -> String` is the second line the
/// shadow prints for a compiled `cargo` whose first line it cannot read,
/// spelt out here as a person meets it.
/// Why:
/// The state is a mode,
/// so the line has to name the file whose mode it is and the command that changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAProgramThisProgramMayNotRead = (program: string): string => `cargo-shadow: what to do: give the file a mode this account can read (\`chmod u+r\` on ${program}), ...`;
/// ```
fn the_what_to_do_part_of_a_program_this_program_may_not_read(program: &Path) -> String {
    // What:     `format!` puts the program's own path into the repair, because the `chmod` that repairs the state names
    //           it.
    // Why:      A person has one command to type, and the line gives it whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: what to do: give the file a mode this account can read (\`chmod u+r\` on ${program}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real \`cargo\` again, which writes a whole new copy of the program into place`;
    // ```
    return format!(
        "cargo-shadow: what to do: give the file a mode this account can read (`chmod u+r` on {}), then run the command again so that the line can name the interpreter or loader that is missing, or install the real `cargo` again, which writes a whole new copy of the program into place",
        program.display()
    );
}

/// What:
/// `fn the_exit_status_part() -> String` is the third line a refused start prints,
/// spelt out here as a person meets it.
/// Why:
/// The control compares the whole line the built program wrote,
/// so a word that changed in the crate shows up here rather than passing on a fragment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theExitStatusPart = (): string => `cargo-shadow: exit status: ...`;
/// ```
fn the_exit_status_part() -> String {
    // What:     The number comes from the crate's own constant, and the words are the line itself.
    // Why:      A control that read the number from a literal would pass on a crate that returned another status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: exit status: cargo-shadow exits with ${EXEC_FAILED_EXIT_CODE}, ...`;
    // ```
    return format!(
        "cargo-shadow: exit status: cargo-shadow exits with {EXEC_FAILED_EXIT_CODE}, the shell convention for a program that was found but could not be started; the command you ran therefore reports {EXEC_FAILED_EXIT_CODE}, not an exit status of cargo's own, and nothing of cargo ran",
        EXEC_FAILED_EXIT_CODE = cargo_shadow::constants::EXEC_FAILED_EXIT_CODE
    );
}

/// The state this control holds:
/// the lookup chooses a `cargo` the kernel will not start,
/// so no cargo ran and the shadow reports that in its three parts and with its own status.
/// Why it is worth a control:
/// the lines are the only text a person sees for a start that did not happen,
/// a status a reader cannot tell apart from cargo's own is what a script acts on,
/// and the kernel answers this state with the same words it answers a missing loader with,
/// so the part that names the interpreter is what makes the repair usable.
#[test]
fn a_start_the_kernel_refuses_prints_the_cause_what_to_do_and_the_exit_status_on_both_paths() {
    let world = make_world();
    write_a_cargo_the_kernel_will_not_start(&world);

    // What:     The exec path: `fmt --check` needs no notice, so the shadow replaces itself with the program it found.
    // Why:      This is the path a person's own command takes, and the one that used to print the cause alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const execMode = runShadow(world, ['fmt', '--check'], '', 0);
    // ```
    let exec_mode = run_shadow(&world, &["fmt", "--check"], "", 0);
    let line: String = String::from_utf8_lossy(&exec_mode.stderr).to_string();

    assert_eq!(
        exec_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start: {line}"
    );
    // What:     `line.lines()` splits what the shadow wrote into the lines a person reads.
    // Why:      The cause, the repair and the part about the status are three lines, and none may be missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed: string[] = line.split('\n');
    // ```
    let printed: Vec<&str> = line.lines().collect();
    assert_eq!(
        printed.len(),
        THE_LINES_OF_A_REFUSED_START,
        "a refused start prints the cause, what to do and what its status means: {line}"
    );
    assert_eq!(
        printed[0],
        format!(
            "cargo-shadow: could not start {}: No such file or directory (os error 2)",
            world.fake_directory.join("cargo").display()
        ),
        "the first line names the program the search chose and what the kernel found: {line}"
    );
    assert_eq!(
        printed[1],
        the_what_to_do_part_of_a_script_whose_interpreter_is_not_there(),
        "the second line names the interpreter the first line of the file names, because the file itself is there: {line}"
    );
    assert_eq!(
        printed[2],
        the_exit_status_part(),
        "the third line says what the exit status means: {line}"
    );
    assert!(
        exec_mode.stdout.is_empty(),
        "no cargo ran, so nothing is on standard output: {}",
        String::from_utf8_lossy(&exec_mode.stdout)
    );

    // What:     The spawn path: `--version` keeps the shadow alive for the notice, so it starts the program as a child.
    // Why:      The two paths print one text for one fault, and a part that only one of them printed would be this
    //           control's defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawnMode = runShadow(world, ['--version'], '', 0);
    // ```
    let spawn_mode = run_shadow(&world, &["--version"], "", 0);
    assert_eq!(
        spawn_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        ": {line}"
    );
    assert_eq!(
        String::from_utf8_lossy(&spawn_mode.stderr),
        line,
        "the exec path and the spawn path must print one text for one fault"
    );
}

/// The state this control holds:
/// the lookup chooses a compiled `cargo` whose loader the kernel cannot find,
/// which answers the same words an interpreter that is not there answers.
/// Why it is worth a control:
/// `README.md` lists a missing loader as a state of its own,
/// and the whole point of the repair part is that a person is told which of the two files is missing,
/// so this state must say the loader and not the interpreter.
#[test]
fn a_start_whose_loader_is_not_there_says_the_loader_on_both_paths() {
    let world = make_world();
    write_a_cargo_whose_loader_is_not_there(&world, 0o755);

    // What:     The exec path, which replaces the shadow's process with the program it found.
    // Why:      This is the path a person's own command takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const execMode = runShadow(world, ['fmt', '--check'], '', 0);
    // ```
    let exec_mode = run_shadow(&world, &["fmt", "--check"], "", 0);
    let line: String = String::from_utf8_lossy(&exec_mode.stderr).to_string();

    assert_eq!(
        exec_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start: {line}"
    );
    let printed: Vec<&str> = line.lines().collect();
    assert_eq!(
        printed.len(),
        THE_LINES_OF_A_REFUSED_START,
        "a refused start prints the cause, what to do and what its status means: {line}"
    );
    assert_eq!(
        printed[0],
        format!(
            "cargo-shadow: could not start {}: No such file or directory (os error 2)",
            world.fake_directory.join("cargo").display()
        ),
        "the kernel names the program and the words it answers with, which are the same words a missing interpreter answers: {line}"
    );
    assert_eq!(
        printed[1],
        the_what_to_do_part_of_a_compiled_program_whose_loader_is_not_there(),
        "the second line says the loader is what is missing, not the program and not an interpreter: {line}"
    );
    assert_eq!(
        printed[2],
        the_exit_status_part(),
        "the third line says what the exit status means: {line}"
    );
    assert!(
        exec_mode.stdout.is_empty(),
        "no cargo ran, so nothing is on standard output: {}",
        String::from_utf8_lossy(&exec_mode.stdout)
    );

    let spawn_mode = run_shadow(&world, &["--version"], "", 0);
    assert_eq!(
        spawn_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        ": {line}"
    );
    assert_eq!(
        String::from_utf8_lossy(&spawn_mode.stderr),
        line,
        "the exec path and the spawn path must print one text for one fault"
    );
}

/// What:
/// `const RUNNABLE_BUT_UNREADABLE_MODE: u32 = 0o111;` is a mode this account may run a program with and may not read it
/// with
/// (`u32` is the mode's own width;
/// the siblings `u16` and `usize` would hold the value,
/// and `from_mode` takes `u32`).
/// Why:
/// The print reads the program's first line to name what is missing,
/// and a mode that denies the read is the state whose repair is that mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNNABLE_BUT_UNREADABLE_MODE = 0o111;
/// ```
const RUNNABLE_BUT_UNREADABLE_MODE: u32 = 0o111;

/// The state this control holds:
/// the lookup chooses a compiled `cargo` whose loader is not there and whose file this account may not read,
/// so the print cannot name the loader and says which mode lets the next line name it.
/// Why it is worth a control:
/// a `chmod u+r` is the one repair that makes the next print name the missing loader,
/// and this control carries that repair out and reads what the shadow says next.
#[test]
fn a_start_of_a_program_this_program_may_not_read_says_which_mode_to_change() {
    let world = make_world();
    write_a_cargo_whose_loader_is_not_there(&world, RUNNABLE_BUT_UNREADABLE_MODE);
    let fake: PathBuf = world.fake_directory.join("cargo");
    // What: whether this account reads the mode-0o111 stand-in anyway occupies this control.
    // Why: a run as root does, and the start then names the missing loader instead of the mode (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(fake)) skipOrFail('this account may read a file of mode 0o111...')
    // ```
    if std::fs::File::open(&fake).is_ok() {
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
            .expect("make the file readable");
        // What: the test's name is the name the runner gave its thread.
        // Why: the task leaves a test out of its run by that name.
        let test: String = std::thread::current()
            .name()
            .map(str::to_string)
            .unwrap_or_else(|| {
                return "a_start_of_a_program_this_program_may_not_read_says_which_mode_to_change"
                    .to_string();
            });
        panic!(
            "cargo-shadow tests: not run [{test}]: this account may read a file of mode 0o111, as a test run as root does, so the arm for a program this account may not read cannot be shown here"
        );
    }

    // What:     The exec path, which replaces the shadow's process with the program it found.
    // Why:      A program of mode `0o111` is one the lookup accepts and the start cannot make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const execMode = runShadow(world, ['fmt', '--check'], '', 0);
    // ```
    let exec_mode = run_shadow(&world, &["fmt", "--check"], "", 0);
    let line: String = String::from_utf8_lossy(&exec_mode.stderr).to_string();

    assert_eq!(
        exec_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start: {line}"
    );
    let printed: Vec<&str> = line.lines().collect();
    assert_eq!(
        printed.len(),
        THE_LINES_OF_A_REFUSED_START,
        "a refused start prints the cause, what to do and what its status means: {line}"
    );
    assert_eq!(
        printed[1],
        the_what_to_do_part_of_a_program_this_program_may_not_read(&fake),
        "the second line names the mode that lets the next print name what is missing: {line}"
    );
    assert_eq!(
        printed[2],
        the_exit_status_part(),
        "the third line says what the exit status means: {line}"
    );

    // What:     The repair the second line names is carried out here: the file becomes readable to this account.
    // Why:      A repair a person is told to type has to make the next run say something truer,
    //           or the line is advice nobody can follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(fake, 0o755);
    // ```
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755))
        .expect("make the file readable");
    let repaired = run_shadow(&world, &["fmt", "--check"], "", 0);
    let repaired_line: String = String::from_utf8_lossy(&repaired.stderr).to_string();
    let repaired_parts: Vec<&str> = repaired_line.lines().collect();
    assert_eq!(
        repaired_parts.get(1).copied(),
        Some(the_what_to_do_part_of_a_compiled_program_whose_loader_is_not_there().as_str()),
        "after the mode is changed the same state names the loader that is missing: {repaired_line}"
    );
}

/// What:
/// `fn the_what_to_do_part_of_a_program_another_process_holds_open_for_writing(program: &Path) -> String` is the second
/// line the shadow prints for a `cargo` this test holds open for writing,
/// spelt out here as a person meets it.
/// Why:
/// The kernel answers `Text file busy` for a write that has not ended,
/// and the repair is to wait for it rather than to change anything on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWhatToDoPartOfAProgramAnotherProcessHoldsOpenForWriting = (program: string): string => `cargo-shadow: what to do: wait for the write that holds it open to finish, ...`;
/// ```
fn the_what_to_do_part_of_a_program_another_process_holds_open_for_writing(
    program: &Path
) -> String {
    // What:     `format!` puts the program's path where the `lsof` command names it, because that is how a person finds
    //           the writer.
    // Why:      The line gives the command whole, so a person needs no second thought about which process to look for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: what to do: wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (\`lsof\` on ${program} names the process holding it open), then run the command again`;
    // ```
    return format!(
        "cargo-shadow: what to do: wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (`lsof` on {} names the process holding it open), then run the command again",
        program.display()
    );
}

/// The state this control holds:
/// the lookup chooses a `cargo` this test holds open for writing,
/// so the kernel refuses the start with `Text file busy`.
/// Why it is worth a control:
/// an install or an upgrade writing the real cargo is the state a person meets by accident,
/// and the only repair is to wait for that write to end.
#[test]
fn a_start_of_a_program_held_open_for_writing_says_to_let_the_write_end() {
    let world = make_world();
    write_lock(&world, SATISFIED);
    let fake: PathBuf = world.fake_directory.join("cargo");

    // What:     `std::fs::OpenOptions::new().write(true).open(&fake)` opens the file for writing without cutting it short,
    //           and the binding keeps it open for as long as it lives: that open file is the write the kernel sees.
    // Why:      `execve` refuses a file any process holds open for writing, which is the state under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = openSync(fake, 'r+');
    // ```
    let writer: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(&fake)
        .expect("hold the fake cargo open for writing");

    // What:     The exec path, run while the file is open for writing.
    // Why:      A program a person starts after an upgrade began writing it meets this refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const execMode = runShadow(world, ['fmt', '--check'], '', 0);
    // ```
    let exec_mode = run_shadow(&world, &["fmt", "--check"], "", 0);
    let line: String = String::from_utf8_lossy(&exec_mode.stderr).to_string();

    assert_eq!(
        exec_mode.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "the status of a refused start: {line}"
    );
    let printed: Vec<&str> = line.lines().collect();
    assert_eq!(
        printed.len(),
        THE_LINES_OF_A_REFUSED_START,
        "a refused start prints the cause, what to do and what its status means: {line}"
    );
    assert_eq!(
        printed[0],
        format!(
            "cargo-shadow: could not start {}: Text file busy (os error 26)",
            fake.display()
        ),
        "the first line names the program the search chose and what the kernel found: {line}"
    );
    assert_eq!(
        printed[1],
        the_what_to_do_part_of_a_program_another_process_holds_open_for_writing(&fake),
        "the second line says to wait for the write that holds the file open: {line}"
    );
    assert_eq!(
        printed[2],
        the_exit_status_part(),
        "the third line says what the exit status means: {line}"
    );

    // What:     `drop(writer)` closes the open file this test held for writing, which is the repair the second line names;
    //           `drop` is the call that ends a value's life.
    // Why:      The control then runs the same command again and reads what the repair made happen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // closeSync(writer);
    // ```
    drop(writer);
    let repaired = run_shadow(&world, &["fmt", "--check"], "", DISTINCT_EXIT_CODE);
    assert_eq!(
        String::from_utf8_lossy(&repaired.stdout).trim_end(),
        format!("{FAKE_MARKER} fmt --check"),
        "after the write ended the same command ran the program the search chose: {}",
        String::from_utf8_lossy(&repaired.stderr)
    );
    assert_eq!(
        repaired.status.code(),
        Some(DISTINCT_EXIT_CODE),
        "the program the search chose answers its own status once it runs"
    );
}

/// The pound sign byte followed by one that begins no text.
/// This is the first entry of the list in the control below,
/// and no text type can hold it.
/// It is a boundary input of the test rather than a copy of any program's output.
const NOT_TEXT: [u8; 2] = [b'#', 0xff];

#[test]
fn runs_the_real_tool_after_a_path_entry_that_is_not_valid_text() {
    // What: The list's first entry holds the byte `0xFF`, which no text type can hold,
    // and the stand-in real cargo sits in the
    // entry behind it.
    // Why: The shadow used to read the whole value as text, fail on it,
    // and answer that no real cargo was on the list (issue
    // 6802). The entry names no folder that exists, which is the shape a shell also passes over,
    // so nothing on this machine has
    // to hold a name that is not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = Buffer.concat([Buffer.from([0x23, 0xff]), Buffer.from(':'), Buffer.from(world.fake_directory)]);
    // ```
    let world = make_world();
    write_lock(&world, STALE);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&NOT_TEXT);
    bytes.push(b':');
    bytes.extend_from_slice(world.fake_directory.as_os_str().as_encoded_bytes());
    let path_variable: std::ffi::OsString = std::ffi::OsString::from_vec(bytes);

    let output = shadow_command(&world)
        .args(["fmt", "--check"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", &path_variable)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", DISTINCT_EXIT_CODE.to_string())
        .output()
        .expect("start the shadow");

    // What: `String::from_utf8_lossy(&output.stdout)` reads the stand-in's standard output; the stand-in prints text,
    // so the lossy
    // read loses nothing here.
    // Why: The answer must be the stand-in's own output, not a line of the shadow's.
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} fmt --check"),
        "the shadow did not run the stand-in behind the entry that is not text: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(DISTINCT_EXIT_CODE),
        "the shadow did not pass the stand-in's own status through"
    );
    assert_eq!(log_lines(&world), vec!["fmt --check".to_string()]);
}

#[test]
fn an_unset_path_says_that_the_variable_is_missing() {
    // What: The variable is removed from the shadow's environment, and the shadow is asked for its version.
    // Why: The sentence about a list with no real cargo is false when there is no list at all,
    // and a reader sent to fix a
    // `PATH` that is not there is sent to nothing (issue 6802).
    let world = make_world();

    let output = shadow_command(&world)
        .args(["--version"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env_remove("PATH")
        .output()
        .expect("start the shadow");

    let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(127),
        "the shadow did not end with the status a missing program is given: {said}"
    );
    assert!(
        said.contains("PATH is not set"),
        "the shadow does not say the variable is missing: {said}"
    );
    assert!(
        said.contains("no default path"),
        "the shadow does not say it keeps no default path of its own: {said}"
    );
    assert!(
        !said.contains("no real cargo found on PATH"),
        "the shadow asked its reader to fix a list that is not there: {said}"
    );
}

#[test]
fn an_empty_path_entry_is_skipped_on_purpose() {
    // What: The list is one empty entry followed by the stand-in's folder,
    // and the crate root holds an executable file named
    // `cargo` that a shell would run, because a shell reads the empty entry as the folder the command stands in.
    // Why: The shadow skips that entry on purpose,
    // so the folder a cargo command was pointed at cannot choose the program that
    // runs it; the one case this loses is a real cargo reachable only through the empty entry (issue 6802).
    let world = make_world();
    write_lock(&world, STALE);
    let in_the_folder: PathBuf = world.repository.join(CRATE_DIR).join("cargo");
    std::fs::write(&in_the_folder, "#!/bin/sh\nexit 42\n").expect("write the file in the folder");
    std::fs::set_permissions(&in_the_folder, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
    let path_variable: String = format!(":{}", world.fake_directory.display());

    let output = shadow_command(&world)
        .args(["fmt", "--check"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path_variable)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", DISTINCT_EXIT_CODE.to_string())
        .output()
        .expect("start the shadow");

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} fmt --check"),
        "the empty entry chose the file in the folder the command stood in: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(DISTINCT_EXIT_CODE));
}

#[test]
fn cargo_update_is_answered_as_pnpm_update_and_cargos_own_resolver_never_sees_the_bare_command() {
    let world = make_world();
    write_lock(&world, SATISFIED);

    let output = run_shadow(&world, &["update"], "", 0);

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<String> = log_lines(&world);
    assert!(
        lines.iter().any(|line| {
            return line.contains("generate-lockfile");
        }),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| {
            return line == "update";
        }),
        "the bare cargo update must not reach cargo: {lines:?}"
    );
}

#[test]
fn cargo_update_locked_is_pnpm_install_frozen_lockfile_and_fails_naming_a_stale_lock() {
    let world = make_world();
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["update", "--locked"], "", 0);

    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(CRATE_DIR), "{message}");
    // A nonzero status alone also occurs when Cargo cannot read the configuration.
    // Identify the check that failed without promising that an update will repair it.
    assert!(
        message.contains("cargo update --workspace --locked"),
        "{message}"
    );
    assert!(!message.contains("need an update to satisfy"), "{message}");
    assert_eq!(read_lock(&world), STALE);
}

#[test]
fn cargo_generate_lockfile_keeps_locked_versions_by_running_the_install_step_instead() {
    let world = make_world();
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["generate-lockfile"], "", 0);

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(read_lock(&world), SATISFIED);
    assert!(!log_lines(&world).iter().any(|line| {
        return line.contains("generate-lockfile");
    }));
}

#[test]
fn precise_for_an_indirect_dependency_is_refused_as_pnpm_refuses_it() {
    let world = make_world();
    write_lock(&world, SATISFIED);

    let output = run_shadow(&world, &["update", "serde", "--precise", "1.0.0"], "", 0);

    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("not a direct dependency"), "{message}");
    assert!(
        message.contains("CARGO_SHADOW_TRUST_BASE=<commit> cargo check"),
        "{message}"
    );
    assert!(message.contains("package/x/y/Cargo.lock"), "{message}");
    assert!(message.contains("[patch]"), "{message}");
    assert!(!log_lines(&world).iter().any(|line| {
        return line.contains("--precise");
    }));
}

#[test]
fn outside_a_catalog_repository_cargo_update_goes_to_cargo_untouched() {
    let world = make_world();
    std::fs::remove_file(world.repository.join("rust-catalog.toml")).expect("remove the marker");
    write_lock(&world, STALE);

    let output = run_shadow(&world, &["update", "-p", "serde"], "", 0);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(log_lines(&world), vec!["update -p serde".to_string()]);
}

/// A launcher:
/// a `cargo` that runs the shadow again,
/// as the toolchain plan's launcher-backed links do.
/// It carries a nesting counter in the environment and gives up (exit 99) at the fourth nested level,
/// so a regression of the loop guard fails fast with a small process tree instead of looping;
/// it also counts its runs in a file.
fn write_launcher(world: &World) -> (PathBuf, PathBuf) {
    let directory: PathBuf = world
        .shadow_directory
        .parent()
        .expect("a parent")
        .join("launcher");
    std::fs::create_dir_all(&directory).expect("make the launcher directory");
    let count: PathBuf = directory.join("count");
    let script: String = format!(
        "#!/bin/sh\ndepth=$((${{LAUNCHER_DEPTH:-0}} + 1))\necho \"run $depth ${{MONOCHROMATIC_SHADOW_STARTED_BY:-none}}\" >> '{count}'\nif [ \"$depth\" -gt 3 ]; then echo 'launcher nested too deep' >&2; exit 99; fi\nexport LAUNCHER_DEPTH=$depth\nexec '{shadow}' \"$@\"\n",
        count = count.display(),
        shadow = world.shadow_directory.join("cargo").display()
    );
    let launcher: PathBuf = directory.join("cargo");
    std::fs::write(&launcher, script).expect("write the launcher");
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
    return (directory, count);
}

//region the helper of this file
// What the region covers: the two waits every control above runs the shadow through, reading each child's streams while it runs.

/// How long a writer the command left behind is given to close its pipe once the command's process group was killed.
/// Why:
/// A killed process's descriptors close as it is torn down,
/// which took 1 ms to 5 ms in the probes beside `REAP_BOUND` in `src/bounded_run.rs`,
/// so five seconds is only ever reached by a writer that nothing can end.
const WRITER_END_GRACE: Duration = Duration::from_secs(5);

/// How often a running command is asked whether it ended.
const POLL: Duration = Duration::from_millis(50);

/// How many cargo calls one resolving run makes one after another at most.
/// Why:
/// The install step updates the lockfile,
/// updates it again when the first update did not settle it,
/// checks it against its manifests,
/// and then the user's own command runs:
/// five calls,
/// which is what this file's own fake cargo logged for a fixed run
/// (`update --workspace --locked --offline`,
/// `update --workspace --offline`,
/// two `metadata` calls,
/// and `check -q`).
/// The program bounds each of those calls and never the run,
/// and no call of this fixture takes anything like its allowance,
/// so one more call would still end far inside the bound below.
const RUN_CALLS: u64 = 5;

/// How long a run of the built shadow may take here before the control ends it.
/// Why:
/// The bound ends a run that hangs,
/// and it must never decide a healthy run's outcome:
/// a control that fails on this machine's speed measures the machine and not the program.
/// The program allows each cargo call `CARGO_CALL_SECONDS` and allows a run no bound at all,
/// so the bound of a run is that allowance times the calls a run makes in sequence.
/// Its predecessor was twenty seconds of wall clock,
/// which no healthy run on this host was bounded by:
/// with it the control could not tell a loop from a slow machine,
/// and its message claimed a loop either way.
const RUN_BOUND: Duration =
    Duration::from_secs(cargo_shadow::cargo_run::CARGO_CALL_SECONDS * RUN_CALLS);

/// What a chain that must not nest did.
enum ChainEnd {
    /// The command ended by itself,
    /// with its complete output.
    Ended(Output),
    /// A launcher was entered at a depth other than the first shadow's:
    /// the second start led back,
    /// and the command was killed.
    Nested(Vec<String>),
    /// Neither happened within the bound.
    Hung,
}

/// A started command whose two streams are read while it runs.
/// Why:
/// A child that prints more than a pipe holds blocks in a write nobody reads and then never exits,
/// so a correct run looks like a hang
/// until a clock ends it:
/// that measures the reader and not the program under test.
/// A pipe of this host holds 8192 bytes,
/// measured 2026-11-27 in a plain shell and in a user scope alike,
/// so a message of a few kilobytes per start is enough to reach it.
struct Running {
    /// The command itself,
    /// still running or ended and not yet reaped.
    child: Child,
    /// Everything it wrote to standard output,
    /// read on its own thread.
    printed_out: Receiver<Vec<u8>>,
    /// Everything it wrote to standard error,
    /// read on its own thread.
    printed_err: Receiver<Vec<u8>>,
}

/// Reads one pipe to its end on a thread and hands the bytes back through a channel.
/// Why:
/// The channel is what lets the wait for a pipe be bounded:
/// a `JoinHandle` can only be joined,
/// and a descendant that inherited the pipe keeps that join open after the command itself is gone.
fn read_pipe<R: std::io::Read + Send + 'static>(mut pipe: R) -> Receiver<Vec<u8>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut found: Vec<u8> = Vec::new();
        let _ = pipe.read_to_end(&mut found);
        let _ = sender.send(found);
    });
    return receiver;
}

/// Ends one process group with a signal and reaps the command that led it.
/// Why:
/// The group is the command and everything it started,
/// and it is also what holds the two pipes after the command itself ended.
/// `--` ends the options because procps-ng 4.0.4 read a negative process group without it as an option and signalled every process (measured on Beam,
/// 2026-12-20).
fn kill_group_and_reap(
    child: &mut Child,
    group: u32,
) -> std::process::ExitStatus {
    let _ = Command::new("kill")
        .args(["-KILL", "--"])
        .arg(format!("-{group}"))
        .status();
    return child.wait().expect("reap the command");
}

/// Ends one stream at `deadline`,
/// killing the run's process group when a writer the run left behind still holds its pipe.
/// Why:
/// The wait for a pipe is part of the run's own bound:
/// a descendant that inherited the pipe keeps it open after the command ended,
/// and only the end of the group frees it.
/// `None` says a writer nothing can end still holds it,
/// so what arrived is not the run's output.
/// `--` ends the options because procps-ng 4.0.4 read a negative process group without it as an option and signalled every process (measured on Beam,
/// 2026-12-20).
fn ended_stream(
    printed: &Receiver<Vec<u8>>,
    group: u32,
    deadline: Instant,
) -> Option<Vec<u8>> {
    let until_deadline: Duration = deadline.saturating_duration_since(Instant::now());
    if let Ok(text) = printed.recv_timeout(until_deadline) {
        return Some(text);
    }
    let _ = Command::new("kill")
        .args(["-KILL", "--"])
        .arg(format!("-{group}"))
        .status();
    return printed.recv_timeout(WRITER_END_GRACE).ok();
}

/// One stream's whole text,
/// or a stop that says it is not the run's output.
/// Why:
/// A pipe that a killed group still holds holds output nothing can rescue,
/// and a part of it must never be read as the whole.
fn whole_stream(
    printed: &Receiver<Vec<u8>>,
    group: u32,
    deadline: Instant,
    which: &str,
) -> Vec<u8> {
    return match ended_stream(printed, group, deadline) {
        Some(text) => text,
        None => panic!(
            "the command ended, but a process it left behind held its {which} past the run's bound and past the kill of its whole process group, so the output is not the run's"
        ),
    };
}

/// How a running command is asked.
impl Running {
    /// Starts the command in its own process group,
    /// so a runaway tree can be killed whole,
    /// and reads both of its streams.
    fn start(command: &mut Command) -> Running {
        use std::os::unix::process::CommandExt;
        use std::process::Stdio;
        let mut child: Child = command
            .stdin(Stdio::null())
            .process_group(0)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start the command");
        let out_pipe = child.stdout.take().expect("the standard output pipe");
        let err_pipe = child.stderr.take().expect("the standard error pipe");
        return Running {
            child,
            printed_out: read_pipe(out_pipe),
            printed_err: read_pipe(err_pipe),
        };
    }

    /// Whether the command ended,
    /// without waiting for it.
    fn ended(&mut self) -> bool {
        return self.child.try_wait().expect("poll").is_some();
    }

    /// Kills the command's whole process group and reaps it.
    fn kill(&mut self) {
        let group: u32 = self.child.id();
        let _ = kill_group_and_reap(&mut self.child, group);
    }

    /// Ends the command if it has not ended,
    /// and collects both streams without waiting past `deadline`.
    /// Why:
    /// The same deadline ends the wait for a stream and the group that holds it,
    /// so a run whose descendant kept a pipe is reported with its complete output,
    /// instead of hanging the control,
    /// and a pipe that no kill frees stops the control,
    /// instead of passing a part of the output as the run's.
    fn finish(
        mut self,
        deadline: Instant,
    ) -> Output {
        let group: u32 = self.child.id();
        let status: std::process::ExitStatus = match self.child.try_wait().expect("poll") {
            Some(found) => found,
            None => kill_group_and_reap(&mut self.child, group),
        };
        let stdout: Vec<u8> = whole_stream(&self.printed_out, group, deadline, "standard output");
        let stderr: Vec<u8> = whole_stream(&self.printed_err, group, deadline, "standard error");
        return Output {
            status,
            stdout,
            stderr,
        };
    }
}

/// Runs a command with a deadline,
/// in its own process group so a runaway tree can be killed whole;
/// `None` on a timeout.
fn output_within(
    command: &mut Command,
    bound: Duration,
) -> Option<Output> {
    let deadline: Instant = Instant::now() + bound;
    let mut running: Running = Running::start(command);
    loop {
        if running.ended() {
            return Some(running.finish(deadline));
        }
        if Instant::now() >= deadline {
            running.kill();
            return None;
        }
        std::thread::sleep(POLL);
    }
}

/// The launcher entries whose depth is not the first shadow's.
/// Why:
/// The entry trace is append-only and every line is `run <depth> <what started the launcher>`.
/// The first shadow's own starts are all at depth one,
/// and a second start that reaches the launcher again enters it at depth two or more,
/// and writes that line before it prints anything,
/// so the line is the loop's own evidence and is there the instant the loop happens,
/// whatever this machine's speed.
/// Only whole lines count:
/// a line still being appended is not an entry yet.
fn entries_below_the_first_shadows_depth(trace: &Path) -> Vec<String> {
    let text: String = std::fs::read_to_string(trace).unwrap_or_default();
    let Some(last) = text.rfind('\n') else {
        return Vec::new();
    };
    let whole: &str = &text[..last + 1];
    return whole
        .lines()
        .filter(|line| {
            return line.split(' ').nth(1).is_some_and(|depth| {
                return depth != "1";
            });
        })
        .map(str::to_string)
        .collect();
}

/// Runs a command whose chain must not nest,
/// reading the entry trace as the event that shows a loop.
/// Why:
/// The verdict is the whole trace,
/// read after the chain ended:
/// the entry and the end of a stopped inner shadow can fall in the same poll,
/// so a verdict taken from that poll can lose an entry that is already on disk.
/// Reading the trace while the chain still runs stays as an early exit for a runaway,
/// and it can only report a nesting,
/// never hide one.
/// The bound only ends a run that neither ended nor nested,
/// so nothing here reports this machine's speed as a loop.
fn chain_end_within(
    command: &mut Command,
    trace: &Path,
    bound: Duration,
) -> ChainEnd {
    let deadline: Instant = Instant::now() + bound;
    let mut running: Running = Running::start(command);
    loop {
        if running.ended() {
            let nested: Vec<String> = entries_below_the_first_shadows_depth(trace);
            if !nested.is_empty() {
                running.kill();
                return ChainEnd::Nested(nested);
            }
            return ChainEnd::Ended(running.finish(deadline));
        }
        let nested: Vec<String> = entries_below_the_first_shadows_depth(trace);
        if !nested.is_empty() {
            running.kill();
            return ChainEnd::Nested(nested);
        }
        if Instant::now() >= deadline {
            running.kill();
            return ChainEnd::Hung;
        }
        std::thread::sleep(POLL);
    }
}

/// The output of a chain that must have ended by itself.
/// Why:
/// A run that neither ended nor entered the launcher again is a hang,
/// and the message has to say what the run had done,
/// rather than claim a loop it never saw.
fn ended(
    end: ChainEnd,
    world: &World,
) -> Output {
    return match end {
        ChainEnd::Ended(output) => output,
        ChainEnd::Nested(nested) => panic!(
            "the second start led back into the launcher, which entered it at a depth of its own: {nested:?}"
        ),
        ChainEnd::Hung => panic!(
            "the run neither ended nor entered the launcher again within {RUN_BOUND:?}, this program's own allowance for the cargo calls one run makes in sequence; the cargo calls it had made are {:?}, so this is a hang and not a slow machine",
            log_lines(world)
        ),
    };
}
//endregion

//region the windows the helper has to survive
// What the region covers: each way this host's speed, pipe size or poll timing can make a healthy run or a stopped chain look like
// something else, as a control that fails while the helper reads its child only after the child ends.

/// How long the helper may take to hand back the output of a command that ended at once while one of its descendants kept a pipe.
/// Why:
/// A second is a hundred times the milliseconds a shell needs to start and quit,
/// and a tenth of the hold of the writer below,
/// so a helper that waits for the writer fails this control,
/// and a helper that ends the wait at its own bound passes it,
/// without this machine's speed deciding either way.
const INHERITED_PIPE_BOUND: Duration = Duration::from_secs(1);

/// How long the descendant in the control below holds the pipes its parent left it.
/// Why:
/// The hold has to outlast the bound by a clear margin,
/// so that a helper which waits for the pipe instead of the command is visibly slow rather than marginally so.
const WRITER_HOLD: Duration = Duration::from_secs(10);

/// A command that ends at once and leaves a descendant holding its pipes.
/// Why:
/// A helper that reads a pipe to its end waits for the end of the pipe and not for the end of the command,
/// and a writer the command left behind is what holds it:
/// this is the window in which a bound on the command alone never ends the wait.
#[test]
fn a_run_whose_child_leaves_a_writer_holding_a_pipe_ends_at_its_bound_and_not_when_that_writer_ends()
 {
    let hold: String = format!("sleep {} & exit 0", WRITER_HOLD.as_secs());
    let mut command = Command::new("/bin/sh");
    command.args(["-c", &hold]);
    let started: Instant = Instant::now();

    let output: Output =
        output_within(&mut command, INHERITED_PIPE_BOUND).expect("the direct shell ends at once");

    let elapsed: Duration = started.elapsed();
    let yardstick: Duration = WRITER_HOLD / 2;
    assert!(
        output.status.success(),
        "the direct shell did not end well: {:?}",
        output.status
    );
    assert!(
        elapsed < yardstick,
        "the helper handed the output back after {elapsed:?} for a command that ended at once: a writer the command left behind held its pipes for {WRITER_HOLD:?}, and the bound ended neither the wait nor that writer"
    );
}

/// How many bytes the child in the control below prints.
/// Why:
/// A reader that starts only after the child ended cannot collect more than its pipe holds,
/// and the child cannot end until it is read.
/// Two megabytes is above the largest pipe this host allows at all,
/// where `fs.pipe-max-size` is 1048576 bytes,
/// and above the 64 KiB that the kernels this package's probes ran on held,
/// so the window is the same on any host,
/// rather than one message further on.
const OUTPUT_OVER_A_PIPE: usize = 2 * 1024 * 1024;

/// How long the child below is given to print two megabytes and exit.
/// Why:
/// Copying that through two processes takes milliseconds,
/// and thirty seconds is thousands of times that,
/// so a run that reaches it is one whose output nobody read,
/// rather than a slow machine.
const OVER_A_PIPE_BOUND: Duration = Duration::from_secs(30);

/// A child that prints more than a pipe holds.
/// Why:
/// The child blocks in a write nobody reads and never exits,
/// so a helper that reads only after the child exits reports a hang,
/// for a run that finished its work.
#[test]
fn a_child_that_prints_more_than_a_pipe_holds_is_read_while_it_runs_and_its_output_arrives_whole() {
    let wanted: String = OUTPUT_OVER_A_PIPE.to_string();
    let mut command = Command::new("/bin/sh");
    command.args([
        "-c",
        "head -c \"$1\" /dev/zero | tr '\\0' 'x'",
        "sh",
        &wanted,
    ]);

    let output: Output = output_within(&mut command, OVER_A_PIPE_BOUND)
        .expect("a child that prints and exits ends at once");

    assert_eq!(
        output.stdout.len(),
        OUTPUT_OVER_A_PIPE,
        "the helper lost output a pipe could not hold in one go"
    );
    assert!(
        output.stdout.iter().all(|byte| {
            return *byte == b'x';
        }),
        "the helper mixed what it collected"
    );
}

/// How many times the window of a chain that ends inside one poll is tried before the control gives up making it.
/// Why:
/// The entry and the end of a stopped inner shadow can fall in the same poll of the helper,
/// so a chain that enters the launcher again and stops at once is the window;
/// a handful of tries makes it appear,
/// and a control that never sees it still fails.
const NESTED_ENTRY_ATTEMPTS: usize = 8;

/// How long a chain in the control below is given to write its entry and stop.
/// Why:
/// That control is about the verdict and not about speed,
/// so its bound only ends a child that never ends:
/// a shell that writes one line and exits takes milliseconds,
/// and thirty seconds is far above what this machine's load has ever added to that.
const CHAIN_PROMPT_BOUND: Duration = Duration::from_secs(30);

/// A chain that enters the launcher at a depth of its own and stops at once,
/// as a second start that leads back does.
/// Why:
/// The entry is on disk before the command exits,
/// so a verdict taken from the poll that saw the exit can report an end and lose it,
/// and the remaining assertions of a stop control pass on an ended chain as well.
#[test]
fn a_chain_that_entered_the_launcher_again_is_reported_as_nested_even_when_it_ends_at_once() {
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
    let trace: PathBuf = guard.path().join("count");
    let mut seen: usize = 0;
    for _attempt in 0..NESTED_ENTRY_ATTEMPTS {
        std::fs::remove_file(&trace).ok();
        let mut command = Command::new("/bin/sh");
        command.args([
            "-c",
            "printf 'run 2 spawn\\n' >> \"$1\"; printf 'because cargo-shadow was started by cargo-shadow\\n' >&2; exit 2",
            "sh",
        ]);
        command.arg(&trace);

        match chain_end_within(&mut command, &trace, CHAIN_PROMPT_BOUND) {
            ChainEnd::Nested(_nested) => seen += 1,
            ChainEnd::Ended(output) => panic!(
                "the helper reported an end for a chain that entered the launcher at depth two and exited with {:?}: the entry was on disk and the verdict was taken before the whole trace was read",
                output.status.code()
            ),
            ChainEnd::Hung => panic!("a command that exits at once reached the helper's bound"),
        }
    }
    assert_eq!(
        seen, NESTED_ENTRY_ATTEMPTS,
        "the nested entry was reported {seen} times of {NESTED_ENTRY_ATTEMPTS}"
    );
}

/// The fewest cargo calls one resolving run makes one after another.
/// Why:
/// The install step's update,
/// its check of the lockfile against its manifests,
/// and the user's own command:
/// three calls at the very least,
/// each of which the program may allow `CARGO_CALL_SECONDS`.
const LEAST_SEQUENTIAL_CALLS: u32 = 3;

/// The bound of a whole run covers the cargo calls that run makes one after another.
/// Why:
/// The program bounds each cargo call and not the run,
/// so a whole-run bound of one call ends a healthy run whose every call met its own allowance.
/// It reads the two numbers rather than running two slow cargo calls,
/// so it costs nothing and cannot itself be slow.
#[test]
fn the_bound_of_a_whole_run_covers_the_cargo_calls_it_makes_in_sequence() {
    let one_call: Duration = Duration::from_secs(cargo_shadow::cargo_run::CARGO_CALL_SECONDS);
    assert!(
        RUN_BOUND >= one_call * LEAST_SEQUENTIAL_CALLS,
        "the whole run is given {RUN_BOUND:?} where one cargo call alone may take {one_call:?} and a resolving run makes at least {LEAST_SEQUENTIAL_CALLS} calls in sequence"
    );
}
//endregion

#[test]
fn an_unrecorded_launcher_that_leads_back_stops_the_second_start_at_once_and_its_message_fixes_the_problem_when_copied()
 {
    let world = make_world();
    write_lock(&world, STALE);
    let (launcher_directory, count) = write_launcher(&world);
    let launcher: PathBuf = launcher_directory.join("cargo");
    let path: String = path_of(&[
        &world.shadow_directory,
        &launcher_directory,
        &world.fake_directory,
    ]);
    let run = || -> ChainEnd {
        let mut command = shadow_command(&world);
        command
            .args(["check", "-q"])
            .current_dir(world.repository.join(CRATE_DIR))
            .env("PATH", &path)
            .env("CI", "")
            .env("FAKE_CARGO_LOG", &world.log);
        return chain_end_within(&mut command, &count, RUN_BOUND);
    };

    let output = ended(run(), &world);

    // The second start stops before doing any work, with status 2: no lockfile was touched, and no cargo ran.
    let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(2), "{said}");
    let entries: Vec<String> = std::fs::read_to_string(&count)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    let runs: usize = entries.len();
    // The first shadow reaches the launcher once for each real-cargo start it makes (the install step's calls, then the command itself);
    // every one of those starts is a second cargo-shadow that stopped at once, so no cargo ran and nothing was changed.
    assert!(
        runs >= 1,
        "the launcher never ran, so the schedule was not built"
    );
    // The append-only entry trace is depth-aware: every launcher invocation is at depth 1 (started directly by the first shadow),
    // so no second shadow re-entered a launcher and every second shadow is the terminal shadow of its chain (sixth pass,
    // group 14).
    // A regression that lets the second shadow run on would add a depth-2 entry and a second starter before it printed anything.
    let nested: Vec<String> = entries_below_the_first_shadows_depth(&count);
    assert!(
        nested.is_empty(),
        "a launcher was entered at a depth other than the first shadow's: {nested:?}"
    );
    // A second shadow that entered this launcher again would inherit the launcher's depth and add a depth-2 entry before it printed
    // anything; one that began an install step would add a second "snapshotted" line, which the assertion above forbids.
    assert!(
        runs <= entries.len(),
        "the entry trace lost an invocation: {entries:?}"
    );
    assert_eq!(
        read_lock(&world),
        STALE,
        "the second start touched the lockfile"
    );
    assert!(
        log_lines(&world).is_empty(),
        "a cargo ran: {:?}",
        log_lines(&world)
    );
    assert!(
        said.matches("snapshotted").count() <= 1,
        "a second start began an install step: {said}"
    );
    // The message names what is real for this fixture: the launcher it chose, the shadow it is, the PATH it saw, and the real cargo.
    assert!(
        said.contains(&launcher.display().to_string()),
        "the launcher is not named: {said}"
    );
    assert!(said.contains(&path), "the PATH it saw is not shown: {said}");
    assert!(
        said.contains(&world.fake_directory.join("cargo").display().to_string()),
        "the real cargo is not listed: {said}"
    );
    assert!(
        said.contains("cargo --version") && said.contains("Fix A") && said.contains("Fix B"),
        "{said}"
    );
    // The message says which way the earlier cargo-shadow started the file it chose, where the shared one line names
    // only the tool and the process: a command that replaces the shadow with its candidate is the `exec` arm.
    assert!(
        said.contains("replaced itself with that file"),
        "the chain does not say how the file was started: {said}"
    );

    // Fix A, copied as printed: the export line puts the real cargo's folder first, and the command then reaches the real cargo.
    let export: &str = said
        .lines()
        .map(str::trim)
        .find(|line| {
            return line.starts_with("export PATH=");
        })
        .expect("an export line");
    let fixed_path: String = {
        let shown = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("{export}; printf %s \"$PATH\""))
            .env("PATH", &path)
            .output()
            .expect("runs the export line");
        assert!(
            shown.status.success(),
            "the export line does not run as printed: {export}"
        );
        String::from_utf8_lossy(&shown.stdout).into_owned()
    };
    assert!(
        fixed_path.starts_with(&world.fake_directory.display().to_string()),
        "the export line did not put the real cargo's folder first: {fixed_path}"
    );
    let mut fixed = shadow_command(&world);
    fixed
        .args(["check", "-q"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", &fixed_path)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log);
    let after_a = output_within(&mut fixed, RUN_BOUND)
        .expect("the fixed command did not end within the bound this program allows a run");
    assert_eq!(
        after_a.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&after_a.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&after_a.stdout).trim_end(),
        format!("{FAKE_MARKER} check -q --locked")
    );

    // Fix B, copied as printed: the record command writes the launcher's `.launch` file, after which the original PATH works.
    let record_command: &str = said
        .lines()
        .map(str::trim)
        .find(|line| {
            return line.starts_with("printf %s '{");
        })
        .expect("a record line");
    let written = Command::new("/bin/sh")
        .arg("-c")
        .arg(record_command)
        .output()
        .expect("runs the record line");
    assert!(
        written.status.success(),
        "the record line does not run as printed: {record_command}: {}",
        String::from_utf8_lossy(&written.stderr)
    );
    assert!(
        launcher_directory.join("cargo.launch").exists(),
        "the record line did not write the record beside the launcher"
    );
    std::fs::remove_file(&world.log).ok();
    // A second run is a fresh chain: the entry trace is cleared so its one starting shadow is what the assertions above mean.
    std::fs::remove_file(&count).ok();
    write_lock(&world, STALE);
    let after_b = ended(run(), &world);
    assert_eq!(
        after_b.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&after_b.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&after_b.stdout).trim_end(),
        format!("{FAKE_MARKER} check -q --locked")
    );
}

/// Review finding (recursion guard kind):
/// `cargo add` and `cargo remove` are started as a child
/// (the shadow stays alive to warn afterwards),
/// so the guard it leaves must be the spawn kind.
/// With the exec kind a launcher that execs the shadow again has a different process id than the guard names,
/// the guard is ignored,
/// the hop count restarts,
/// and the chain never reaches the cap.
#[test]
fn an_unrecorded_launcher_that_leads_back_stops_the_second_start_of_add_with_status_2() {
    let world = make_world();
    // What:     `&x` lends `x` read-only to the callee, `&mut x` lends it for changes; nothing is copied and the caller keeps ownership. `*x` reads through such a reference.
    // Why:      Large values (lists, texts, paths) are passed without copying and the callee cannot keep them.
    // Gotcha:   A borrow cannot outlive the value it points to; the compiler rejects code that would keep one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS passes objects by reference already; `&x` is just `x`, `&mut x` is `x` that the callee may mutate
    // ```
    write_lock(&world, SATISFIED);
    // Borrow `&world`: lends the value without copying or giving it away.
    let (launcher_directory, count) = write_launcher(&world);
    // Borrow `&[`: lends the value without copying or giving it away.
    // What:     `let name: Type = value;` declares a variable with an explicit type, written after a colon, as in TS.
    // Why:      The type is stated so the reader sees what the value is without tracing the right-hand side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: Type = value;
    // ```
    // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
    // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: string
    // ```
    // What:     `Vec<T>` is an owned growable list; the siblings are `&[T]`, a borrowed view of a list, and `[T; N]`, a fixed-size array.
    // Why:      The list is built or returned here, so `Vec<T>` and not a borrowed slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has one type for this: T[] / Set / Map / number
    // ```
    let path: String = path_of(&[
        &world.shadow_directory,
        &launcher_directory,
        &world.fake_directory,
    ]);
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    let mut command = shadow_command(&world);
    command
        .args(["add", "serde"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path)
        .env("CI", "")
        // Borrow `&world.log`: lends the value without copying or giving it away.
        .env("FAKE_CARGO_LOG", &world.log);

    // Borrow `&mut command`: lends the value without copying or giving it away.
    // What:     `.unwrap_or(x)`, `.unwrap_or_default()` and `.unwrap_or_else(f)` take the value out of an `Option`/`Result` or use a fallback (a given value, the type's empty value, or the result of a function). `.unwrap()`/`.expect()` instead stop the program on absence.
    // Why:      A missing value or a failure becomes a deliberate default here instead of an error.
    // Gotcha:   `unwrap_or*` on a `Result` silently drops its error value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // value ?? fallback
    // ```
    let output = ended(chain_end_within(&mut command, &count, RUN_BOUND), &world);

    // What:     `Some(value)` is the "present" variant of `Option<T>` and `None` is the "absent" one (siblings: `Result<T, E>`, which carries an error; a TS `T | undefined`).
    // Why:      Absence is a value the caller must check; there is no `null`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Some(value) is  value
    // // None        is  undefined
    // ```
    // Borrow `&output.stderr`: lends the value without copying or giving it away.
    // What:     A name ending in `!` is a macro: code that expands before compiling. `format!("..{}..", x)` builds a `String` from a template (a TS template literal); `eprintln!`/`println!` print a line to standard error/output; `vec![..]` builds a `Vec`; `matches!(v, Pattern)` tests a pattern.
    // Why:      Text building and printing are written as one call instead of string concatenation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `..${x}..`   // template literal
    // console.error(text);   // eprintln!
    // [a, b]            // vec![a, b]
    // ```
    // The shadow started `cargo add` as a child of itself (it stays alive to warn afterwards), so the second start is a spawn guard:
    // it stops at once with status 2 and the message, and the real cargo never ran (owner decision of 2026-11-04, option A).
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("because cargo-shadow was started by cargo-shadow"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // The message says which way the earlier cargo-shadow started the file it chose: `cargo add` is started as a
    // child, so this stop is the child arm, and the shared one line has no word for either arm.
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("started that file as a child"),
        "the chain does not say how the file was started: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        log_lines(&world).is_empty(),
        "the real cargo ran after the second start: {:?}",
        log_lines(&world)
    );
    // The trace of the launcher: every entry is the first shadow's, so no second start reached the launcher again. The status and the
    // message alone do not show that, because a stopped inner shadow has both of them too.
    let nested: Vec<String> = entries_below_the_first_shadows_depth(&count);
    assert!(
        nested.is_empty(),
        "a launcher was entered at a depth other than the first shadow's: {nested:?}"
    );
}

/// A toolchain-style launcher (certification of 0.1.0 behind the repository's launcher,
/// 2026-11-04):
/// the link directory holds `cargo`,
/// a symlink to an executable in a launchers directory that starts the shadow through the `current`
/// link of the tool's tree and has a `<name>.launch` record beside it naming that real binary,
/// as `chromapm` writes it.
/// The launcher appends a line to a file for each of its runs.
/// Returns the directory with the `cargo` link and the count file.
fn write_recorded_launcher(world: &World) -> (PathBuf, PathBuf) {
    let root: PathBuf = world
        .shadow_directory
        .parent()
        .expect("a parent")
        .join("recorded");
    let launchers: PathBuf = root.join("chromapm-launchers");
    let tree: PathBuf = root.join("tree");
    let links: PathBuf = root.join("cargo-shadow-bin");
    for directory in [&launchers, &tree.join("0.1.0").join("bin"), &links] {
        std::fs::create_dir_all(directory).expect("make a directory");
    }
    symlink(
        built_executable(),
        tree.join("0.1.0").join("bin").join("cargo-shadow"),
    )
    .expect("the real binary of the tree");
    symlink("0.1.0", tree.join("current")).expect("the current link");
    let real: PathBuf = tree.join("current").join("bin").join("cargo-shadow");
    let count: PathBuf = root.join("count");
    // The launcher keeps the name it was started under for the program it starts (`exec -a`), as the toolchain launcher does.
    let script: String = format!(
        "#!/bin/bash\necho run >> '{count}'\nexec -a cargo '{real}' \"$@\"\n",
        count = count.display(),
        real = real.display()
    );
    let launcher: PathBuf = launchers.join("cargo-shadow");
    std::fs::write(&launcher, script).expect("write the launcher");
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
    // Built field by field because the `json!` macro unwraps a conversion that clippy.toml disallows.
    let mut fields = serde_json::Map::new();
    fields.insert(
        "toolId".to_string(),
        serde_json::Value::String("cargo:monochromatic-cargo-shadow".to_string()),
    );
    fields.insert(
        "lockFile".to_string(),
        serde_json::Value::String(
            root.join("chromapm.lock.json")
                .to_string_lossy()
                .to_string(),
        ),
    );
    fields.insert(
        "real".to_string(),
        serde_json::Value::String(real.to_string_lossy().to_string()),
    );
    fields.insert(
        "scope".to_string(),
        serde_json::Value::String("repo".to_string()),
    );
    let record: String = serde_json::Value::Object(fields).to_string();
    std::fs::write(launchers.join("cargo-shadow.launch"), record).expect("write the record");
    symlink(&launcher, links.join("cargo")).expect("link the launcher as cargo");
    return (links, count);
}

/// The shadow started through a launcher that execs it runs once per command and the real cargo runs once for the command:
/// no PATH entry that leads back to the shadow (its own binary,
/// a launcher whose record names it,
/// a link to either) is taken for the real cargo,
/// so there is no second run to stop with a marker.
#[test]
fn started_through_a_launcher_the_shadow_runs_once_and_never_takes_the_launcher_for_the_real_cargo()
{
    let world = make_world();
    write_lock(&world, SATISFIED);
    let (links, count) = write_recorded_launcher(&world);
    let path: String = path_of(&[&links, &world.fake_directory]);
    let mut command = Command::new(links.join("cargo"));
    command
        .args(["check", "-q"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("CARGO_HOME", world.shadow_directory.join("cargo-home"))
        .env("PATH", path)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log);

    let output = output_within(&mut command, RUN_BOUND).expect("the command timed out");

    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{FAKE_MARKER} check -q")
    );
    let runs: usize = std::fs::read_to_string(&count)
        .expect("the launcher counted its runs")
        .lines()
        .count();
    assert_eq!(
        runs, 1,
        "the launcher ran {runs} times: the shadow took it for the real cargo and ran itself again"
    );
    let real_runs: usize = log_lines(&world)
        .iter()
        .filter(|line| {
            return line.starts_with("check");
        })
        .count();
    assert_eq!(
        real_runs,
        1,
        "the real cargo ran {real_runs} times for one command: {:?}",
        log_lines(&world)
    );
}

/// Acceptance row K1 (certification,
/// third pass):
/// the warning about kept files is on the command's real standard error on every completed run past the count,
/// with the count,
/// the combined size and the central folder,
/// and the completed runs delete none of the kept files and replace none of them (content and inode are compared,
/// not only the names).
/// The central folder and the lockfile's directory are populated;
/// each run is a stale lockfile that the shadow updates.
#[test]
fn the_shadow_prints_the_kept_files_warning_on_stderr_every_completed_run_and_keeps_every_kept_file_itself()
 {
    use std::os::unix::fs::MetadataExt;
    // The count past which the warning is printed (`KEPT_FILES_WARNING_COUNT`) and the central folder (`QUARANTINE_DIR`), read from
    // the library so the test cannot drift from them.
    let count: usize = cargo_shadow::journal::KEPT_FILES_WARNING_COUNT;
    let world = make_world();
    let central: PathBuf = world.repository.join(cargo_shadow::journal::QUARANTINE_DIR);
    std::fs::create_dir_all(&central).expect("the central folder");
    let crate_root: PathBuf = world.repository.join(CRATE_DIR);
    for index in 0..count {
        std::fs::write(
            central.join(format!("Cargo.lock.displaced.{index}")),
            format!("kept {index}"),
        )
        .expect("a central kept file");
    }
    std::fs::write(crate_root.join("Cargo.lock.refused"), "refused text")
        .expect("a kept copy beside the lockfile");
    std::fs::write(crate_root.join(".Cargo.lock.shadow-abc.tmp"), "stranded")
        .expect("a stranded temporary");
    // Every kept file: path, content, inode. A directory that cannot be listed fails the test instead of reading as empty.
    let inventory = || -> Vec<(PathBuf, Vec<u8>, u64)> {
        let mut found: Vec<(PathBuf, Vec<u8>, u64)> = Vec::new();
        for directory in [&central, &crate_root] {
            for listed in std::fs::read_dir(directory).expect("lists the directory") {
                let entry = listed.expect("reads an entry");
                let name: String = entry.file_name().to_string_lossy().into_owned();
                let kept_beside: bool = name.starts_with("Cargo.lock.displaced")
                    || name.starts_with("Cargo.lock.refused")
                    || (name.starts_with(".Cargo.lock.shadow-") && name.ends_with(".tmp"));
                if directory == &central || kept_beside {
                    found.push((
                        entry.path(),
                        std::fs::read(entry.path()).expect("reads a kept file"),
                        entry.metadata().expect("examines").ino(),
                    ));
                }
            }
        }
        found.sort();
        return found;
    };

    for run in 0..3 {
        write_lock(&world, STALE);
        let before = inventory();

        let output = run_shadow(&world, &["check", "-q"], "", 0);

        assert_eq!(
            output.status.code(),
            Some(0),
            "run {run}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        let bytes: usize = before
            .iter()
            .map(|(_, content, _)| {
                return content.len();
            })
            .sum();
        let notices: Vec<&str> = stderr
            .lines()
            .filter(|line| {
                return line.contains("They were moved aside instead of deleted");
            })
            .collect();
        assert_eq!(
            notices.len(),
            1,
            "run {run}: the warning was not printed exactly once on stderr: {stderr}"
        );
        assert!(
            notices[0].contains(&format!("{} files, {bytes} bytes in all", before.len()))
                && notices[0].contains(&central.display().to_string()),
            "run {run}: {}",
            notices[0]
        );
        // No kept file was deleted, replaced or changed by the completed run (a file with the same name but another inode or content fails).
        let after = inventory();
        for kept in &before {
            assert!(
                after.contains(kept),
                "run {run}: the kept file {} was deleted, replaced or changed",
                kept.0.display()
            );
        }
    }
}

/// Acceptance row K1 (sixth pass,
/// group 7):
/// the warning is on the real standard error of an ordinary repeated run too,
/// one that finds the lockfile already satisfied and changes nothing.
/// The lockfile is made stale once;
/// later runs leave the accepted lockfile as it is
/// (the real cargo is not asked to update anything on them),
/// and each still prints the warning exactly once,
/// with the same inventory.
#[test]
fn the_shadow_prints_the_kept_files_warning_on_a_run_that_finds_the_lockfile_already_satisfied() {
    let count: usize = cargo_shadow::journal::KEPT_FILES_WARNING_COUNT;
    let world = make_world();
    let central: PathBuf = world.repository.join(cargo_shadow::journal::QUARANTINE_DIR);
    std::fs::create_dir_all(&central).expect("the central folder");
    for index in 0..=count {
        std::fs::write(
            central.join(format!("Cargo.lock.displaced.{index}")),
            "kept",
        )
        .expect("a central kept file");
    }
    write_lock(&world, STALE);
    let first = run_shadow(&world, &["check", "-q"], "", 0);
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let accepted: String = read_lock(&world);
    assert_ne!(
        accepted, STALE,
        "the first run did not update the stale lockfile, so the later runs would not be unchanged ones"
    );

    for run in 1..3 {
        std::fs::remove_file(&world.log).ok();
        let output = run_shadow(&world, &["check", "-q"], "", 0);

        assert_eq!(
            output.status.code(),
            Some(0),
            "run {run}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        let notices: usize = stderr
            .lines()
            .filter(|line| {
                return line.contains("They were moved aside instead of deleted");
            })
            .count();
        assert_eq!(
            notices, 1,
            "run {run}: the warning was not printed exactly once on a run that changed nothing: {stderr}"
        );
        assert_eq!(
            read_lock(&world),
            accepted,
            "run {run}: an unchanged run rewrote the accepted lockfile"
        );
        assert!(
            log_lines(&world).iter().all(|line| {
                return !line.contains("update");
            }),
            "run {run}: the real cargo was asked to update on a run that found the lockfile satisfied: {:?}",
            log_lines(&world)
        );
        assert_eq!(
            std::fs::read_dir(&central).expect("lists").count(),
            count + 1,
            "run {run}: a kept file was deleted"
        );
    }
}

/// A catalog repository that is a real git repository,
/// with `ignored/` ignored by git,
/// a tracked crate and,
/// in the ignored directory,
/// a staged copy of that crate (as a gate's disposable build context is).
/// Both lockfiles are stale,
/// so a command that the shadow takes on updates the lock to satisfied,
/// and one it leaves alone does not.
fn make_git_world() -> World {
    let world = make_world();
    let git = |arguments: &[&str]| {
        let status = Command::new("/usr/bin/git")
            .args(arguments)
            .current_dir(&world.repository)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .status()
            .expect("git runs");
        assert!(status.success(), "git {arguments:?} failed");
    };
    std::fs::write(world.repository.join(".gitignore"), "ignored/\n").expect("gitignore");
    write_lock(&world, STALE);
    git(&["init", "--quiet"]);
    git(&["add", "--", ".gitignore", "rust-catalog.toml", "package"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.com",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "--quiet",
        "--message",
        "base",
    ]);
    let staged: PathBuf = world
        .repository
        .join("ignored")
        .join("context")
        .join(CRATE_DIR);
    std::fs::create_dir_all(&staged).expect("the staged crate");
    for name in ["Cargo.toml", "Cargo.lock"] {
        std::fs::copy(
            world.repository.join(CRATE_DIR).join(name),
            staged.join(name),
        )
        .expect("copy the crate");
    }
    return world;
}

/// A cargo command whose manifest is a staged copy under a directory that git ignores is not the repository's lockfile:
/// the shadow does not take it on (no update of the staged lock,
/// only the user's command reaches cargo),
/// where the same command on the tracked crate is taken on.
/// Found by `cargo vendor --manifest-path` of the git-policy gate,
/// which counted every locked version of the staged copy as
/// newly locked (no committed lockfile at its path) and refused versions nobody added.
#[test]
fn a_staged_copy_in_an_ignored_directory_is_left_to_cargo_and_the_tracked_crate_is_not() {
    let world = make_git_world();
    let staged_manifest: PathBuf = world
        .repository
        .join("ignored/context")
        .join(CRATE_DIR)
        .join("Cargo.toml");
    let staged_lock: PathBuf = world
        .repository
        .join("ignored/context")
        .join(CRATE_DIR)
        .join("Cargo.lock");
    // The system directories are on PATH so that the shadow finds `git`, as it does outside this test.
    let path: String = path_of(&[
        &world.shadow_directory,
        &world.fake_directory,
        Path::new("/usr/bin"),
    ]);
    let run = |manifest: &Path| -> Output {
        return shadow_command(&world)
            .args(["vendor", "--manifest-path"])
            .arg(manifest)
            .arg("--offline")
            .current_dir(&world.repository)
            .env("PATH", &path)
            .env("CI", "")
            .env("FAKE_CARGO_LOG", &world.log)
            .output()
            .expect("start the shadow");
    };

    let staged = run(&staged_manifest);

    assert_eq!(
        staged.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&staged.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(&staged_lock).expect("the staged lock"),
        STALE,
        "the shadow took on a staged copy in an ignored directory"
    );
    let calls: Vec<String> = log_lines(&world);
    assert_eq!(
        calls.len(),
        1,
        "cargo was asked more than the user's command for the staged copy: {calls:?}"
    );
    assert!(calls[0].starts_with("vendor"), "{calls:?}");
    assert!(
        !String::from_utf8_lossy(&staged.stderr).contains("comparing lockfiles"),
        "the shadow compared the lockfiles of a staged copy: {}",
        String::from_utf8_lossy(&staged.stderr)
    );

    // The control: the same command on the tracked crate is taken on (its stale lock is updated before the command).
    let tracked = run(&world.repository.join(CRATE_DIR).join("Cargo.toml"));
    assert_eq!(
        tracked.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&tracked.stderr)
    );
    assert_eq!(
        read_lock(&world),
        SATISFIED,
        "the tracked crate was not taken on, so the staged copy's passing proves nothing"
    );
}

//region a compiled real cargo
// What the region covers: a real cargo that is a compiled program (rustup's proxy is one) is started through the file the shadow
// checked, by both of the shadow's own starts, and the descriptor stays open until the start.

/// C source for a compiled program that prints its arguments separated by spaces and ends with a newline.
/// Why:
/// The hosted runner's coreutils programs are one multi-call binary that refuses another name,
/// so the fixture compiles its own echo-like program.
const ECHO_PROGRAM_SOURCE: &str = r#"#include <stdio.h>
int main(int argc, char **argv) {
  for (int index = 1; index < argc; index += 1) {
    if (index > 1) { putchar(' '); }
    fputs(argv[index], stdout);
  }
  putchar('\n');
  return 0;
}
"#;

/// What:
/// `fn compile_echo_program(target: &Path) -> PathBuf` builds the argument-printing fixture at `target`.
/// Why:
/// The compiled real cargo fixtures need a program that ignores its own copied name.
fn compile_echo_program(target: &Path) -> PathBuf {
    let source: PathBuf = target.with_extension("c");
    std::fs::write(&source, ECHO_PROGRAM_SOURCE).expect("write the fixture program's source");
    let status = Command::new("cc")
        .arg("-o")
        .arg(target)
        .arg(&source)
        .status()
        .expect("a C compiler named cc must be on PATH: the shim test compiles a fixture program");
    assert!(status.success(), "the C fixture did not compile");
    return target.to_path_buf();
}

/// The fake cargo of the world is replaced by a compiled program with the given mode.
fn use_compiled_real_cargo(
    world: &World,
    mode: u32,
) {
    let real: PathBuf = world.fake_directory.join("cargo");
    std::fs::remove_file(&real).expect("remove the script");
    compile_echo_program(&real);
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(mode))
        .expect("set the mode of the real cargo");
}

/// A command that resolves nothing is started by `exec`:
/// the shadow's process becomes the real cargo.
/// Red when the descriptor the compiled program is started through is closed before the `exec`:
/// the start then fails.
#[test]
fn a_compiled_real_cargo_is_started_by_the_exec_branch_with_its_arguments() {
    let world = make_world();
    use_compiled_real_cargo(&world, 0o755);

    let output = run_shadow(&world, &["fmt", "--check"], "", 0);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        "fmt --check",
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A command that is followed by a notice (`add`) is started as a child that the shadow waits for.
#[test]
fn a_compiled_real_cargo_is_started_by_the_child_branch_with_its_arguments() {
    let world = make_world();
    use_compiled_real_cargo(&world, 0o755);

    let output = run_shadow(&world, &["add", "serde"], "", 0);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        "add serde",
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
/// `fn cannot_read_real_cargo(world: &World)` asserts that the real cargo of the world really cannot be read by this process:
/// as the superuser (or with a capability that bypasses permissions) a file of mode `0o111` can still be opened,
/// and a test of the execute-only case would pass without exercising it.
/// Then the test fails with the line the package's `test` task reads as a test that did not run.
/// Why:
/// A runner counts a test that returns early as passed,
/// so the account that can read the file has to say what it lacks (issue 7132).
fn cannot_read_real_cargo(world: &World) {
    if std::fs::File::open(world.fake_directory.join("cargo")).is_err() {
        return;
    }
    // What: the test's name is the name the runner gave its thread.
    // Why: the task leaves a test out of its run by that name.
    let test: String = std::thread::current()
        .name()
        .map(str::to_string)
        .unwrap_or_else(|| {
            return "an_execute_only_control".to_string();
        });
    panic!(
        "cargo-shadow tests: not run [{test}]: this process can read a file of mode 0o111, so the execute-only case is not exercised"
    );
}

/// A compiled program that can be executed and not read is still the real cargo:
/// executing needs no read permission,
/// and the PATH search accepts it,
/// so the start must too (it was started by its path before the check was made on an open file).
#[test]
fn an_execute_only_compiled_real_cargo_is_started_like_any_other() {
    let world = make_world();
    use_compiled_real_cargo(&world, 0o111);
    cannot_read_real_cargo(&world);

    let output = run_shadow(&world, &["fmt", "--check"], "", 0);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        "fmt --check",
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// An execute-only script is still the real cargo:
/// the kernel reads the interpreter line itself,
/// so the file runs when its interpreter needs nothing of it (here `echo`,
/// which prints the script's name it is given).
/// The interpreter is given the path the program was chosen under;
/// a descriptor path (`/proc/self/fd/<n>`) is closed by then,
/// so the start of anything that may be a script keeps the pathname.
#[test]
fn an_execute_only_script_real_cargo_is_given_its_own_path_by_the_kernel() {
    let world = make_world();
    let real: PathBuf = world.fake_directory.join("cargo");
    let interpreter: PathBuf = compile_echo_program(&world.fake_directory.join("echo-interpreter"));
    std::fs::write(&real, format!("#!{}\n", interpreter.display())).expect("write the script");
    std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o111))
        .expect("make it execute-only");
    cannot_read_real_cargo(&world);

    let output = run_shadow(&world, &["fmt", "--check"], "", 0);

    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        format!("{} fmt --check", real.display()),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
//endregion

/// Runs the shadow as `cargo fmt` (no install step) with a configured build base,
/// and returns the line the fake cargo printed for its `CARGO_BUILD_BUILD_DIR`.
fn build_dir_seen_by_cargo(
    world: &World,
    base: &Path,
    toolchain: Option<&str>,
    own_value: Option<&str>,
) -> String {
    let home: PathBuf = world.shadow_directory.join("cargo-home");
    std::fs::create_dir_all(&home).expect("cargo home");
    std::fs::write(
        home.join("config.toml"),
        format!(
            "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n",
            base.display()
        ),
    )
    .expect("config");
    let mut command: Command = shadow_command(world);
    command
        .arg("fmt")
        .current_dir(world.repository.join(CRATE_DIR))
        .env(
            "PATH",
            path_of(&[&world.shadow_directory, &world.fake_directory]),
        )
        .env_remove("RUSTUP_TOOLCHAIN")
        .env_remove("CARGO_BUILD_BUILD_DIR")
        .env("FAKE_PRINT_BUILD_DIR", "1")
        .env("FAKE_CARGO_LOG", &world.log);
    if let Some(name) = toolchain {
        command.env("RUSTUP_TOOLCHAIN", name);
    }
    if let Some(value) = own_value {
        command.env("CARGO_BUILD_BUILD_DIR", value);
    }
    let output: Output = command.output().expect("start the shadow");
    return String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|line| {
            return line.starts_with("build-dir=");
        })
        .unwrap_or("no line")
        .to_string();
}

/// How long a command whose manifest is a pipe is given to answer before the control calls it a hang.
/// Why:
/// A healthy stand-in answers in milliseconds,
/// and the defect under test waits for a writer that never comes,
/// so ten seconds lets a loaded machine finish and fails before the suite waits on the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIFO_ANSWER_BOUND = 10_000;
/// ```
const FIFO_ANSWER_BOUND: Duration = Duration::from_secs(10);

/// What:
/// `make_fifo(path)` makes one named pipe at `path` with no reader and no writer.
/// Why:
/// Only a pipe with no writer is the shape a plain read waits on forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeFifo = (path: string) => execFileSync('mkfifo', [path]);
/// ```
fn make_fifo(path: &Path) {
    // What: `mknodat` makes one special entry in the folder `CWD` names, and `FileType::Fifo` asks for a named pipe.
    // Why: a pipe with no writer is what a blocking read waits on forever.
    rustix::fs::mknodat(
        rustix::fs::CWD,
        path,
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::from_raw_mode(0o600),
        0,
    )
    .expect("a pipe at the name");
}

/// What:
/// `run_with_keyed_build` configures the fixture's Cargo home to key build folders under `base` and runs one command
/// through the shadow within `bound`.
/// Why:
/// Both the affected pipe and the unaffected regular and linked manifests need the same disposable home,
/// stand-in cargo and deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runWithKeyedBuild = (world: World, base: string, args: string[], toolchain: string, bound: number): SpawnSyncReturns | undefined => { ... };
/// ```
fn run_with_keyed_build(
    world: &World,
    base: &Path,
    arguments: &[&str],
    toolchain: &str,
    bound: Duration,
) -> Option<Output> {
    let home: PathBuf = world.shadow_directory.join("cargo-home");
    std::fs::create_dir_all(&home).expect("cargo home");
    std::fs::write(
        home.join("config.toml"),
        format!(
            "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n",
            base.display()
        ),
    )
    .expect("config");
    let disposable_home: PathBuf = world.shadow_directory.join("home");
    let runtime: PathBuf = world.shadow_directory.join("runtime");
    std::fs::create_dir_all(&disposable_home).expect("disposable home");
    std::fs::create_dir_all(&runtime).expect("runtime directory");
    let mut command: Command = shadow_command(world);
    command
        .args(arguments)
        .current_dir(world.repository.join(CRATE_DIR))
        .env(
            "PATH",
            path_of(&[&world.shadow_directory, &world.fake_directory]),
        )
        .env("HOME", &disposable_home)
        .env("XDG_RUNTIME_DIR", &runtime)
        .env_remove("CARGO_BUILD_BUILD_DIR")
        .env("RUSTUP_TOOLCHAIN", toolchain)
        .env("FAKE_PRINT_BUILD_DIR", "1")
        .env("FAKE_CARGO_LOG", &world.log);
    return output_within(&mut command, bound);
}

/// What:
/// `build_dir_line(output)` is the line the stand-in cargo printed for `CARGO_BUILD_BUILD_DIR`.
/// Why:
/// The controls read the keyed folder from this one line the stand-in wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildDirLine = (output: Output): string => output.stdout.split('\n').find(line => line.startsWith('build-dir=')) ?? 'no line';
/// ```
fn build_dir_line(output: &Output) -> String {
    return String::from_utf8_lossy(&output.stdout)
        .lines()
        .find(|line| {
            return line.starts_with("build-dir=");
        })
        .unwrap_or("no line")
        .to_string();
}

#[test]
fn a_pipe_at_the_manifest_does_not_hold_a_pass_through_and_keys_no_folder() {
    let world = make_world();
    let manifest: PathBuf = world.repository.join(CRATE_DIR).join("Cargo.toml");
    std::fs::remove_file(&manifest).expect("regular manifest");
    make_fifo(&manifest);
    let base: PathBuf = world.shadow_directory.join("build-base");
    let output: Output = run_with_keyed_build(
        &world,
        &base,
        &["--version"],
        "nightly-2026-12-22",
        FIFO_ANSWER_BOUND,
    )
    .expect("the shadow waited for a writer on the pipe at Cargo.toml");
    let stdout: String = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(output.status.code(), Some(0), "{stdout}\n{stderr}");
    assert!(
        stdout.contains(&format!("{FAKE_MARKER} --version")),
        "{stdout}\n{stderr}"
    );
    assert_eq!(build_dir_line(&output), "build-dir=unset", "{stdout}");
    assert!(
        !base.exists(),
        "a pipe at the manifest is no workspace, so no keyed folder is created"
    );
}

#[test]
fn keyed_folders_still_follow_a_linked_manifest_and_skip_a_missing_one() {
    let world = make_world();
    let manifest: PathBuf = world.repository.join(CRATE_DIR).join("Cargo.toml");
    let real: PathBuf = world.shadow_directory.join("real-manifest.toml");
    std::fs::write(
        &real,
        "[package]\nname = \"y\"\nversion = \"0.1.0\"\n\n[workspace]\n",
    )
    .expect("manifest");
    std::fs::remove_file(&manifest).expect("regular manifest");
    symlink(&real, &manifest).expect("manifest link");
    let linked_base: PathBuf = world.shadow_directory.join("linked-base");
    let linked: Output = run_with_keyed_build(
        &world,
        &linked_base,
        &["--version"],
        "nightly-2026-12-22",
        FIFO_ANSWER_BOUND,
    )
    .expect("the shadow waited on a linked regular manifest");
    let linked_line: String = build_dir_line(&linked);
    assert!(
        linked_line.starts_with(&format!(
            "build-dir={}/toolchain/nightly-2026-12-22/",
            linked_base.display()
        )),
        "{linked_line}"
    );
    let linked_folder: PathBuf =
        PathBuf::from(linked_line.strip_prefix("build-dir=").expect("the prefix"));
    let ledger: String = std::fs::read_to_string(linked_folder.join(".cargo-shadow-workspace"))
        .expect("the ledger of the linked manifest's keyed folder");
    assert!(ledger.trim_end().ends_with(CRATE_DIR), "{ledger}");
    std::fs::remove_file(&manifest).expect("linked manifest");
    let missing_base: PathBuf = world.shadow_directory.join("missing-base");
    let missing: Output = run_with_keyed_build(
        &world,
        &missing_base,
        &["--version"],
        "nightly-2026-12-22",
        FIFO_ANSWER_BOUND,
    )
    .expect("the shadow waited on a missing manifest");
    assert_eq!(
        build_dir_line(&missing),
        "build-dir=unset",
        "a missing manifest names no workspace"
    );
    assert!(
        !missing_base.exists(),
        "a missing manifest creates no keyed folder"
    );
}

#[test]
fn a_host_run_under_a_known_toolchain_gets_a_folder_keyed_by_toolchain_and_leaves_a_ledger() {
    let world = make_world();
    let base: PathBuf = world.shadow_directory.join("build-base");
    let seen: String = build_dir_seen_by_cargo(&world, &base, Some("nightly-2026-11-07"), None);
    let folder: &str = seen
        .strip_prefix("build-dir=")
        .expect("the fake printed the variable");
    assert!(
        folder.starts_with(&format!("{}/toolchain/nightly-2026-11-07/", base.display())),
        "{seen}"
    );
    let ledger: String = std::fs::read_to_string(Path::new(folder).join(".cargo-shadow-workspace"))
        .expect("the ledger");
    assert!(ledger.trim_end().ends_with(CRATE_DIR), "{ledger}");
}

#[test]
fn an_explicit_build_dir_of_the_user_wins_and_no_toolchain_means_no_keying() {
    let world = make_world();
    let base: PathBuf = world.shadow_directory.join("build-base");
    assert_eq!(
        build_dir_seen_by_cargo(&world, &base, Some("nightly-x"), Some("/somewhere/else")),
        "build-dir=/somewhere/else"
    );
    assert_eq!(
        build_dir_seen_by_cargo(&world, &base, None, None),
        "build-dir=unset"
    );
    assert!(!base.exists(), "nothing is created when nothing is keyed");
}

/// The slice this account's user manager reports,
/// or nothing where a call here would send the manager a request this test may not make:
/// a manager that reports no control group for `app.slice`,
/// or one that already has a job queued on it.
/// The job is read beside the path because a discovery that finds a job starts the slice,
/// which is a request to this account's manager that no test of this package makes
/// (`doc/the-route-question-that-is-asked-again-when-one-ask-fails.md`).
fn a_running_slice_with_no_job() -> Option<String> {
    let answered = Command::new("systemctl")
        .args([
            "--user",
            "show",
            "app.slice",
            "--property=ControlGroup",
            "--property=Job",
        ])
        .output();
    let output: Output = match answered {
        Ok(found) => found,
        Err(_) => return None,
    };
    if !output.status.success() {
        return None;
    }
    let text: String = String::from_utf8_lossy(&output.stdout).to_string();
    let mut path: String = String::new();
    let mut a_job_stands: bool = false;
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        match name {
            "ControlGroup" => path = value.trim().to_string(),
            "Job" => a_job_stands = !value.trim().is_empty(),
            _ => {}
        }
    }
    if path.is_empty() || a_job_stands {
        return None;
    }
    return Some(path);
}

/// The control of a start that spends the discovery's bound and leaves a job on the slice (Medium 1 of the alpha.18 read):
/// a stand-in `systemctl` answers the first ask with the slice's path and a queued job,
/// makes the start spend the bound it is given,
/// and answers the ask after it with the same path and job.
/// The path beside that job is the stop the start was waiting out,
/// so the call must stop there,
/// name the program and the bound,
/// leave the lockfile as it found it,
/// and run none of the user's command
/// (measured 2026-11-28 against the released `0.1.5-alpha.18`:
/// the same state made that release take the path as its route and wait 29.8 s to 29.9 s inside the scope launcher).
#[test]
fn a_start_that_spends_the_discovery_s_bound_stops_the_command_and_leaves_the_lockfile_as_it_was() {
    let world = make_world();
    write_lock(&world, STALE);
    let slice: String = match a_running_slice_with_no_job() {
        Some(found) => found,
        None => {
            println!(
                "cargo-shadow tests: not run [{}]: this host's user manager reports no running app.slice with no job queued on it, so a discovery here would start this account's slice; it runs where `systemctl --user show app.slice --property=ControlGroup --property=Job` answers a path and no job",
                std::thread::current().name().unwrap_or(
                    "a_start_that_spends_the_discovery_s_bound_stops_the_command_and_leaves_the_lockfile_as_it_was"
                )
            );
            return;
        }
    };
    let standin: PathBuf = world._guard.path().join("standin");
    std::fs::create_dir_all(&standin).expect("make the stand-in's folder");
    let asks: PathBuf = world._guard.path().join("systemctl-asks");
    // The stand-in writes down every ask, spends the bound on the start, and answers every ask of where the slice is with the
    // path and a queued job.
    let program: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{asks}'\ncase \" $* \" in\n  *\" start \"*) exec sleep 120 ;;\n  *\" show \"*) printf 'ControlGroup={slice}\\nJob=42\\n'; exit 0 ;;\nesac\nexit 0\n",
        asks = asks.display(),
        slice = slice
    );
    let systemctl: PathBuf = standin.join("systemctl");
    std::fs::write(&systemctl, program).expect("write the stand-in");
    std::fs::set_permissions(&systemctl, std::fs::Permissions::from_mode(0o755))
        .expect("make it executable");
    // The real PATH follows the three folders of the world, because the scope launcher and the stand-in cargo start from it.
    let path: String = format!(
        "{}:{}",
        path_of(&[&standin, &world.shadow_directory, &world.fake_directory]),
        std::env::var("PATH").unwrap_or_default()
    );

    let began: Instant = Instant::now();
    let output: Output = shadow_command(&world)
        .args(["metadata", "--format-version", "1"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", "0")
        .output()
        .expect("start the shadow");
    let took: Duration = began.elapsed();

    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(cargo_shadow::constants::INSTALL_FAILED_EXIT_CODE),
        "the call did not stop on a route it cannot wait out: {stderr}"
    );
    assert!(
        stderr.contains("no delegated control group can be had now"),
        "the refusal does not say what is missing: {stderr}"
    );
    assert!(
        stderr.contains("systemctl did not answer within"),
        "the refusal does not name the program and the bound: {stderr}"
    );
    assert!(
        stderr.contains("a job is still queued on app.slice"),
        "the refusal does not say what stands in the way: {stderr}"
    );
    assert_eq!(
        read_lock(&world),
        STALE,
        "a refused call changed the lockfile it was checking"
    );
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains(FAKE_MARKER),
        "a refused call ran the user's command: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let asked: String = std::fs::read_to_string(&asks).expect("the stand-in's asks");
    let asks_of_the_call: Vec<&str> = asked.lines().collect();
    assert_eq!(
        asks_of_the_call.len(),
        3,
        "the call asked more than the answer that refused it: {asks_of_the_call:?}"
    );
    assert!(
        asks_of_the_call[1].contains("start app.slice"),
        "the discovery did not ask the start through the slice that a job stands on: {asks_of_the_call:?}"
    );
    println!("the call refused after {took:?}");
}

/// A refusal to enter the private namespace affects only resolving commands.
/// Use an inert stand-in for unshare so this control needs no mount operation.
#[test]
fn metadata_without_dependency_resolution_does_not_need_a_private_cargo_home() {
    let world = make_world();
    write_lock(&world, "version = 4\n");
    // The existing stand-in records its arguments and exits with the supplied code.
    // It only emulates metadata when the first word is the Cargo verb.
    symlink(
        world.fake_directory.join("cargo"),
        world.fake_directory.join("unshare"),
    )
    .expect("recording unshare stand-in");
    let state = world.fake_directory.join("private");
    std::fs::create_dir(&state).expect("the run's private folder");
    let run = |args: &[&str]| {
        return shadow_command(&world)
            .env_clear()
            .env("HOME", world.shadow_directory.as_path())
            .env("CARGO_HOME", world.shadow_directory.join("cargo-home"))
            .env(
                cargo_shadow::private_build_home::PRIVATE_STATE_VARIABLE,
                &state,
            )
            .env("FAKE_CARGO_LOG", &world.log)
            .env("FAKE_CARGO_EXIT", DISTINCT_EXIT_CODE.to_string())
            .env(
                "PATH",
                path_of(&[&world.shadow_directory, &world.fake_directory]),
            )
            .current_dir(world.repository.join(CRATE_DIR))
            .args(args)
            .output()
            .expect("run shadow with private state");
    };
    let resolving = run(&["metadata", "--offline"]);
    assert_eq!(resolving.status.code(), Some(DISTINCT_EXIT_CODE));
    let before = log_lines(&world);
    let [request] = before.as_slice() else {
        panic!("the namespace request must be the only invocation: {before:?}");
    };
    assert!(request.starts_with("--user "), "{request}");
    assert!(request.ends_with(" metadata --offline"), "{request}");
    let independent = run(&["metadata", "--offline", "--no-deps"]);
    assert!(
        independent.status.success(),
        "{}",
        String::from_utf8_lossy(&independent.stderr)
    );
    assert_eq!(
        log_lines(&world),
        [request.as_str(), "metadata --offline --no-deps"]
    );
}

/// What:
/// `const RETRY_TOOLCHAIN: &str = "nightly-fixture";` is the toolchain name the retry controls' keyed build folder
/// is made for.
/// Why:
/// The keyed folder rule keys by the toolchain a command names,
/// and one name here makes the folder the control builds and the folder the shadow prepares the same folder.
/// It is a made-up name for these controls and names no toolchain this machine has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_TOOLCHAIN = 'nightly-fixture';
/// ```
const RETRY_TOOLCHAIN: &str = "nightly-fixture";

/// What:
/// `fn hold_the_claim_beside_the_keyed_folder(world: &World, base: &Path) -> (PathBuf, std::fs::File)` makes the
/// keyed build folder of this world,
/// ages its ledger to a moment before the checkout,
/// writes the cargo configuration that names `base`,
/// and takes the claim beside the folder with an exclusive lock this test holds.
/// Why:
/// A build in this world then waits in the shadow's preparation of that folder,
/// with the start's own folder already made,
/// until this test lets go of the claim:
/// that wait is the stretch in which the start's folder can go,
/// and holding it open is what makes the retry controls hold that state instead of racing it.
/// The folder and the held claim file come back because the wait lasts while this test holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdTheClaimBesideTheKeyedFolder(world, base) { /* make folder, age ledger, write config, flock claim */ }
/// ```
fn hold_the_claim_beside_the_keyed_folder(
    world: &World,
    base: &Path,
) -> (PathBuf, std::fs::File) {
    // What:     `std::fs::canonicalize(world.repository.join(CRATE_DIR))` is this world's workspace root as the
    //           shadow finds it.
    // Why:      The keyed folder is keyed by that root,
    //           so the folder made here has to be the folder the shadow prepares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fs.realpathSync(path.join(world.repository, CRATE_DIR));
    // ```
    let root: PathBuf = std::fs::canonicalize(world.repository.join(CRATE_DIR))
        .expect("the world's workspace root");
    // What:     `cargo_shadow::lean_keyed_folder::keyed_build_dir(base, RETRY_TOOLCHAIN, &root)` is the folder the
    //           shadow prepares for a build under that toolchain.
    // Why:      The folder's own name is that rule's result,
    //           so the folder made here stands where the shadow looks for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = keyedBuildDir(base, RETRY_TOOLCHAIN, root);
    // ```
    let folder: PathBuf =
        cargo_shadow::lean_keyed_folder::keyed_build_dir(base, RETRY_TOOLCHAIN, &root);
    std::fs::create_dir_all(&folder).expect("make the keyed build folder");
    // What:     `folder.join(cargo_shadow::lean_keyed_folder::LEDGER_FILE)` is the folder's workspace record.
    // Why:      Its time is what the preparation reads to tell a folder a newer worktree found
    //           from one this worktree built,
    //           so the record is written and then aged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledger = path.join(folder, LEDGER_FILE); fs.writeFileSync(ledger, root + '\n');
    // ```
    let ledger: PathBuf = folder.join(cargo_shadow::lean_keyed_folder::LEDGER_FILE);
    std::fs::write(&ledger, format!("{}\n", root.display())).expect("write the folder's record");
    // What:     `std::fs::File::options().write(true).open(&ledger)` opens the record for writing,
    //           and `.set_modified(...)` puts its time one second after the epoch.
    // Why:      A record older than the checkout makes the preparation take the clean path
    //           that holds the claim this control holds an exclusive lock on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.utimesSync(ledger, new Date(1000), new Date(1000));
    // ```
    let record: std::fs::File = std::fs::File::options()
        .write(true)
        .open(&ledger)
        .expect("open the folder's record");
    record
        .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1))
        .expect("age the folder's record");
    // What:     `world.shadow_directory.join("cargo-home")` is the cargo home the shadow reads its configuration from,
    //           and the file written there names `base` as the build folder's base.
    // Why:      With that configuration the shadow keys the folder it prepares,
    //           which is the folder made above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(cargoHome, { recursive: true });
    // fs.writeFileSync(join(cargoHome, 'config.toml'), `[build]\nbuild-dir = "${base}/{workspace-path-hash}"\n`);
    // ```
    let cargo_home: PathBuf = world.shadow_directory.join("cargo-home");
    std::fs::create_dir_all(&cargo_home).expect("make the cargo home");
    std::fs::write(
        cargo_home.join("config.toml"),
        format!(
            "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n",
            base.display()
        ),
    )
    .expect("write the build folder configuration");
    // What:     `folder` with `.cargo-shadow-copy-claim` pushed onto its name is the claim file beside the folder.
    // Why:      That name is the file the shadow locks before it prepares the folder,
    //           so locking it here makes the shadow wait in that preparation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claim = folder + '.cargo-shadow-copy-claim';
    // ```
    let mut claim_name: std::ffi::OsString = folder.as_os_str().to_os_string();
    claim_name.push(".cargo-shadow-copy-claim");
    let claim_path: PathBuf = PathBuf::from(claim_name);
    // What:     `std::fs::File::options().read(true).write(true).create(true).open(&claim_path)` is the claim file
    //           opened for locking.
    // Why:      An exclusive lock on its descriptor is what the shadow waits for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = fs.openSync(claim, 'r+');
    // ```
    let held: std::fs::File = std::fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .open(&claim_path)
        .expect("open the claim beside the folder");
    // What:     `libc::flock(held.as_raw_fd(), libc::LOCK_EX)` takes the exclusive lock on that descriptor.
    // Why:      While it stands, the shadow's preparation of the folder waits,
    //           and the start's folder stands made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // flock(held.fd, LOCK_EX)
    // ```
    let locked: i32 = unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) };
    assert_eq!(locked, 0, "hold the claim beside the keyed folder");
    // What:     `(folder, held)` is this call's answer: the folder and the claim file whose lock holds the wait.
    // Why:      The caller drops the file to let the preparation go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [folder, held];
    // ```
    return (folder, held);
}

/// What:
/// `fn remove_start_folders_as_they_appear(runtime: &Path, ledger: &Path, only_first: bool, stop: std::sync::Arc<std::sync::atomic::AtomicBool>) -> Receiver<()>` starts a
/// thread that removes each start folder the shadow makes under `runtime`,
/// ageing `ledger` back as it goes,
/// and answers a receiver that hears of the first removal.
/// Why:
/// A start folder removed between its making and the start is the state the retry controls hold:
/// the thread watches the folder the start's name is made in,
/// removes the link and the folder when one appears,
/// and,
/// when `only_first` stands,
/// stops removing after that one,
/// so the retried start finds its folder standing.
/// The ageing makes the second preparation take the same waiting path as the first,
/// so a folder made for the retry stands through a preparation the thread can still remove it in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeStartFoldersAsTheyAppear(runtime, ledger, onlyFirst, stop) { /* thread: poll, unlink, rmdir */ }
/// ```
fn remove_start_folders_as_they_appear(
    runtime: PathBuf,
    ledger: PathBuf,
    only_first: bool,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Receiver<()> {
    // What:     `std::sync::mpsc::channel()` is the pair whose sending end the thread holds and whose receiving
    //           end this call answers.
    // Why:      The caller learns that the first start folder went
    //           before it lets the shadow's preparation go on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { promise, resolve } = Promise.withResolvers();
    // ```
    let (removed_sender, removed_receiver): (std::sync::mpsc::Sender<()>, Receiver<()>) =
        std::sync::mpsc::channel();
    // What:     `std::thread::spawn(move || { ... })` starts the removing thread with the folders it owns.
    // Why:      The removal happens while the shadow waits,
    //           which is a different process from the one this test runs in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thread = new Thread(() => { /* poll and remove */ });
    // ```
    std::thread::spawn(move || {
        // What:     `std::fs::metadata("/proc/self")` read through `MetadataExt::uid()` is this account's number.
        // Why:      The root folder every start's folder is made in carries that number in its name,
        //           so the thread watches that folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uid = fs.statSync('/proc/self').uid;
        // ```
        let account: u32 = std::fs::metadata("/proc/self")
            .expect("this process's record")
            .uid();
        let root: PathBuf = runtime.join(format!(
            "monochromatic-shadow-start-names-{account}"
        ));
        // What:     `removed_sender` is moved into the thread and sent on once.
        // Why:      The caller waits for that one sending to let the shadow's preparation go on.
        let mut told: bool = false;
        loop {
            // What:     `stop.load(std::sync::atomic::Ordering::Relaxed)` asks whether the caller has ended the run.
            // Why:      The thread ends when the shadow has ended,
            //           so no thread outlives its control.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (stop.load()) break;
            // ```
            if stop.load(std::sync::atomic::Ordering::Relaxed) {
                break;
            }
            // What:     `std::fs::read_dir(&root)` lists the names in the root the starts are made in.
            // Why:      A folder made for a start appears there while the shadow waits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const entry of fs.readdirSync(root, { withFileTypes: true })) { /* ... */ }
            // ```
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    // What:     `entry.path().join("cargo")` is the link inside one made start folder.
                    // Why:      That link is the path the start is given,
                    //           so removing it and its folder is removing what the start enters first.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const link = path.join(entry.path, 'cargo');
                    // ```
                    let link: PathBuf = entry.path().join("cargo");
                    if std::fs::symlink_metadata(&link).is_err() {
                        continue;
                    }
                    let _ = std::fs::remove_file(&link);
                    let _ = std::fs::remove_dir(entry.path());
                    if !told {
                        told = true;
                        let _ = removed_sender.send(());
                    }
                    if only_first {
                        return;
                    }
                }
            }
            // What:     Re-ageing the record keeps the next preparation on the waiting path.
            // Why:      A record a first preparation marked would let the retry's preparation run without
            //           the wait that holds its folder where this thread can remove it.
            if let Ok(record) = std::fs::File::options().write(true).open(&ledger) {
                let _ = record.set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1));
            }
            // What:     `std::thread::sleep(Duration::from_micros(200))` pauses this thread between two looks.
            // Why:      A start answers in microseconds,
            //           so the pause is short enough to meet the next folder inside its preparation
            //           and long enough not to spin.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await sleep(0.2);
            // ```
            std::thread::sleep(Duration::from_micros(200));
        }
    });
    // What:     `removed_receiver` is this call's answer.
    // Why:      The caller hears of the first removal on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return promise;
    // ```
    return removed_receiver;
}

/// The state this control holds:
/// the start's own folder is removed while the shadow waits to prepare the build folder,
/// so the first start fails with `No such file or directory`
/// although the program,
/// the loader it names and the working folder all stand,
/// and the retried start,
/// through a fresh folder,
/// runs the program.
/// Why it is worth a control:
/// a folder a cleaner takes between a start folder's making and the start is the state
/// the 2027-01-01 run met after its two-minute copy,
/// and only the retry turns that into the command running.
#[test]
fn a_start_whose_start_folder_went_runs_on_the_retry() {
    let world = make_world();
    write_lock(&world, SATISFIED);
    use_compiled_real_cargo(&world, 0o755);
    let fake: PathBuf = world.fake_directory.join("cargo");
    assert!(fake.is_file(), "the compiled stand-in cargo stands");
    // What:     `world._guard.path().join("build-base")` is the base the cargo configuration names.
    // Why:      The keyed folder rule reads its base from there,
    //           so the folder prepared is the folder whose claim this control holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = path.join(world.guard, 'build-base'); fs.mkdirSync(base);
    // ```
    let base: PathBuf = world._guard.path().join("build-base");
    std::fs::create_dir_all(&base).expect("make the build base");
    let (folder, held): (PathBuf, std::fs::File) =
        hold_the_claim_beside_the_keyed_folder(&world, &base);
    let ledger: PathBuf = folder.join(cargo_shadow::lean_keyed_folder::LEDGER_FILE);
    // What:     `world._guard.path().join("runtime")` is the runtime folder the shadow makes its start folders in.
    // Why:      The first candidate the start-name root reads is the runtime folder,
    //           so the folders made there are the ones this control removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = path.join(world.guard, 'runtime'); fs.mkdirSync(runtime, { mode: 0o700 });
    // ```
    let runtime: PathBuf = world._guard.path().join("runtime");
    std::fs::create_dir_all(&runtime).expect("make the runtime folder");
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700))
        .expect("make the runtime folder this account's own");
    // What:     `std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false))` is the flag that ends the removing thread.
    // Why:      The thread ends when this control has read the shadow's answer,
    //           so no thread outlives its control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stop = { value: false };
    // ```
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let removed: Receiver<()> = remove_start_folders_as_they_appear(
        runtime.clone(),
        ledger.clone(),
        true,
        std::sync::Arc::clone(&stop),
    );
    // What:     The shadow is started as a child that this control waits for itself.
    // Why:      The claim is let go only once the start folder has gone,
    //           which is after the shadow has started waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnShadow(world, ['build'], { XDG_RUNTIME_DIR: runtime, RUSTUP_TOOLCHAIN: RETRY_TOOLCHAIN });
    // ```
    let path_text: String = path_of(&[&world.shadow_directory, &world.fake_directory]);
    let mut child: Child = shadow_command(&world)
        .args(["build"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path_text)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", "0")
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("RUSTUP_TOOLCHAIN", RETRY_TOOLCHAIN)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("start the shadow");
    // What:     `removed.recv_timeout(Duration::from_secs(60))` waits for the removing thread's word.
    // Why:      Only then is the state held: the start folder gone, the shadow still waiting on the claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await removed;
    // ```
    removed
        .recv_timeout(Duration::from_secs(60))
        .expect("the start folder was made and removed while the shadow waited");
    // What:     `drop(held)` lets go of the claim file's lock.
    // Why:      The shadow's preparation then goes on to the start that fails,
    //           and the retry it makes is what runs the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // closeSync(held);
    // ```
    drop(held);
    let output: Output = child.wait_with_output().expect("the shadow ends");
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let line: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the retried start ran the program: {line}"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim_end(),
        "build --locked",
        "the program the search chose ran with the command's words: {line}"
    );
    assert!(
        !line.contains("what to do:"),
        "no refusal was printed for a start that ran on its retry: {line}"
    );
}

/// The state this control holds:
/// every start folder is removed as it appears,
/// so the retry fails with the same answer,
/// although the program,
/// the loader it names and the working folder all stand.
/// Why it is worth a control:
/// that state has to say everything stands and the start failed again,
/// instead of naming a loader that is there
/// (the 2027-01-01 run's wrong thousands-words,
/// against a program and loader that stood).
#[test]
fn a_start_whose_start_folder_keeps_going_fails_again_saying_everything_stands() {
    let world = make_world();
    write_lock(&world, SATISFIED);
    use_compiled_real_cargo(&world, 0o755);
    let base: PathBuf = world._guard.path().join("build-base");
    std::fs::create_dir_all(&base).expect("make the build base");
    let (folder, held): (PathBuf, std::fs::File) =
        hold_the_claim_beside_the_keyed_folder(&world, &base);
    let ledger: PathBuf = folder.join(cargo_shadow::lean_keyed_folder::LEDGER_FILE);
    let runtime: PathBuf = world._guard.path().join("runtime");
    std::fs::create_dir_all(&runtime).expect("make the runtime folder");
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700))
        .expect("make the runtime folder this account's own");
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let removed: Receiver<()> = remove_start_folders_as_they_appear(
        runtime.clone(),
        ledger.clone(),
        false,
        std::sync::Arc::clone(&stop),
    );
    let path_text: String = path_of(&[&world.shadow_directory, &world.fake_directory]);
    let mut child: Child = shadow_command(&world)
        .args(["build"])
        .current_dir(world.repository.join(CRATE_DIR))
        .env("PATH", path_text)
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_CARGO_EXIT", "0")
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("RUSTUP_TOOLCHAIN", RETRY_TOOLCHAIN)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("start the shadow");
    removed
        .recv_timeout(Duration::from_secs(60))
        .expect("the first start folder was made and removed while the shadow waited");
    drop(held);
    let output: Output = child.wait_with_output().expect("the shadow ends");
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let line: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(EXEC_FAILED_EXIT_CODE),
        "a start that fails again ends with the refused start's status: {line}"
    );
    // What:     The expected second line, built from the program the search chose and the folder the shadow ran in.
    // Why:      Both stand, so the sentence names both and says the start failed again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = fs.realpathSync(path.join(world.repository, CRATE_DIR));
    // ```
    let cwd: PathBuf = std::fs::canonicalize(world.repository.join(CRATE_DIR))
        .expect("the folder the shadow ran in");
    let expected: String = format!(
        "cargo-shadow: what to do: the program {}, the loader it names, and the working folder {} all stand, and the start failed again: read the system's answer in the line above",
        world.fake_directory.join("cargo").display(),
        cwd.display()
    );
    assert!(
        line.lines().any(|printed| printed == expected),
        "the second line says everything stands and the start failed again: {line}"
    );
}
