//! What:
//! End-to-end controls of chromapm's record of the folders it installed for:
//! `install` writes one entry per folder,
//! `forget` drops it,
//! a missing folder whose parent is readable on the recorded file system is taken as deleted,
//! and a missing parent leaves the recorded versions as the only ones kept.
//! Why:
//! `store prune` and manager retirement judge shared installs by the locks of living folders,
//! so the record is what keeps a version a folder away on an unmounted disk still uses,
//! and what lets dozens of worktrees come and go without a person cleaning the list.
//! Nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.

use monochromatic_empty_home as _;

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::{
    Component,
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

use chromapm::toolchain::archive_staging::COMPLETE_MARKER;
use chromapm::toolchain::layout::install_dir_name;
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
use chromapm::toolchain::scope::ScopeKind;

/// The tool the store holds and the fixtures' locks name.
const TOOL_ID: &str = "github:example/tool";
/// The one program the tool declares.
const PROGRAM: &str = "tool";

/// The variable that names the process table a control of `store prune` reads.
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// One disposable tree with its own home and XDG folders.
struct Fixture {
    /// The folder keeping the tree alive.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// Builds the tree.
    fn new() -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make a fixture root");
        for under in [
            "home", "data", "config", "cache", "state", "checkout", "table",
        ] {
            fs::create_dir_all(directory.path().join(under)).expect("make one folder of the tree");
        }
        return Fixture {
            directory,
        };
    }

    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    fn data(&self) -> PathBuf {
        return self.directory.path().join("data");
    }

    fn state(&self) -> PathBuf {
        return self.directory.path().join("state");
    }

    fn checkout(&self) -> PathBuf {
        return self.directory.path().join("checkout");
    }

    /// The repository toolchain root under this tree's data home.
    fn toolchain_root(&self) -> PathBuf {
        return self.data().join("monochromatic-dev").join("toolchain");
    }

    /// Runs the built binary in `directory` with this tree's folders and no caller environment.
    fn run_in(
        &self,
        directory: &Path,
        arguments: &[&str],
    ) -> Output {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .args(arguments)
            .current_dir(directory)
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", "/usr/bin:/bin")
            .env("XDG_DATA_HOME", self.data())
            .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
            .env("XDG_CACHE_HOME", self.directory.path().join("cache"))
            .env("XDG_STATE_HOME", self.state())
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .env(A_TABLE_A_CONTROL_NAMES, self.directory.path().join("table"))
            .output()
            .expect("run chromapm");
    }

    /// Writes a plan and its signed lock naming `TOOL_ID` at `version` into `folder`.
    fn write_project(
        &self,
        folder: &Path,
        version: &str,
    ) {
        let plan: String = format!(
            "{{\"schemaVersion\":1,\"tools\":{{\"{TOOL_ID}\":{{\"request\":\"{TOOL_ID}@{version}\",\
             \"route\":\"archive\",\"bins\":[\"{PROGRAM}\"]}}}}}}"
        );
        let lock: String = format!(
            "{{\"schemaVersion\":1,\"tools\":{{\"{TOOL_ID}\":{{\"request\":\"{TOOL_ID}@{version}\",\
             \"version\":\"{version}\",\"route\":\"archive\",\"bins\":[\"{PROGRAM}\"],\"env\":{{}},\
             \"options\":{{}},\"artifacts\":{{}}}}}}}}"
        );
        let parsed = parse_lock(ScopeKind::Repo, &lock, "the fixture lock")
            .expect("the fixture lock parses");
        fs::write(folder.join("chromapm.plan.jsonc"), plan).expect("write the plan");
        fs::write(folder.join("chromapm.lock.json"), render_lock(&parsed.lock))
            .expect("write the signed lock");
    }

    /// Writes a finished copy of `TOOL_ID` at `version` under the repository toolchain root.
    fn write_finished_copy(
        &self,
        version: &str,
    ) -> PathBuf {
        let copy: PathBuf = self
            .toolchain_root()
            .join(install_dir_name(TOOL_ID))
            .join(version);
        let program: PathBuf = copy.join("bin").join(PROGRAM);
        fs::create_dir_all(copy.join("bin")).expect("make the copy's bin folder");
        fs::write(&program, "#!/bin/sh\nexit 0\n").expect("write the program");
        let mut permissions = fs::metadata(&program)
            .expect("read the program's mode")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&program, permissions).expect("make the program executable");
        fs::write(copy.join(COMPLETE_MARKER), format!("{TOOL_ID} {version}\n"))
            .expect("write the completion marker");
        return copy;
    }

    /// Writes a plan and its signed lock that name no tool into `folder`.
    fn write_empty_project(
        &self,
        folder: &Path,
    ) {
        let empty_lock = parse_lock(
            ScopeKind::Repo,
            "{\"schemaVersion\":1,\"tools\":{}}",
            "empty lock",
        )
        .expect("the empty lock parses");
        fs::write(
            folder.join("chromapm.plan.jsonc"),
            "{\"schemaVersion\":1,\"tools\":{}}",
        )
        .expect("write the empty plan");
        fs::write(
            folder.join("chromapm.lock.json"),
            render_lock(&empty_lock.lock),
        )
        .expect("write the empty lock");
    }

    /// Writes the allowed copy an install before the record left for `physical`.
    fn allow_before_the_record(
        &self,
        physical: &Path,
    ) {
        let mut allowed: PathBuf = self.state().join("monochromatic-dev").join("allowed-lists");
        for component in physical.components() {
            if let Component::Normal(name) = component {
                allowed.push(name);
            }
        }
        fs::create_dir_all(&allowed).expect("make the allowed list's folder");
        fs::write(allowed.join("list"), "bin\n").expect("write the allowed list");
    }

    /// The entry file the record keeps for `folder`.
    fn entry_file(
        &self,
        folder: &Path,
    ) -> PathBuf {
        let mut file: PathBuf = self
            .data()
            .join("monochromatic-dev")
            .join("chromapm")
            .join("installed-folders");
        let names: Vec<OsString> = folder
            .components()
            .filter_map(|component| match component {
                Component::Normal(name) => return Some(name.to_os_string()),
                _ => return None,
            })
            .collect();
        for (index, name) in names.iter().enumerate() {
            let mut part: OsString = name.clone();
            if index + 1 == names.len() {
                part.push(".json");
            }
            file.push(part);
        }
        return file;
    }

    /// Writes one record entry for `folder`,
    /// with its parent evidence and one recorded tool version.
    fn write_entry(
        &self,
        folder: &Path,
        parent_device: u64,
        parent_inode: u64,
        version: &str,
    ) -> PathBuf {
        let file: PathBuf = self.entry_file(folder);
        fs::create_dir_all(file.parent().expect("a parent")).expect("make the entry's folder");
        let text: String = format!(
            "{{\"folder\":{:?},\"parentDevice\":{parent_device},\"parentInode\":{parent_inode},\
             \"tools\":{{\"{TOOL_ID}\":{{\"request\":\"{TOOL_ID}@{version}\",\"version\":\"{version}\",\
             \"route\":\"archive\",\"bins\":[\"{PROGRAM}\"]}}}}}}",
            folder.to_string_lossy()
        );
        fs::write(&file, text).expect("write the entry");
        return file;
    }
}

fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

#[test]
fn forget_drops_a_recorded_folder_and_says_so_for_one_that_was_not_recorded() {
    let fixture = Fixture::new();
    let folder: PathBuf = fixture.directory.path().join("work");
    fs::create_dir_all(&folder).expect("make the folder");
    let parent = fs::metadata(folder.parent().expect("a parent")).expect("the parent's metadata");
    let entry: PathBuf = fixture.write_entry(&folder, parent.dev(), parent.ino(), "1.0.0");
    let forgot = fixture.run_in(&fixture.home(), &["forget", &folder.to_string_lossy()]);
    assert_eq!(
        forgot.status.code(),
        Some(0),
        "{}{}",
        text(&forgot.stdout),
        text(&forgot.stderr)
    );
    assert!(
        text(&forgot.stdout).contains("chromapm forget: forgot "),
        "{}",
        text(&forgot.stdout)
    );
    assert!(!entry.exists(), "the entry is gone");
    let again = fixture.run_in(&fixture.home(), &["forget", &folder.to_string_lossy()]);
    assert_eq!(
        again.status.code(),
        Some(0),
        "{}{}",
        text(&again.stdout),
        text(&again.stderr)
    );
    assert!(
        text(&again.stdout).contains("was not recorded"),
        "{}",
        text(&again.stdout)
    );
}

#[test]
fn a_missing_parent_entry_keeps_its_version_while_another_version_goes() {
    let fixture = Fixture::new();
    fixture.write_project(&fixture.checkout(), "1.0.5");
    for version in ["1.0.1", "1.0.2", "1.0.3", "1.0.4", "1.0.5"] {
        fixture.write_finished_copy(version);
    }
    let away: PathBuf = fixture.directory.path().join("missing-parent").join("work");
    let entry: PathBuf = fixture.write_entry(&away, 7, 7, "1.0.1");
    let pruned = fixture.run_in(&fixture.checkout(), &["store", "prune"]);
    assert_eq!(
        pruned.status.code(),
        Some(0),
        "{}{}",
        text(&pruned.stdout),
        text(&pruned.stderr)
    );
    assert!(
        fixture
            .toolchain_root()
            .join(install_dir_name(TOOL_ID))
            .join("1.0.1")
            .exists(),
        "the version the missing folder's recorded lock names stays: {}",
        text(&pruned.stdout)
    );
    assert!(
        !fixture
            .toolchain_root()
            .join(install_dir_name(TOOL_ID))
            .join("1.0.2")
            .exists(),
        "another version is still deleted: {}",
        text(&pruned.stdout)
    );
    assert!(
        entry.exists(),
        "the entry stays while its parent is missing"
    );
}

#[test]
fn a_present_readable_parent_on_the_same_device_drops_the_entry() {
    let fixture = Fixture::new();
    fixture.write_project(&fixture.checkout(), "1.0.5");
    let gone_parent: PathBuf = fixture.directory.path().join("gone");
    fs::create_dir_all(&gone_parent).expect("make the parent");
    let metadata = fs::metadata(&gone_parent).expect("the parent's metadata");
    let entry: PathBuf = fixture.write_entry(
        &gone_parent.join("work"),
        metadata.dev(),
        metadata.ino(),
        "1.0.1",
    );
    let pruned = fixture.run_in(&fixture.checkout(), &["store", "prune"]);
    assert_eq!(
        pruned.status.code(),
        Some(0),
        "{}{}",
        text(&pruned.stdout),
        text(&pruned.stderr)
    );
    assert!(
        !entry.exists(),
        "the entry is dropped when its parent is there on the recorded file system"
    );
}

#[test]
fn a_folder_installed_before_the_record_is_seeded_from_its_allowed_list() {
    let fixture = Fixture::new();
    fixture.write_project(&fixture.checkout(), "1.0.5");
    for version in ["1.0.1", "1.0.2", "1.0.3", "1.0.4", "1.0.5"] {
        fixture.write_finished_copy(version);
    }
    let old_work: PathBuf = fixture.directory.path().join("old-work");
    fs::create_dir_all(&old_work).expect("make the old folder");
    fixture.write_project(&old_work, "1.0.1");
    let physical: PathBuf = fs::canonicalize(&old_work).expect("resolve the old folder");
    fixture.allow_before_the_record(&physical);
    let entry: PathBuf = fixture.entry_file(&physical);
    let pruned = fixture.run_in(&fixture.checkout(), &["store", "prune"]);
    assert_eq!(
        pruned.status.code(),
        Some(0),
        "{}{}",
        text(&pruned.stdout),
        text(&pruned.stderr)
    );
    assert!(entry.exists(), "the seeded entry is written");
    assert!(
        fixture
            .toolchain_root()
            .join(install_dir_name(TOOL_ID))
            .join("1.0.1")
            .exists(),
        "the seeded folder's version is kept: {}",
        text(&pruned.stdout)
    );
    assert!(
        !fixture
            .toolchain_root()
            .join(install_dir_name(TOOL_ID))
            .join("1.0.2")
            .exists(),
        "another version is still deleted: {}",
        text(&pruned.stdout)
    );
}

/// An install writes its own entry first,
/// so an entry in the record does not say the older folders are known.
#[test]
fn an_older_folder_is_taken_over_once_although_an_install_wrote_first() {
    let fixture = Fixture::new();
    fixture.write_project(&fixture.checkout(), "1.0.5");
    for version in ["1.0.1", "1.0.2", "1.0.3", "1.0.4", "1.0.5"] {
        fixture.write_finished_copy(version);
    }
    let old_work: PathBuf = fixture.directory.path().join("old-work");
    let gone_work: PathBuf = fixture.directory.path().join("gone-work");
    let new_work: PathBuf = fixture.directory.path().join("new-work");
    for folder in [&old_work, &gone_work, &new_work] {
        fs::create_dir_all(folder).expect("make one working folder");
    }
    fixture.write_project(&old_work, "1.0.1");
    fixture.write_empty_project(&new_work);
    let old_physical: PathBuf = fs::canonicalize(&old_work).expect("resolve the old folder");
    let gone_physical: PathBuf = fs::canonicalize(&gone_work).expect("resolve the gone folder");
    fixture.allow_before_the_record(&old_physical);
    fixture.allow_before_the_record(&gone_physical);
    fs::remove_dir_all(&gone_work).expect("remove the folder that is gone");
    let old_entry: PathBuf = fixture.entry_file(&old_physical);
    let run = |folder: &Path, arguments: &[&str]| {
        let output: Output = fixture.run_in(folder, arguments);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{arguments:?}: {}{}",
            text(&output.stdout),
            text(&output.stderr)
        );
    };
    run(&new_work, &["install", "--frozen-lockfile"]);
    assert!(
        old_entry.exists(),
        "the install that wrote the first entry took the older folder over"
    );
    assert!(
        !fixture.entry_file(&gone_physical).exists(),
        "a deleted folder gets no entry"
    );
    run(&fixture.checkout(), &["store", "prune"]);
    let versions: PathBuf = fixture.toolchain_root().join(install_dir_name(TOOL_ID));
    assert!(
        versions.join("1.0.1").exists(),
        "the version only the older folder names is kept"
    );
    assert!(
        !versions.join("1.0.2").exists(),
        "a version no folder names is still deleted"
    );
    let forgotten: &str = old_physical.to_str().expect("the fixture path is text");
    run(&fixture.checkout(), &["forget", forgotten]);
    run(&new_work, &["install", "--frozen-lockfile"]);
    assert!(
        !old_entry.exists(),
        "the older folders are taken over once, so a forgotten one stays forgotten"
    );
}

#[test]
fn an_old_wrapper_installing_frozen_in_a_new_folder_records_it_and_removal_drops_it() {
    let fixture = Fixture::new();
    fixture.write_project(&fixture.checkout(), "1.0.5");
    let new_work: PathBuf = fixture.directory.path().join("new-work");
    fs::create_dir_all(&new_work).expect("make the new folder");
    fixture.write_empty_project(&new_work);
    let installed = fixture.run_in(&new_work, &["install", "--frozen-lockfile"]);
    assert_eq!(
        installed.status.code(),
        Some(0),
        "{}{}",
        text(&installed.stdout),
        text(&installed.stderr)
    );
    let physical: PathBuf = fs::canonicalize(&new_work).expect("resolve the new folder");
    let entry: PathBuf = fixture.entry_file(&physical);
    assert!(
        entry.exists(),
        "install records the folder it installed for"
    );
    fs::remove_dir_all(&new_work).expect("remove the folder without forget");
    let pruned = fixture.run_in(&fixture.checkout(), &["store", "prune"]);
    assert_eq!(
        pruned.status.code(),
        Some(0),
        "{}{}",
        text(&pruned.stdout),
        text(&pruned.stderr)
    );
    assert!(
        !entry.exists(),
        "the record drops a folder whose parent is there on the recorded file system"
    );
}

#[test]
fn many_installs_in_different_folders_keep_every_entry() {
    let fixture = Fixture::new();
    let empty_lock = parse_lock(
        ScopeKind::Repo,
        "{\"schemaVersion\":1,\"tools\":{}}",
        "empty lock",
    )
    .expect("the empty lock parses");
    let lock_text: String = render_lock(&empty_lock.lock);
    let mut folders: Vec<PathBuf> = Vec::new();
    for index in 0..4 {
        let folder: PathBuf = fixture.directory.path().join(format!("work-{index}"));
        fs::create_dir_all(&folder).expect("make a work folder");
        fs::write(
            folder.join("chromapm.plan.jsonc"),
            "{\"schemaVersion\":1,\"tools\":{}}",
        )
        .expect("write the empty plan");
        fs::write(folder.join("chromapm.lock.json"), &lock_text).expect("write the empty lock");
        folders.push(folder);
    }
    let handle = std::thread::spawn(move || {
        let mut children = Vec::new();
        for folder in folders {
            let child = Command::new(env!("CARGO_BIN_EXE_chromapm"))
                .args(["install", "--frozen-lockfile"])
                .current_dir(&folder)
                .env_clear()
                .env("HOME", folder.parent().expect("a parent").join("home"))
                .env("PATH", "/usr/bin:/bin")
                .env(
                    "XDG_DATA_HOME",
                    folder.parent().expect("a parent").join("data"),
                )
                .env(
                    "XDG_CONFIG_HOME",
                    folder.parent().expect("a parent").join("config"),
                )
                .env(
                    "XDG_CACHE_HOME",
                    folder.parent().expect("a parent").join("cache"),
                )
                .env(
                    "XDG_STATE_HOME",
                    folder.parent().expect("a parent").join("state"),
                )
                .env(
                    "GIT_CEILING_DIRECTORIES",
                    folder.parent().expect("a parent"),
                )
                .env(
                    A_TABLE_A_CONTROL_NAMES,
                    folder.parent().expect("a parent").join("table"),
                )
                .output()
                .expect("run chromapm");
            children.push((folder, child));
        }
        return children;
    });
    let children = handle.join().expect("the installs run");
    for (folder, output) in children {
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}: {}{}",
            folder.display(),
            text(&output.stdout),
            text(&output.stderr)
        );
        let physical: PathBuf = fs::canonicalize(&folder).expect("resolve the folder");
        assert!(
            fixture.entry_file(&physical).exists(),
            "every concurrent install's entry is there: {}",
            physical.display()
        );
    }
}
