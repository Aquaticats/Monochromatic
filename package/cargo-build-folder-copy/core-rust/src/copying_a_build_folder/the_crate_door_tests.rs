//! What:
//!  Controls of the crate's one door:
//!  a source build folder is copied and published,
//!  an existing destination is kept,
//!  absent staged state is nothing to copy,
//!  a missing source fails with its kind,
//!  and two fillings of one folder run together leave one published copy.
//! Why:
//!  `cargo-shadow` and the wrapper's service both call this door,
//!  and two builds of one package may start at the same moment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = copyBuildFolder(source, destination, fill);
//! expect(outcome.kind).toBe('filled');
//! ```

use super::{
    CopyOutcome,
    DestinationPackageManifest,
    SourcePackageManifest,
    copy_build_folder,
};
use crate::copying_a_build_folder::build_folder_filling::Fill;
use crate::copying_a_build_folder::cargo_lock_keeping_the_bytes::ExclusiveWrite;
use crate::copying_a_build_folder::cargo_lock_names::EncodedNameOfAPath;
use crate::copying_a_build_folder::the_names_a_filling_works_in::marker_of;
use crate::copying_a_build_folder::the_names_a_filling_works_in::staging_of;
use crate::copying_a_build_folder::tool_command_and_its_end::{
    ToolCommand,
    ToolEnd,
    ToolLimits,
    ToolRun,
};
use crate::copying_a_build_folder::tree_clone_placing::{
    CopyFileExclusively,
    CopyFileFailure,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Condvar,
    Mutex,
    OnceLock,
};
use std::time::Duration;

/// The write this crate's controls hand in:
/// create the file and never replace one already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const write: ExclusiveWrite = (path, bytes) => writeFileSync(path, bytes, { flag: 'wx' });
/// ```
fn a_plain_write(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)?;
    return file.sync_all();
}

/// The encoder this crate's controls hand in:
/// a path's own text,
/// which is enough for a fixture's ASCII names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encode = (path: string) => path;
/// ```
fn a_plain_encoder(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// The write result a control's copy answers when it fails before making the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = (error: Error): CopyFileFailure => ({ error, madeTheDestination: false });
/// ```
fn failed_before_making(error: std::io::Error) -> CopyFileFailure {
    return CopyFileFailure {
        error,
        made_the_destination: false,
    };
}

/// The write result a control's copy answers when it fails after making the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = (error: Error): CopyFileFailure => ({ error, madeTheDestination: true });
/// ```
fn failed_after_making(error: std::io::Error) -> CopyFileFailure {
    return CopyFileFailure {
        error,
        made_the_destination: true,
    };
}

/// The copy this crate's controls hand in:
/// create the destination and never replace one already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = (from, to) => { const out = openSync(to, 'wx'); writeFileSync(out, readFileSync(from)); };
/// ```
fn a_plain_copy(
    from: &Path,
    to: &Path,
) -> Result<(), CopyFileFailure> {
    let mut input: std::fs::File = std::fs::File::open(from).map_err(failed_before_making)?;
    let mut output: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(failed_before_making)?;
    std::io::copy(&mut input, &mut output).map_err(failed_after_making)?;
    return output.sync_all().map_err(failed_after_making);
}

/// The program path the controls' runner ignores.
const NO_PROGRAM: &str = "/nonexistent/cargo-build-folder-copy-control/cargo";

/// The bounds the controls' runner ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits: ToolLimits = { window: 1, connectedWindow: 1, ceiling: 1, noticeAfter: 1, start: 1, noticeWriteCeiling: 1 };
/// ```
fn control_limits() -> ToolLimits {
    return ToolLimits {
        window: Duration::from_millis(1),
        connected_window: Duration::from_millis(1),
        ceiling: Duration::from_millis(1),
        notice_after: Duration::from_millis(1),
        start: Duration::from_millis(1),
        notice_write_ceiling: Duration::from_millis(1),
    };
}

/// A tool run that succeeded with the metadata answer or with nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = (program, command, limits) => ({ end: { kind: 'succeeded' }, millis: 0, stdout: metadata, notes: [] });
/// ```
fn a_succeeding_runner(
    _program: &Path,
    command: &ToolCommand,
    _limits: ToolLimits,
) -> ToolRun {
    let metadata: bool = command
        .arguments
        .first()
        .is_some_and(|word| return word == "metadata");
    return ToolRun {
        end: ToolEnd::Succeeded,
        millis: 0,
        stdout: if metadata {
            b"{\"packages\":[]}".to_vec()
        } else {
            Vec::new()
        },
        notes: Vec::new(),
    };
}

/// The fill every control here uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fill: Fill = { cargo: NO_PROGRAM, limits: controlLimits(), keptIn: undefined, write: a_plain_write, encode: a_plain_encoder, copy: a_plain_copy, runTool: a_succeeding_runner };
/// ```
fn control_fill() -> Fill {
    return Fill {
        cargo: PathBuf::from(NO_PROGRAM),
        limits: control_limits(),
        kept_in: None,
        write: a_plain_write,
        encode: a_plain_encoder,
        copy: a_plain_copy,
        run_tool: a_succeeding_runner,
    };
}

/// A source build folder holding one dependency build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = fixture('door-source');
/// mkdirSync(join(source, 'debug/deps'), { recursive: true });
/// writeFileSync(join(source, 'debug/deps/libserde.rlib'), 'a dependency build');
/// ```
fn a_source_build(name: &str) -> PathBuf {
    let source: PathBuf = fixture(name);
    std::fs::create_dir_all(source.join("debug/deps")).expect("the source's dependency build");
    std::fs::write(
        source.join("debug/deps/libserde.rlib"),
        b"a dependency build",
    )
    .expect("the dependency");
    return source;
}

/// The destination workspace and its manifest facts for one destination build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const destination = (root, to) => ({ workspaceRoot: root, buildDirectory: to, members: ['own'], stagedIn: undefined });
/// ```
fn a_destination(
    workspace: &Path,
    build: &Path,
) -> DestinationPackageManifest {
    return DestinationPackageManifest {
        workspace_root: workspace.to_path_buf(),
        build_directory: build.to_path_buf(),
        members: vec![String::from("own")],
        staged_in: None,
    };
}

/// What:
///  The door copies a source build folder into a destination that has none,
///  and cleans up its staging names.
/// Why:
///   The published copy is what the first build reuses,
///  and no staging copy or marker may stay beside it.
#[test]
fn the_door_copies_and_publishes_a_source_build_folder() {
    let root: PathBuf = fixture("door-filled");
    let source_build: PathBuf = a_source_build("door-filled-source");
    let workspace: PathBuf = root.join("workspace");
    std::fs::create_dir_all(workspace.as_path()).expect("the workspace");
    let destination_build: PathBuf = root.join("destination-build");
    let outcome: CopyOutcome = copy_build_folder(
        &SourcePackageManifest {
            build_directory: source_build.clone(),
        },
        &a_destination(workspace.as_path(), destination_build.as_path()),
        &control_fill(),
    );
    assert!(
        matches!(outcome, CopyOutcome::Filled(stats) if stats.entries > 0),
        "the source build folder is published: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(destination_build.join("debug/deps/libserde.rlib"))
            .expect("the published copy"),
        b"a dependency build"
    );
    let staged: PathBuf = staging_of(destination_build.as_path());
    assert!(!staged.exists(), "no staging copy stays beside it");
    assert!(!marker_of(staged.as_path()).exists(), "no marker stays");
    remove(root.as_path());
    remove(source_build.as_path());
}

/// What:
///  A destination a build already made is kept byte for byte.
/// Why:
///   The door runs in front of a build,
///  and must never replace a folder the build or a person made.
#[test]
fn the_door_keeps_a_destination_that_is_already_there() {
    let root: PathBuf = fixture("door-kept");
    let source_build: PathBuf = a_source_build("door-kept-source");
    let workspace: PathBuf = root.join("workspace");
    std::fs::create_dir_all(workspace.as_path()).expect("the workspace");
    let destination_build: PathBuf = root.join("destination-build");
    std::fs::create_dir_all(destination_build.as_path()).expect("the build's folder");
    std::fs::write(destination_build.join("kept"), b"a build's own artifact")
        .expect("the artifact");
    let outcome: CopyOutcome = copy_build_folder(
        &SourcePackageManifest {
            build_directory: source_build.clone(),
        },
        &a_destination(workspace.as_path(), destination_build.as_path()),
        &control_fill(),
    );
    assert!(
        matches!(outcome, CopyOutcome::AlreadyThere(_)),
        "the existing destination is kept: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(destination_build.join("kept")).expect("the artifact"),
        b"a build's own artifact"
    );
    remove(root.as_path());
    remove(source_build.as_path());
}

/// What:
///  A staged entry whose staging copy is gone says there was nothing to copy.
/// Why:
///  The add stages the destination's own state and may have moved nothing.
#[test]
fn the_door_says_there_is_nothing_to_copy_when_the_staged_state_is_absent() {
    let root: PathBuf = fixture("door-nothing");
    let source_build: PathBuf = a_source_build("door-nothing-source");
    let workspace: PathBuf = root.join("workspace");
    std::fs::create_dir_all(workspace.as_path()).expect("the workspace");
    let destination_build: PathBuf = root.join("destination-build");
    let mut destination: DestinationPackageManifest =
        a_destination(workspace.as_path(), destination_build.as_path());
    destination.staged_in = Some(root.join("absent-staging"));
    let outcome: CopyOutcome = copy_build_folder(
        &SourcePackageManifest {
            build_directory: source_build.clone(),
        },
        &destination,
        &control_fill(),
    );
    assert_eq!(outcome, CopyOutcome::NothingToCopy);
    assert!(!destination_build.exists(), "nothing is published");
    remove(root.as_path());
    remove(source_build.as_path());
}

/// What:
///  A source build folder that is not there fails with the missing-source kind.
/// Why:
///   A caller tells a source removed by a cleanup from a failed copy,
///  so it may build again instead of reporting the failure.
#[test]
fn the_door_fails_with_the_missing_source_kind() {
    let root: PathBuf = fixture("door-missing-source");
    let workspace: PathBuf = root.join("workspace");
    std::fs::create_dir_all(workspace.as_path()).expect("the workspace");
    let destination_build: PathBuf = root.join("destination-build");
    let outcome: CopyOutcome = copy_build_folder(
        &SourcePackageManifest {
            build_directory: root.join("absent-source-build"),
        },
        &a_destination(workspace.as_path(), destination_build.as_path()),
        &control_fill(),
    );
    assert!(
        matches!(outcome, CopyOutcome::Failed(failure) if failure.source_missing),
        "a missing source is named: {outcome:?}"
    );
    assert!(!destination_build.exists(), "nothing is published");
    remove(root.as_path());
}

/// One pair of threads at the copy of a control,
/// so two fillings overlap there at most once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const both = { count: 0, changed: new Condvar() };
/// ```
struct BothAtTheCopy {
    /// How many fillings reached the copy.
    arrived: Mutex<usize>,
    /// Wakes the first filling when the second arrives or its wait ends.
    changed: Condvar,
}

/// The one pair of controls this binary runs together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const both = new BothAtTheCopy();
/// ```
static BOTH_AT_THE_COPY: OnceLock<BothAtTheCopy> = OnceLock::new();

/// Wait until two fillings reached the copy,
/// at most `longest`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForBoth(longestMs: number): void { /* count with timeout */ }
/// ```
fn wait_for_both_at_the_copy(longest: Duration) {
    let both: &BothAtTheCopy = BOTH_AT_THE_COPY.get_or_init(|| {
        return BothAtTheCopy {
            arrived: Mutex::new(0),
            changed: Condvar::new(),
        };
    });
    let mut count = both.arrived.lock().expect("the count");
    *count += 1;
    if *count >= 2 {
        both.changed.notify_all();
        return;
    }
    let (count, _waited) = both.changed.wait_timeout(count, longest).expect("the wait");
    if *count < 2 {
        return;
    }
}

/// A copy that meets the other filling at the first file and then copies plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = (from, to) => { waitForBoth(500); aPlainCopy(from, to); };
/// ```
fn a_copy_that_meets_the_other(
    from: &Path,
    to: &Path,
) -> Result<(), CopyFileFailure> {
    wait_for_both_at_the_copy(Duration::from_millis(500));
    return a_plain_copy(from, to);
}

/// What:
///  Two fillings of one destination run together leave one published copy and no staging names.
/// Why:
///   Two builds of one package may start at the same moment later on,
///  and publishing is one rename that never replaces:
///  one filling publishes,
///  the other keeps or reports a failed clone,
///  and nothing of either filling's staging names stays beside the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [a, b] = await Promise.all([fill(), fill()]);
/// expect(existsSync(join(destination, 'debug/deps/libserde.rlib'))).toBe(true);
/// ```
#[test]
fn two_fillings_of_one_folder_leave_one_published_copy() {
    let root: PathBuf = fixture("door-two-fillings");
    let source_build: PathBuf = a_source_build("door-two-fillings-source");
    let workspace: PathBuf = root.join("workspace");
    std::fs::create_dir_all(workspace.as_path()).expect("the workspace");
    let destination_build: PathBuf = root.join("destination-build");
    let _first = BOTH_AT_THE_COPY.get_or_init(|| {
        return BothAtTheCopy {
            arrived: Mutex::new(0),
            changed: Condvar::new(),
        };
    });
    let one = {
        let source_build: PathBuf = source_build.clone();
        let workspace: PathBuf = workspace.clone();
        let destination_build: PathBuf = destination_build.clone();
        std::thread::spawn(move || {
            let mut fill: Fill = control_fill();
            fill.copy = a_copy_that_meets_the_other as CopyFileExclusively;
            return copy_build_folder(
                &SourcePackageManifest {
                    build_directory: source_build,
                },
                &a_destination(workspace.as_path(), destination_build.as_path()),
                &fill,
            );
        })
    };
    let two = {
        let source_build: PathBuf = source_build.clone();
        let workspace: PathBuf = workspace.clone();
        let destination_build: PathBuf = destination_build.clone();
        std::thread::spawn(move || {
            let mut fill: Fill = control_fill();
            fill.copy = a_copy_that_meets_the_other as CopyFileExclusively;
            return copy_build_folder(
                &SourcePackageManifest {
                    build_directory: source_build,
                },
                &a_destination(workspace.as_path(), destination_build.as_path()),
                &fill,
            );
        })
    };
    let first: CopyOutcome = one.join().expect("the first filling");
    let second: CopyOutcome = two.join().expect("the second filling");
    let published: usize = usize::from(matches!(first, CopyOutcome::Filled(_)))
        + usize::from(matches!(second, CopyOutcome::Filled(_)));
    assert!(
        published <= 1,
        "at most one filling publishes: {first:?} and {second:?}"
    );
    if destination_build.exists() {
        assert_eq!(
            std::fs::read(destination_build.join("debug/deps/libserde.rlib"))
                .expect("the published copy"),
            b"a dependency build",
            "the destination holds one complete copy"
        );
    } else {
        assert_eq!(
            published, 0,
            "no filling says it published a destination that is absent"
        );
    }
    let staged: PathBuf = staging_of(destination_build.as_path());
    assert!(
        !staged.exists(),
        "no staging copy stays: {}",
        staged.display()
    );
    assert!(
        !marker_of(staged.as_path()).exists(),
        "no marker stays after both fillings"
    );
    remove(root.as_path());
    remove(source_build.as_path());
}
