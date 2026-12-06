//! Unit tests of the newest-only layout for archive-route tools this repository publishes (`mpm-shadow` itself):
//! which tools count,
//! install and replacement,
//! the no-downgrade guard,
//! the warnings of every command,
//! the launcher's version,
//! and the cleanup.
//! Each runs against the fake runner and the fake network inside disposable homes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

use rustix::fs::{
    AtFlags,
    StatxFlags,
    statx,
};
use rustix::io::Errno;
use rustix::process::{
    DumpableBehavior,
    Signal,
    set_dumpable_behavior,
    set_parent_process_death_signal,
};

use super::archive_staging::write_complete_marker;
use super::cargo_installs::{
    is_repository_published,
    older_lock_message,
    older_lock_warnings,
    version_directory,
};
use super::commands::older_lock_warning_lines;
use super::context::Context;
use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::finish_install;
use super::hash::sha256_hex;
use super::launcher::{
    LaunchRecord,
    parse_record,
    prepare_launch,
    warning_naming_program,
};
use super::layout::{
    find_tool_bin,
    tool_directory,
};
use super::lock::{
    Lock,
    render_lock,
};
use super::model::{
    Artifact,
    LockedTool,
    OsFamily,
    Request,
    Route,
};
use super::observe::observe_all;
use super::prune_cargo::{
    PresentVersion,
    THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN,
    a_scan_that_holds_nothing,
    prune_toolchain,
    read_the_table_as,
};
use super::published_archive::{
    current_link_of,
    is_published_archive,
    named_archives,
    newest_installed_archive,
    plan_archive_prune,
    running_version_archive,
};
use super::runner::RunRequest;
use super::scope::{
    Scope,
    ScopeKind,
    repo_scope,
};
use super::status_cmd::run_status;
use super::sync::sync_tools;

/// The tool id.
pub(super) const ID: &str = "mpm-shadow";

/// The program the release archive holds
/// (not `mpm-shadow`,
/// which the sample plan's crate tool already exposes under that name).
pub(super) const BIN: &str = "mpm-shadow-release";

/// The tag prefix that names this program's releases.
pub(super) const PREFIX: &str = "monochromatic-mpm-shadow-v";

/// A digest a test writes into a marker that no lock has to vouch for.
pub(super) const A_TEST_SHA256: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

/// The SHA-256 the lock records for the release archive of `version`.
pub(super) fn release_digest(version: &str) -> String {
    return sha256_hex(&release_body(version));
}

/// Where a release of the tool is downloaded from.
pub(super) fn release_url(version: &str) -> String {
    return format!(
        "https://example.invalid/releases/{PREFIX}{version}/mpm-shadow-{version}.tar.gz"
    );
}

/// The bytes of a release archive (the fake `tar` does not read them).
pub(super) fn release_body(version: &str) -> Vec<u8> {
    return format!("release archive {version}").into_bytes();
}

/// The release-archive tool at `version`,
/// with the archive row of the host.
pub(super) fn release_tool(
    rig: &Rig,
    version: &str,
) -> LockedTool {
    let mut tool = rig.tool("node");
    tool.declaration.id = ID.to_string();
    tool.declaration.request =
        Request::parse("github:Aquaticats/Monochromatic@latest").expect("parses");
    tool.declaration.bins = vec![BIN.to_string()];
    tool.declaration.options.tag_prefix = Some(PREFIX.to_string());
    tool.version = version.to_string();
    tool.artifacts = vec![(
        rig.host.platform.clone(),
        Artifact {
            url: release_url(version),
            sha256: sha256_hex(&release_body(version)),
        },
    )];
    return tool;
}

/// A lock holding only the release-archive tool at `version`.
pub(super) fn lock_at(
    rig: &Rig,
    version: &str,
) -> Lock {
    return Lock {
        tools: vec![release_tool(rig, version)],
    };
}

/// Makes the fake network serve a release and the fake `tar` unpack it as `<folder>/mpm-shadow`.
pub(super) fn serve_releases(
    rig: &Rig,
    versions: &[&str],
) {
    for version in versions {
        rig.http
            .serve(&release_url(version), &release_body(version));
    }
    rig.runner.on(
        "tar --extract",
        Box::new(|request: &RunRequest| {
            let position: usize = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a directory");
            let directory: PathBuf = PathBuf::from(&request.args[position + 1]);
            write_executable(&directory.join("release-folder").join(BIN));
        }),
    );
}

/// The folder a release archive of this repository unpacks into,
/// named after the version the way the release job names it.
pub(super) fn release_folder(version: &str) -> String {
    return format!("monochromatic-mpm-shadow-{version}-x86_64-unknown-linux-gnu");
}

/// Makes the fake network serve releases whose unpacking folder carries the version,
/// the way a real release archive of this repository unpacks.
/// The version is read from the download's own directory,
/// `<toolchain root>/downloads/<tool id>/<version>/`,
/// which is what a real `tar --extract` receives.
pub(super) fn serve_versioned_releases(
    rig: &Rig,
    versions: &[&str],
) {
    for version in versions {
        rig.http
            .serve(&release_url(version), &release_body(version));
    }
    rig.runner.on(
        "tar --extract",
        Box::new(|request: &RunRequest| {
            let position: usize = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a directory");
            let directory: PathBuf = PathBuf::from(&request.args[position + 1]);
            let file: usize = request
                .args
                .iter()
                .position(|argument| return argument == "--file")
                .expect("a file");
            let version: String = PathBuf::from(&request.args[file + 1])
                .parent()
                .and_then(Path::file_name)
                .map(|name| return name.to_string_lossy().to_string())
                .expect("the download's version directory");
            write_executable(&directory.join(release_folder(&version)).join(BIN));
        }),
    );
}

/// The `tar` lines the fake runner saw.
pub(super) fn tar_lines(rig: &Rig) -> Vec<String> {
    return rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.starts_with("tar --extract"))
        .collect();
}

/// A second tree that shares the rig's home,
/// and so its toolchain root.
pub(super) fn second_tree(rig: &Rig) -> Scope {
    let root = rig._directory.path().join("work-two");
    fs::create_dir_all(&root).expect("make the second tree");
    return repo_scope(&root, &rig.env).expect("a scope");
}

/// A context for one tree of the rig.
pub(super) fn context_of<'a>(
    rig: &'a Rig,
    scope: &'a Scope,
    lock: &'a Lock,
) -> Context<'a> {
    return Context {
        scope,
        env: &rig.env,
        runner: &rig.runner,
        http: &rig.http,
        host: &rig.host,
        tools: &lock.tools,
    };
}

/// Leaves what an unpacking that was cut short,
/// or an earlier release that unpacked in place,
/// leaves:
/// the program inside the folder an archive would hold,
/// and no completion marker.
pub(super) fn unmarked_archive(
    root: &Path,
    version: &str,
) -> PathBuf {
    let program = tool_directory(root, ID)
        .expect("a plain name")
        .join(version)
        .join("release-folder")
        .join(BIN);
    write_executable(&program);
    return program;
}

/// Finishes an install of `version` by hand:
/// the program inside the folder an archive would hold,
/// and the completion marker the installer writes last.
pub(super) fn finish_archive(
    root: &Path,
    version: &str,
) -> PathBuf {
    let program = unmarked_archive(root, version);
    write_complete_marker(
        &tool_directory(root, ID)
            .expect("a plain name")
            .join(version),
        ID,
        version,
        A_TEST_SHA256,
    )
    .expect("write the marker");
    return program;
}

#[test]
fn only_an_archive_tool_with_a_repository_tag_prefix_is_repository_published() {
    let rig = Rig::new();
    let published = release_tool(&rig, "0.2.0");
    assert!(is_published_archive(&published));
    assert!(is_repository_published(&published));

    let mut without_prefix = release_tool(&rig, "0.2.0");
    without_prefix.declaration.options.tag_prefix = None;
    assert!(
        !is_repository_published(&without_prefix),
        "a plain archive tool is third-party"
    );

    let mut other_prefix = release_tool(&rig, "0.2.0");
    other_prefix.declaration.options.tag_prefix = Some("other-project-v".to_string());
    assert!(
        !is_repository_published(&other_prefix),
        "a prefix that does not start with monochromatic- names another project"
    );

    let mut wrong_route = release_tool(&rig, "0.2.0");
    wrong_route.declaration.route = Route::BinSourced;
    assert!(
        !is_repository_published(&wrong_route),
        "the prefix only counts on the archive route"
    );

    let mut other_repository = release_tool(&rig, "0.2.0");
    other_repository.declaration.request =
        Request::parse("github:other-owner/Monochromatic@latest").expect("parses");
    assert!(
        !is_published_archive(&other_repository),
        "the prefix of another repository's tool does not make it this repository's"
    );
    assert!(!is_repository_published(&other_repository));

    // GitHub owner and repository names are case-insensitive, so another spelling of this repository still counts.
    for spelling in [
        "github:aquaticats/monochromatic@latest",
        "github:AQUATICATS/MONOCHROMATIC@latest",
        "github:aquaticats/Monochromatic@0.2.0",
    ] {
        let mut respelled = release_tool(&rig, "0.2.0");
        respelled.declaration.request = Request::parse(spelling).expect("parses");
        assert!(
            is_published_archive(&respelled),
            "{spelling}: the same repository in another letter case"
        );
        assert!(is_repository_published(&respelled), "{spelling}");
    }
    for spelling in [
        "github:Aquaticats/Monochromatic-fork@latest",
        "github:Aquaticats/Monochromatic2@latest",
        "github:Aquaticats/Monochromati@latest",
        "github:Aquaticats2/Monochromatic@latest",
        "github:aquaticats/monochromatic/x@latest",
    ] {
        let mut near_miss = release_tool(&rig, "0.2.0");
        near_miss.declaration.request = Request::parse(spelling).expect("parses");
        assert!(
            !is_published_archive(&near_miss),
            "{spelling}: a different repository, whatever its letter case"
        );
    }
    let mut pinned = release_tool(&rig, "0.2.0");
    pinned.declaration.request =
        Request::parse("github:Aquaticats/Monochromatic@0.2.0").expect("parses");
    assert!(
        is_published_archive(&pinned),
        "the range of the request does not matter"
    );

    let mut crate_with_prefix = rig.tool("cargo:fd-find");
    crate_with_prefix.declaration.options.tag_prefix = Some(PREFIX.to_string());
    assert!(
        !is_repository_published(&crate_with_prefix),
        "a third-party crate is decided by its crate name"
    );
}

#[test]
fn installing_a_newer_release_removes_the_older_one_its_download_and_leaves_no_dangling_link() {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.0", "0.2.1"]);
    let lock_old = lock_at(&rig, "0.2.0");
    let lock_new = lock_at(&rig, "0.2.1");
    let root = rig.scope.toolchain_root.clone();

    let first = sync_tools(&context_of(&rig, &rig.scope, &lock_old), None);
    assert_eq!(first.installed, vec![ID.to_string()], "{first:?}");
    assert_eq!(running_version_archive(&root, ID).as_deref(), Some("0.2.0"));
    let old_download = root
        .join("downloads")
        .join(ID)
        .join("0.2.0")
        .join("mpm-shadow-0.2.0.tar.gz");
    assert!(old_download.is_file());

    let second = sync_tools(&context_of(&rig, &rig.scope, &lock_new), None);
    assert_eq!(second.installed, vec![ID.to_string()], "{second:?}");
    assert!(
        !tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .exists(),
        "installing 0.2.1 removed 0.2.0"
    );
    assert!(!old_download.exists(), "and the archive downloaded for it");
    assert!(
        root.join("downloads")
            .join(ID)
            .join("0.2.1")
            .join("mpm-shadow-0.2.1.tar.gz")
            .is_file()
    );
    assert!(
        !root.join("downloads").join(ID).join("0.2.0").exists(),
        "the superseded version's download directory is gone too"
    );
    assert_eq!(running_version_archive(&root, ID).as_deref(), Some("0.2.1"));

    // This tree's exposed link goes through its launcher to the program behind `current`, which resolves.
    let launcher = rig.scope.launcher_dir.join(BIN);
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join(BIN)).expect("a link"),
        launcher
    );
    let through_current = fs::canonicalize(
        current_link_of(&root, ID)
            .expect("a plain name")
            .join("release-folder")
            .join(BIN),
    )
    .expect("current resolves");
    assert!(
        through_current
            .to_string_lossy()
            .ends_with("0.2.1/release-folder/mpm-shadow-release"),
        "{}",
        through_current.display()
    );
}

/// What:
/// A tree's launcher record names the program through the tool's `current` link,
/// never a folder whose name carries the version,
/// so a newer install in another tree,
/// which deletes the older version's folder,
/// leaves that record naming a program that is still there.
/// Why:
/// The census of this machine on 2026-11-08 found 289 of 1105 launcher records naming a deleted folder,
/// and every one of them named a release folder of a repository-published archive tool.
/// A launcher repairs such a record on its first run,
/// but only after that run;
/// a record written through `current` never goes stale in the first place.
#[test]
fn a_record_names_a_program_a_newer_install_in_another_tree_leaves_in_place() {
    let rig = Rig::new();
    serve_versioned_releases(&rig, &["0.2.0", "0.2.1"]);
    let scope_old = second_tree(&rig);
    let lock_old = lock_at(&rig, "0.2.0");
    let lock_new = lock_at(&rig, "0.2.1");

    let first = sync_tools(&context_of(&rig, &scope_old, &lock_old), None);
    assert_eq!(first.installed, vec![ID.to_string()], "{first:?}");
    let record_file: PathBuf = scope_old.launcher_dir.join(format!("{BIN}.launch"));
    let record =
        parse_record(&fs::read_to_string(&record_file).expect("a record")).expect("a record");
    let through_current: PathBuf = current_link_of(&scope_old.toolchain_root, ID)
        .expect("a plain id")
        .join(BIN);
    assert_eq!(
        record.real, through_current,
        "the record names the program through `current`, not a folder named after the version"
    );

    // The other tree installs the newer release, which deletes the folder 0.2.0 unpacked into.
    let second = sync_tools(&context_of(&rig, &rig.scope, &lock_new), None);
    assert_eq!(second.installed, vec![ID.to_string()], "{second:?}");
    assert!(
        !tool_directory(&scope_old.toolchain_root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .exists(),
        "installing 0.2.1 removed 0.2.0"
    );
    assert!(
        record.real.is_file(),
        "the record of a tree that installed the older release still names a program that exists: {}",
        record.real.display()
    );
}

/// What:
/// The program a record written before this rule names is still the version-carrying folder below `current`,
/// so a newer install,
/// which deletes the older folder,
/// leaves another tree's record naming a path that no longer exists.
/// Why:
/// The census of this machine on 2026-11-08 found 284 such records and 891 launcher binaries that predate the code which
/// follows `current` and rewrites the record.
/// Such a record keeps working,
/// because the launcher follows `current` to the program of the same name and then rewrites the record,
/// and a directory an older release unpacked in place carries no `current`-relative program path of its own.
#[test]
fn the_program_a_record_names_is_the_version_folder_a_newer_install_deletes() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let tool = release_tool(&rig, "0.2.0");
    let tool_dir = tool_directory(&root, ID).expect("a plain name");
    let link = current_link_of(&root, ID).expect("a plain name");
    let folder = |version: &str| {
        return format!("monochromatic-mpm-shadow-{version}-x86_64-unknown-linux-gnu");
    };

    // The install of 0.2.0, in the folder a release archive of this repository unpacks into.
    write_executable(&tool_dir.join("0.2.0").join(folder("0.2.0")).join(BIN));
    write_complete_marker(&tool_dir.join("0.2.0"), ID, "0.2.0", A_TEST_SHA256)
        .expect("write the marker");
    std::os::unix::fs::symlink("0.2.0", &link).expect("link current");
    let named = find_tool_bin(&tool, BIN, &rig.scope, &rig.env, &[], None).expect("a program");
    assert_eq!(
        named,
        link.join(folder("0.2.0")).join(BIN),
        "the record names the version's own folder"
    );

    // Installing 0.2.1 moves `current` and deletes the folder of 0.2.0; no other tree's record is rewritten.
    write_executable(&tool_dir.join("0.2.1").join(folder("0.2.1")).join(BIN));
    write_complete_marker(&tool_dir.join("0.2.1"), ID, "0.2.1", A_TEST_SHA256)
        .expect("write the marker");
    fs::remove_file(&link).expect("replace current");
    std::os::unix::fs::symlink("0.2.1", &link).expect("link current");
    fs::remove_dir_all(tool_dir.join("0.2.0")).expect("remove the older version");
    assert!(
        !named.exists(),
        "the folder the record named is gone, which is the dangling record the census counts: {}",
        named.display()
    );
    assert!(
        find_tool_bin(&tool, BIN, &rig.scope, &rig.env, &[], None)
            .is_some_and(|found| return found.is_file()),
        "a launcher follows current to the program that is there"
    );
}

#[test]
fn a_tree_pinning_an_older_release_keeps_the_newer_install_runs_it_and_is_warned() {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.0", "0.2.1"]);
    let scope_old = second_tree(&rig);
    let lock_new = lock_at(&rig, "0.2.1");
    let lock_old = lock_at(&rig, "0.2.0");
    let root = rig.scope.toolchain_root.clone();

    let report_new = sync_tools(&context_of(&rig, &rig.scope, &lock_new), None);
    assert_eq!(report_new.installed, vec![ID.to_string()]);
    assert!(report_new.warnings.is_empty(), "{report_new:?}");

    let report_old = sync_tools(&context_of(&rig, &scope_old, &lock_old), None);
    assert!(
        report_old.installed.is_empty(),
        "an older version is never installed beside a newer one"
    );
    assert_eq!(report_old.unchanged, vec![ID.to_string()]);
    assert_eq!(
        tar_lines(&rig).len(),
        1,
        "0.2.0 was not even downloaded unpacked"
    );
    assert!(
        !tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .exists()
    );
    assert_eq!(
        report_old.warnings,
        vec![older_lock_message(
            ID,
            "0.2.0",
            "0.2.1",
            &scope_old.lock_file
        )],
        "{report_old:?}"
    );
    assert!(report_old.warnings[0].contains("older repository tools are never kept"));
    assert!(report_old.warnings[0].contains(&format!("`mpm update {ID}`")));

    // The old tree's link goes through its own launcher, so every run of the tool warns there.
    assert_eq!(
        fs::read_link(scope_old.exposure_dir.join(BIN)).expect("a link"),
        scope_old.launcher_dir.join(BIN)
    );
    assert!(
        scope_old
            .launcher_dir
            .join(format!("{BIN}.launch"))
            .is_file()
    );
    assert_eq!(running_version_archive(&root, ID).as_deref(), Some("0.2.1"));
}

#[test]
fn a_release_is_observed_as_the_newest_finished_install_and_an_unfinished_one_is_not_counted() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let lock = lock_at(&rig, "0.2.0");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN),
        None,
        "nothing installed"
    );

    // An interrupted unpacking: the version directory exists, the program does not.
    fs::create_dir_all(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.2")
            .join("release-folder"),
    )
    .expect("make");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN),
        None,
        "an unfinished install is not counted"
    );
    let before = observe_all(&context_of(&rig, &rig.scope, &lock), &lock.tools)
        .expect("the observer answers");
    assert!(!before[0].in_sync);
    assert_eq!(before[0].observed, None);

    finish_archive(&root, "0.2.1");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.1"),
        "the unfinished 0.2.2 is skipped"
    );
    assert_eq!(
        newest_installed_archive(&root, ID, "").as_deref(),
        Some("0.2.1"),
        "a tool that declares no program finishes on its marker alone"
    );
    unmarked_archive(&root, "0.2.3");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.1"),
        "a program without the marker is not finished"
    );
    let after = observe_all(&context_of(&rig, &rig.scope, &lock), &lock.tools)
        .expect("the observer answers");
    assert!(
        after[0].in_sync,
        "the newer install satisfies an older lock"
    );
    assert_eq!(after[0].observed.as_deref(), Some("0.2.1"));

    // Rejected fixture: an older install does not satisfy a newer lock.
    let lock_newer = lock_at(&rig, "0.3.0");
    let behind = observe_all(
        &context_of(&rig, &rig.scope, &lock_newer),
        &lock_newer.tools,
    )
    .expect("the observer answers");
    assert!(!behind[0].in_sync);
}

/// Writes the rig's on-disk plan and lock with the release tool first,
/// the lock pinning `locked`,
/// and installs `installed`.
fn tree_with_installed(
    rig: &Rig,
    locked: &str,
    installed: &str,
) {
    let entry = r#""mpm-shadow": { "request": "github:Aquaticats/Monochromatic@latest", "route": "archive", "bins": ["mpm-shadow-release"], "options": { "tagPrefix": "monochromatic-mpm-shadow-v" } },"#;
    let plan = fs::read_to_string(&rig.scope.plan_file).expect("read the plan");
    fs::write(
        &rig.scope.plan_file,
        plan.replacen("\"tools\": {", &format!("\"tools\": {{\n{entry}"), 1),
    )
    .expect("write the plan");
    let mut lock = rig.lock.clone();
    lock.tools.insert(0, release_tool(rig, locked));
    fs::write(&rig.scope.lock_file, render_lock(&lock)).expect("write the lock");
    finish_archive(&rig.scope.toolchain_root, installed);
}

#[test]
fn every_command_warns_about_an_older_lock_for_a_release_archive_and_stays_silent_when_they_match()
{
    let rig = Rig::new();
    tree_with_installed(&rig, "0.2.0", "0.2.1");
    for verb in ["install", "update", "outdated", "bin"] {
        let lines = older_lock_warning_lines(verb, &rig.scope, Some(OsFamily::Linux));
        assert_eq!(
            lines,
            vec![format!(
                "toolchain {verb}: warning: {}",
                older_lock_message(ID, "0.2.0", "0.2.1", &rig.scope.lock_file)
            )],
            "{verb}"
        );
    }
    let report = run_status(&rig.scope, &rig.env, &rig.runner, &rig.host).expect("status runs");
    let warning = format!(
        "toolchain list: warning: {}\n",
        older_lock_message(ID, "0.2.0", "0.2.1", &rig.scope.lock_file)
    );
    assert!(report.text.contains(&warning), "{}", report.text);

    let matching = Rig::new();
    tree_with_installed(&matching, "0.2.1", "0.2.1");
    for verb in ["install", "update", "outdated", "bin"] {
        assert!(
            older_lock_warning_lines(verb, &matching.scope, Some(OsFamily::Linux)).is_empty(),
            "{verb}"
        );
    }
    let lock = lock_at(&matching, "0.2.1");
    assert!(older_lock_warnings(&matching.scope, &lock.tools, Some(OsFamily::Linux)).is_empty());
}

/// A record for a launcher whose real program sits `depth` folders below the `current` link.
fn record_below_current(
    directory: &Path,
    current: &str,
    depth: usize,
) -> LaunchRecord {
    let tool_dir = directory.join(ID);
    fs::create_dir_all(tool_dir.join(current)).expect("make");
    std::os::unix::fs::symlink(current, tool_dir.join("current")).expect("link current");
    let mut real = tool_dir.join("current");
    for level in 0..depth {
        real = real.join(format!("folder-{level}"));
    }
    return LaunchRecord {
        tool_id: ID.to_string(),
        lock_file: directory.join("toolchain.lock.json"),
        real: real.join(BIN),
        scope: ScopeKind::Repo,
    };
}

/// A lock text pinning the release tool at `version`.
fn lock_text(version: &str) -> String {
    return format!(
        "{{\"schemaVersion\":1,\"tools\":{{\"{ID}\":{{\"version\":\"{version}\",\"route\":\"archive\"}}}}}}"
    );
}

#[test]
fn the_launcher_finds_the_version_of_a_release_archive_below_any_number_of_folders() {
    let rig = Rig::new();
    for depth in [0, 1, 3] {
        let record = record_below_current(
            &rig._directory.path().join(format!("depth-{depth}")),
            "0.2.1",
            depth,
        );
        let launch = prepare_launch(&record, Some(&lock_text("0.2.0")));
        assert_eq!(
            launch.warning,
            Some(warning_naming_program(
                &older_lock_message(ID, "0.2.0", "0.2.1", &record.lock_file),
                &record.real
            )),
            "depth {depth}"
        );
        assert_eq!(
            prepare_launch(&record, Some(&lock_text("0.2.1"))).warning,
            None,
            "depth {depth}: matching"
        );
    }
    let unlinked = LaunchRecord {
        tool_id: ID.to_string(),
        lock_file: rig._directory.path().join("toolchain.lock.json"),
        real: rig
            ._directory
            .path()
            .join("elsewhere")
            .join("folder")
            .join(BIN),
        scope: ScopeKind::Repo,
    };
    assert_eq!(
        prepare_launch(&unlinked, Some(&lock_text("0.1.0"))).warning,
        None,
        "no current link above the program"
    );
}

#[test]
fn an_archive_folder_named_current_does_not_hide_the_link_that_names_the_version() {
    let rig = Rig::new();
    let tool_dir = rig._directory.path().join("folder-named-current").join(ID);
    fs::create_dir_all(tool_dir.join("0.2.1").join("current"))
        .expect("make the version and its folder");
    std::os::unix::fs::symlink("0.2.1", tool_dir.join("current")).expect("link current");
    let record = LaunchRecord {
        tool_id: ID.to_string(),
        lock_file: rig._directory.path().join("toolchain.lock.json"),
        real: tool_dir.join("current").join("current").join(BIN),
        scope: ScopeKind::Repo,
    };
    let launch = prepare_launch(&record, Some(&lock_text("0.2.0")));
    assert_eq!(
        launch.warning,
        Some(warning_naming_program(
            &older_lock_message(ID, "0.2.0", "0.2.1", &record.lock_file),
            &record.real
        )),
        "the nearest ancestor that is a link wins, not the folder"
    );
    assert_eq!(
        prepare_launch(&record, Some(&lock_text("0.2.1"))).warning,
        None
    );
}

/// A lock text naming the release tool at `version`,
/// with its prefix and first bin.
pub(super) fn named_lock(version: &str) -> String {
    return format!(
        "{{\"tools\":{{\"{ID}\":{{\"request\":\"github:Aquaticats/Monochromatic@latest\",\"version\":\"{version}\",\"route\":\"archive\",\"bins\":[\"{BIN}\"],\"options\":{{\"tagPrefix\":\"{PREFIX}\"}}}}}}}}"
    );
}

#[test]
fn a_lock_names_only_the_release_archives_of_this_repository() {
    let named = named_archives(&named_lock("0.2.1"), "the lock")
        .expect("a lock that names a release archive");
    assert_eq!(named.len(), 1);
    assert_eq!(
        named[ID].versions.iter().cloned().collect::<Vec<_>>(),
        vec!["0.2.1".to_string()]
    );
    assert_eq!(named[ID].first_bin, BIN);

    for spelling in ["aquaticats/monochromatic", "AQUATICATS/MONOCHROMATIC"] {
        let respelled = named_lock("0.2.1").replace("Aquaticats/Monochromatic", spelling);
        let in_other_case = named_archives(&respelled, "the lock").expect("reads");
        assert_eq!(
            in_other_case.keys().cloned().collect::<Vec<_>>(),
            vec![ID.to_string()],
            "{spelling}: the same repository in another letter case"
        );
    }
    let other_repository = named_lock("0.2.1").replace("Aquaticats/Monochromatic", "other/repo");
    assert!(
        named_archives(&other_repository, "the lock")
            .expect("reads")
            .is_empty(),
        "a prefix of this repository's style on another repository's tool"
    );
    let no_request = named_lock("0.2.1").replace(
        "\"request\":\"github:Aquaticats/Monochromatic@latest\",",
        "",
    );
    assert!(
        named_archives(&no_request, "the lock")
            .expect("reads")
            .is_empty(),
        "a lock entry without a request names nothing"
    );

    let third_party = r#"{"tools":{"node":{"version":"26.0.0","route":"archive","bins":["node"]},
        "bin":{"version":"1.0.0","route":"archive","bins":["bin"],"options":{"tagPrefix":"other-v"}},
        "cargo:x":{"version":"1.0.0","route":"cargo-binstall","bins":["x"],"options":{"tagPrefix":"monochromatic-x-v"}}}}"#;
    assert!(
        named_archives(third_party, "the lock")
            .expect("reads")
            .is_empty(),
        "no prefix, a foreign prefix and another route name nothing"
    );
    let typescript_format =
        r#"{"tools":{"node":{"request":{"track":"latest"},"version":"26.0.0","route":"archive"}}}"#;
    assert!(
        named_archives(typescript_format, "the lock")
            .expect("reads")
            .is_empty()
    );
    assert!(
        named_archives("not json", "the lock")
            .expect("reads")
            .is_empty()
    );
    assert!(named_archives("{}", "the lock").expect("reads").is_empty());
}

fn versions_present(entries: &[(&str, bool)]) -> BTreeMap<String, Vec<PresentVersion>> {
    let mut map = BTreeMap::new();
    map.insert(
        ID.to_string(),
        entries
            .iter()
            .map(|(version, finished)| {
                return PresentVersion {
                    version: (*version).to_string(),
                    finished: *finished,
                };
            })
            .collect(),
    );
    return map;
}

#[test]
fn the_archive_prune_rule_keeps_the_newest_finished_version_and_never_judges_by_an_unfinished_one()
{
    let removals = plan_archive_prune(&versions_present(&[
        ("0.1.0", true),
        ("0.2.0", true),
        ("0.2.1", true),
    ]));
    assert_eq!(
        removals,
        vec![
            (ID.to_string(), "0.1.0".to_string()),
            (ID.to_string(), "0.2.0".to_string())
        ]
    );
    let installing = plan_archive_prune(&versions_present(&[("0.2.0", true), ("0.3.0", false)]));
    assert_eq!(
        installing,
        Vec::<(String, String)>::new(),
        "0.2.0 is the newest finished, 0.3.0 may be installing"
    );
    let none_finished =
        plan_archive_prune(&versions_present(&[("0.2.0", false), ("0.2.1", false)]));
    assert!(
        none_finished.is_empty(),
        "with no finished version nothing is deleted"
    );
}

/// A prune that cannot repoint an archive's `current` deletes nothing:
/// the link moves to the newest finished version before the older one goes,
/// so a run that stops at the link has never deleted the version the link named.
/// A failure after a removal says what the run has already removed:
/// the report is the only place a person learns what is gone from the tree.
#[test]
fn a_failure_after_the_crate_deletions_names_what_was_removed() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // What: one crate version that the rule removes, with two newer finished versions beside it.
    // Why: the owner's answer keeps the two newest finished versions of a tool, so a crate holding one version keeps
    //  it and the crate step removes nothing before the archive step runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finishInstall(versionDirectory(root, 'fd-find', '1.1.0'), 'fd-find', '1.1.0', ['fd']);
    // for (const newer of ['1000.0.1', '1000.0.2']) finishInstall(versionDirectory(root, 'fd-find', newer), 'fd-find', newer, []);
    // ```
    finish_install(
        &version_directory(&root, "fd-find", "1.1.0"),
        "fd-find",
        "1.1.0",
        &["fd"],
    );
    for newer in ["1000.0.1", "1000.0.2"] {
        finish_install(
            &version_directory(&root, "fd-find", newer),
            "fd-find",
            newer,
            &[],
        );
    }
    for version in ["0.2.0", "0.2.1"] {
        finish_archive(&root, version);
    }
    fs::create_dir(current_link_of(&root, ID).expect("a plain name"))
        .expect("squat the archive link");
    let cargo_entry = "{\"cargo:fd-find\":{\"request\":\"cargo:fd-find@latest\",\"version\":\"1.2.0\",\"route\":\"cargo-binstall\"},";
    let prefix = format!("{{\"tools\":{cargo_entry}");
    let lock = named_lock("0.2.0").replace("{\"tools\":{", &prefix);
    fs::write(rig.scope.root.join("toolchain.lock.json"), lock).expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let error = prune_toolchain(&rig.scope, &rig.runner, &[], false)
        .expect_err("the archive link cannot be written");
    let gone = version_directory(&root, "fd-find", "1.1.0");
    assert!(
        !gone.exists(),
        "the crate version was removed before the archive step: {error}"
    );
    assert!(
        error.message.contains(&gone.display().to_string()),
        "the report names what was removed: {error}"
    );
}

#[test]
fn an_archive_prune_that_cannot_repoint_current_deletes_no_version() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    for version in ["0.2.0", "0.2.1"] {
        finish_archive(&root, version);
    }
    // `current` is a directory here, so the atomic link write cannot land: the prune stops at the repoint.
    fs::create_dir(current_link_of(&root, ID).expect("a plain name")).expect("squat the link");
    fs::write(
        rig.scope.root.join("toolchain.lock.json"),
        named_lock("0.2.0"),
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let pruned = prune_toolchain(&rig.scope, &rig.runner, &[], false);
    let error = pruned.expect_err("the link cannot be written over a directory");
    assert!(
        error.message.contains("current"),
        "the message names the link: {error}"
    );
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .is_dir(),
        "the version `current` named was deleted"
    );
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1")
            .is_dir(),
        "the newest finished version was deleted"
    );
}

#[test]
fn the_prune_command_removes_older_release_archives_a_lock_names_and_leaves_other_archive_tools_alone()
 {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    for version in ["0.2.0", "0.2.1"] {
        finish_archive(&root, version);
    }
    std::os::unix::fs::symlink("0.2.0", current_link_of(&root, ID).expect("a plain name"))
        .expect("a stale current");
    let third_party = root.join("node").join("1.0.0");
    fs::create_dir_all(&third_party).expect("make");
    fs::write(
        rig.scope.root.join("toolchain.lock.json"),
        named_lock("0.2.0"),
    )
    .expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );

    let planned = prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("dry run");
    assert_eq!(
        planned,
        vec![
            tool_directory(&root, ID)
                .expect("a plain name")
                .join("0.2.0")
        ]
    );
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .is_dir(),
        "a dry run deletes nothing"
    );
    assert_eq!(
        running_version_archive(&root, ID).as_deref(),
        Some("0.2.0"),
        "and moves no link"
    );

    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(
        removed,
        vec![
            tool_directory(&root, ID)
                .expect("a plain name")
                .join("0.2.0")
        ]
    );
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1")
            .is_dir()
    );
    assert_eq!(
        running_version_archive(&root, ID).as_deref(),
        Some("0.2.1"),
        "current follows the survivor"
    );
    assert!(
        third_party.is_dir(),
        "a copy of another archive tool whose install did not finish is left alone"
    );

    // The other half of the same rule: a finished copy of a tool no lock names as a release archive is judged by
    // the rule over the version directories at the toolchain root, which keeps the tool's two newest finished
    // versions and removes the one below them.
    let unnamed = Rig::new();
    finish_archive(&unnamed.scope.toolchain_root, "0.1.9");
    finish_archive(&unnamed.scope.toolchain_root, "0.2.0");
    finish_archive(&unnamed.scope.toolchain_root, "0.2.1");
    fs::write(
        unnamed.scope.root.join("toolchain.lock.json"),
        "{\"tools\":{}}",
    )
    .expect("write");
    unnamed.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", unnamed.scope.root.display()),
        0,
    );
    let unnamed_root = unnamed.scope.toolchain_root.clone();
    assert_eq!(
        prune_toolchain(&unnamed.scope, &unnamed.runner, &[], false).expect("pruned"),
        vec![
            tool_directory(&unnamed_root, ID)
                .expect("a plain name")
                .join("0.1.9")
        ],
        "no lock names any copy, so the one the count leaves out goes"
    );
    assert!(
        !tool_directory(&unnamed_root, ID)
            .expect("a plain name")
            .join("0.1.9")
            .is_dir()
    );
    for kept in ["0.2.0", "0.2.1"] {
        assert!(
            tool_directory(&unnamed_root, ID)
                .expect("a plain name")
                .join(kept)
                .is_dir(),
            "the tool's two newest finished copies stay: {kept}"
        );
    }
}

/// The variable that tells this test binary it was started as the stand-in the control below ends.
/// Why:
/// A run of the whole binary must start no stand-in,
/// and a stand-in that started by accident would hide a process of this account and wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_THAT_HIDES_ITS_RECORD = 'MPM_SHADOW_TEST_STAND_IN_THAT_HIDES_ITS_RECORD';
/// ```
const A_STAND_IN_THAT_HIDES_ITS_RECORD: &str = "MPM_SHADOW_TEST_STAND_IN_THAT_HIDES_ITS_RECORD";

/// The name of the stand-in's own case in this binary,
/// which is the one case a started stand-in runs.
/// Why:
/// This binary is the only program a test may start without another dependency,
/// and `--exact` beside `--ignored` runs that one case and nothing else of the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_STAND_INS_OWN_CASE = 'toolchain::published_archive_tests::a_stand_in_that_hides_its_record_waits_to_be_ended';
/// ```
const THE_STAND_INS_OWN_CASE: &str =
    "toolchain::published_archive_tests::a_stand_in_that_hides_its_record_waits_to_be_ended";

/// The wait between two reads of the clock or of the stand-in's own record.
/// Why:
/// Every wait here is on a fact the clock or another process states,
/// so this is how often the test asks again,
/// and the bound each wait has is what ends it.
const THE_WAIT_BETWEEN_TWO_READS: Duration = Duration::from_millis(100);

/// The longest this test waits for a stand-in to hide its own record.
/// Why:
/// A stand-in that never hid its record would prove nothing,
/// so this bound makes the test fail instead of waiting forever.
const THE_STAND_INS_PATIENCE: Duration = Duration::from_secs(30);

/// What:
/// The stand-in the control below starts:
/// a process of this test's own whose record this account may not read,
/// waiting to be ended.
/// Why:
/// A process hides its own record only after its own start,
/// because `execve` puts `PR_SET_DUMPABLE` back,
/// so the stand-in is this binary running one case of its own rather than a second program.
/// Gotcha:
/// `std::thread::park()` may return spuriously,
/// so the wait is a loop and not a single call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env[A_STAND_IN_THAT_HIDES_ITS_RECORD]) return;
/// setParentDeathSignal('SIGKILL');
/// setDumpable(false);
/// while (true) park();
/// ```
#[test]
#[ignore = "a fixture a control starts: it hides its own record and waits to be ended"]
fn a_stand_in_that_hides_its_record_waits_to_be_ended() {
    // What: whether this process was started as the stand-in at all, which only the control's own start states.
    // Why: the suite's own run of this binary must leave no process parked behind it.
    if std::env::var(A_STAND_IN_THAT_HIDES_ITS_RECORD).is_err() {
        return;
    }
    // What: `SIGKILL` from the kernel when the process that started this stand-in ends.
    // Why: a test process killed before its own drop would otherwise leave the stand-in waiting,
    //  and such a process keeps every copy born in or after its start in every later pass of the suite.
    set_parent_process_death_signal(Some(Signal::KILL))
        .expect("the stand-in takes a parent-death signal");
    // What: the process stops every other reader of its `/proc` entries, which is the state the pass judges by two
    //  times.
    // Why: this is the state the control is about, and only the process itself can put itself into it.
    set_dumpable_behavior(DumpableBehavior::NotDumpable)
        .expect("the stand-in hides its own record");
    loop {
        std::thread::park();
    }
}

/// What:
/// One stand-in process of this test's own whose record this account may not read,
/// ended when this value drops.
/// Why:
/// The pass this case drives keeps every copy a process that hides its record may have opened,
/// so the control needs such a process alive while the pass answers,
/// and a value that ends it on every path keeps the control from leaving a process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStandInThatHidesItsRecord {
///   static startedAfter(versionDirectory: string): AStandInThatHidesItsRecord;
///   get pid(): number;
///   [Symbol.dispose](): void;
/// }
/// ```
struct AStandInThatHidesItsRecord {
    /// What:
    /// the process this test started,
    /// which the drop below ends.
    /// Why:
    /// the process number and the end both come from this one record.
    child: Child,
}

/// The methods of `AStandInThatHidesItsRecord`.
impl AStandInThatHidesItsRecord {
    /// What:
    /// Starts one stand-in of `version_directory`,
    /// two whole seconds or more after the second that directory was born in,
    /// and answers once this account's own read of the stand-in's program is refused with `EACCES`.
    /// Why:
    /// Both readings the pass compares are truncated to a whole second
    /// (`THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN`),
    /// so a process that started in the copy's own second keeps the copy,
    /// and a start two whole seconds later places the stand-in certainly after the copy
    /// whatever second a truncated reading lands in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startedAfter(versionDirectory: string) {
    ///   const born = birthSecondOf(versionDirectory);
    ///   while (wallClockSecond() < born + 2 * THE_SECOND) sleep(THE_WAIT_BETWEEN_TWO_READS);
    ///   const child = spawn(process.execPath, ['--exact', THE_STAND_INS_OWN_CASE, '--ignored', '--test-threads=1'], {
    ///     env: { ...process.env, [A_STAND_IN_THAT_HIDES_ITS_RECORD]: 'yes' }, stdio: 'ignore',
    ///   });
    ///   waitUntil(() => theProgramIsRefused(child.pid));
    ///   return new AStandInThatHidesItsRecord(child);
    /// }
    /// ```
    fn started_after(version_directory: &Path) -> AStandInThatHidesItsRecord {
        // What: the whole second the copy was born in, read from the file system's own record of the copy.
        // Why: it is the second the stand-in's own start is placed after.
        let born: i64 = the_birth_second_of(version_directory);
        // What: two whole seconds, one for each of the comparison's two truncated readings.
        // Why: a start that far past the birth's second is certainly not in the birth's own second.
        let apart: i64 = 2 * THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN;
        while the_wall_clock_second() < born + apart {
            std::thread::sleep(THE_WAIT_BETWEEN_TWO_READS);
        }
        // What: this test binary again, running the stand-in's own case, with both of its streams thrown away.
        // Why: the stand-in states nothing this test reads, and a captured harness report of it would only wait.
        let child: Child =
            Command::new(std::env::current_exe().expect("the test binary's own path"))
                .arg("--exact")
                .arg(THE_STAND_INS_OWN_CASE)
                .arg("--ignored")
                .arg("--test-threads=1")
                .env(A_STAND_IN_THAT_HIDES_ITS_RECORD, "yes")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("start the stand-in that hides its record");
        // What: the process number the kernel gave this start, which is the entry the read is made on.
        // Why: a process number the test took from anywhere else would be no process of its own.
        let pid: i32 = i32::try_from(child.id()).expect("a process number fits one");
        let began: Instant = Instant::now();
        while !the_program_is_refused(pid) {
            assert!(
                began.elapsed() < THE_STAND_INS_PATIENCE,
                "the stand-in hid its own record within {THE_STAND_INS_PATIENCE:?}: {pid}"
            );
            std::thread::sleep(THE_WAIT_BETWEEN_TWO_READS);
        }
        // What: the stand-in, whose drop ends the process.
        // Why: every path out of this test, an assertion's panic included, then ends the stand-in.
        return AStandInThatHidesItsRecord {
            child,
        };
    }

    /// What:
    /// the process number of the stand-in,
    /// which the read of its record is made on.
    /// Why:
    /// the control asks the read about this process and about no other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get pid(): number
    /// ```
    fn pid(&self) -> i32 {
        return i32::try_from(self.child.id()).expect("a process number fits one");
    }
}

/// What:
/// what the drop of a stand-in does.
/// Why:
/// the process ends on every path out of the control,
/// and never outlives the test that started it.
impl Drop for AStandInThatHidesItsRecord {
    /// What:
    /// ends the stand-in and waits for it,
    /// so the process is gone when the test returns.
    /// Why:
    /// a signal that is sent and not waited for leaves the process alive beside the next case.
    fn drop(&mut self) {
        // What: `kill` asks the kernel for `SIGKILL`, and its refusal means the process had already ended.
        // Why: the drop must not fail on a stand-in whose own start failed after it was forked.
        let _ended: std::io::Result<()> = self.child.kill();
        // What: `wait` reaps the ended process, so no entry of it is left in this test's own table.
        // Why: an unreaped process stays beside the case that started it.
        let _waited: std::io::Result<ExitStatus> = self.child.wait();
    }
}

/// What:
/// The whole second the wall clock stands in now.
/// Why:
/// It is the unit the copy's own birth is read in,
/// so the wait for the stand-in's start is counted in the same unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wallClockSecond(): number
/// ```
fn the_wall_clock_second() -> i64 {
    // What: the moment this line reads, as a count of whole seconds and nanoseconds since 1970 UTC.
    // Why: the file system reports a birth as that same wall-clock time.
    let now: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock stands after 1970");
    return i64::try_from(now.as_secs()).expect("a wall-clock second fits one");
}

/// What:
/// The whole second the directory at `directory` was born in.
/// Why:
/// It is the moment the pass compares a process's start with,
/// so the control places the stand-in's start past the same reading rather than past a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function birthSecondOf(directory: string): number  // throws when the file system reports no birth
/// ```
fn the_birth_second_of(directory: &Path) -> i64 {
    // What: the facts `statx(2)` reports about the directory, asked for its birth alone.
    // Why: the birth is one field of that record and no other call reports it.
    let found: rustix::fs::Statx = statx(
        rustix::fs::CWD,
        directory,
        AtFlags::empty(),
        StatxFlags::BTIME,
    )
    .expect("the copy's birth is read");
    // What: whether the file system filled the birth field, which its own mask says.
    // Why: a file system without birth times answers the rest of the record and leaves this field empty.
    assert!(
        found.stx_mask & StatxFlags::BTIME.bits() != 0,
        "the file system reports the birth of {}",
        directory.display()
    );
    return found.stx_btime.tv_sec;
}

/// What:
/// Whether this account's own read of the program the process `pid` runs is refused with `EACCES`.
/// Why:
/// That refusal is what makes the pass judge the process by its start,
/// and the control is only a control when the process really is in that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProgramIsRefused(pid: number): boolean
/// ```
fn the_program_is_refused(pid: i32) -> bool {
    // What: the link the kernel keeps to the program this process runs.
    // Why: it is the first of the four reads the pass makes of a process's record.
    let program: PathBuf = PathBuf::from(format!("/proc/{pid}/exe"));
    return match std::fs::read_link(&program) {
        // What: the program, which this account may read, so the process hides nothing.
        // Why: a readable record leaves the stand-in no different from every other process.
        Ok(_target) => false,
        // What: the kernel's own refusal, compared with the number `EACCES` names.
        // Why: `EPERM` and `ENOENT` are different answers, and only `EACCES` is a hidden record.
        Err(error) => error.raw_os_error() == Some(Errno::ACCESS.raw_os_error()),
    };
}

/// The release-archive tool at `version`,
/// but of another repository that tags its releases with this repository's style of prefix.
fn other_repository_tool(
    rig: &Rig,
    version: &str,
) -> LockedTool {
    let mut tool = release_tool(rig, version);
    tool.declaration.request =
        Request::parse("github:other-owner/other-repo@latest").expect("parses");
    return tool;
}

/// What:
/// A tool of another repository that tags its releases with this repository's style of prefix:
/// its two newest finished versions stay,
/// the third and older one goes,
/// and no warning names the tool.
/// Why:
/// The pass that removes the third copy keeps every copy a process that hides its record may have opened,
/// so read from this machine's own table its verdict is whatever this account happens to be running.
/// On 2026-12-06 a whole-suite run stopped at this case
/// (the merge commit `2d862482e0` records it passing alone and in every later whole run,
/// which is the reading `AGENTS.md` rule `SUF` refuses),
/// and the cause was this case's own body and not the host.
/// The process-table answer this case judges by is named below,
/// so the verdict turns on the case's own state.
#[test]
fn a_tool_of_another_repository_with_this_repositorys_style_of_prefix_keeps_its_versions_and_is_never_warned_about()
 {
    // What: the process-table answer this case's prune judges by, armed for this test thread until the case returns.
    // Why: `keeps` then answers `false` for every copy without reading this machine's table or a copy's birth,
    //  which is what the five controls of the process rule already do;
    //  the case's verdict is its own state and no longer whichever processes this account happens to be running.
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.0", "0.2.1"]);
    let root = rig.scope.toolchain_root.clone();
    let old_lock = Lock {
        tools: vec![other_repository_tool(&rig, "0.2.0")],
    };
    let new_lock = Lock {
        tools: vec![other_repository_tool(&rig, "0.2.1")],
    };

    sync_tools(&context_of(&rig, &rig.scope, &old_lock), None);
    let report = sync_tools(&context_of(&rig, &rig.scope, &new_lock), None);
    assert_eq!(report.installed, vec![ID.to_string()], "{report:?}");
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .is_dir(),
        "installing 0.2.1 removes no older version"
    );
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1")
            .is_dir()
    );
    assert_eq!(
        running_version_archive(&root, ID),
        None,
        "no current link is made for it"
    );

    // A newer install does not satisfy an older pin as drift-free, and no warning names the tool.
    let behind = observe_all(&context_of(&rig, &rig.scope, &old_lock), &old_lock.tools)
        .expect("the observer answers");
    assert_eq!(
        behind[0].observed.as_deref(),
        Some("0.2.0"),
        "the locked version's own directory is what is read"
    );
    let warnings = older_lock_warnings(&rig.scope, &old_lock.tools, Some(OsFamily::Linux));
    assert!(warnings.is_empty(), "{warnings:?}");

    // A third, older version, which is the one copy the count leaves out of a tool that is not this repository's.
    // What: the version directory the pass below is expected to remove, named once so the stand-in's start is placed
    //  after that very directory's own second.
    // Why: the copy is the subject of both the fixture and the assertion.
    let copy: PathBuf = tool_directory(&root, ID)
        .expect("a plain name")
        .join("0.1.9");
    finish_archive(&root, "0.1.9");
    // What: a process of this test's own whose record this account may not read, started certainly after the
    //  second the copy was born in.
    // Why: that is the state a real read of this account's table keeps the copy for,
    //  so the case carries the sharing it was stopped by and proves the answer it names is what it judges by.
    let stand_in = AStandInThatHidesItsRecord::started_after(&copy);
    // The cleanup reads it as a third-party archive: the copy the count leaves out goes, while the newest-only rule
    // of this repository's own releases is not inherited.
    let named = named_lock("0.2.1").replace("Aquaticats/Monochromatic", "other-owner/other-repo");
    fs::write(rig.scope.root.join("toolchain.lock.json"), named).expect("write");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    assert_eq!(
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned"),
        vec![
            tool_directory(&root, ID)
                .expect("a plain name")
                .join("0.1.9")
        ],
        "the copy the count leaves out goes, and the tool's two newest finished copies stay"
    );
    // What: whether the stand-in was still alive and unreadable when the pass answered over it.
    // Why: a pass that read this machine's table would have kept the copy for this very process,
    //  so this line states the state the answer it named overrode.
    assert!(
        the_program_is_refused(stand_in.pid()),
        "the stand-in lived through the pass"
    );
    assert!(
        !tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.1.9")
            .is_dir()
    );
    for kept in ["0.2.0", "0.2.1"] {
        assert!(
            tool_directory(&root, ID)
                .expect("a plain name")
                .join(kept)
                .is_dir(),
            "a tool of another repository keeps its two newest finished versions: {kept}"
        );
    }
}

#[test]
fn a_tool_whose_request_spells_this_repository_in_another_case_is_kept_newest_only() {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.0", "0.2.1"]);
    let root = rig.scope.toolchain_root.clone();
    let respelled = |version: &str| {
        let mut tool = release_tool(&rig, version);
        tool.declaration.request =
            Request::parse("github:aquaticats/monochromatic@latest").expect("parses");
        return Lock {
            tools: vec![tool],
        };
    };
    let old_lock = respelled("0.2.0");
    let new_lock = respelled("0.2.1");
    sync_tools(&context_of(&rig, &rig.scope, &old_lock), None);
    let report = sync_tools(&context_of(&rig, &rig.scope, &new_lock), None);
    assert_eq!(report.installed, vec![ID.to_string()], "{report:?}");
    assert!(
        !tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .exists(),
        "installing 0.2.1 removed 0.2.0"
    );
    assert_eq!(running_version_archive(&root, ID).as_deref(), Some("0.2.1"));

    // A tree pinning the older version is warned, as for the exact spelling.
    let warnings = older_lock_warnings(&rig.scope, &old_lock.tools, Some(OsFamily::Linux));
    assert_eq!(
        warnings,
        vec![older_lock_message(
            ID,
            "0.2.0",
            "0.2.1",
            &rig.scope.lock_file
        )]
    );
}

/// Two pre-releases of one version whose numbers differ in length:
/// `.10` is newer than `.9` by semver.
const EARLIER_ALPHA: &str = "0.2.2-alpha.9";

/// The newer pre-release of the same version as `EARLIER_ALPHA`.
const LATER_ALPHA: &str = "0.2.2-alpha.10";

#[test]
fn the_newest_archive_and_the_removal_of_older_ones_read_a_longer_alpha_number_as_the_newer_one() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    for version in [EARLIER_ALPHA, LATER_ALPHA] {
        finish_archive(&root, version);
    }
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some(LATER_ALPHA)
    );
    let removed = super::published_archive::remove_older_archives(&root, ID, BIN).expect("removed");
    assert_eq!(removed.len(), 1, "{removed:?}");
    assert!(removed[0].ends_with(EARLIER_ALPHA), "{removed:?}");
}

#[test]
fn the_archive_prune_rule_keeps_the_longer_alpha_number() {
    let removals = plan_archive_prune(&versions_present(&[
        (EARLIER_ALPHA, true),
        (LATER_ALPHA, true),
    ]));
    assert_eq!(removals, vec![(ID.to_string(), EARLIER_ALPHA.to_string())]);
}
