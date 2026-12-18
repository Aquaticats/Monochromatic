//! What:
//! Controls of the move of a checkout's older `.cache` folders to the new names,
//! the links the older names become,
//! and what an install leaves when it is cut off at a step.
//! Why:
//! The decision of 2026-12-17 keeps the older names usable for one release,
//! and an install that cuts a program off mid-change must leave both names usable and finish on the next run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const old = join(work, '.cache', LEGACY_EXPOSURE_DIRECTORY_NAME)
//! const next = join(work, '.cache', EXPOSURE_DIRECTORY_NAME)
//! runChromapm(['install'])
//! expect(readlinkSync(old)).toBe('chromapm-bin')
//! expect(existsSync(join(old, 'kept-tool'))).toBe(true)
//! ```

/// Imports file operations for fixtures and assertions.
use std::fs;
/// Imports the file mode trait used to make a fixture tool executable.
use std::os::unix::fs::PermissionsExt;
/// Imports `Path` and `PathBuf` for fixture paths.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Command` for starting the built binary and the fixture tool.
use std::process::Command;
/// Imports `Arc`,
/// `AtomicBool` and `Ordering` for the loop that starts the old-name tool while an install runs.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Imports `Duration` for the small pause between starts in that loop.
use std::time::Duration;

use chromapm::toolchain::the_folder_names::{
    EXPOSURE_DIRECTORY_NAME,
    LAUNCHER_DIRECTORY_NAME,
    LEGACY_EXPOSURE_DIRECTORY_NAME,
    LEGACY_LAUNCHER_DIRECTORY_NAME,
};

/// The environment variable a test binary built with the crate's `test-seams` feature reads as the process table.
const PROCESS_TABLE_VARIABLE: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The name of the folder inside a fixture the built binary reads as the account's empty process table.
const EMPTY_TABLE_NAME: &str = "empty-process-table";

/// A disposable checkout and home for one control.
struct Fixture {
    /// The root of the fixture,
    /// which holds `home`,
    /// `work` and the empty process table.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// Makes the empty home,
    /// worktree,
    /// empty plan and empty process-table folder.
    fn new() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
        fs::create_dir_all(directory.path().join("home")).expect("make home");
        fs::create_dir_all(directory.path().join("work").join(".cache")).expect("make worktree");
        fs::create_dir_all(directory.path().join(EMPTY_TABLE_NAME)).expect("make table");
        fs::write(
            directory.path().join("work").join("chromapm.plan.jsonc"),
            "{\"schemaVersion\":1,\"tools\":{}}\n",
        )
        .expect("write plan");
        return Fixture {
            directory,
        };
    }

    /// The fixture worktree root.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// The older exposure folder.
    fn old_exposure(&self) -> PathBuf {
        return self
            .work()
            .join(".cache")
            .join(LEGACY_EXPOSURE_DIRECTORY_NAME);
    }

    /// The new exposure folder.
    fn new_exposure(&self) -> PathBuf {
        return self.work().join(".cache").join(EXPOSURE_DIRECTORY_NAME);
    }

    /// The older launcher folder.
    fn old_launchers(&self) -> PathBuf {
        return self
            .work()
            .join(".cache")
            .join(LEGACY_LAUNCHER_DIRECTORY_NAME);
    }

    /// The new launcher folder.
    fn new_launchers(&self) -> PathBuf {
        return self.work().join(".cache").join(LAUNCHER_DIRECTORY_NAME);
    }

    /// Runs the built binary in the fixture worktree with the fixture home and empty process table.
    fn run(
        &self,
        arguments: &[&str],
    ) -> std::process::Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(self.work())
            .env_clear()
            .env("HOME", self.directory.path().join("home"))
            .env("PATH", "/usr/bin:/bin")
            .env(
                PROCESS_TABLE_VARIABLE,
                self.directory.path().join(EMPTY_TABLE_NAME),
            )
            .output()
            .expect("run chromapm");
    }

    /// Runs an install and requires it to end 0.
    fn install(&self) {
        let output = self.run(&["install"]);
        assert!(
            output.status.success(),
            "install failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// Writes an executable shell tool at `path`.
fn write_tool(path: &Path) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make tool folder");
    }
    fs::write(path, "#!/bin/sh\nexit 0\n").expect("write tool");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make executable");
}

/// What:
/// A checkout with only the older folders ends with the new folders carrying their entries and the older names as links.
/// Why:
/// This is the first install after the new release in every existing checkout,
/// and the tool kept under the older name must still start after the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeTool(join(oldExposure, 'kept-tool'))
/// run(['install'])
/// expect(isSymbolicLink(oldExposure)).toBe(true)
/// expect(readlinkSync(oldExposure)).toBe(EXPOSURE_DIRECTORY_NAME)
/// expect(statSync(join(oldExposure, 'kept-tool')).isFile()).toBe(true)
/// ```
#[test]
fn only_the_older_folders_become_links_and_keep_their_entries() {
    let fixture: Fixture = Fixture::new();
    write_tool(&fixture.old_exposure().join("kept-tool"));
    fs::write(fixture.old_exposure().join("a-person-file.txt"), "kept\n")
        .expect("write a personal file");
    fs::create_dir_all(fixture.old_launchers()).expect("make old launcher folder");
    fixture.install();
    assert!(
        fs::symlink_metadata(fixture.old_exposure())
            .expect("older exposure metadata")
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read_link(fixture.old_exposure()).expect("older exposure target"),
        Path::new(EXPOSURE_DIRECTORY_NAME)
    );
    assert_eq!(
        fs::read_to_string(fixture.old_exposure().join("a-person-file.txt"))
            .expect("read personal file through older name"),
        "kept\n"
    );
    let status = Command::new(fixture.old_exposure().join("kept-tool"))
        .status()
        .expect("start kept tool by older path");
    assert!(status.success());
    assert!(
        fs::symlink_metadata(fixture.old_launchers())
            .expect("older launcher metadata")
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        fs::read_link(fixture.old_launchers()).expect("older launcher target"),
        Path::new(LAUNCHER_DIRECTORY_NAME)
    );
}

/// What:
/// A checkout that already has only the new folders gets the older names as links without losing its files.
/// Why:
/// A fresh checkout of the new release must still give an older caller the older name.
#[test]
fn only_the_new_folders_get_the_older_names_as_links() {
    let fixture: Fixture = Fixture::new();
    write_tool(&fixture.new_exposure().join("kept-tool"));
    fs::create_dir_all(fixture.new_launchers()).expect("make new launcher folder");
    fixture.install();
    assert_eq!(
        fs::read_link(fixture.old_exposure()).expect("older name link"),
        Path::new(EXPOSURE_DIRECTORY_NAME)
    );
    let status = Command::new(fixture.old_exposure().join("kept-tool"))
        .status()
        .expect("start tool through older name");
    assert!(status.success());
    assert!(fixture.new_exposure().join("kept-tool").is_file());
}

/// What:
/// A checkout with both names as real folders keeps both folders' entries and ends with the older names as links.
/// Why:
/// An install cut off before the swap leaves both folders real,
/// and the next install has to merge them without losing either side.
#[test]
fn both_real_folders_keep_both_sides_and_end_as_links() {
    let fixture: Fixture = Fixture::new();
    write_tool(&fixture.old_exposure().join("old-tool"));
    write_tool(&fixture.new_exposure().join("new-tool"));
    fs::write(fixture.old_exposure().join("old-note.txt"), "old\n").expect("old note");
    fs::write(fixture.new_exposure().join("new-note.txt"), "new\n").expect("new note");
    fs::create_dir_all(fixture.old_launchers()).expect("old launcher folder");
    fs::create_dir_all(fixture.new_launchers()).expect("new launcher folder");
    fixture.install();
    assert!(
        fs::symlink_metadata(fixture.old_exposure())
            .expect("old exposure metadata")
            .file_type()
            .is_symlink()
    );
    assert!(fixture.new_exposure().join("old-tool").is_file());
    assert!(fixture.new_exposure().join("new-tool").is_file());
    assert_eq!(
        fs::read_to_string(fixture.new_exposure().join("old-note.txt")).expect("old note"),
        "old\n"
    );
    assert_eq!(
        fs::read_to_string(fixture.new_exposure().join("new-note.txt")).expect("new note"),
        "new\n"
    );
}

/// What:
/// A person's file in the older folder is in the new folder after the change and is never deleted.
/// Why:
/// Replacing a folder by a link must not take a file this tool did not put there.
#[test]
fn a_persons_file_in_the_older_folder_survives() {
    let fixture: Fixture = Fixture::new();
    fs::create_dir_all(fixture.old_exposure()).expect("old exposure folder");
    fs::write(fixture.old_exposure().join("mine.txt"), "mine\n").expect("write person's file");
    fs::create_dir_all(fixture.old_launchers()).expect("old launcher folder");
    fs::write(fixture.old_launchers().join("mine.launch.notes"), "mine\n")
        .expect("write person's launcher note");
    fixture.install();
    assert_eq!(
        fs::read_to_string(fixture.new_exposure().join("mine.txt")).expect("person's file in new"),
        "mine\n"
    );
    assert_eq!(
        fs::read_to_string(fixture.old_launchers().join("mine.launch.notes"))
            .expect("person's launcher note through link"),
        "mine\n"
    );
    assert_eq!(
        fs::read_to_string(fixture.new_launchers().join("mine.launch.notes"))
            .expect("person's launcher note in new"),
        "mine\n"
    );
}

/// What:
/// A start by the older path repeated while the install runs fails nowhere,
/// and both names find the tool afterwards.
/// Why:
/// The decision keeps every program started by either name found at every moment of the change,
/// including the exchange that turns the older folder into a link.
#[test]
fn the_older_path_keeps_finding_a_tool_while_an_install_runs() {
    let fixture: Fixture = Fixture::new();
    let old_tool: PathBuf = fixture.old_exposure().join("kept-tool");
    write_tool(&old_tool);
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_for_loop: Arc<AtomicBool> = Arc::clone(&stop);
    let tool_for_loop: PathBuf = old_tool.clone();
    let starts: Arc<std::sync::atomic::AtomicUsize> =
        Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let starts_for_loop = Arc::clone(&starts);
    let starter = std::thread::spawn(move || {
        while !stop_for_loop.load(Ordering::Relaxed) {
            let status = Command::new(&tool_for_loop)
                .status()
                .expect("start tool by older path");
            assert!(status.success(), "a start by the older path failed");
            starts_for_loop.fetch_add(1, Ordering::Relaxed);
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    fixture.install();
    std::thread::sleep(Duration::from_millis(20));
    stop.store(true, Ordering::Relaxed);
    starter.join().expect("starter thread");
    assert!(starts.load(Ordering::Relaxed) > 0);
    assert!(
        Command::new(&old_tool)
            .status()
            .expect("start after install")
            .success()
    );
    assert!(
        Command::new(fixture.new_exposure().join("kept-tool"))
            .status()
            .expect("start by new path")
            .success()
    );
}

/// What:
/// The middle states a cut-off install leaves finish on the next install and keep both names usable.
/// Why:
/// A process can die between copying the new folder and exchanging the name,
/// or after the exchange and before removing the old folder;
/// the next install has to clean up and leave the older name a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // both folders real, plus a leftover temporary link folder after exchange
/// run(['install'])
/// expect(readlinkSync(oldExposure)).toBe(EXPOSURE_DIRECTORY_NAME)
/// expect(existsSync(join('.cache', temporaryLinkName))).toBe(false)
/// ```
#[test]
fn the_states_a_cut_off_install_leaves_are_finished_by_the_next_one() {
    let fixture: Fixture = Fixture::new();
    write_tool(&fixture.old_exposure().join("kept-tool"));
    fixture.install();
    assert!(
        fs::symlink_metadata(fixture.old_exposure())
            .expect("old exposure after first install")
            .file_type()
            .is_symlink()
    );
    // A kill in the exchange leaves the older folder under the temporary link's name.
    let leftover: PathBuf = fixture
        .work()
        .join(".cache")
        .join(format!(".{LEGACY_EXPOSURE_DIRECTORY_NAME}.to-new-name"));
    fs::create_dir_all(&leftover).expect("make leftover folder");
    fs::write(leftover.join("old-copy.txt"), "old\n").expect("write leftover file");
    fixture.install();
    assert!(!leftover.exists());
    assert!(fixture.new_exposure().join("kept-tool").is_file());
    assert!(
        Command::new(fixture.old_exposure().join("kept-tool"))
            .status()
            .expect("start tool after finishing the cut-off state")
            .success()
    );
}
