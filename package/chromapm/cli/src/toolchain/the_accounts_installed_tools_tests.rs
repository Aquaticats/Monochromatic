//! What:
//! The controls of reusing tools the account already has in its default toolchain store
//! when a scope's data folder is empty or wrong.
//! Why:
//! A frozen install into another data folder must start the account's complete locked tools read-only
//! and install only what the account lacks into the data folder it was given.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-accounts-installed-tools.test.ts
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::archive_staging::write_complete_marker;
use super::cargo_installs::{
    point_current_at_newest,
    version_directory,
};
use super::context::Context;
use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::{
    fake_binstall,
    finish_install,
};
use super::launcher::{
    LaunchRecord,
    parse_record,
    record_path,
};
use super::layout::tool_install_dir;
use super::lock::Lock;
use super::model::LockedTool;
use super::scope::{
    EnvMap,
    Scope,
    repo_scope,
};
use super::sync::sync_tools;
use super::the_accounts_installed_tools::{
    counting_account_folder_reads,
    using_account_home,
};
use super::the_programs_a_finished_install_recorded::write_the_programs_the_install_placed;

/// The digest a test writes into a completion marker.
const A_TEST_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// What:
/// The toolchain store the account's home holds.
/// Why:
/// Both scopes derive this folder from the home's `.local/share`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountToolchainRoot = (home: string): string => join(home, '.local/share/monochromatic-dev/toolchain');
/// ```
fn account_root_of(account_home: &Path) -> PathBuf {
    return account_home
        .join(".local")
        .join("share")
        .join("monochromatic-dev")
        .join("toolchain");
}

/// What:
/// A lock holding only the named sample tools.
/// Why:
/// Each control needs only the rows whose reuse or fetch it counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockOf = (rig: Rig, ids: string[]): Lock => ({ tools: ids.map((id) => rig.tool(id)) });
/// ```
fn lock_of(
    rig: &Rig,
    ids: &[&str],
) -> Lock {
    let mut tools: Vec<LockedTool> = Vec::new();
    for id in ids {
        tools.push(rig.tool(id));
    }
    return Lock {
        tools,
    };
}

/// A repository scope on disk for the rig's own empty home.
fn scope_with_account(
    rig: &Rig,
    _account_home: &Path,
) -> (EnvMap, Scope) {
    let env: EnvMap = rig.env.clone();
    let scope: Scope = repo_scope(&rig.scope.root, &env).expect("a repository scope");
    return (env, scope);
}

/// A context for one scope,
/// env and lock on the rig's fakes.
fn context_of<'a>(
    rig: &'a Rig,
    scope: &'a Scope,
    env: &'a EnvMap,
    lock: &'a Lock,
) -> Context<'a> {
    return Context {
        scope,
        env,
        runner: &rig.runner,
        http: &rig.http,
        host: &rig.host,
        tools: &lock.tools,
    };
}

/// Finishes a third-party archive version in `root`:
/// an executable program below the version directory,
/// the programs record and the completion marker.
fn finish_third_party_archive(
    root: &Path,
    id: &str,
    version: &str,
    bin: &str,
) {
    let directory: PathBuf =
        tool_install_dir(root, id, version).expect("a plain version directory");
    write_executable(&directory.join("release-folder").join(bin));
    write_the_programs_the_install_placed(&directory, &[bin.to_string()])
        .expect("write the programs record");
    write_complete_marker(&directory, id, version, A_TEST_SHA256).expect("write the marker");
}

/// One entry of a disposable account tree.
#[derive(Debug, Eq, PartialEq)]
enum TreeEntry {
    Dir,
    File(Vec<u8>),
    Link(PathBuf),
}

/// Every entry under `root`,
/// by relative path,
/// so any write,
/// move or removal in the account tree fails a control.
fn tree_of(root: &Path) -> BTreeMap<PathBuf, TreeEntry> {
    let mut entries: BTreeMap<PathBuf, TreeEntry> = BTreeMap::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let listing: fs::ReadDir = match fs::read_dir(&directory) {
            Ok(found) => found,
            Err(_) => continue,
        };
        for entry in listing.flatten() {
            let path: PathBuf = entry.path();
            let relative: PathBuf = path
                .strip_prefix(root)
                .expect("an entry below the root")
                .to_path_buf();
            let metadata: fs::Metadata = fs::symlink_metadata(&path).expect("metadata");
            if metadata.file_type().is_symlink() {
                entries.insert(
                    relative,
                    TreeEntry::Link(fs::read_link(&path).expect("a link target")),
                );
            } else if metadata.is_dir() {
                entries.insert(relative, TreeEntry::Dir);
                pending.push(path);
            } else {
                entries.insert(
                    relative,
                    TreeEntry::File(fs::read(&path).expect("file bytes")),
                );
            }
        }
    }
    return entries;
}

/// The URL the sample lock's artifact row gives a tool.
fn artifact_url(tool: &LockedTool) -> String {
    for (platform, artifact) in &tool.artifacts {
        if platform == "linux-x64" {
            return artifact.url.clone();
        }
    }
    panic!(
        "the sample lock holds a linux-x64 artifact for {}",
        tool.declaration.id
    );
}

/// Makes the account's finished cargo:monochromatic-chromapm copy ready to reuse.
fn finish_the_accounts_chromapm(account_root: &Path) {
    finish_install(
        &version_directory(account_root, "monochromatic-chromapm", "1.2.3"),
        "monochromatic-chromapm",
        "1.2.3",
        &["chromapm"],
    );
    point_current_at_newest(account_root, "monochromatic-chromapm")
        .expect("point the account copy's current link");
}

#[test]
fn a_frozen_install_with_an_empty_data_folder_reuses_the_accounts_tools_and_downloads_nothing() {
    let rig: Rig = Rig::new();
    let account_home: PathBuf = rig._directory.path().join("account-home");
    let account_root: PathBuf = account_root_of(&account_home);
    let lock: Lock = lock_of(
        &rig,
        &["node", "cargo:fd-find", "cargo:monochromatic-chromapm"],
    );
    finish_third_party_archive(&account_root, "node", "1.2.3", "node");
    finish_install(
        &version_directory(&account_root, "fd-find", "1.2.3"),
        "fd-find",
        "1.2.3",
        &["fd"],
    );
    finish_the_accounts_chromapm(&account_root);
    let account_before: BTreeMap<PathBuf, TreeEntry> = tree_of(&account_home);
    let (env, scope): (EnvMap, Scope) = scope_with_account(&rig, &account_home);
    assert_ne!(
        scope.toolchain_root, account_root,
        "the fixture data folder differs from the account's default store"
    );
    let ctx: Context = context_of(&rig, &scope, &env, &lock);
    let report = using_account_home(&account_home, || return sync_tools(&ctx, None));
    assert!(
        report.installed.is_empty() && report.failed.is_empty(),
        "nothing was installed anew: {report:?}"
    );
    assert!(
        rig.http.requests().is_empty(),
        "no download was asked for: {:?}",
        rig.http.requests()
    );
    assert!(
        rig.runner
            .lines()
            .iter()
            .all(|line| return !line.starts_with("tar ") && !line.starts_with("cargo binstall")),
        "no installer ran: {:?}",
        rig.runner.lines()
    );
    assert_eq!(
        tree_of(&account_home),
        account_before,
        "nothing of the account's default folders was written, moved or deleted"
    );
    let node_link: PathBuf = scope.exposure_dir.join("node");
    let node_target: PathBuf = fs::read_link(&node_link).expect("the node link");
    assert!(
        node_target.starts_with(&account_root),
        "the node link points at the account's copy: {}",
        node_target.display()
    );
    let fd_target: PathBuf = fs::read_link(scope.exposure_dir.join("fd")).expect("the fd link");
    assert!(
        fd_target.starts_with(&account_root),
        "the fd link points at the account's copy: {}",
        fd_target.display()
    );
    let launcher: PathBuf = scope.launcher_dir.join("chromapm");
    let record: LaunchRecord =
        parse_record(&fs::read_to_string(record_path(&launcher)).expect("the launcher record"))
            .expect("a launch record");
    assert!(
        record.real.starts_with(&account_root),
        "the launcher names the account's copy: {}",
        record.real.display()
    );
    let alternate: PathBuf = scope
        .root
        .join(".cache")
        .join("fixture-alias-bin")
        .join("alternate-tool");
    assert_eq!(
        fs::read_link(&alternate).expect("the postinstall link"),
        launcher,
        "the postinstall link points at this tree's launcher"
    );
    assert!(
        !scope.toolchain_root.join("node").exists(),
        "the account's tool is not copied into the data folder"
    );
}

#[test]
fn a_version_directory_without_the_completion_marker_is_fetched_not_reused() {
    let rig: Rig = Rig::new();
    let account_home: PathBuf = rig._directory.path().join("account-home");
    let account_root: PathBuf = account_root_of(&account_home);
    finish_third_party_archive(&account_root, "node", "1.2.3", "node");
    let unmarked: PathBuf = tool_install_dir(&account_root, "uv", "1.2.3").expect("a version path");
    write_executable(&unmarked.join("release-folder").join("uv"));
    let lock: Lock = lock_of(&rig, &["node", "uv"]);
    let (env, scope): (EnvMap, Scope) = scope_with_account(&rig, &account_home);
    let ctx: Context = context_of(&rig, &scope, &env, &lock);
    let report = using_account_home(&account_home, || return sync_tools(&ctx, None));
    let uv_url: String = artifact_url(lock.tool("uv").expect("uv"));
    assert_eq!(
        rig.http.requests(),
        vec![uv_url],
        "only the unmarked tool is fetched, the marked account copy is reused: {report:?}"
    );
    assert!(
        report.unchanged.iter().any(|id| return id == "node"),
        "the marked account copy counted as present: {report:?}"
    );
}

#[test]
fn a_broken_account_tool_counts_as_absent_and_is_fetched() {
    let rig: Rig = Rig::new();
    let account_home: PathBuf = rig._directory.path().join("account-home");
    let account_root: PathBuf = account_root_of(&account_home);
    finish_third_party_archive(&account_root, "node", "1.2.3", "node");
    finish_third_party_archive(&account_root, "uv", "1.2.3", "uv");
    let uv_directory: PathBuf =
        tool_install_dir(&account_root, "uv", "1.2.3").expect("a version path");
    fs::remove_file(uv_directory.join("release-folder").join("uv"))
        .expect("remove the recorded program");
    let lock: Lock = lock_of(&rig, &["node", "uv"]);
    let (env, scope): (EnvMap, Scope) = scope_with_account(&rig, &account_home);
    let ctx: Context = context_of(&rig, &scope, &env, &lock);
    let report = using_account_home(&account_home, || return sync_tools(&ctx, None));
    let uv_url: String = artifact_url(lock.tool("uv").expect("uv"));
    assert_eq!(
        rig.http.requests(),
        vec![uv_url],
        "the broken account copy is fetched, the whole one is reused: {report:?}"
    );
    assert!(
        report.unchanged.iter().any(|id| return id == "node"),
        "the whole account copy counted as present: {report:?}"
    );
}

#[test]
fn one_tool_there_and_one_missing_fetches_only_the_missing_one() {
    let rig: Rig = Rig::new();
    let account_home: PathBuf = rig._directory.path().join("account-home");
    let account_root: PathBuf = account_root_of(&account_home);
    finish_third_party_archive(&account_root, "node", "1.2.3", "node");
    rig.runner.on("cargo binstall", fake_binstall(&["fd"]));
    let lock: Lock = lock_of(&rig, &["node", "cargo:fd-find"]);
    let (env, scope): (EnvMap, Scope) = scope_with_account(&rig, &account_home);
    let ctx: Context = context_of(&rig, &scope, &env, &lock);
    let report = using_account_home(&account_home, || return sync_tools(&ctx, None));
    assert_eq!(
        report.installed,
        vec!["cargo:fd-find".to_string()],
        "only the missing tool is installed: {report:?}"
    );
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(rig.http.requests().is_empty(), "nothing was downloaded");
    let installer_lines: Vec<String> = rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return line.starts_with("cargo binstall"))
        .collect();
    assert_eq!(
        installer_lines.len(),
        1,
        "only the missing tool's installer ran: {installer_lines:?}"
    );
    let fd_in_store: PathBuf = version_directory(&scope.toolchain_root, "fd-find", "1.2.3")
        .join("bin")
        .join("fd");
    assert!(
        fd_in_store.is_file(),
        "the missing tool landed in the data folder"
    );
    let node_target: PathBuf =
        fs::read_link(scope.exposure_dir.join("node")).expect("the node link");
    assert!(
        node_target.starts_with(&account_root),
        "the reused node starts from the account's copy: {}",
        node_target.display()
    );
    let fd_target: PathBuf = fs::read_link(scope.exposure_dir.join("fd")).expect("the fd link");
    assert!(
        fd_target.starts_with(&scope.toolchain_root),
        "the fetched fd starts from the data folder: {}",
        fd_target.display()
    );
}

#[test]
fn a_launcher_whose_account_copy_was_pruned_names_the_accounts_cleanup_and_the_repair() {
    let rig: Rig = Rig::new();
    let account_home: PathBuf = rig._directory.path().join("account-home");
    let account_root: PathBuf = account_root_of(&account_home);
    finish_the_accounts_chromapm(&account_root);
    let lock: Lock = lock_of(&rig, &["cargo:monochromatic-chromapm"]);
    let (env, scope): (EnvMap, Scope) = scope_with_account(&rig, &account_home);
    let ctx: Context = context_of(&rig, &scope, &env, &lock);
    let report = using_account_home(&account_home, || return sync_tools(&ctx, None));
    assert!(report.failed.is_empty(), "{report:?}");
    let launcher: PathBuf = scope.launcher_dir.join("chromapm");
    let record: LaunchRecord =
        parse_record(&fs::read_to_string(record_path(&launcher)).expect("the record"))
            .expect("a record");
    fs::remove_dir_all(version_directory(
        &account_root,
        "monochromatic-chromapm",
        "1.2.3",
    ))
    .expect("the account cleanup removes the version");
    let advice: String = super::launcher_current_link::missing_program_advice(
        super::launcher_current_link::MissingProgram {
            tool_id: &record.tool_id,
            scope: record.scope,
            lock_file: &record.lock_file,
            real: &record.real,
            lock_text: None,
        },
    );
    assert!(
        advice.contains("account's default toolchain folder") && advice.contains("cleanup"),
        "the advice names the account's cleanup as what can remove that copy: {advice}"
    );
    assert!(
        advice.contains("chromapm install"),
        "the advice names the repair: {advice}"
    );
}

#[test]
fn an_ordinary_data_folder_starts_no_extra_program() {
    let with_account: Rig = Rig::new();
    let ordinary_home: PathBuf = with_account.scope.home.clone();
    let lock: Lock = lock_of(&with_account, &["rust"]);
    let (env, scope): (EnvMap, Scope) = scope_with_account(&with_account, &ordinary_home);
    assert_eq!(
        scope.toolchain_root,
        account_root_of(&ordinary_home),
        "the ordinary data folder is the account's default store"
    );
    let ctx: Context = context_of(&with_account, &scope, &env, &lock);
    let (_report, account_reads) = using_account_home(&ordinary_home, || {
        return counting_account_folder_reads(|| return sync_tools(&ctx, None));
    });
    let ordinary_lines: Vec<String> = with_account.runner.lines();
    assert_eq!(
        account_reads, 0,
        "the ordinary data folder reads no account toolchain folder"
    );

    let control: Rig = Rig::new();
    let control_lock: Lock = lock_of(&control, &["rust"]);
    let control_env: EnvMap = control.env.clone();
    let control_scope: Scope = repo_scope(&control.scope.root, &control_env).expect("a scope");
    let control_ctx: Context = context_of(&control, &control_scope, &control_env, &control_lock);
    let _control_report = sync_tools(&control_ctx, None);
    let control_lines: Vec<String> = control.runner.lines();
    let ordinary_programs: Vec<String> = ordinary_lines
        .iter()
        .map(|line| return line.split(' ').next().unwrap_or("").to_string())
        .collect();
    let control_programs: Vec<String> = control_lines
        .iter()
        .map(|line| return line.split(' ').next().unwrap_or("").to_string())
        .collect();
    assert_eq!(
        ordinary_programs, control_programs,
        "the ordinary data folder starts the same programs as a run with no account lookup"
    );
}
