//! Unit tests of how an archive install becomes visible:
//! the staging directory,
//! the completion marker,
//! and what a failed install leaves behind.
//! Each runs against the fake runner and the fake network inside disposable homes;
//! the directories are the ones `tar` leaves when it is cut short.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

use super::archive_staging::{
    COMPLETE_MARKER,
    Owner,
    STAGING_PURPOSE,
    has_complete_marker,
    hidden_sibling,
    publish_staged,
    staging_dir_of,
    start_time_of_a_process,
    write_complete_marker,
};
use super::fakes::{
    Rig,
    write_executable,
};
use super::layout::{
    is_executable,
    tool_directory,
    tool_downloads_dir,
};
use super::lock::Lock;
use super::prune_cargo::{
    a_scan_that_holds_nothing,
    prune_toolchain,
    read_the_table_as,
};
use super::published_archive::{
    is_finished,
    newest_installed_archive,
    point_current_at_newest_archive,
    remove_downloads,
    running_version_archive,
};
use super::published_archive_tests::{
    A_TEST_SHA256,
    BIN,
    ID,
    context_of,
    finish_archive,
    lock_at,
    named_lock,
    release_body,
    release_digest,
    release_folder,
    release_url,
    serve_releases,
    serve_versioned_releases,
    tar_lines,
    unmarked_archive,
};
use super::runner::RunRequest;
use super::sync::sync_tools;
use super::the_programs_a_finished_install_recorded::{
    a_recorded_program_is_missing,
    the_programs_it_recorded,
    write_the_programs_the_install_placed,
};
use super::{
    layout::find_bin_under,
    model::Request,
    observe::observe_tool,
};

/// Makes the fake network serve the release archives of `versions`.
fn serve_bodies(
    rig: &Rig,
    versions: &[&str],
) {
    for version in versions {
        rig.http
            .serve(&release_url(version), &release_body(version));
    }
}

/// The `--directory` a `tar --extract` request unpacks into.
fn tar_directory(request: &RunRequest) -> PathBuf {
    let position: usize = request
        .args
        .iter()
        .position(|argument| return argument == "--directory")
        .expect("a directory");
    return PathBuf::from(&request.args[position + 1]);
}

/// The names directly inside the tool's directory,
/// sorted.
fn names_in_tool_directory(rig: &Rig) -> Vec<String> {
    return names_of(&tool_directory(&rig.scope.toolchain_root, ID).expect("a plain name"));
}

/// A rig with 0.2.0 installed and finished by hand,
/// `current` pointing at it.
fn rig_with_working_older_release() -> Rig {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_archive(&root, "0.2.0");
    point_current_at_newest_archive(&root, ID, BIN).expect("link current");
    assert_eq!(running_version_archive(&root, ID).as_deref(), Some("0.2.0"));
    return rig;
}

/// Asserts the working 0.2.0 is untouched and no 0.2.1 or hidden sibling of it exists.
fn assert_older_release_kept_and_nothing_left(rig: &Rig) {
    let root = &rig.scope.toolchain_root;
    assert_eq!(
        names_in_tool_directory(rig),
        vec!["0.2.0".to_string(), "current".to_string()]
    );
    assert!(is_finished(
        &tool_directory(root, ID)
            .expect("a plain name")
            .join("0.2.0"),
        BIN
    ));
    assert_eq!(
        running_version_archive(root, ID).as_deref(),
        Some("0.2.0"),
        "current still names the working version"
    );
}

#[test]
fn a_finished_install_carries_the_marker_and_leaves_no_staging_sibling() {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.1"]);
    let root = rig.scope.toolchain_root.clone();
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock_at(&rig, "0.2.1")), None);
    assert_eq!(report.installed, vec![ID.to_string()], "{report:?}");
    assert_eq!(
        names_in_tool_directory(&rig),
        vec!["0.2.1".to_string(), "current".to_string()]
    );
    let version_dir = tool_directory(&root, ID)
        .expect("a plain name")
        .join("0.2.1");
    assert!(has_complete_marker(&version_dir));
    assert!(is_finished(&version_dir, BIN));
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.1")
    );
}

#[test]
fn an_unpacking_cut_short_leaves_the_working_older_version_and_no_directory_behind() {
    let rig = rig_with_working_older_release();
    serve_releases(&rig, &["0.2.1"]);
    // GNU tar creates the file with its final mode, writes part of it, then fails with "Unexpected EOF".
    rig.runner
        .fail("tar --extract", "tar: Unexpected EOF in archive");
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock_at(&rig, "0.2.1")), None);
    assert!(report.installed.is_empty(), "{report:?}");
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert!(report.failed[0].1.contains("Unexpected EOF"), "{report:?}");
    assert_older_release_kept_and_nothing_left(&rig);
    assert_eq!(tar_lines(&rig).len(), 1, "the unpacking was tried");
}

#[test]
fn a_release_without_its_program_is_refused_and_so_is_one_whose_program_cannot_run() {
    for broken in ["another file", "a dangling link"] {
        let rig = rig_with_working_older_release();
        serve_bodies(&rig, &["0.2.1"]);
        let behaviour = broken.to_string();
        rig.runner.on(
            "tar --extract",
            Box::new(move |request: &RunRequest| {
                let folder = tar_directory(request).join("release-folder");
                fs::create_dir_all(&folder).expect("make the folder");
                if behaviour == "another file" {
                    write_executable(&folder.join("something-else"));
                } else {
                    symlink("does-not-exist", folder.join(BIN)).expect("link");
                }
            }),
        );
        let report = sync_tools(&context_of(&rig, &rig.scope, &lock_at(&rig, "0.2.1")), None);
        assert!(report.installed.is_empty(), "{broken}: {report:?}");
        assert!(
            report.failed[0]
                .1
                .contains(&format!("holds no executable file named {BIN}")),
            "{broken}: {report:?}"
        );
        assert_older_release_kept_and_nothing_left(&rig);
    }
}

#[test]
fn a_directory_with_an_executable_of_the_right_name_but_no_marker_is_never_finished() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = rig_with_working_older_release();
    let root = rig.scope.toolchain_root.clone();
    // What `tar` left of an 8 MB program cut off at 3 MB: mode 755, the right name, the wrong bytes.
    let garbage = unmarked_archive(&root, "0.2.1");
    fs::write(&garbage, "cut off").expect("write");
    assert!(is_executable(&garbage));
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.0"),
        "the unmarked 0.2.1 is not the newest"
    );

    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        named_lock("0.2.1"),
    )
    .expect("write the lock");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let first_pass = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(
        first_pass.is_empty(),
        "nothing is superseded by a copy that never finished: {first_pass:?}"
    );
    assert!(
        tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.0")
            .is_dir()
    );
    assert_eq!(
        running_version_archive(&root, ID).as_deref(),
        Some("0.2.0"),
        "current does not move to the garbage"
    );

    // Positive control: the same layout with the marker on 0.2.1 does delete 0.2.0, so the test can fail.
    write_complete_marker(
        &tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1"),
        ID,
        "0.2.1",
        A_TEST_SHA256,
    )
    .expect("mark");
    let second_pass = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(
        second_pass,
        vec![
            tool_directory(&root, ID)
                .expect("a plain name")
                .join("0.2.0")
        ]
    );
}

#[test]
fn a_marked_directory_whose_program_is_gone_or_cannot_run_is_not_finished() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let program = finish_archive(&root, "0.2.0");
    let version_dir = tool_directory(&root, ID)
        .expect("a plain name")
        .join("0.2.0");
    assert!(is_finished(&version_dir, BIN));
    assert!(
        !is_finished(&version_dir, "another-program"),
        "the program named is not in the directory"
    );
    fs::remove_file(&program).expect("remove");
    assert!(
        !is_finished(&version_dir, BIN),
        "the marker without the program is not finished"
    );
    fs::write(&program, "not executable").expect("write");
    assert!(
        !is_finished(&version_dir, BIN),
        "a program without an execute bit is not finished"
    );
    assert!(
        is_finished(&version_dir, ""),
        "a tool that declares no program finishes on the marker alone"
    );
}

#[test]
fn a_directory_an_earlier_release_unpacked_in_place_is_replaced_by_the_next_install_of_that_version()
 {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.1"]);
    let root = rig.scope.toolchain_root.clone();
    let legacy = unmarked_archive(&root, "0.2.1");
    fs::write(&legacy, "unpacked in place by 0.2.0").expect("write");
    fs::write(legacy.with_file_name("left-over"), "x").expect("write");
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock_at(&rig, "0.2.1")), None);
    assert_eq!(
        report.installed,
        vec![ID.to_string()],
        "an unmarked directory does not count as installed: {report:?}"
    );
    assert!(is_finished(
        &tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1"),
        BIN
    ));
    assert_ne!(
        fs::read_to_string(&legacy).expect("read"),
        "unpacked in place by 0.2.0",
        "the program is the freshly unpacked one"
    );
    assert!(
        !legacy.with_file_name("left-over").exists(),
        "nothing of the old copy is kept"
    );
    assert_eq!(
        names_in_tool_directory(&rig),
        vec!["0.2.1".to_string(), "current".to_string()],
        "no hidden sibling is left"
    );
}

#[test]
fn a_leftover_staging_directory_of_a_run_with_this_process_id_is_cleared_before_unpacking() {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.1"]);
    let version_dir = tool_directory(&rig.scope.toolchain_root, ID)
        .expect("a plain name")
        .join("0.2.1");
    let leftover = staging_dir_of(&version_dir).join("stale-file");
    fs::create_dir_all(leftover.parent().expect("a parent")).expect("make");
    fs::write(&leftover, "from a killed run").expect("write");
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock_at(&rig, "0.2.1")), None);
    assert_eq!(report.installed, vec![ID.to_string()], "{report:?}");
    assert!(!version_dir.join("stale-file").exists());
    assert_eq!(
        names_in_tool_directory(&rig),
        vec!["0.2.1".to_string(), "current".to_string()]
    );
}

#[test]
fn a_published_tool_that_declares_no_program_is_installed_once_not_on_every_sync() {
    let rig = Rig::new();
    serve_releases(&rig, &["0.2.1"]);
    let mut lock: Lock = lock_at(&rig, "0.2.1");
    lock.tools[0].declaration.bins = Vec::new();
    let first = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert_eq!(first.installed, vec![ID.to_string()], "{first:?}");
    let second = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
    assert!(second.installed.is_empty(), "{second:?}");
    assert_eq!(second.unchanged, vec![ID.to_string()]);
    assert_eq!(
        tar_lines(&rig).len(),
        1,
        "the archive was not downloaded and unpacked again"
    );
}

#[test]
fn a_single_binary_that_fails_to_decompress_leaves_no_directory() {
    let rig = Rig::new();
    let body = b"this is not gzip data";
    let url = "https://x.example/releases/tool.gz";
    rig.http.serve(url, body);
    let mut tool = rig.tool("node");
    tool.declaration.bins = vec!["tool".to_string()];
    tool.artifacts = vec![(
        rig.host.platform.clone(),
        super::model::Artifact {
            url: url.to_string(),
            sha256: super::hash::sha256_hex(body),
        },
    )];
    let error = super::install::install_tool(&rig.context(), &tool).expect_err("not gzip data");
    assert!(error.text().contains("cannot decompress"), "{error}");
    let tool_dir = tool_directory(&rig.scope.toolchain_root, "node").expect("a plain name");
    let left: Vec<String> = fs::read_dir(&tool_dir)
        .map(|entries| {
            return entries
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().to_string())
                .collect();
        })
        .unwrap_or_default();
    assert!(
        left.is_empty(),
        "no version directory and no staging directory: {left:?}"
    );
}

#[test]
fn a_link_named_like_the_marker_does_not_mark_a_directory() {
    let rig = Rig::new();
    let directory = rig.scope.toolchain_root.join("probe");
    fs::create_dir_all(&directory).expect("make");
    let real = rig.scope.toolchain_root.join("real-file");
    fs::write(&real, "x").expect("write");
    symlink(&real, directory.join(COMPLETE_MARKER)).expect("link");
    assert!(!has_complete_marker(&directory));
    fs::remove_file(directory.join(COMPLETE_MARKER)).expect("remove");
    write_complete_marker(&directory, ID, "1", A_TEST_SHA256).expect("mark");
    assert!(has_complete_marker(&directory));
}

/// The names directly inside `directory`,
/// sorted.
pub(super) fn names_of(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(directory)
        .expect("list")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    return names;
}

#[test]
fn removing_the_downloads_of_one_version_never_touches_another_tools_with_a_similar_name() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    // Under the earlier flat names `<id>-<version>-<file>`, `a` at 1-b and `a-1` at b made the same prefix `a-1-b-`.
    for (id, version) in [("a", "1-b"), ("a-1", "b"), ("a", "2")] {
        let directory = tool_downloads_dir(&root, id, version).expect("a plain name");
        fs::create_dir_all(&directory).expect("make");
        fs::write(directory.join("file"), "x").expect("write");
    }
    remove_downloads(&root, "a", "1-b").expect("removed");
    assert!(
        !tool_downloads_dir(&root, "a", "1-b")
            .expect("a plain name")
            .exists()
    );
    assert!(
        tool_downloads_dir(&root, "a-1", "b")
            .expect("a plain name")
            .join("file")
            .is_file(),
        "the other tool's download stays"
    );
    assert!(
        tool_downloads_dir(&root, "a", "2")
            .expect("a plain name")
            .join("file")
            .is_file(),
        "so does another version of the same tool"
    );
    remove_downloads(&root, "a", "2").expect("removed");
    assert!(
        !root.join("downloads").join("a").exists(),
        "the tool's downloads directory goes with its last version"
    );
    remove_downloads(&root, "never-installed", "1.0.0").expect("nothing to remove is not an error");
    assert!(
        remove_downloads(&root, "..", "1.0.0").is_err(),
        "a crafted id is refused"
    );
}

/// Breaks the program of a marked version directory the way a person can:
/// deletes it,
/// or removes its execute bit.
fn break_program(
    program: &Path,
    how: &str,
) {
    if how == "deleted" {
        fs::remove_file(program).expect("delete the program");
    } else {
        fs::set_permissions(program, std::os::unix::fs::PermissionsExt::from_mode(0o644))
            .expect("chmod");
    }
}

#[test]
fn publishing_keeps_a_marked_copy_only_while_its_program_is_still_there() {
    for how in ["deleted", "not executable"] {
        let rig = Rig::new();
        let root = rig.scope.toolchain_root.clone();
        let final_dir = tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1");
        let program = finish_archive(&root, "0.2.1");
        fs::write(&program, "the copy that was there").expect("write");
        let stage = |content: &str| {
            let staging = staging_dir_of(&final_dir);
            let staged_program = staging.join("release-folder").join(BIN);
            write_executable(&staged_program);
            fs::write(&staged_program, content).expect("write");
            write_complete_marker(&staging, ID, "0.2.1", A_TEST_SHA256).expect("mark");
            return staging;
        };

        // Marker and program: finished, so the copy is kept and the staged one is discarded.
        let discarded = stage("the staged copy");
        publish_staged(&discarded, &final_dir, &[BIN.to_string()]).expect("kept");
        assert_eq!(
            fs::read_to_string(&program).expect("read"),
            "the copy that was there",
            "{how}: a finished copy is kept"
        );
        assert!(!discarded.exists());

        // Marker but no usable program: not finished, so the staged copy replaces it.
        break_program(&program, how);
        let staging = stage("the staged copy");
        publish_staged(&staging, &final_dir, &[BIN.to_string()]).expect("replaced");
        assert_eq!(
            fs::read_to_string(&program).expect("read"),
            "the staged copy",
            "{how}: a marked copy without its program is replaced"
        );
        assert!(is_finished(&final_dir, BIN), "{how}");
        assert_eq!(
            names_of(final_dir.parent().expect("a parent")),
            vec!["0.2.1".to_string()],
            "{how}: no hidden sibling is left"
        );
    }
}

#[test]
fn a_marked_version_whose_program_was_deleted_or_made_non_executable_is_reinstalled_once() {
    for how in ["deleted", "not executable"] {
        let rig = Rig::new();
        serve_releases(&rig, &["0.2.1"]);
        let root = rig.scope.toolchain_root.clone();
        let lock = lock_at(&rig, "0.2.1");
        let first = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
        assert_eq!(first.installed, vec![ID.to_string()], "{how}: {first:?}");
        let program = tool_directory(&root, ID)
            .expect("a plain name")
            .join("0.2.1")
            .join("release-folder")
            .join(BIN);
        break_program(&program, how);
        assert_eq!(
            newest_installed_archive(&root, ID, BIN),
            None,
            "{how}: the marker alone does not make it installed"
        );

        let second = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
        assert_eq!(second.installed, vec![ID.to_string()], "{how}: {second:?}");
        assert!(
            is_executable(&program),
            "{how}: the good copy replaced the broken one instead of being discarded"
        );
        assert_eq!(
            names_in_tool_directory(&rig),
            vec!["0.2.1".to_string(), "current".to_string()],
            "{how}"
        );

        let third = sync_tools(&context_of(&rig, &rig.scope, &lock), None);
        assert!(
            third.installed.is_empty() && third.unchanged == vec![ID.to_string()],
            "{how}: not installed again: {third:?}"
        );
        assert_eq!(
            tar_lines(&rig).len(),
            2,
            "{how}: one unpacking for the install, one for the repair"
        );
    }
}

/// A repository lock text that names the release tool at `version` with `first_bin` as its first program.
fn lock_naming_first_bin(
    version: &str,
    first_bin: &str,
) -> String {
    return named_lock(version).replace(
        &format!("\"bins\":[\"{BIN}\"]"),
        &format!("\"bins\":[\"{first_bin}\"]"),
    );
}

#[test]
fn a_symlinked_or_hidden_directory_is_never_a_version() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = rig_with_working_older_release();
    let root = rig.scope.toolchain_root.clone();
    let tool_dir = tool_directory(&root, ID).expect("a plain name");
    // A finished-looking version that sorts above 0.2.0 under a hidden name, and a link to one outside the toolchain
    // root: a copy below the root would be a version directory of the tool at that name, which `store prune`
    // removes once no known lock names it, and this control is about the link alone.
    finish_archive(&root, ".9.9.9");
    let elsewhere = rig._directory.path().join("elsewhere");
    let outside_program = elsewhere.join("9.9.9").join("release-folder").join(BIN);
    write_executable(&outside_program);
    write_complete_marker(&elsewhere.join("9.9.9"), ID, "9.9.9", A_TEST_SHA256).expect("mark");
    symlink(elsewhere.join("9.9.9"), tool_dir.join("9.9.9")).expect("link");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.0"),
        "neither is listed as a version"
    );

    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        named_lock("0.2.0"),
    )
    .expect("write the lock");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let untouched = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert!(untouched.is_empty(), "{untouched:?}");
    assert!(
        tool_dir.join(".9.9.9").is_dir() && outside_program.is_file(),
        "nothing they point at or hide was touched"
    );
    assert_eq!(running_version_archive(&root, ID).as_deref(), Some("0.2.0"));

    // Positive control: the link replaced by a real finished directory is the newest and supersedes 0.2.0.
    fs::remove_file(tool_dir.join("9.9.9")).expect("unlink");
    finish_archive(&root, "9.9.9");
    let superseded = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(superseded, vec![tool_dir.join("0.2.0")]);
}

#[test]
fn installing_leaves_an_unfinished_newer_directory_alone_and_replaces_the_older_working_version() {
    let rig = rig_with_working_older_release();
    serve_releases(&rig, &["0.2.1"]);
    let root = rig.scope.toolchain_root.clone();
    // Another run may be installing 0.2.2, or an earlier release was cut short there: either way it is not finished.
    unmarked_archive(&root, "0.2.2");
    let report = sync_tools(&context_of(&rig, &rig.scope, &lock_at(&rig, "0.2.1")), None);
    assert_eq!(report.installed, vec![ID.to_string()], "{report:?}");
    assert_eq!(
        names_in_tool_directory(&rig),
        vec![
            "0.2.1".to_string(),
            "0.2.2".to_string(),
            "current".to_string()
        ]
    );
    assert_eq!(
        running_version_archive(&root, ID).as_deref(),
        Some("0.2.1"),
        "current names the newest finished version"
    );
}

#[test]
fn the_last_lock_read_decides_which_program_shows_an_install_finished() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_archive(&root, "0.2.0");
    finish_archive(&root, "0.2.1");
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        named_lock("0.2.1"),
    )
    .expect("write the lock");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );
    let extra = rig.scope.root.join("extra.lock.json");

    // The scope's lock is read first and `--lockfile` files last, so the extra lock's program decides: no version of
    // the tool holds `other-program`, none is finished, and nothing is judged superseded.
    fs::write(&extra, lock_naming_first_bin("0.2.1", "other-program")).expect("write");
    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("planned");
    assert_eq!(
        removed.len(),
        1,
        "with the scope's lock alone 0.2.0 is superseded: {removed:?}"
    );
    let judged_by_extra =
        prune_toolchain(&rig.scope, &rig.runner, std::slice::from_ref(&extra), true)
            .expect("planned");
    assert!(
        judged_by_extra.is_empty(),
        "the extra lock's first program is the last one read: {judged_by_extra:?}"
    );

    // The same two locks in the other order: the scope's program is last, and 0.2.0 is superseded again.
    fs::write(&extra, named_lock("0.2.1")).expect("write");
    fs::write(
        rig.scope.root.join("chromapm.lock.json"),
        lock_naming_first_bin("0.2.1", "other-program"),
    )
    .expect("write");
    let reversed = prune_toolchain(&rig.scope, &rig.runner, std::slice::from_ref(&extra), true)
        .expect("planned");
    assert_eq!(
        reversed,
        vec![
            tool_directory(&root, ID)
                .expect("a plain name")
                .join("0.2.0")
        ]
    );
}

/// What:
/// An installer that no longer runs,
/// in this reader's boot and namespace.
/// Why:
/// A prune control needs a hidden name the reader may remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function a_dead_installer(): Owner;
/// ```
fn a_dead_installer() -> Owner {
    let here: Owner = Owner::here();
    let started: u64 =
        start_time_of_a_process(1).expect("the system reports the first process's start");
    return Owner {
        pid: 1,
        started: started + 1,
        boot: here.boot,
        namespace: here.namespace,
    };
}

#[test]
fn prune_removes_hidden_installs_a_dead_installer_left_and_keeps_the_ones_it_cannot_judge() {
    // What: the process-table answer this case's pass judges by, armed for this test thread until it ends.
    // Why: the pass keeps every copy a running process holds, and every copy a process that hides what it runs may
    //  have opened, so an answer nobody named would leave this case's verdict to whichever processes this account
    //  happens to be running; this answer holds no path and names no hidden process, so `keeps` answers `false`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using scan = readTheTableAs(aScanThatHoldsNothing());
    // ```
    let _scan = read_the_table_as(a_scan_that_holds_nothing());
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let tool_dir: PathBuf = tool_directory(&root, ID).expect("a plain name");
    fs::create_dir_all(&tool_dir).expect("make the tool directory");
    // The lock names 0.0.2, so its vouched finished hidden copy is kept for that version's own install.
    fs::write(rig.scope.lock_file.clone(), named_lock("0.0.2")).expect("write the lock");
    rig.runner.answer(
        "git -C",
        &format!("worktree {}\nHEAD a\n\n", rig.scope.root.display()),
        0,
    );

    let named_hidden: PathBuf =
        hidden_sibling(&tool_dir.join("0.0.2"), STAGING_PURPOSE, a_dead_installer());
    fs::create_dir_all(named_hidden.join("release-folder")).expect("make the named copy");
    write_executable(&named_hidden.join("release-folder").join(BIN));
    write_complete_marker(&named_hidden, ID, "0.0.2", &release_digest("0.0.2"))
        .expect("write its marker");

    let unlocked_hidden: PathBuf =
        hidden_sibling(&tool_dir.join("0.0.1"), STAGING_PURPOSE, a_dead_installer());
    fs::create_dir_all(unlocked_hidden.join("release-folder"))
        .expect("make the unlocked finished copy");
    write_executable(&unlocked_hidden.join("release-folder").join(BIN));
    write_complete_marker(&unlocked_hidden, ID, "0.0.1", A_TEST_SHA256).expect("write its marker");

    // The shape alpha.13 wrote: it carries no start time, so the prune cannot judge it.
    let unjudged: PathBuf = tool_dir.join(format!(".0.0.1.{STAGING_PURPOSE}.42"));
    fs::create_dir_all(&unjudged).expect("make the unjudged copy");

    let planned = prune_toolchain(&rig.scope, &rig.runner, &[], true).expect("planned");
    assert_eq!(
        planned,
        vec![unlocked_hidden.clone()],
        "the dry run lists the dead installer's unlocked copy"
    );
    assert!(
        named_hidden.is_dir() && unjudged.is_dir(),
        "and it lists nothing it keeps"
    );

    let removed = prune_toolchain(&rig.scope, &rig.runner, &[], false).expect("pruned");
    assert_eq!(removed, vec![unlocked_hidden.clone()]);
    assert!(
        !unlocked_hidden.exists(),
        "the copy of a version no known lock names is gone"
    );
    assert!(
        named_hidden.is_dir(),
        "a vouched finished copy of a named version is kept for its install"
    );
    assert!(
        unjudged.is_dir(),
        "a name the prune cannot judge is named and left"
    );
}

/// What:
/// A plan for the fixture's release tool that declares a second program the archive holds.
/// Why:
/// The record's question is about the programs a plan declares and the archive placed,
/// and one program cannot show a copy that lost one of two.
const A_SECOND_PROGRAM: &str = "chromapm-second";

/// What:
/// The fixture's tool at a version,
/// with the request of a third-party archive and both programs declared.
/// Why:
/// `observe_version_directory` is the observer of a third-party archive,
/// which reads the version directory and its record and nothing else.
fn a_third_party_archive_declaring_two_programs(
    rig: &Rig,
    version: &str,
) -> Lock {
    let mut lock: Lock = lock_at(rig, version);
    lock.tools[0].declaration.request =
        Request::parse("github:example/other@latest").expect("parses");
    lock.tools[0].declaration.bins = vec![BIN.to_string(), A_SECOND_PROGRAM.to_string()];
    return lock;
}

/// What:
/// A `tar --extract` stand-in that unpacks both declared programs into the folder a release holds.
/// Why:
/// The record names what the unpacking placed,
/// so a control that wants two recorded programs has to place two.
fn unpacking_both_programs() -> Box<dyn Fn(&RunRequest)> {
    return Box::new(|request: &RunRequest| {
        let directory: PathBuf = tar_directory(request);
        write_executable(&directory.join("release-folder").join(BIN));
        write_executable(&directory.join("release-folder").join(A_SECOND_PROGRAM));
    });
}

/// What:
/// The version directory the fixture's tool installs into.
fn the_version_directory(
    rig: &Rig,
    version: &str,
) -> PathBuf {
    return tool_directory(&rig.scope.toolchain_root, ID)
        .expect("a plain name")
        .join(version);
}

#[test]
fn a_declared_program_the_archive_placed_and_a_later_change_removed_reads_drift_and_one_install_puts_it_back()
 {
    let rig = Rig::new();
    let lock: Lock = a_third_party_archive_declaring_two_programs(&rig, "0.2.1");
    serve_releases(&rig, &["0.2.1"]);
    rig.runner.on("tar --extract", unpacking_both_programs());
    let ctx = context_of(&rig, &rig.scope, &lock);
    let first = sync_tools(&ctx, None);
    assert_eq!(first.installed, vec![ID.to_string()], "{first:?}");
    let version_dir: PathBuf = the_version_directory(&rig, "0.2.1");
    assert_eq!(
        the_programs_it_recorded(&version_dir),
        Some(vec![BIN.to_string(), A_SECOND_PROGRAM.to_string()]),
        "the install records every declared program the archive placed"
    );
    for path in [
        version_dir.join("release-folder").join(A_SECOND_PROGRAM),
        version_dir.join(A_SECOND_PROGRAM),
    ] {
        let _ = fs::remove_file(path);
    }
    assert_eq!(
        observe_tool(&ctx, &lock.tools[0]).expect("the observer answers"),
        None,
        "a program the record names and the copy lost is drift, not a tool that is in sync"
    );
    let repairing = sync_tools(&ctx, None);
    assert_eq!(repairing.installed, vec![ID.to_string()], "{repairing:?}");
    assert!(
        find_bin_under(&version_dir, A_SECOND_PROGRAM).is_some(),
        "the fresh archive replaced the copy and the program is back"
    );
    assert_eq!(
        observe_tool(&ctx, &lock.tools[0]).expect("the observer answers"),
        Some("0.2.1".to_string()),
        "one install repairs the state, and the copy's record names the program again"
    );
}

#[test]
fn a_declared_program_the_archive_never_held_is_not_drift() {
    let rig = Rig::new();
    let lock: Lock = a_third_party_archive_declaring_two_programs(&rig, "0.2.1");
    serve_releases(&rig, &["0.2.1"]);
    let ctx = context_of(&rig, &rig.scope, &lock);
    let first = sync_tools(&ctx, None);
    assert_eq!(first.installed, vec![ID.to_string()], "{first:?}");
    let version_dir: PathBuf = the_version_directory(&rig, "0.2.1");
    assert_eq!(
        the_programs_it_recorded(&version_dir),
        Some(vec![BIN.to_string()]),
        "the record names only what the archive placed"
    );
    assert_eq!(
        observe_tool(&ctx, &lock.tools[0]).expect("the observer answers"),
        Some("0.2.1".to_string()),
        "a program no install of that tool adds keeps the tool in sync, which is the README's rule"
    );
}

#[test]
fn a_copy_with_no_record_is_read_as_the_directory_alone_was() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    let lock: Lock = a_third_party_archive_declaring_two_programs(&rig, "0.2.1");
    finish_archive(&root, "0.2.1");
    let ctx = context_of(&rig, &rig.scope, &lock);
    assert_eq!(
        the_programs_it_recorded(&the_version_directory(&rig, "0.2.1")),
        None,
        "a copy an earlier release left carries no record"
    );
    assert_eq!(
        observe_tool(&ctx, &lock.tools[0]).expect("the observer answers"),
        Some("0.2.1".to_string()),
        "a copy no record was written for is read the way it was before the record existed"
    );
}

#[test]
fn the_newest_finished_archive_is_one_that_holds_every_program_its_record_names() {
    let rig = Rig::new();
    let root = rig.scope.toolchain_root.clone();
    finish_archive(&root, "0.2.0");
    finish_archive(&root, "0.2.1");
    let newer: PathBuf = the_version_directory(&rig, "0.2.1");
    write_executable(&newer.join("release-folder").join(A_SECOND_PROGRAM));
    write_the_programs_the_install_placed(&newer, &[BIN.to_string(), A_SECOND_PROGRAM.to_string()])
        .expect("record the two programs the copy held");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.1"),
        "a copy that holds every program its record names is the finished one"
    );
    fs::remove_file(newer.join("release-folder").join(A_SECOND_PROGRAM))
        .expect("delete the second program the record names");
    assert_eq!(
        newest_installed_archive(&root, ID, BIN).as_deref(),
        Some("0.2.0"),
        "a copy that lost a program its record names is not the finished one, so `list` reads drift"
    );
}

#[test]
fn the_record_holds_no_name_it_cannot_write_on_a_line_of_its_own() {
    let rig = Rig::new();
    let directory: PathBuf = the_version_directory(&rig, "0.2.1");
    fs::create_dir_all(&directory).expect("make the version directory");
    write_the_programs_the_install_placed(
        &directory,
        &[
            BIN.to_string(),
            "two\nlines".to_string(),
            String::new(),
            A_SECOND_PROGRAM.to_string(),
        ],
    )
    .expect("write the record");
    assert_eq!(
        the_programs_it_recorded(&directory),
        Some(vec![BIN.to_string(), A_SECOND_PROGRAM.to_string()]),
        "a name with a line end and an empty name are left out rather than read back as other names"
    );
}

#[test]
fn a_recorded_program_that_is_there_reads_none_missing() {
    let rig = Rig::new();
    let directory: PathBuf = the_version_directory(&rig, "0.2.1");
    fs::create_dir_all(directory.join("release-folder")).expect("make the copy");
    write_executable(&directory.join("release-folder").join(BIN));
    write_the_programs_the_install_placed(&directory, &[BIN.to_string()])
        .expect("write the record");
    assert_eq!(
        a_recorded_program_is_missing(&directory),
        None,
        "a copy that holds what its record names asks for nothing"
    );
    fs::remove_file(directory.join("release-folder").join(BIN)).expect("delete the program");
    assert_eq!(
        a_recorded_program_is_missing(&directory),
        Some(BIN.to_string()),
        "the answer names the program the copy lost"
    );
}

#[test]
fn a_release_archive_install_records_the_released_program_it_placed() {
    let rig = Rig::new();
    let lock: Lock = lock_at(&rig, "0.2.0");
    serve_versioned_releases(&rig, &["0.2.0"]);
    let ctx = context_of(&rig, &rig.scope, &lock);
    let first = sync_tools(&ctx, None);
    assert_eq!(first.installed, vec![ID.to_string()], "{first:?}");
    let version_dir: PathBuf = the_version_directory(&rig, "0.2.0");
    let record: PathBuf = version_dir.join(format!(".chromapm-released-{BIN}"));
    let recorded: String =
        fs::read_to_string(&record).expect("the install records its released program");
    assert_eq!(
        recorded.trim(),
        format!("{}/{BIN}", release_folder("0.2.0")),
        "the record names the relative target the install placed"
    );
}
