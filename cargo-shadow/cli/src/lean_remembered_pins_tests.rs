//! The controls of what a workspace keeps once its folder cannot be read (issue 7268)
/// What:
///     `GuardEnvironment` says where the toolchain step reads the process table.
/// Why:
///     The controls give it an empty table,
///     so no process of this computer is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuardEnvironment } from './lean-guard.ts'
/// ```
use crate::lean_guard::GuardEnvironment;
/// What:
///     `Deadline` is a point in time a pass stops at.
/// Why:
///     The toolchain step takes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deadline } from './lean-identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
///     `workspace_key` gives the two folder names of the keyed build folder of a workspace.
/// Why:
///     A control makes a keyed folder whose ledger names its workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workspaceKey } from './lean-keyed-folder.ts'
/// ```
use crate::lean_keyed_folder::workspace_key;
/// What:
///     The path of the record of one workspace.
/// Why:
///     Controls damage it and look whether it is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordFile } from './lean-remembered-pins.ts'
/// ```
use crate::lean_remembered_pins::{
    record_file,
    write_pin_record,
};
/// What:
///     `REMEMBERED_FOLDER` is the name of the list of remembered workspaces in the state directory.
/// Why:
///     A control writes a workspace into the list the way the build folder step does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REMEMBERED_FOLDER } from './lean-remembered-workspaces.ts'
/// ```
use crate::lean_remembered_workspaces::REMEMBERED_FOLDER;
/// What:
///     The call the build folder step makes before it takes folders,
///     which also forgets what is gone.
/// Why:
///     A workspace that no pass reads any more loses its record there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rememberBeforeRemoval } from './lean-remembered-workspaces.ts'
/// ```
use crate::lean_remembered_workspaces::remember_before_removal;
/// What:
///     `run_toolchains` is the toolchain step as a run calls it.
/// Why:
///     The controls judge what a person reads from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runToolchains } from './lean-run-steps.ts'
/// ```
use crate::lean_run_steps::run_toolchains;
/// What:
///     The pass that reads pins and also answers the lines it prints,
///     with a say on whether it may write.
/// Why:
///     The controls of the lines and of a dry run need both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pinsAndBlockedFolders } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::pins_and_blocked_folders;
/// What:
///     `Pins` is the set of toolchain names a pass found pinned,
///     and `pinned_by` is the pass that reads them.
///     `installed_toolchains` lists a toolchains folder.
/// Why:
///     Each control reads the pins of a fixture and judges fixture toolchains by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Pins, pinnedBy } from './lean-rustup-toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::{
    Pins,
    pinned_by,
};
/// What:
///     `DAY` is the seconds of a day and `age_everything` sets the modification time of a tree.
/// Why:
///     A nightly has to be older than the grace period to be judged at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DAY, ageEverything } from './lean-test-support.ts'
/// ```
use crate::lean_test_support::{
    DAY,
    age_everything,
};
/// What:
///     `own` states a state directory for this test,
///     and `Own` is what holds it.
/// Why:
///     No control may read or write the account's own records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { own, type Own } from './test-scratch/stated-state-directory.ts'
/// ```
use crate::test_scratch::stated_state_directory::{
    Own,
    own,
};
/// What:
///     `scratch` makes a folder that is removed when the value is dropped.
/// Why:
///     Each control has a fixture of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts'
/// ```
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};
/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The fixtures are built with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// What:
///     `PermissionsExt` adds the Unix mode to the permissions of a file.
/// Why:
///     A control takes every permission off a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs'
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     The fixtures are named by paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Duration` is a length of time.
/// Why:
///     A deadline is made from one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number
/// ```
use std::time::Duration;

/// The nightly the workspace pins when a pass reads it.
const PINNED: &str = "nightly-2026-11-01";

/// A nightly nothing pins.
const UNPINNED: &str = "nightly-2026-11-02";

/// A nightly the workspace moves to.
const MOVED_TO: &str = "nightly-2026-11-03";

/// The end of a toolchain folder's name.
const TRIPLE: &str = "x86_64-unknown-linux-gnu";

/// What:
///     `struct Fixture` is one workspace on a folder that can be emptied,
///     a toolchains folder and a state directory.
/// Why:
///     Every control starts from the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { state: Own; root: TempDir }
/// ```
struct Fixture {
    /// The state directory stated for this test,
    /// held so it lasts as long as the fixture.
    state: Own,
    /// The scratch folder,
    /// removed when the fixture is dropped.
    root: tempfile::TempDir,
}

/// What:
///     `impl Fixture { ... }` holds the functions that belong to a `Fixture`.
/// Why:
///     The paths of one fixture are spelled in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { workspace(): string; pin(name: string): void; loseTheFolder(): void }
/// ```
impl Fixture {
    /// What:
    ///     `fn new() -> Fixture` builds the fixture:
    ///     an empty process table,
    ///     a `.git` at the top so no pin file of a folder above the fixture is read,
    ///     and the workspace written into the list of remembered workspaces.
    /// Why:
    ///     A workspace in that list is read as one whose build folder is gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(): Fixture
    /// ```
    fn new() -> Fixture {
        let fixture: Fixture = Fixture {
            state: own(),
            root: scratch(),
        };
        // What: `.expect("...")` takes the value out of a `Result` and ends the test with these words when it holds an error.
        // Why: a fixture that could not be built proves nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(path, { recursive: true }) // throws by itself
        // ```
        fs::create_dir_all(fixture.root.path().join(".git")).expect("the top of the fixture");
        fs::create_dir_all(fixture.root.path().join("proc")).expect("a process table");
        fs::create_dir_all(fixture.workspace()).expect("the workspace");
        // A file that pins nothing: a folder that holds nothing reads as one a file system may be missing from.
        fs::write(fixture.workspace().join("main.rs"), "").expect("a source file");
        // A build base with a folder in it, so a pass that reads ledgers does not take it for a base that is away.
        fs::create_dir_all(fixture.root.path().join("base").join("0a")).expect("the build base");
        // What: `&fixture.workspace()` lends the path, and `to_str` answers it as text when it is UTF-8.
        // Why: an entry of the list holds the path as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(list, 'workspace'), fixture.workspace())
        // ```
        let list: PathBuf = fixture.state.directory().join(REMEMBERED_FOLDER);
        fs::create_dir_all(&list).expect("the list");
        let workspace: PathBuf = fixture.workspace();
        fs::write(list.join("workspace"), workspace.to_str().expect("UTF-8")).expect("the entry");
        // The fixture goes to the control.
        return fixture;
    }

    /// The workspace,
    /// one folder below a folder that stands for a drive.
    fn workspace(&self) -> PathBuf {
        return self.root.path().join("drive").join("workspace");
    }

    /// Writes the workspace's pin file.
    fn pin(
        &self,
        name: &str,
    ) {
        // What: `format!` builds an owned `String` from a template.
        // Why: the file holds the channel on a line of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(join(workspace, 'rust-toolchain'), `${name}\n`)
        // ```
        fs::write(self.workspace().join("rust-toolchain"), format!("{name}\n"))
            .expect("the pin file");
    }

    /// Takes the workspace away and leaves the folder above it empty,
    /// which is how a file system that is not mounted looks.
    fn lose_the_folder(&self) {
        fs::rename(self.workspace(), self.root.path().join("taken-away")).expect("move it away");
    }

    /// Makes one dated nightly that was last changed `idle` seconds ago.
    fn install(
        &self,
        name: &str,
        idle: i64,
    ) {
        let path: PathBuf = self
            .root
            .path()
            .join("toolchains")
            .join(format!("{name}-{TRIPLE}"));
        fs::create_dir_all(path.join("bin")).expect("a toolchain");
        // What: `pass_now() - idle` is the moment the tree is dated to, in seconds since 1970.
        // Why: the step weighs a nightly's age against this same clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ageEverything(path, passNow() - idle)
        // ```
        age_everything(&path, crate::lean_clock::pass_now() - idle);
    }

    /// Reads the pins as a real pass does.
    fn read_pins(&self) -> Pins {
        // What: `&[]` is an empty list lent to the call, and `None` says there is no build base.
        // Why: the remembered list is the only way this workspace is known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pinnedBy([], settings, undefined, fallback)
        // ```
        return pinned_by(
            &[],
            &self.root.path().join("no-settings.toml"),
            None,
            &self.root.path().join("no-fallback-settings.toml"),
        );
    }

    /// Reads the pins and answers the lines of the read,
    /// as a real pass or as a dry run,
    /// with the build base of the fixture,
    /// whose ledgers name workspaces.
    fn read_with_lines(
        &self,
        writes_records: bool,
    ) -> (Pins, Vec<String>) {
        return pins_and_blocked_folders(
            &[],
            &self.root.path().join("no-settings.toml"),
            Some(&self.root.path().join("base")),
            &self.root.path().join("no-fallback-settings.toml"),
            None,
            writes_records,
        );
    }

    /// Where the record of this workspace is.
    fn record(&self) -> PathBuf {
        return record_file(self.state.directory(), &self.workspace());
    }

    /// Two nightlies long idle:
    /// the one the workspace pins and one nothing pins.
    fn install_two(&self) {
        self.install(PINNED, 30 * DAY);
        self.install(UNPINNED, 30 * DAY);
    }

    /// Takes the workspace away and leaves a file beside it,
    /// so the folder above is not empty
    /// and the workspace is confirmed gone.
    fn remove_for_certain(&self) {
        fs::write(self.root.path().join("drive").join("other"), "").expect("a neighbour");
        self.lose_the_folder();
    }

    /// The lines of the toolchain step over these pins,
    /// as a dry run,
    /// so no toolchain is asked of `rustup`.
    fn step(
        &self,
        pins: &Pins,
    ) -> Vec<String> {
        let root: &Path = self.root.path();
        // What: `GuardEnvironment { ... }` builds the record with its three fields.
        // Why: the process table is the fixture's empty folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = { lockTable, procRoot, ownPid: process.pid }
        // ```
        let environment: GuardEnvironment = GuardEnvironment {
            lock_table: root.join("no-locks"),
            proc_root: root.join("proc"),
            own_pid: i32::try_from(std::process::id()).expect("pid"),
        };
        return run_toolchains(
            &root.join("toolchains"),
            pins,
            true,
            &Deadline::after(Duration::from_secs(60)),
            &environment,
        );
    }
}

/// What:
///     `fn kept(lines: &[String], name: &str) -> bool` says whether the step kept the nightly.
/// Why:
///     `&[String]` is a borrowed view of the lines,
///     so the control can go on to print them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = (lines: string[], name: string): boolean => lines.some(line => line.startsWith(`  kept ${name}-`))
/// ```
fn kept(
    lines: &[String],
    name: &str,
) -> bool {
    let start: String = format!("  kept {name}-");
    // What: `.iter().any(...)` asks whether one line answers true. `|line|` begins a small function.
    // Why: the step writes one line for each nightly it keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.some(line => line.startsWith(start))
    // ```
    return lines.iter().any(|line| {
        return line.starts_with(&start);
    });
}

#[test]
fn a_workspace_that_cannot_be_read_keeps_only_the_nightly_it_pinned() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    fixture.install(PINNED, 30 * DAY);
    fixture.install(UNPINNED, 30 * DAY);
    // The pass that reads the workspace whole. Its answer is not judged here.
    drop(fixture.read_pins());
    fixture.lose_the_folder();
    let lines: Vec<String> = fixture.step(&fixture.read_pins());
    // What: `assert!` ends the test unless the condition holds, and `{lines:?}` prints the list when it does not.
    // Why: the two nightlies and the count are what a person reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(kept(lines, PINNED) && !kept(lines, UNPINNED), lines)
    // ```
    assert!(kept(&lines, PINNED), "{lines:?}");
    assert!(!kept(&lines, UNPINNED), "{lines:?}");
    assert!(lines[0].contains("would retire 1 "), "{lines:?}");
}

#[test]
fn a_workspace_that_was_never_read_keeps_every_nightly_and_is_named() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    fixture.install_two();
    fixture.lose_the_folder();
    let (pins, lines) = fixture.read_with_lines(true);
    let step: Vec<String> = fixture.step(&pins);
    assert!(kept(&step, PINNED) && kept(&step, UNPINNED), "{step:?}");
    // `concat` of the list makes one text to look into.
    let said: String = lines.concat();
    assert!(
        said.contains(&fixture.workspace().display().to_string()),
        "{lines:?}"
    );
    assert!(
        said.contains("no pass has written down what it pins"),
        "{lines:?}"
    );
    assert!(
        said.contains(REMEMBERED_FOLDER),
        "the line names its entry: {lines:?}"
    );
}

#[test]
fn the_line_about_a_stood_in_workspace_names_the_workspace_and_the_nightly() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.lose_the_folder();
    let (pins, lines) = fixture.read_with_lines(true);
    assert_eq!(pins.unread_reason(), None);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(&fixture.workspace().display().to_string()),
        "{lines:?}"
    );
    assert!(
        lines[0].contains(&format!("it keeps {PINNED}")),
        "{lines:?}"
    );
}

#[test]
fn a_nightly_moved_to_after_the_last_read_is_kept_by_its_idle_time() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    // The pin changes and no pass reads it before the folder goes. The new nightly was just installed.
    fixture.pin(MOVED_TO);
    fixture.install_two();
    fixture.install(MOVED_TO, 0);
    fixture.lose_the_folder();
    let step: Vec<String> = fixture.step(&fixture.read_pins());
    assert!(kept(&step, PINNED) && kept(&step, MOVED_TO), "{step:?}");
    assert!(!kept(&step, UNPINNED), "{step:?}");
    assert!(
        step.concat().contains("within the grace period"),
        "{step:?}"
    );
}

#[test]
fn a_whole_read_replaces_what_was_written_down() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.pin(UNPINNED);
    drop(fixture.read_pins());
    fixture.install_two();
    fixture.lose_the_folder();
    let step: Vec<String> = fixture.step(&fixture.read_pins());
    assert!(!kept(&step, PINNED) && kept(&step, UNPINNED), "{step:?}");
}

#[test]
fn a_workspace_that_pinned_nothing_keeps_nothing() {
    let fixture: Fixture = Fixture::new();
    fixture.install_two();
    drop(fixture.read_pins());
    fixture.lose_the_folder();
    let (pins, lines) = fixture.read_with_lines(true);
    let step: Vec<String> = fixture.step(&pins);
    assert!(step[0].contains("would retire 2 "), "{step:?}");
    assert!(
        lines.concat().contains("it pinned no dated nightly"),
        "{lines:?}"
    );
}

#[test]
fn a_damaged_record_is_never_read_as_no_pin() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.install_two();
    fixture.lose_the_folder();
    let whole: String = fs::read_to_string(fixture.record()).expect("the record");
    // Half written: empty, the hash alone, the workspace without the nightly, and one byte short.
    let without_the_nightly: usize = whole.find(PINNED).expect("the nightly");
    let hash_alone: usize = whole.find('\n').expect("the first line") + 1;
    for length in [0, hash_alone, without_the_nightly, whole.len() - 1] {
        // `&whole[..length]` lends the first `length` bytes of the text.
        fs::write(fixture.record(), &whole[..length]).expect("a damaged record");
        let (pins, lines) = fixture.read_with_lines(true);
        let step: Vec<String> = fixture.step(&pins);
        assert!(
            kept(&step, PINNED) && kept(&step, UNPINNED),
            "{length}: {step:?}"
        );
        assert!(lines.concat().contains("is damaged"), "{length}: {lines:?}");
    }
    // A whole record of another workspace under this one's name is no record of this one.
    let other: PathBuf = fixture.root.path().join("another");
    write_pin_record(fixture.state.directory(), &other, &[]).expect("a record");
    fs::copy(
        record_file(fixture.state.directory(), &other),
        fixture.record(),
    )
    .expect("the copy");
    let step: Vec<String> = fixture.step(&fixture.read_pins());
    assert!(
        kept(&step, PINNED) && kept(&step, UNPINNED),
        "another workspace's record: {step:?}"
    );
}

#[test]
fn a_read_that_failed_changes_no_record_and_a_folder_that_can_be_read_is_not_stood_in_for() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.install_two();
    // A manifest that is not TOML: the folder can be read and the read is not whole.
    fs::write(fixture.workspace().join("Cargo.toml"), "[workspace\n").expect("a broken manifest");
    fs::remove_file(fixture.workspace().join("rust-toolchain")).expect("the pin file goes");
    let step: Vec<String> = fixture.step(&fixture.read_pins());
    assert!(
        kept(&step, PINNED) && kept(&step, UNPINNED),
        "stood in for a folder that can be read: {step:?}"
    );
    fixture.lose_the_folder();
    let after: Vec<String> = fixture.step(&fixture.read_pins());
    assert!(kept(&after, PINNED) && !kept(&after, UNPINNED), "{after:?}");
}

#[test]
fn a_folder_that_may_not_be_listed_or_searched_is_stood_in_for() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.install_two();
    // `from_mode(0)` takes every permission off the folder.
    fs::set_permissions(fixture.workspace(), fs::Permissions::from_mode(0o0)).expect("mode");
    if fs::read_dir(fixture.workspace()).is_ok() {
        skip_or_fail("this account reads a folder of mode 0, as root does");
    }
    let step: Vec<String> = fixture.step(&fixture.read_pins());
    // The mode goes back before anything can end the test, so the scratch folder can be removed.
    fs::set_permissions(fixture.workspace(), fs::Permissions::from_mode(0o700)).expect("mode");
    assert!(kept(&step, PINNED) && !kept(&step, UNPINNED), "{step:?}");
}

#[test]
fn a_dry_run_writes_no_record() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_with_lines(false));
    assert!(!fixture.record().exists());
    drop(fixture.read_with_lines(true));
    assert!(fixture.record().exists());
}

#[test]
fn a_record_is_dropped_once_its_workspace_is_confirmed_gone() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.remove_for_certain();
    // No build folder names it, so only the step that forgets sees the record.
    drop(remember_before_removal(
        Some(fixture.state.directory()),
        &[],
        &Deadline::after(Duration::from_secs(60)),
    ));
    assert!(!fixture.record().exists());
}

#[test]
fn a_gone_workspace_a_build_folder_still_names_is_not_written_down_as_pinning_nothing() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    let (shard, key) = workspace_key(&fixture.workspace());
    let tree: PathBuf = fixture
        .root
        .path()
        .join("base")
        .join("toolchain")
        .join(PINNED)
        .join(shard)
        .join(key);
    fs::create_dir_all(&tree).expect("the keyed folder");
    fs::write(
        tree.join(".cargo-shadow-workspace"),
        format!("{}\n", fixture.workspace().display()),
    )
    .expect("the ledger");
    drop(fixture.read_with_lines(true));
    assert!(
        fixture.record().exists(),
        "the ledger walk writes it down too"
    );
    fixture.remove_for_certain();
    drop(fixture.read_with_lines(false));
    assert!(fixture.record().exists(), "a dry run forgets nothing");
    drop(fixture.read_with_lines(true));
    assert!(!fixture.record().exists());
}
#[test]
fn a_folder_left_holding_nothing_is_stood_in_for() {
    let fixture: Fixture = Fixture::new();
    fixture.pin(PINNED);
    drop(fixture.read_pins());
    fixture.install_two();
    // The folder stays and everything in it goes: what a file system that is not mounted leaves.
    fs::remove_dir_all(fixture.workspace()).expect("the workspace goes");
    fs::create_dir(fixture.workspace()).expect("an empty folder in its place");
    let step: Vec<String> = fixture.step(&fixture.read_pins());
    assert!(kept(&step, PINNED) && !kept(&step, UNPINNED), "{step:?}");
}
