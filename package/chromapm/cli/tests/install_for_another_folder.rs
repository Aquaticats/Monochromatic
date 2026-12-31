//! What:
//! The controls of `chromapm install --folder <folder> --reuse-from <source>`:
//! installing for a folder from another one,
//! reusing a locked tool from the source folder's records,
//! and the one-line refusals for a folder or source that is missing.
//! Why:
//! The Git wrapper calls `chromapm install --frozen-lockfile --folder <folder> --reuse-from <source>`
//! after making a folder,
//! so the result must match an install started inside that folder,
//! a tool only the source folder's records know must be reused without a download,
//! and a source record of another version or with a missing program must not be taken.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const output = runChromapm(['install', '--frozen-lockfile', '--folder', folder, '--reuse-from', source]);
//! expect(output.status).toBe(0);
//! ```

use monochromatic_empty_home as _;

/// What:
/// File operations for the fixture's folders,
/// files and links.
/// Why:
/// Each control builds its own small checkout,
/// home and store.
use std::fs;
/// What:
/// The permission bits the fixture uses to make a stand-in program executable.
/// Why:
/// A link or launcher record only counts when its program can be found as an executable file.
use std::os::unix::fs::PermissionsExt;
/// What:
/// The symbolic-link call the fixtures use for the store's `current` link and the exposure links.
/// Why:
/// A source folder's records are links beside launcher records.
use std::os::unix::fs::symlink;
/// What:
/// Borrowed and owned filesystem paths.
/// Why:
/// The controls join the fixture's folders into the paths they read and write.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// Runs the built binary as a caller does and reads its status and streams.
/// Why:
/// The command's contract is its output,
/// its links and its installed store.
use std::process::{
    Command,
    Output,
};

/// The launcher record type and its rendering,
/// so a source fixture writes the record the installer reads.
use chromapm::toolchain::launcher::{
    LaunchRecord,
    record_path,
    render_record,
};
/// The plan and lock readers and writers,
/// so a fixture signs its lock the way the program signs one.
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
/// The scope kind the lock and launcher records use.
use chromapm::toolchain::scope::ScopeKind;
/// The plan and lock file names the commands read.
use chromapm::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
};

/// The digest a fixture writes into the lock and completion marker.
const A_TEST_SHA256: &str = "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791";

/// The published archive tool fixture's id,
/// bin,
/// request and version.
const PUBLISHED_ID: &str = "sample";
const PUBLISHED_BIN: &str = "sample";
const PUBLISHED_REQUEST: &str = "github:Aquaticats/Monochromatic@0.2.0";
const PUBLISHED_TAG_PREFIX: &str = "monochromatic-";
const PUBLISHED_VERSION: &str = "0.2.0";

/// The published cargo-binstall tool fixture's id,
/// crate,
/// bin,
/// request and version.
const CARGO_ID: &str = "sample";
const CARGO_CRATE: &str = "monochromatic-sample";
const CARGO_BIN: &str = "sample";
const CARGO_REQUEST: &str = "cargo:monochromatic-sample@latest";
const CARGO_VERSION: &str = "1.2.3";

/// What:
/// Writes an executable stand-in program and every folder above it.
/// Why:
/// A tool counts as present only when its program file is executable there.
fn write_executable(path: &Path) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make the program's folder");
    }
    fs::write(path, b"#!/bin/sh\nexit 0\n").expect("write the program");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

/// What:
/// Writes and signs a plan and lock in `folder`.
/// Why:
/// `install --frozen-lockfile` reads the plan and checks the lock's digest.
fn write_plan_and_lock(
    folder: &Path,
    plan_text: &str,
    lock_body: &str,
) {
    fs::create_dir_all(folder).expect("make the checkout folder");
    fs::write(folder.join(PLAN_FILE_NAME), plan_text).expect("write the plan");
    let parsed = parse_lock(ScopeKind::Repo, lock_body, "the fixture lock")
        .expect("the fixture lock parses");
    fs::write(folder.join(LOCK_FILE_NAME), render_lock(&parsed.lock))
        .expect("write the signed lock");
}

/// What:
/// The plan text of the published archive fixture.
/// Why:
/// Its repository release makes the installer write a launcher and a launch record as well as a link.
fn published_plan() -> String {
    return format!(
        r#"{{
  "schemaVersion": 1,
  "tools": {{
    "{PUBLISHED_ID}": {{
      "request": "{PUBLISHED_REQUEST}",
      "route": "archive",
      "bins": ["{PUBLISHED_BIN}"],
      "options": {{ "tagPrefix": "{PUBLISHED_TAG_PREFIX}" }}
    }}
  }}
}}
"#
    );
}

/// What:
/// The lock body of the published archive fixture at `version`.
/// Why:
/// One helper gives both the same and the other-version controls a lock the parser accepts.
fn published_lock(version: &str) -> String {
    return format!(
        r#"{{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {{
    "{PUBLISHED_ID}": {{
      "request": "{PUBLISHED_REQUEST}",
      "version": "{version}",
      "route": "archive",
      "bins": ["{PUBLISHED_BIN}"],
      "options": {{ "tagPrefix": "{PUBLISHED_TAG_PREFIX}" }},
      "artifacts": {{ "linux-x64": {{ "url": "https://example.invalid/sample.tar.gz", "sha256": "{A_TEST_SHA256}" }} }}
    }}
  }}
}}
"#
    );
}

/// What:
/// The plan text of the published cargo-binstall fixture.
/// Why:
/// A third-party cargo route lets a stand-in `cargo` show that the installer was or was not started.
fn cargo_plan() -> String {
    return format!(
        r#"{{
  "schemaVersion": 1,
  "tools": {{
    "{CARGO_ID}": {{
      "request": "{CARGO_REQUEST}",
      "route": "cargo-binstall",
      "manager": "cargo",
      "packageId": "{CARGO_CRATE}",
      "bins": ["{CARGO_BIN}"]
    }}
  }}
}}
"#
    );
}

/// What:
/// The lock body of the published cargo-binstall fixture at `version`.
/// Why:
/// The version decides whether a source folder's record matches the locked one.
fn cargo_lock(version: &str) -> String {
    return format!(
        r#"{{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {{
    "{CARGO_ID}": {{
      "request": "{CARGO_REQUEST}",
      "version": "{version}",
      "route": "cargo-binstall",
      "manager": "cargo",
      "packageId": "{CARGO_CRATE}",
      "bins": ["{CARGO_BIN}"],
      "artifacts": {{}}
    }}
  }}
}}
"#
    );
}

/// What:
/// The toolchain root under one home.
/// Why:
/// Both the destination and the source fixture put their copies under the home's default data folder.
fn toolchain_root(home: &Path) -> PathBuf {
    return home
        .join(".local")
        .join("share")
        .join("monochromatic-dev")
        .join("toolchain");
}

/// What:
/// Plants a finished published archive copy of the fixture tool in `home`'s store.
/// Why:
/// An install started inside a folder and one given with `--folder` must find this copy without a download.
fn plant_published_archive(home: &Path) {
    let root: PathBuf = toolchain_root(home);
    let version_dir: PathBuf = root.join(PUBLISHED_ID).join(PUBLISHED_VERSION);
    write_executable(&version_dir.join("release-folder").join(PUBLISHED_BIN));
    fs::write(
        version_dir.join(".chromapm-programs"),
        format!("{PUBLISHED_BIN}\n"),
    )
    .expect("write the programs record");
    fs::write(
        version_dir.join(".chromapm-installed"),
        format!("{PUBLISHED_ID} {PUBLISHED_VERSION} sha256:{A_TEST_SHA256}\n"),
    )
    .expect("write the completion marker");
    symlink(PUBLISHED_VERSION, root.join(PUBLISHED_ID).join("current"))
        .expect("point current at the planted version");
}

/// What:
/// Plants a source folder's own launcher,
/// link record and lock for the published cargo fixture at `version`.
/// Why:
/// This is the state the Git wrapper's source folder has after an earlier install:
/// a lock naming the version,
/// a launcher record naming the real program,
/// and an exposure link to that launcher.
fn plant_source_records(
    source: &Path,
    source_home: &Path,
    version: &str,
) -> PathBuf {
    fs::create_dir_all(source).expect("make the source folder");
    fs::write(
        source.join(LOCK_FILE_NAME),
        format!(
            r#"{{"schemaVersion":1,"generatedFrom":"chromapm.plan.jsonc","tools":{{"{CARGO_ID}":{{"version":"{version}"}}}}}}"#
        ),
    )
    .expect("write the source lock");
    let crate_dir: PathBuf = toolchain_root(source_home).join("cargo").join(CARGO_CRATE);
    let version_dir: PathBuf = crate_dir.join(version);
    let program_in_version: PathBuf = version_dir.join("bin").join(CARGO_BIN);
    write_executable(&program_in_version);
    fs::write(
        version_dir.join(".crates.toml"),
        format!(
            "[v1]\n\"{CARGO_CRATE} {version} (registry+https://example.invalid/index)\" = [\"{CARGO_BIN}\"]\n"
        ),
    )
    .expect("write cargo's install record");
    let current: PathBuf = crate_dir.join("current");
    symlink(version, &current).expect("point the source current link at the version");
    let real: PathBuf = current.join("bin").join(CARGO_BIN);
    let launcher_dir: PathBuf = source.join(".cache").join("chromapm-launchers");
    fs::create_dir_all(&launcher_dir).expect("make the source launcher folder");
    let launcher: PathBuf = launcher_dir.join(CARGO_BIN);
    write_executable(&launcher);
    let record = LaunchRecord {
        tool_id: CARGO_ID.to_string(),
        lock_file: source.join(LOCK_FILE_NAME),
        real: real.clone(),
        scope: ScopeKind::Repo,
    };
    fs::write(record_path(&launcher), render_record(&record)).expect("write the launch record");
    let exposure: PathBuf = source.join(".cache").join("chromapm-bin");
    fs::create_dir_all(&exposure).expect("make the source exposure folder");
    symlink(&launcher, exposure.join(CARGO_BIN)).expect("link the source exposure bin");
    return real;
}

/// What:
/// A stand-in `cargo` that records its start in `marker` and fails.
/// Why:
/// Its marker shows whether an install that should reuse a source tool tried to install it instead.
fn plant_poison_cargo(
    programs: &Path,
    marker: &Path,
) {
    fs::create_dir_all(programs).expect("make the programs folder");
    let path: PathBuf = programs.join("cargo");
    write_executable(&path);
    fs::write(
        &path,
        format!("#!/bin/sh\n: > '{}'\nexit 1\n", marker.display()),
    )
    .expect("write the poison cargo");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("make it executable");
}

/// What:
/// Runs the built binary with a disposable home and a chosen `PATH`.
/// Why:
/// Every control sets its own home and `PATH` and clears the rest of the environment.
fn run_chromapm(
    home: &Path,
    programs: &Path,
    cwd: &Path,
    arguments: &[&str],
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .env("HOME", home)
        .env("PATH", programs)
        .env("GITHUB_TOKEN", "fixture-token")
        .current_dir(cwd)
        .args(arguments)
        .output()
        .expect("start chromapm");
}

/// What:
/// One tree entry a snapshot keeps:
/// a folder,
/// file bytes,
/// or a symbolic link's target.
/// Why:
/// Comparing snapshots shows whether two installs made the same links,
/// launchers and records.
#[derive(Debug, Eq, PartialEq)]
enum SnapshotEntry {
    Folder,
    File(Vec<u8>),
    Link(PathBuf),
}

/// What:
/// Every entry under `root`,
/// keyed by relative path.
/// Why:
/// A second install into the same folder must produce the same bytes and links.
fn snapshot_of(root: &Path) -> std::collections::BTreeMap<PathBuf, SnapshotEntry> {
    let mut entries = std::collections::BTreeMap::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let listing = match fs::read_dir(&directory) {
            Ok(found) => found,
            Err(_) => continue,
        };
        for entry in listing.flatten() {
            let path: PathBuf = entry.path();
            let relative: PathBuf = path
                .strip_prefix(root)
                .expect("an entry below the root")
                .to_path_buf();
            let metadata = fs::symlink_metadata(&path).expect("metadata");
            if metadata.file_type().is_symlink() {
                entries.insert(
                    relative,
                    SnapshotEntry::Link(fs::read_link(&path).expect("a link target")),
                );
            } else if metadata.is_dir() {
                entries.insert(relative, SnapshotEntry::Folder);
                pending.push(path);
            } else {
                entries.insert(
                    relative,
                    SnapshotEntry::File(fs::read(&path).expect("the file bytes")),
                );
            }
        }
    }
    return entries;
}

/// What:
/// Removes every generated entry under `folder` except its plan and lock.
/// Why:
/// The same folder can then receive a second install from another starting folder.
fn clear_generated_entries(folder: &Path) {
    for entry in fs::read_dir(folder).expect("list the folder").flatten() {
        let name: std::ffi::OsString = entry.file_name();
        if name == PLAN_FILE_NAME || name == LOCK_FILE_NAME {
            continue;
        }
        let path: PathBuf = entry.path();
        let metadata = fs::symlink_metadata(&path).expect("metadata");
        if metadata.is_dir() {
            fs::remove_dir_all(&path).expect("remove a generated folder");
        } else {
            fs::remove_file(&path).expect("remove a generated file");
        }
    }
}

/// What:
/// Whether the combined output is exactly one non-empty line.
/// Why:
/// Each of the three refusals must be one line each.
fn is_one_line(output: &Output) -> bool {
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    let lines: Vec<&str> = stdout
        .lines()
        .chain(stderr.lines())
        .filter(|line| return !line.trim().is_empty())
        .collect();
    return lines.len() == 1;
}

#[test]
fn a_folder_install_started_from_another_folder_matches_one_started_inside() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let home: PathBuf = directory.path().join("home");
    let programs: PathBuf = directory.path().join("programs");
    let folder: PathBuf = directory.path().join("work");
    let elsewhere: PathBuf = directory.path().join("elsewhere");
    fs::create_dir_all(&home).expect("make home");
    fs::create_dir_all(&programs).expect("make programs");
    fs::create_dir_all(&elsewhere).expect("make elsewhere");
    plant_published_archive(&home);
    write_plan_and_lock(
        &folder,
        &published_plan(),
        &published_lock(PUBLISHED_VERSION),
    );

    let inside = run_chromapm(&home, &programs, &folder, &["install", "--frozen-lockfile"]);
    assert!(
        inside.status.success(),
        "{}",
        String::from_utf8_lossy(&inside.stderr)
    );
    let first = snapshot_of(&folder);
    assert!(
        first.contains_key(&PathBuf::from(".cache/chromapm-bin").join(PUBLISHED_BIN)),
        "the install made the exposure link"
    );
    assert!(
        first.contains_key(&PathBuf::from(".cache/chromapm-launchers").join(PUBLISHED_BIN)),
        "the install made the launcher"
    );
    clear_generated_entries(&folder);

    let folder_word: &str = folder.to_str().expect("utf-8 folder path");
    let outside = run_chromapm(
        &home,
        &programs,
        &elsewhere,
        &["install", "--frozen-lockfile", "--folder", folder_word],
    );
    assert!(
        outside.status.success(),
        "{}",
        String::from_utf8_lossy(&outside.stderr)
    );
    let second = snapshot_of(&folder);
    assert_eq!(
        second, first,
        "an install given --folder made the same links, launchers and records as one started inside"
    );
}

#[test]
fn a_tool_only_the_source_folders_records_know_is_reused_without_a_download() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let source_home: PathBuf = directory.path().join("source-home");
    let source: PathBuf = directory.path().join("source");
    let home: PathBuf = directory.path().join("home");
    let destination: PathBuf = directory.path().join("destination");
    let programs: PathBuf = directory.path().join("programs");
    let marker: PathBuf = directory.path().join("cargo-was-started");
    fs::create_dir_all(&source_home).expect("make source home");
    fs::create_dir_all(&home).expect("make home");
    let real: PathBuf = plant_source_records(&source, &source_home, CARGO_VERSION);
    plant_poison_cargo(&programs, &marker);
    write_plan_and_lock(&destination, &cargo_plan(), &cargo_lock(CARGO_VERSION));

    let source_word: &str = source.to_str().expect("utf-8 source path");
    let folder_word: &str = destination.to_str().expect("utf-8 folder path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &[
            "install",
            "--frozen-lockfile",
            "--folder",
            folder_word,
            "--reuse-from",
            source_word,
        ],
    );
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !marker.exists(),
        "the source folder's record was reused, so cargo was never started"
    );
    let link: PathBuf = destination
        .join(".cache")
        .join("chromapm-bin")
        .join(CARGO_BIN);
    assert!(link.exists(), "the destination exposure link exists");
    let destination_launcher: PathBuf = destination
        .join(".cache")
        .join("chromapm-launchers")
        .join(CARGO_BIN);
    let record = chromapm::toolchain::launcher::parse_record(
        &fs::read_to_string(record_path(&destination_launcher)).expect("the destination record"),
    )
    .expect("a destination launch record");
    assert_eq!(
        record.real, real,
        "the destination launcher runs the source folder's program"
    );
}

#[test]
fn a_source_record_with_another_version_is_not_taken() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let source_home: PathBuf = directory.path().join("source-home");
    let source: PathBuf = directory.path().join("source");
    let home: PathBuf = directory.path().join("home");
    let destination: PathBuf = directory.path().join("destination");
    let programs: PathBuf = directory.path().join("programs");
    let marker: PathBuf = directory.path().join("cargo-was-started");
    fs::create_dir_all(&source_home).expect("make source home");
    fs::create_dir_all(&home).expect("make home");
    plant_source_records(&source, &source_home, "9.9.9");
    plant_poison_cargo(&programs, &marker);
    write_plan_and_lock(&destination, &cargo_plan(), &cargo_lock(CARGO_VERSION));

    let source_word: &str = source.to_str().expect("utf-8 source path");
    let folder_word: &str = destination.to_str().expect("utf-8 folder path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &[
            "install",
            "--frozen-lockfile",
            "--folder",
            folder_word,
            "--reuse-from",
            source_word,
        ],
    );
    assert!(
        !output.status.success(),
        "the other version was not taken, so the missing locked version failed"
    );
    assert!(
        marker.exists(),
        "the installer ran because the source folder's other version was not reused"
    );
    assert!(
        !destination
            .join(".cache")
            .join("chromapm-bin")
            .join(CARGO_BIN)
            .exists(),
        "no exposure link was made for the version that is not locked"
    );
}

#[test]
fn a_source_record_whose_program_is_missing_is_not_taken() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let source_home: PathBuf = directory.path().join("source-home");
    let source: PathBuf = directory.path().join("source");
    let home: PathBuf = directory.path().join("home");
    let destination: PathBuf = directory.path().join("destination");
    let programs: PathBuf = directory.path().join("programs");
    let marker: PathBuf = directory.path().join("cargo-was-started");
    fs::create_dir_all(&source_home).expect("make source home");
    fs::create_dir_all(&home).expect("make home");
    plant_source_records(&source, &source_home, CARGO_VERSION);
    let real: PathBuf = toolchain_root(&source_home)
        .join("cargo")
        .join(CARGO_CRATE)
        .join(CARGO_VERSION)
        .join("bin")
        .join(CARGO_BIN);
    fs::remove_file(&real).expect("remove the source program");
    plant_poison_cargo(&programs, &marker);
    write_plan_and_lock(&destination, &cargo_plan(), &cargo_lock(CARGO_VERSION));

    let source_word: &str = source.to_str().expect("utf-8 source path");
    let folder_word: &str = destination.to_str().expect("utf-8 folder path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &[
            "install",
            "--frozen-lockfile",
            "--folder",
            folder_word,
            "--reuse-from",
            source_word,
        ],
    );
    assert!(
        !output.status.success(),
        "the source record without its program was not taken"
    );
    assert!(
        marker.exists(),
        "the installer ran because the source record's program was missing"
    );
    assert!(
        !destination
            .join(".cache")
            .join("chromapm-bin")
            .join(CARGO_BIN)
            .exists(),
        "no exposure link was made from a record whose program is gone"
    );
}

#[test]
fn a_source_folder_holding_nothing_usable_is_not_an_error() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let home: PathBuf = directory.path().join("home");
    let source: PathBuf = directory.path().join("empty-source");
    let destination: PathBuf = directory.path().join("destination");
    let programs: PathBuf = directory.path().join("programs");
    fs::create_dir_all(&home).expect("make home");
    fs::create_dir_all(&source).expect("make the empty source folder");
    fs::create_dir_all(&programs).expect("make programs");
    plant_published_archive(&home);
    write_plan_and_lock(
        &destination,
        &published_plan(),
        &published_lock(PUBLISHED_VERSION),
    );

    let source_word: &str = source.to_str().expect("utf-8 source path");
    let folder_word: &str = destination.to_str().expect("utf-8 folder path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &[
            "install",
            "--frozen-lockfile",
            "--folder",
            folder_word,
            "--reuse-from",
            source_word,
        ],
    );
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_folder_without_a_plan_is_refused_in_one_line() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let home: PathBuf = directory.path().join("home");
    let folder: PathBuf = directory.path().join("no-plan");
    let programs: PathBuf = directory.path().join("programs");
    fs::create_dir_all(&home).expect("make home");
    fs::create_dir_all(&folder).expect("make the folder without a plan");
    fs::create_dir_all(&programs).expect("make programs");
    let folder_word: &str = folder.to_str().expect("utf-8 folder path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &["install", "--frozen-lockfile", "--folder", folder_word],
    );
    assert!(
        !output.status.success(),
        "a folder without a plan is refused"
    );
    assert!(is_one_line(&output), "the refusal is one line");
}

#[test]
fn a_folder_that_does_not_exist_is_refused_in_one_line() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let home: PathBuf = directory.path().join("home");
    let folder: PathBuf = directory.path().join("missing-folder");
    let programs: PathBuf = directory.path().join("programs");
    fs::create_dir_all(&home).expect("make home");
    fs::create_dir_all(&programs).expect("make programs");
    let folder_word: &str = folder.to_str().expect("utf-8 folder path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &["install", "--frozen-lockfile", "--folder", folder_word],
    );
    assert!(!output.status.success(), "a missing folder is refused");
    assert!(is_one_line(&output), "the refusal is one line");
}

#[test]
fn a_source_folder_that_does_not_exist_is_refused_in_one_line() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
    let home: PathBuf = directory.path().join("home");
    let folder: PathBuf = directory.path().join("work");
    let source: PathBuf = directory.path().join("missing-source");
    let programs: PathBuf = directory.path().join("programs");
    fs::create_dir_all(&home).expect("make home");
    fs::create_dir_all(&programs).expect("make programs");
    write_plan_and_lock(
        &folder,
        &published_plan(),
        &published_lock(PUBLISHED_VERSION),
    );
    let folder_word: &str = folder.to_str().expect("utf-8 folder path");
    let source_word: &str = source.to_str().expect("utf-8 source path");
    let output = run_chromapm(
        &home,
        &programs,
        directory.path(),
        &[
            "install",
            "--frozen-lockfile",
            "--folder",
            folder_word,
            "--reuse-from",
            source_word,
        ],
    );
    assert!(!output.status.success(), "a missing source is refused");
    assert!(is_one_line(&output), "the refusal is one line");
}
