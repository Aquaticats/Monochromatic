#![cfg(unix)]

//! What:
//! Tests the Git-folder,
//! branch,
//! operation and combined at-once readers.
//! Why:
//! These readers follow Git's own files,
//! so the tests use throwaway repositories made by plain `git` with their own `HOME` and runtime folder.

use monochromatic_empty_home as _;

mod common;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use async_prompt::reading_what_is_known_at_once::checking_a_git_folder::is_git_folder;
use async_prompt::reading_what_is_known_at_once::finding_gits_folder::find_gits_folder;
use async_prompt::reading_what_is_known_at_once::reading_a_gitfile::git_folder_from_gitfile;
use async_prompt::reading_what_is_known_at_once::reading_the_branch_from_head::BranchFromHead;
use async_prompt::reading_what_is_known_at_once::reading_the_branch_from_head::read_branch_from_head;
use async_prompt::reading_what_is_known_at_once::reading_the_container_or_network_namespace_marker::ContainerOrNetworkNamespaceMarker;
use async_prompt::reading_what_is_known_at_once::reading_the_operation_in_progress::read_operation_in_progress;
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;
use async_prompt::reading_what_is_known_at_once::the_segments_known_at_once::read_segments_known_at_once;
use async_prompt::reading_what_is_known_at_once::what_operation_is_in_progress::OperationInProgress;
use async_prompt::reading_what_is_known_at_once::what_operation_is_in_progress::OperationKind;
use async_prompt::reading_what_is_known_at_once::what_operation_is_in_progress::OperationProgress;

use crate::common::ScratchFolder;
use crate::common::machine_in;
use crate::common::write_file;

const SHORT_OBJECT_ID_LENGTH: usize = 7;
const SHA1_OBJECT_ID_HEX_LENGTH: usize = 40;
const SHA256_OBJECT_ID_HEX_LENGTH: usize = 64;
const OTHER_ID: u32 = 1234;
const REBASE_STEP: &str = "2";
const REBASE_TOTAL: &str = "5";
const APPLY_STEP: &str = "1";
const APPLY_TOTAL: &str = "3";

fn machine_for_scratch(
    scratch: &ScratchFolder,
    extra: &[(&str, &str)],
) -> MachineThePromptRunsOn {
    let ceiling: &str = scratch.path().to_str().expect("scratch path is UTF-8");
    let mut variables: Vec<(&str, &str)> = vec![("GIT_CEILING_DIRECTORIES", ceiling)];
    variables.extend_from_slice(extra);
    return machine_in(scratch.path(), &variables);
}

fn head_of(git_folder: &Path) -> String {
    return common::read_file(&git_folder.join("HEAD"));
}

fn clean_markers(git_folder: &Path) {
    for directory_name in ["rebase-merge", "rebase-apply", "sequencer"] {
        let folder: PathBuf = git_folder.join(directory_name);
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("remove marker folder");
        }
    }
    for file_name in [
        "MERGE_HEAD",
        "CHERRY_PICK_HEAD",
        "REVERT_HEAD",
        "BISECT_LOG",
    ] {
        let marker: PathBuf = git_folder.join(file_name);
        if marker.exists() {
            fs::remove_file(&marker).expect("remove marker file");
        }
    }
}

fn create_fifo(path: &Path) {
    let status = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo failed for {}", path.display());
}

fn git_like_folder(
    scratch: &ScratchFolder,
    name: &str,
) -> PathBuf {
    let folder: PathBuf = scratch.dir(name);
    write_file(&folder.join("HEAD"), "ref: refs/heads/main\n");
    fs::create_dir_all(folder.join("objects")).expect("make objects folder");
    fs::create_dir_all(folder.join("refs")).expect("make refs folder");
    return folder;
}

#[test]
fn git_folder_check_requires_head_objects_and_refs() {
    let scratch = ScratchFolder::new();
    let valid: PathBuf = git_like_folder(&scratch, "valid-folder");
    assert!(is_git_folder(&valid));

    let no_head: PathBuf = git_like_folder(&scratch, "no-head");
    fs::remove_file(no_head.join("HEAD")).expect("remove HEAD");
    assert!(!is_git_folder(&no_head));

    let dir_head: PathBuf = git_like_folder(&scratch, "dir-head");
    fs::remove_file(dir_head.join("HEAD")).expect("remove HEAD file");
    fs::create_dir_all(dir_head.join("HEAD")).expect("make HEAD directory");
    assert!(!is_git_folder(&dir_head));

    let symlink_head: PathBuf = git_like_folder(&scratch, "symlink-head");
    fs::remove_file(symlink_head.join("HEAD")).expect("remove HEAD file");
    symlink("refs/heads/main", symlink_head.join("HEAD")).expect("link HEAD");
    assert!(is_git_folder(&symlink_head));

    let no_objects: PathBuf = git_like_folder(&scratch, "no-objects");
    fs::remove_dir(no_objects.join("objects")).expect("remove objects");
    assert!(!is_git_folder(&no_objects));

    let no_refs: PathBuf = git_like_folder(&scratch, "no-refs");
    fs::remove_dir(no_refs.join("refs")).expect("remove refs");
    assert!(!is_git_folder(&no_refs));

    let common: PathBuf = git_like_folder(&scratch, "common-folder");
    let worktree_git: PathBuf = scratch.dir("worktree-with-absolute-common");
    write_file(&worktree_git.join("HEAD"), "ref: refs/heads/main\n");
    write_file(
        &worktree_git.join("commondir"),
        &format!("{}\n", common.display()),
    );
    assert!(is_git_folder(&worktree_git));

    let blank_common: PathBuf = git_like_folder(&scratch, "blank-common");
    write_file(&blank_common.join("commondir"), "\n");
    assert!(is_git_folder(&blank_common));
}

#[test]
fn gitfile_reader_handles_each_line_shape_and_target_kind() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("real", &["--initial-branch=topic"]);
    let real_git: PathBuf = repository.join(".git");

    let consumer: PathBuf = scratch.dir("consumer");
    let absolute_pointer: PathBuf = consumer.join("absolute-pointer");
    write_file(
        &absolute_pointer,
        &format!("gitdir: {}\n", real_git.display()),
    );
    assert_eq!(
        git_folder_from_gitfile(&absolute_pointer),
        Some(real_git.clone())
    );

    let relative_pointer: PathBuf = consumer.join("relative-pointer");
    write_file(&relative_pointer, "gitdir: ../real/.git\r\n");
    let relative_target: Option<PathBuf> = git_folder_from_gitfile(&relative_pointer);
    assert!(relative_target.is_some(), "relative gitdir should resolve");
    assert_eq!(
        fs::canonicalize(relative_target.expect("relative target")).expect("canonicalize target"),
        fs::canonicalize(&real_git).expect("canonicalize real git")
    );

    let missing_pointer: PathBuf = consumer.join("missing-pointer");
    assert_eq!(git_folder_from_gitfile(&missing_pointer), None);

    let malformed_pointer: PathBuf = consumer.join("malformed-pointer");
    write_file(&malformed_pointer, "not a gitdir line\n");
    assert_eq!(git_folder_from_gitfile(&malformed_pointer), None);

    let empty_pointer: PathBuf = consumer.join("empty-pointer");
    write_file(&empty_pointer, "gitdir: \r\n");
    assert_eq!(git_folder_from_gitfile(&empty_pointer), None);

    let missing_target_pointer: PathBuf = consumer.join("missing-target");
    write_file(&missing_target_pointer, "gitdir: no-such-folder\n");
    assert_eq!(git_folder_from_gitfile(&missing_target_pointer), None);

    let plain_file: PathBuf = consumer.join("plain-file");
    write_file(&plain_file, "content");
    let file_target_pointer: PathBuf = consumer.join("file-target");
    write_file(&file_target_pointer, "gitdir: plain-file\n");
    assert_eq!(git_folder_from_gitfile(&file_target_pointer), None);

    let empty_target_folder: PathBuf = scratch.dir("empty-target");
    let empty_target_pointer: PathBuf = consumer.join("empty-target-pointer");
    write_file(
        &empty_target_pointer,
        &format!("gitdir: {}\n", empty_target_folder.display()),
    );
    assert_eq!(git_folder_from_gitfile(&empty_target_pointer), None);
}

#[test]
fn linked_worktree_gitfile_finds_the_worktrees_git_folder_and_branch() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("main-repo", &["--initial-branch=main"]);
    let linked: PathBuf = scratch.path().join("linked");
    let linked_text: &str = linked.to_str().expect("linked path is UTF-8");
    scratch.git(
        &repository,
        &["worktree", "add", linked_text, "-b", "linked-branch"],
    );

    let machine: MachineThePromptRunsOn = machine_for_scratch(&scratch, &[]);
    let found: Option<PathBuf> = find_gits_folder(&linked, &machine);
    assert!(found.is_some(), "linked worktree must be found");
    let found_folder: PathBuf = found.expect("found git folder");
    assert!(
        found_folder.ends_with("worktrees/linked"),
        "linked git folder path: {}",
        found_folder.display()
    );
    assert_eq!(
        read_branch_from_head(&found_folder),
        Some(BranchFromHead::OnBranch(String::from("linked-branch")))
    );
}

#[test]
fn branch_follows_head_branch_and_reftable_waits_for_status() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("branch-repo", &["--initial-branch=topic"]);
    let nested: PathBuf = scratch.dir("branch-repo/a/b");
    let machine: MachineThePromptRunsOn = machine_for_scratch(&scratch, &[]);
    let found: Option<PathBuf> = find_gits_folder(&nested, &machine);
    assert_eq!(found, Some(repository.join(".git")));
    assert_eq!(
        read_branch_from_head(&repository.join(".git")),
        Some(BranchFromHead::OnBranch(String::from("topic")))
    );

    let reftable: PathBuf = scratch.repository(
        "reftable-repo",
        &["--ref-format=reftable", "--initial-branch=main"],
    );
    assert_eq!(read_branch_from_head(&reftable.join(".git")), None);
    let symbolic: String =
        String::from_utf8_lossy(&scratch.git(&reftable, &["symbolic-ref", "HEAD"]).stdout)
            .trim()
            .to_string();
    assert_eq!(symbolic, "refs/heads/main");
}

#[test]
fn detached_head_shows_a_short_object_id() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("detached-repo", &["--initial-branch=main"]);
    scratch.git(&repository, &["checkout", "--detach", "HEAD"]);
    let head_text: String = head_of(&repository.join(".git"));
    let full_id: &str = head_text.trim();
    assert_eq!(full_id.len(), SHA1_OBJECT_ID_HEX_LENGTH);
    let expected_short: String = String::from(&full_id[..SHORT_OBJECT_ID_LENGTH]);
    assert_eq!(
        read_branch_from_head(&repository.join(".git")),
        Some(BranchFromHead::DetachedAtShortObjectId(expected_short))
    );
}

#[test]
fn detached_head_with_sha256_uses_the_first_short_characters() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository(
        "sha256-repo",
        &["--object-format=sha256", "--initial-branch=main"],
    );
    scratch.git(&repository, &["checkout", "--detach", "HEAD"]);
    let head_text: String = head_of(&repository.join(".git"));
    let full_id: &str = head_text.trim();
    assert_eq!(full_id.len(), SHA256_OBJECT_ID_HEX_LENGTH);
    assert_eq!(
        read_branch_from_head(&repository.join(".git")),
        Some(BranchFromHead::DetachedAtShortObjectId(String::from(
            &full_id[..SHORT_OBJECT_ID_LENGTH]
        )))
    );
}

#[test]
fn branch_reader_rejects_empty_malformed_and_other_head_lines() {
    let scratch = ScratchFolder::new();
    let cases: &[(&str, Option<BranchFromHead>)] = &[
        ("", None),
        ("ref: refs/heads/.invalid\n", None),
        ("ref: refs/heads/\n", None),
        ("ref: refs/tags/v1\n", None),
        ("not-a-hash\n", None),
        (
            "ref: refs/heads/crlf\r\n",
            Some(BranchFromHead::OnBranch(String::from("crlf"))),
        ),
    ];
    for (index, (content, expected)) in cases.iter().enumerate() {
        let folder: PathBuf = scratch.dir(&format!("head-case-{index}"));
        if !content.is_empty() {
            write_file(&folder.join("HEAD"), content);
        }
        assert_eq!(
            read_branch_from_head(&folder),
            expected.clone(),
            "case {content:?}"
        );
    }

    let long_hex_folder: PathBuf = scratch.dir("long-hex");
    let too_long: String = "a".repeat(SHA1_OBJECT_ID_HEX_LENGTH + 1);
    write_file(&long_hex_folder.join("HEAD"), &format!("{too_long}\n"));
    assert_eq!(read_branch_from_head(&long_hex_folder), None);

    let non_hex_folder: PathBuf = scratch.dir("non-hex");
    let non_hex: String = "z".repeat(SHA1_OBJECT_ID_HEX_LENGTH);
    write_file(&non_hex_folder.join("HEAD"), &format!("{non_hex}\n"));
    assert_eq!(read_branch_from_head(&non_hex_folder), None);
}

#[test]
fn git_dir_explicit_folder_relative_gitfile_and_invalid_values() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("explicit-repo", &["--initial-branch=main"]);
    let elsewhere: PathBuf = scratch.dir("elsewhere");

    let absolute_machine: MachineThePromptRunsOn = machine_in(
        &scratch.path().join("fake-root"),
        &[("GIT_DIR", repository.join(".git").to_str().expect("utf8"))],
    );
    assert_eq!(
        find_gits_folder(&elsewhere, &absolute_machine),
        Some(repository.join(".git"))
    );

    let nested: PathBuf = scratch.dir("explicit-repo/nested");
    let relative_machine: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_DIR", "../.git")]);
    let relative_found: Option<PathBuf> = find_gits_folder(&nested, &relative_machine);
    assert_eq!(
        fs::canonicalize(relative_found.expect("relative GIT_DIR")).expect("canonicalize found"),
        fs::canonicalize(repository.join(".git")).expect("canonicalize real git")
    );

    let pointer: PathBuf = scratch.dir("pointer-holder").join("pointer");
    write_file(
        &pointer,
        &format!("gitdir: {}\n", repository.join(".git").display()),
    );
    let pointer_machine: MachineThePromptRunsOn = machine_in(
        &scratch.path().join("fake-root"),
        &[("GIT_DIR", pointer.to_str().expect("utf8"))],
    );
    assert_eq!(
        find_gits_folder(&elsewhere, &pointer_machine),
        Some(repository.join(".git"))
    );

    let empty_machine: MachineThePromptRunsOn =
        machine_in(&scratch.path().join("fake-root"), &[("GIT_DIR", "")]);
    assert_eq!(find_gits_folder(&elsewhere, &empty_machine), None);

    let missing_machine: MachineThePromptRunsOn = machine_in(
        &scratch.path().join("fake-root"),
        &[("GIT_DIR", "no-such-folder")],
    );
    assert_eq!(find_gits_folder(&elsewhere, &missing_machine), None);

    let fifo_folder: PathBuf = scratch.dir("GIT_DIR-fifo");
    let fifo_path: PathBuf = fifo_folder.join("fifo");
    create_fifo(&fifo_path);
    let fifo_machine: MachineThePromptRunsOn = machine_in(
        &scratch.path().join("fake-root"),
        &[("GIT_DIR", fifo_path.to_str().expect("utf8"))],
    );
    assert_eq!(find_gits_folder(&elsewhere, &fifo_machine), None);

    let empty_folder: PathBuf = scratch.dir("empty-git-dir");
    let empty_folder_machine: MachineThePromptRunsOn = machine_in(
        &scratch.path().join("fake-root"),
        &[("GIT_DIR", empty_folder.to_str().expect("utf8"))],
    );
    assert_eq!(find_gits_folder(&elsewhere, &empty_folder_machine), None);
}

#[test]
fn discovery_handles_ceiling_entries_like_git() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("ceiling-repo", &["--initial-branch=main"]);
    let nested: PathBuf = scratch.dir("ceiling-repo/a/b");
    let repo_text: &str = repository.to_str().expect("utf8 repo path");
    let nested_a: PathBuf = repository.join("a");
    let nested_a_text: &str = nested_a.to_str().expect("utf8 nested path");
    let nested_text: &str = nested.to_str().expect("utf8 nested path");

    let equal_cwd: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", nested_text)]);
    assert_eq!(
        find_gits_folder(&nested, &equal_cwd),
        Some(repository.join(".git"))
    );

    let stop_at_repo: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", repo_text)]);
    assert_eq!(find_gits_folder(&nested, &stop_at_repo), None);

    let stop_at_a: MachineThePromptRunsOn = machine_in(
        scratch.path(),
        &[("GIT_CEILING_DIRECTORIES", nested_a_text)],
    );
    assert_eq!(find_gits_folder(&nested, &stop_at_a), None);

    let relative_entry: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", "relative")]);
    assert_eq!(
        find_gits_folder(&nested, &relative_entry),
        Some(repository.join(".git"))
    );

    let missing_entry: PathBuf = scratch.path().join("missing-ceiling");
    let missing_entry_text: &str = missing_entry.to_str().expect("utf8 missing path");
    let missing_machine: MachineThePromptRunsOn = machine_in(
        scratch.path(),
        &[("GIT_CEILING_DIRECTORIES", missing_entry_text)],
    );
    assert_eq!(
        find_gits_folder(&nested, &missing_machine),
        Some(repository.join(".git"))
    );

    let sibling: PathBuf = scratch.dir("sibling");
    let sibling_text: &str = sibling.to_str().expect("utf8 sibling path");
    let sibling_machine: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", sibling_text)]);
    assert_eq!(
        find_gits_folder(&nested, &sibling_machine),
        Some(repository.join(".git"))
    );

    let link_to_repo: PathBuf = scratch.path().join("link-to-repo");
    symlink(&repository, &link_to_repo).expect("make ceiling symlink");
    let link_text: &str = link_to_repo.to_str().expect("utf8 link path");
    let link_machine: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", link_text)]);
    assert_eq!(find_gits_folder(&nested, &link_machine), None);

    let empty_before_link: String = format!("::{link_text}");
    let empty_before_machine: MachineThePromptRunsOn = machine_in(
        scratch.path(),
        &[("GIT_CEILING_DIRECTORIES", &empty_before_link)],
    );
    assert_eq!(
        find_gits_folder(&nested, &empty_before_machine),
        Some(repository.join(".git"))
    );
}

#[test]
fn discovery_picks_the_longest_ceiling_ancestor() {
    let scratch = ScratchFolder::new();
    let outer: PathBuf = scratch.repository("outer", &["--initial-branch=main"]);
    let inner: PathBuf = scratch.repository("outer/inner", &["--initial-branch=main"]);
    let deepest: PathBuf = scratch.dir("outer/inner/a/b");
    let outer_text: &str = outer.to_str().expect("utf8 outer path");
    let inner_text: &str = inner.to_str().expect("utf8 inner path");

    let outer_first: String = format!("{outer_text}:{inner_text}");
    let outer_first_machine: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", &outer_first)]);
    assert_eq!(find_gits_folder(&deepest, &outer_first_machine), None);

    let inner_first: String = format!("{inner_text}:{outer_text}");
    let inner_first_machine: MachineThePromptRunsOn =
        machine_in(scratch.path(), &[("GIT_CEILING_DIRECTORIES", &inner_first)]);
    assert_eq!(find_gits_folder(&deepest, &inner_first_machine), None);
}

#[test]
fn discovery_stops_at_a_filesystem_boundary_unless_the_flag_is_true() {
    let scratch = ScratchFolder::new();
    let parent_repo: PathBuf = scratch.repository("boundary/parent", &["--initial-branch=main"]);
    let child_link: PathBuf = parent_repo.join("into-proc");
    symlink("/proc", &child_link).expect("link child to /proc");

    let no_flag_machine: MachineThePromptRunsOn = machine_in(scratch.path(), &[]);
    assert_eq!(find_gits_folder(&child_link, &no_flag_machine), None);

    for value in ["false", "no", "off", "0", "", "maybe", "0"] {
        let false_machine: MachineThePromptRunsOn = machine_in(
            scratch.path(),
            &[("GIT_DISCOVERY_ACROSS_FILESYSTEM", value)],
        );
        assert_eq!(
            find_gits_folder(&child_link, &false_machine),
            None,
            "value {value:?} should not cross"
        );
    }

    for value in ["true", "yes", "on", "1", "TRUE", "2"] {
        let true_machine: MachineThePromptRunsOn = machine_in(
            scratch.path(),
            &[("GIT_DISCOVERY_ACROSS_FILESYSTEM", value)],
        );
        assert_eq!(
            find_gits_folder(&child_link, &true_machine),
            Some(parent_repo.join(".git")),
            "value {value:?} should cross"
        );
    }
}

#[test]
fn discovery_handles_invalid_git_files_other_files_and_missing_paths() {
    let scratch = ScratchFolder::new();

    let fifo_folder: PathBuf = scratch.dir("fifo-repo");
    create_fifo(&fifo_folder.join(".git"));
    let machine: MachineThePromptRunsOn = machine_for_scratch(&scratch, &[]);
    assert_eq!(find_gits_folder(&fifo_folder, &machine), None);

    let bad_pointer_folder: PathBuf = scratch.dir("bad-pointer");
    write_file(&bad_pointer_folder.join(".git"), "not a gitdir line\n");
    assert_eq!(find_gits_folder(&bad_pointer_folder, &machine), None);

    let empty_target_pointer_folder: PathBuf = scratch.dir("empty-target-dot-git");
    let empty_target: PathBuf = scratch.dir("empty-target-folder");
    write_file(
        &empty_target_pointer_folder.join(".git"),
        &format!("gitdir: {}\n", empty_target.display()),
    );
    assert_eq!(
        find_gits_folder(&empty_target_pointer_folder, &machine),
        None
    );

    let parent_repo: PathBuf =
        scratch.repository("invalid-dot-git-parent", &["--initial-branch=main"]);
    let child: PathBuf = scratch.dir("invalid-dot-git-parent/child");
    fs::create_dir_all(child.join(".git")).expect("make invalid .git folder");
    assert_eq!(
        find_gits_folder(&child, &machine),
        Some(parent_repo.join(".git"))
    );

    let missing_target_folder: PathBuf = scratch.dir("missing-target-pointer");
    write_file(&missing_target_folder.join(".git"), "gitdir: nowhere\n");
    assert_eq!(find_gits_folder(&missing_target_folder, &machine), None);

    let relative_pointer_folder: PathBuf = scratch.dir("relative-pointer-repo");
    let target_parent: PathBuf = scratch.repository("target-repo", &["--initial-branch=main"]);
    let target_name: &str = target_parent
        .file_name()
        .expect("target name")
        .to_str()
        .expect("utf8 target name");
    let target_relative: String = format!("gitdir: ../{target_name}/.git\n");
    write_file(&relative_pointer_folder.join(".git"), &target_relative);
    let relative_found: Option<PathBuf> = find_gits_folder(&relative_pointer_folder, &machine);
    assert_eq!(
        fs::canonicalize(relative_found.expect("relative gitdir file"))
            .expect("canonicalize found"),
        fs::canonicalize(target_parent.join(".git")).expect("canonicalize target")
    );

    let missing_working: PathBuf = scratch.path().join("does-not-exist/child");
    assert_eq!(find_gits_folder(&missing_working, &machine), None);

    let root_machine: MachineThePromptRunsOn = machine_in(Path::new("/"), &[]);
    assert_eq!(find_gits_folder(Path::new("/"), &root_machine), None);
}

#[test]
fn every_operation_marker_file_is_read_as_git_prompt_does() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("ops-repo", &["--initial-branch=main"]);
    let git_folder: PathBuf = repository.join(".git");

    clean_markers(&git_folder);
    assert_eq!(read_operation_in_progress(&git_folder), None);

    // rebase-merge: kind and progress branches.
    fs::create_dir_all(git_folder.join("rebase-merge")).expect("make rebase-merge");
    assert_eq!(
        read_operation_in_progress(&git_folder),
        Some(OperationInProgress {
            kind: OperationKind::Rebase,
            progress: None,
        })
    );
    write_file(
        &git_folder.join("rebase-merge/msgnum"),
        &format!("{REBASE_STEP}\n"),
    );
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("rebase")
            .progress,
        None
    );
    write_file(
        &git_folder.join("rebase-merge/end"),
        &format!("{REBASE_TOTAL}\n"),
    );
    write_file(&git_folder.join("rebase-merge/msgnum"), "\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("rebase")
            .progress,
        None
    );
    write_file(
        &git_folder.join("rebase-merge/msgnum"),
        &format!("{REBASE_STEP}\n"),
    );
    write_file(&git_folder.join("rebase-merge/end"), "\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("rebase")
            .progress,
        None
    );
    write_file(
        &git_folder.join("rebase-merge/end"),
        &format!("{REBASE_TOTAL}\n"),
    );
    assert_eq!(
        read_operation_in_progress(&git_folder),
        Some(OperationInProgress {
            kind: OperationKind::Rebase,
            progress: Some(OperationProgress {
                step: String::from(REBASE_STEP),
                total: String::from(REBASE_TOTAL),
            }),
        })
    );
    write_file(&git_folder.join("MERGE_HEAD"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("rebase wins")
            .kind,
        OperationKind::Rebase
    );
    clean_markers(&git_folder);

    // rebase-apply: rebasing, applying and neither.
    fs::create_dir_all(git_folder.join("rebase-apply")).expect("make rebase-apply");
    write_file(
        &git_folder.join("rebase-apply/next"),
        &format!("{APPLY_STEP}\n"),
    );
    write_file(
        &git_folder.join("rebase-apply/last"),
        &format!("{APPLY_TOTAL}\n"),
    );
    assert_eq!(
        read_operation_in_progress(&git_folder),
        Some(OperationInProgress {
            kind: OperationKind::ApplyMailboxOrRebase,
            progress: Some(OperationProgress {
                step: String::from(APPLY_STEP),
                total: String::from(APPLY_TOTAL),
            }),
        })
    );
    write_file(&git_folder.join("rebase-apply/rebasing"), "");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("rebasing")
            .kind,
        OperationKind::Rebase
    );
    fs::remove_file(git_folder.join("rebase-apply/rebasing")).expect("remove rebasing");
    write_file(&git_folder.join("rebase-apply/applying"), "");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("applying")
            .kind,
        OperationKind::ApplyMailbox
    );
    write_file(&git_folder.join("MERGE_HEAD"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("rebase-apply wins")
            .kind,
        OperationKind::ApplyMailbox
    );
    clean_markers(&git_folder);

    // MERGE_HEAD.
    write_file(&git_folder.join("MERGE_HEAD"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder),
        Some(OperationInProgress {
            kind: OperationKind::Merge,
            progress: None,
        })
    );
    write_file(&git_folder.join("BISECT_LOG"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("merge wins")
            .kind,
        OperationKind::Merge
    );
    clean_markers(&git_folder);

    // Sequencer head files and priority.
    write_file(&git_folder.join("CHERRY_PICK_HEAD"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("cherry-pick")
            .kind,
        OperationKind::CherryPick
    );
    write_file(&git_folder.join("REVERT_HEAD"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("cherry-pick wins")
            .kind,
        OperationKind::CherryPick
    );
    fs::remove_file(git_folder.join("CHERRY_PICK_HEAD")).expect("remove cherry pick head");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("revert")
            .kind,
        OperationKind::Revert
    );
    clean_markers(&git_folder);

    // BISECT_LOG.
    write_file(&git_folder.join("BISECT_LOG"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("bisect")
            .kind,
        OperationKind::Bisect
    );
    clean_markers(&git_folder);

    // sequencer/todo.
    let todo_cases: &[(&str, Option<OperationKind>)] = &[
        ("pick abc\n", Some(OperationKind::CherryPick)),
        ("p abc\n", Some(OperationKind::CherryPick)),
        ("p\tabc\n", Some(OperationKind::CherryPick)),
        ("pick\tabc\n", Some(OperationKind::CherryPick)),
        ("revert abc\n", Some(OperationKind::Revert)),
        ("revert\tabc\n", Some(OperationKind::Revert)),
        ("pick\n", None),
        ("unknown abc\n", None),
        ("", None),
        ("\n", None),
    ];
    for (todo_content, expected) in todo_cases.iter() {
        clean_markers(&git_folder);
        write_file(&git_folder.join("sequencer/todo"), todo_content);
        let answer: Option<OperationInProgress> = read_operation_in_progress(&git_folder);
        let expected_kind: Option<OperationKind> = expected.clone();
        assert_eq!(
            // `return` inside the closure satisfies the implicit-return lint.
            answer.map(|operation| return operation.kind),
            expected_kind,
            "todo {todo_content:?}"
        );
    }

    clean_markers(&git_folder);
    fs::create_dir_all(git_folder.join("sequencer")).expect("make sequencer folder");
    assert_eq!(read_operation_in_progress(&git_folder), None);

    write_file(&git_folder.join("sequencer/todo"), "pick abc\n");
    write_file(&git_folder.join("BISECT_LOG"), "x\n");
    assert_eq!(
        read_operation_in_progress(&git_folder)
            .expect("sequencer wins")
            .kind,
        OperationKind::CherryPick
    );
}

#[test]
fn segments_known_at_once_gathers_every_value() {
    let scratch = ScratchFolder::new();
    let repository: PathBuf = scratch.repository("segments-repo", &["--initial-branch=main"]);
    write_file(&repository.join(".git/MERGE_HEAD"), "x\n");
    let fake_root: PathBuf = scratch.dir("fake-root");
    write_file(
        &fake_root.join("proc/self/status"),
        &format!("Uid:\t{OTHER_ID}\t{OTHER_ID}\t{OTHER_ID}\t{OTHER_ID}\n"),
    );
    write_file(
        &fake_root.join("etc/passwd"),
        &format!("alice:x:{OTHER_ID}:{OTHER_ID}:Alice:/home/alice:/bin/sh\n"),
    );
    write_file(
        &fake_root.join("proc/sys/kernel/hostname"),
        "work.example\n",
    );
    write_file(&fake_root.join(".dockerenv"), "");
    let machine: MachineThePromptRunsOn = machine_in(
        &fake_root,
        &[
            ("LOGNAME", "bob"),
            ("SSH_CONNECTION", "x"),
            (
                "GIT_CEILING_DIRECTORIES",
                scratch.path().to_str().expect("utf8"),
            ),
        ],
    );
    let segments = read_segments_known_at_once(&repository, &machine);
    assert_eq!(segments.folder, repository);
    assert_eq!(
        segments.git_branch,
        Some(BranchFromHead::OnBranch(String::from("main")))
    );
    assert_eq!(
        segments.git_operation,
        Some(OperationInProgress {
            kind: OperationKind::Merge,
            progress: None,
        })
    );
    assert_eq!(segments.user_and_host.user, Some(String::from("alice")));
    assert_eq!(segments.user_and_host.host, Some(String::from("work")));
    assert_eq!(
        segments.container_or_network_namespace,
        Some(ContainerOrNetworkNamespaceMarker::Container(String::from(
            "Docker"
        )))
    );

    let empty_root: PathBuf = scratch.dir("empty-root");
    let no_repo: PathBuf = scratch.dir("empty-work");
    let no_repo_machine: MachineThePromptRunsOn = machine_in(
        &empty_root,
        &[(
            "GIT_CEILING_DIRECTORIES",
            scratch.path().to_str().expect("utf8"),
        )],
    );
    let no_segments = read_segments_known_at_once(&no_repo, &no_repo_machine);
    assert_eq!(no_segments.folder, no_repo);
    assert_eq!(no_segments.git_branch, None);
    assert_eq!(no_segments.git_operation, None);
    assert_eq!(no_segments.user_and_host.user, None);
    assert_eq!(no_segments.user_and_host.host, None);
    assert_eq!(no_segments.container_or_network_namespace, None);
}
