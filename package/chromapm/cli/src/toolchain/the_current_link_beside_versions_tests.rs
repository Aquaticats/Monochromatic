//! What:
//! The controls of the `current` link that stands beside the versions of a tool whose row declares a variable naming
//! its folder:
//! an install makes it,
//! an older lock never moves it back,
//! a foreign entry stays with one warning line,
//! and `store prune` keeps the version it names and leaves no link that leads nowhere.
//! Why:
//! The link is the stable name an account's environment variables point at,
//! so it must exist after an install,
//! move only after the new version is complete,
//! and never outlive the version it names.
//! Each control runs against the fake runner and fake network in a disposable home.

/// Imports the global file system operations.
use std::fs;
/// Imports the owned path type.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the synchronization types the unpacking observation shares with the test.
use std::sync::{
    Arc,
    Mutex,
};

/// Imports the marker writer of a finished copy.
use super::archive_staging::write_complete_marker;
/// Imports the context a sync reads.
use super::context::Context;
/// Imports the fake runner,
/// fake network,
/// rig and executable writer.
use super::fakes::{
    Rig,
    write_executable,
};
/// Imports the digest a test marker records.
use super::fixtures::SAMPLE_SHA256;
/// Imports the SHA-256 helper.
use super::hash::sha256_hex;
/// Imports the lock shape a sync is given.
use super::lock::Lock;
/// Imports the model types a fixture lock row needs.
use super::model::{
    Artifact,
    LockedTool,
    Request,
    Route,
};
/// Imports the prune entry point and the empty process-table answer.
use super::prune_cargo::{
    a_scan_that_holds_nothing,
    prune_toolchain,
    read_the_table_as,
};
/// Imports the scope type a context borrows.
use super::scope::Scope;
/// Imports the sync entry point.
use super::sync::sync_tools;

/// The id of the java fixture tool.
const JAVA_ID: &str = "java";
/// The id of the android fixture tool.
const ANDROID_ID: &str = "android-sdk";
/// The name of the link that names the installed version.
const CURRENT: &str = "current";

/// What:
/// The directory of one fixture version.
/// Why:
/// The tests state where a version lives themselves,
/// so they prove the layout rather than agreeing with a helper that builds the same path.
fn version_dir(
    root: &Path,
    id: &str,
    version: &str,
) -> PathBuf {
    return root.join(id).join(version);
}

/// What:
/// A context for one fixture lock in one scope.
/// Why:
/// Every control gives the sync only the lock rows it builds.
fn context_of<'a>(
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

/// What:
/// A lock holding exactly `tools`.
/// Why:
/// A fixture with one row keeps a sync's failures and installed list about that row alone.
fn lock_of(tools: Vec<LockedTool>) -> Lock {
    return Lock {
        tools,
    };
}

/// What:
/// A `java` archive row at `version` whose variable names its own folder,
/// with the archive bytes the fake network serves.
/// Why:
/// This is the shape of the repository's java row:
/// an archive whose `JAVA_HOME` names `<toolchain root>/java/<version>`.
fn java_tool(
    rig: &Rig,
    version: &str,
) -> (LockedTool, Vec<u8>) {
    let mut tool: LockedTool = rig.tool("node");
    tool.declaration.id = JAVA_ID.to_string();
    tool.declaration.request =
        Request::parse(&format!("github:example/java@{version}")).expect("parses");
    tool.declaration.route = Route::Archive;
    tool.declaration.bins = vec!["java".to_string(), "jar".to_string()];
    tool.declaration.env = vec![("JAVA_HOME".to_string(), format!("java/{version}"))];
    tool.declaration.options = Default::default();
    tool.version = version.to_string();
    let body: Vec<u8> = format!("java archive {version}").into_bytes();
    tool.artifacts = vec![(
        rig.host.platform.clone(),
        Artifact {
            url: format!("https://example.invalid/java-{version}.tar.gz"),
            sha256: sha256_hex(&body),
        },
    )];
    return (tool, body);
}

/// What:
/// The directory argument `tar --extract` was given.
/// Why:
/// The fake unpacking writes its fixture files there.
fn tar_directory(request: &super::runner::RunRequest) -> PathBuf {
    let position: usize = request
        .args
        .iter()
        .position(|argument| return argument == "--directory")
        .expect("a directory");
    return PathBuf::from(&request.args[position + 1]);
}

/// What:
/// Makes the fake unpacking of `version` leave the JDK folder a real Adoptium archive leaves.
/// Why:
/// The link must point at the JDK home inside the version directory,
/// which is what the environment declaration also names.
fn serve_java_archive(
    rig: &Rig,
    version: &str,
    body: &[u8],
) {
    rig.http.serve(
        &format!("https://example.invalid/java-{version}.tar.gz"),
        body,
    );
    let version_owned: String = version.to_string();
    rig.runner.on(
        "tar --extract",
        Box::new(move |request| {
            let directory: PathBuf = tar_directory(request);
            let home: PathBuf = directory.join(format!("jdk-{version_owned}"));
            write_executable(&home.join("bin").join("java"));
            write_executable(&home.join("bin").join("jar"));
        }),
    );
}

/// What:
/// Finishes a `java` version by hand with the layout and marker an install leaves.
/// Why:
/// The downgrade and pruning controls start from installed versions and need no download.
fn finish_java_copy(
    root: &Path,
    version: &str,
) -> PathBuf {
    let directory: PathBuf = version_dir(root, JAVA_ID, version);
    let home: PathBuf = directory.join(format!("jdk-{version}"));
    write_executable(&home.join("bin").join("java"));
    write_complete_marker(&directory, JAVA_ID, version, SAMPLE_SHA256)
        .expect("write the completion marker");
    return directory;
}

/// What:
/// Finishes an `android-sdk` version by hand with the folders a real SDK version holds.
/// Why:
/// The SDK root itself is the link target,
/// and two child directories keep the version directory from being mistaken for one unpacked folder.
fn finish_android_copy(
    root: &Path,
    version: &str,
) -> PathBuf {
    let directory: PathBuf = version_dir(root, ANDROID_ID, version);
    write_executable(
        &directory
            .join("cmdline-tools")
            .join(version)
            .join("bin")
            .join("android"),
    );
    write_executable(&directory.join("platform-tools").join("adb"));
    write_complete_marker(&directory, ANDROID_ID, version, SAMPLE_SHA256)
        .expect("write the completion marker");
    return directory;
}

/// What:
/// The declaration text of the repository's tool environment.
/// Why:
/// The declaration must keep the version path it always wrote,
/// not the stable link.
fn declared_environment(rig: &Rig) -> std::collections::BTreeMap<String, String> {
    let text: String = fs::read_to_string(rig.scope.root.join(".cache/chromapm.env.json"))
        .expect("the declaration exists");
    return serde_json::from_str(&text).expect("the declaration is a JSON object");
}

/// What:
/// Makes the fake `git worktree list` answer name the fixture worktree alone.
/// Why:
/// The prune reads every listed worktree's lock,
/// and a control names only the lock it wrote.
fn list_the_worktree(rig: &Rig) {
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
}

/// What:
/// Writes a lock with one row naming `id`,
/// `route`,
/// `version` and `bins`.
/// Why:
/// The prune judges a tool folder by the locks it reads,
/// so a control writes the exact rows it means.
fn write_lock_naming(
    rig: &Rig,
    id: &str,
    route: &str,
    version: &str,
    bins: &[&str],
) {
    let mut declared: Vec<String> = Vec::new();
    for bin in bins {
        declared.push(format!("\"{bin}\""));
    }
    let text: String = format!(
        "{{\"tools\":{{\"{id}\":{{\"request\":\"{id}@latest\",\"route\":\"{route}\",\"version\":\"{version}\",\"bins\":[{}]}}}}}}",
        declared.join(",")
    );
    fs::write(rig.scope.root.join("chromapm.lock.json"), text).expect("write the scope's lock");
}

#[test]
fn install_leaves_a_current_link_that_leads_to_the_locked_version_and_the_declaration_keeps_the_version()
 {
    let rig = Rig::new();
    let version = "21.0.13";
    let (tool, body) = java_tool(&rig, version);
    serve_java_archive(&rig, version, &body);
    let lock: Lock = lock_of(vec![tool]);
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(report.installed, vec![JAVA_ID.to_string()], "{report:?}");
    let root: PathBuf = rig.scope.toolchain_root.clone();
    let link: PathBuf = root.join(JAVA_ID).join(CURRENT);
    let target: PathBuf = fs::read_link(&link).expect("the current link exists");
    assert_eq!(
        target,
        PathBuf::from(format!("{version}/jdk-{version}")),
        "the link leads to the version's home inside the locked version directory"
    );
    assert!(
        link.join("bin").join("java").is_file(),
        "the link resolves to the installed JDK"
    );
    let declared: std::collections::BTreeMap<String, String> = declared_environment(&rig);
    let expected_home: PathBuf = root
        .join(JAVA_ID)
        .join(version)
        .join(format!("jdk-{version}"));
    assert_eq!(
        declared.get("JAVA_HOME"),
        Some(&expected_home.to_string_lossy().to_string()),
        "the declaration keeps the version path, not the link"
    );
    assert_ne!(
        declared.get("JAVA_HOME").map(String::as_str),
        Some(link.to_string_lossy().as_ref()),
        "the declaration does not name the link"
    );
}

#[test]
fn an_install_moves_current_only_after_the_new_version_is_complete() {
    let rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    finish_java_copy(&root, "1.0.0");
    let link: PathBuf = root.join(JAVA_ID).join(CURRENT);
    std::os::unix::fs::symlink("1.0.0/jdk-1.0.0", &link).expect("the old link is there");
    let seen_during_unpacking: Arc<Mutex<Option<PathBuf>>> = Arc::new(Mutex::new(None));
    let seen_for_effect: Arc<Mutex<Option<PathBuf>>> = Arc::clone(&seen_during_unpacking);
    let link_for_effect: PathBuf = link.clone();
    rig.runner.on(
        "tar --extract",
        Box::new(move |request| {
            let during: PathBuf =
                fs::read_link(&link_for_effect).expect("the old link is still there");
            *seen_for_effect.lock().expect("the lock") = Some(during);
            let directory: PathBuf = tar_directory(request);
            let home: PathBuf = directory.join("jdk-2.0.0");
            write_executable(&home.join("bin").join("java"));
            write_executable(&home.join("bin").join("jar"));
        }),
    );
    let version = "2.0.0";
    let (tool, body) = java_tool(&rig, version);
    rig.http
        .serve("https://example.invalid/java-2.0.0.tar.gz", &body);
    let lock: Lock = lock_of(vec![tool]);
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(report.installed, vec![JAVA_ID.to_string()], "{report:?}");
    assert_eq!(
        *seen_during_unpacking.lock().expect("the lock"),
        Some(PathBuf::from("1.0.0/jdk-1.0.0")),
        "the link still names the old version while the new one is unpacked"
    );
    assert_eq!(
        fs::read_link(&link).expect("the new link"),
        PathBuf::from("2.0.0/jdk-2.0.0"),
        "the link moves to the new version after its install finished"
    );
    assert!(link.join("bin").join("java").is_file(), "the link resolves");
}

#[test]
fn an_older_lock_never_moves_current_back_unless_the_newer_version_is_gone() {
    let rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    // A third version stands the whole time,
    // so the link is mended also when the locked version is not the only one left.
    finish_java_copy(&root, "0.9.0");
    finish_java_copy(&root, "1.0.0");
    let newer: PathBuf = finish_java_copy(&root, "2.0.0");
    let link: PathBuf = root.join(JAVA_ID).join(CURRENT);
    std::os::unix::fs::symlink("2.0.0/jdk-2.0.0", &link).expect("the newer link is there");
    let (older_tool, _body) = java_tool(&rig, "1.0.0");
    let lock: Lock = lock_of(vec![older_tool]);
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(
        fs::read_link(&link).expect("the link is still there"),
        PathBuf::from("2.0.0/jdk-2.0.0"),
        "a checkout with an older lock does not move the link back"
    );
    fs::remove_dir_all(&newer).expect("remove the newer version by hand");
    let after_the_newer_went = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert!(
        after_the_newer_went.failed.is_empty(),
        "{after_the_newer_went:?}"
    );
    assert_eq!(
        fs::read_link(&link).expect("the link moved to a version that is there"),
        PathBuf::from("1.0.0/jdk-1.0.0"),
        "a link that leads nowhere is moved to the locked version, also beside other versions"
    );
    assert!(link.join("bin").join("java").is_file(), "the link resolves");
}

#[test]
fn a_foreign_current_folder_or_file_stays_with_one_warning_line() {
    for is_folder in [true, false] {
        let rig = Rig::new();
        let root: PathBuf = rig.scope.toolchain_root.clone();
        finish_java_copy(&root, "1.0.0");
        let path: PathBuf = root.join(JAVA_ID).join(CURRENT);
        fs::create_dir_all(&path).expect("make the tool directory");
        if is_folder {
            fs::write(path.join("mine"), "a person's folder").expect("write inside the folder");
        } else {
            fs::remove_dir(&path).expect("remove the empty folder");
            fs::write(&path, "a person's file").expect("write the file");
        }
        let (tool, _body) = java_tool(&rig, "1.0.0");
        let lock: Lock = lock_of(vec![tool]);
        let report = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
        assert!(report.failed.is_empty(), "{report:?}");
        if is_folder {
            assert_eq!(
                fs::read_to_string(path.join("mine")).expect("the folder stays"),
                "a person's folder"
            );
        } else {
            assert_eq!(
                fs::read_to_string(&path).expect("the file stays"),
                "a person's file"
            );
        }
        let path_text: String = path.to_string_lossy().to_string();
        let lines: Vec<&String> = report
            .warnings
            .iter()
            .filter(|warning| return warning.contains(&path_text))
            .collect();
        assert_eq!(
            lines.len(),
            1,
            "one line names the foreign entry: {report:?}"
        );
        assert!(
            lines[0].contains("stays"),
            "the line says the entry stays: {}",
            lines[0]
        );
    }
}

#[test]
fn an_android_sdk_install_leaves_current_beside_its_versions() {
    let rig = Rig::new();
    let mut tool: LockedTool = rig.tool(ANDROID_ID);
    let version = "23.0";
    let body: Vec<u8> = b"command line tools zip".to_vec();
    let url = "https://example.invalid/commandlinetools-linux.zip";
    rig.http.serve(url, &body);
    tool.artifacts = vec![(
        rig.host.platform.clone(),
        Artifact {
            url: url.to_string(),
            sha256: sha256_hex(&body),
        },
    )];
    rig.runner.on(
        "unzip",
        Box::new(|request| {
            let target = request.args.last().expect("unzip -d <dir>");
            write_executable(
                &Path::new(target)
                    .join("cmdline-tools")
                    .join("bin")
                    .join("android"),
            );
        }),
    );
    let lock: Lock = lock_of(vec![tool]);
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(report.installed, vec![ANDROID_ID.to_string()], "{report:?}");
    let root: PathBuf = rig.scope.toolchain_root.clone();
    let link: PathBuf = root.join(ANDROID_ID).join(CURRENT);
    assert_eq!(
        fs::read_link(&link).expect("the current link exists"),
        PathBuf::from(version),
        "the SDK root is the link target"
    );
    assert!(link.is_dir(), "the link resolves to the SDK root");
    let declared: std::collections::BTreeMap<String, String> = declared_environment(&rig);
    let expected_root: PathBuf = version_dir(&root, ANDROID_ID, version);
    assert_eq!(
        declared.get("ANDROID_HOME"),
        Some(&expected_root.to_string_lossy().to_string()),
        "the declaration keeps the version path"
    );
}

#[test]
fn prune_keeps_the_version_current_names_even_when_the_count_and_locks_would_delete_it() {
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    let linked: PathBuf = finish_java_copy(&root, "1.0.0");
    let superseded: PathBuf = finish_java_copy(&root, "2.0.0");
    finish_java_copy(&root, "3.0.0");
    finish_java_copy(&root, "4.0.0");
    let link: PathBuf = root.join(JAVA_ID).join(CURRENT);
    std::os::unix::fs::symlink("1.0.0/jdk-1.0.0", &link).expect("point current");
    write_lock_naming(&rig, JAVA_ID, "archive", "4.0.0", &["java"]);
    list_the_worktree(&rig);
    let removed: Vec<PathBuf> =
        prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(
        removed,
        vec![superseded.clone()],
        "only the version neither kept by the count nor named by the link goes"
    );
    assert!(linked.is_dir(), "the version the link names stays");
    assert!(
        !superseded.exists(),
        "the version outside the keep set went"
    );
    assert_eq!(
        fs::read_link(&link).expect("the link stays"),
        PathBuf::from("1.0.0/jdk-1.0.0")
    );
    assert!(link.join("bin").join("java").is_file(), "the link resolves");
}

#[test]
fn prune_repairs_a_current_link_that_already_leads_nowhere() {
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    finish_android_copy(&root, "1.0");
    finish_android_copy(&root, "2.0");
    let kept: PathBuf = finish_android_copy(&root, "3.0");
    let link: PathBuf = root.join(ANDROID_ID).join(CURRENT);
    std::os::unix::fs::symlink("0.9", &link).expect("point current at a missing version");
    write_lock_naming(&rig, ANDROID_ID, "android-sdk", "3.0", &["android", "adb"]);
    list_the_worktree(&rig);
    prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(
        fs::read_link(&link).expect("the link was repaired"),
        PathBuf::from("3.0"),
        "the link is pointed at the newest kept finished version"
    );
    assert!(kept.is_dir(), "the newest kept version stays");
    assert!(link.is_dir(), "the link resolves after the prune");
}

#[test]
fn prune_removes_a_current_link_when_no_version_is_left_to_point_at() {
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root: PathBuf = rig.scope.toolchain_root.clone();
    fs::create_dir_all(root.join(ANDROID_ID)).expect("make the SDK directory");
    let link: PathBuf = root.join(ANDROID_ID).join(CURRENT);
    std::os::unix::fs::symlink("0.9", &link).expect("point current at a missing version");
    write_lock_naming(&rig, ANDROID_ID, "android-sdk", "3.0", &["android", "adb"]);
    list_the_worktree(&rig);
    prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        fs::symlink_metadata(&link).is_err(),
        "no version is left, so the link is removed rather than left leading nowhere"
    );
}
