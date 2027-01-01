//! Read-only inspection of disposable copies and the ordered moves that follow it.

use super::{Aside, set_aside_copies};
use super::super::set_aside_entries::sweep_containers_in_worktree_folders::watch_folders_listed;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::make_trash;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// One copied worktree lists the one folder that holds its own worktrees.
const WORKTREE_FOLDERS_IN_ONE_COPY: usize = 1;

/// A copied checkout with a real held root and an empty trash.
fn checkout(path: &Path) -> Aside {
    let root = open_root(path).expect("hold the snapshot");
    let trash = make_trash(&root).expect("make its trash");
    return Aside {
        stage: path.to_path_buf(),
        root,
        trash: Some(trash),
        entries: Vec::new(),
        count: 0,
        worktree_folders: vec![PathBuf::from(".claude/worktrees")],
    };
}

/// What:
/// The order of inputs decides the manifest even when the copies differ in size.
/// Why:
/// A worker cannot move a worktree or delete a private stage.
/// The caller must still remove the stage before handing the copy to the service.
#[test]
fn nested_copies_keep_order_and_only_the_caller_removes_a_stage() {
    for workers in [1, 2, 3] {
        let root = fixture("nested-copies-in-order");
        let mut aside = checkout(&root);
        let copies = [PathBuf::from("z"), PathBuf::from("a"), PathBuf::from("m")];
        let stage = PathBuf::from(".claude/worktrees").join(format!("{STAGE_PREFIX}other"));
        for (number, relative) in copies.iter().enumerate() {
            let dir = root.join(relative);
            fs::create_dir_all(dir.join(&stage)).expect("copy");
            fs::write(dir.join(".git"), b"pointer").expect("pointer");
            fs::write(dir.join("keep"), number.to_string()).expect("ordinary file");
        }
        let inside = root.join(&copies[0]).join(&stage);
        fs::write(inside.join("data"), b"private").expect("private file");
        let external = root.join("outside");
        fs::create_dir_all(external.join(&stage)).expect("an unrelated directory");
        std::os::unix::fs::symlink(&external, root.join(&copies[1]).join("link")).expect("link");
        let _checked = aside
            .inspect_copy(&copies[0])
            .expect("inspection found the stage");
        assert!(inside.join("data").is_file(), "inspection must only read");
        assert!(
            root.join("z/.git").is_file(),
            "the pointer belongs to the caller"
        );
        set_aside_copies(&mut aside, &copies, workers).expect("move the copies");
        assert_eq!(aside.count, copies.len());
        let manifest = aside
            .trash
            .expect("trash")
            .finish(aside.entries, true)
            .expect("manifest");
        let moved = root.join(TRASH_PARENT).join(manifest.name);
        for (number, relative) in copies.iter().enumerate() {
            let dir = moved.join(entry_name(number));
            assert_eq!(
                fs::read_to_string(dir.join("keep")).expect("file"),
                number.to_string()
            );
            assert!(!dir.join(".git").exists());
            assert!(!dir.join(&stage).exists());
            assert!(!root.join(relative).exists());
        }
        assert!(external.join(stage).is_dir(), "the link was never followed");
        remove(&root);
    }
}

/// A renamed replacement must retain its pointer and all its contents.
#[test]
fn a_new_directory_at_the_checked_name_never_inherits_the_check() {
    // A reader finding a private stage hands it to the caller for removal.
    // That handoff still belongs to the directory the reader opened.
    for with_stage in [false, true] {
        let root = fixture("nested-copy-replacement");
        let mut aside = checkout(&root);
        let relative = Path::new("copy");
        let copy = root.join(relative);
        fs::create_dir(&copy).expect("old directory");
        if with_stage {
            fs::create_dir_all(
                copy.join(".claude/worktrees")
                    .join(format!("{STAGE_PREFIX}held")),
            )
            .expect("a stage to sweep");
        }
        let checked = aside.inspect_copy(relative).expect("listed");
        fs::rename(&copy, root.join("old")).expect("move the checked directory");
        fs::create_dir(&copy).expect("replacement");
        fs::write(copy.join(".git"), b"new pointer").expect("replacement pointer");
        let error = aside
            .put_copy(relative, Some(checked))
            .expect_err("not the same directory");
        assert!(error.contains("changed after"), "{error}");
        assert_eq!(
            fs::read(copy.join(".git")).expect("pointer stays"),
            b"new pointer"
        );
        assert_eq!(aside.count, 0);
        remove(&root);
    }
}

/// A copied worktree's ordinary directories are never listed,
/// however deep and numerous they are;
/// only the folder that holds its worktrees is.
/// Why:
///   A stage container stands beside the destination of an add,
/// so a copied worktree that carries a whole dependency install needs one listing,
/// not one per target and node_modules folder.
#[test]
fn a_copied_worktree_lists_only_the_folder_that_holds_worktrees() {
    let root = fixture("nested-copy-list-count");
    let mut aside = checkout(&root);
    let relative = Path::new("copy");
    let copy = root.join(relative);
    fs::create_dir_all(copy.join(".claude/worktrees")).expect("worktree folder");
    for branch in 0..6 {
        for depth in 0..6 {
            fs::create_dir_all(copy.join(format!("target/deep{branch}/level{depth}/output")))
                .expect("ordinary deep folder");
            fs::create_dir_all(copy.join(format!("node_modules/pkg{branch}/nested{depth}/dist")))
                .expect("ordinary dependency folder");
        }
    }
    let stage = copy
        .join(".claude/worktrees")
        .join(format!("{STAGE_PREFIX}listed"));
    fs::create_dir(&stage).expect("private stage");
    fs::write(stage.join("data"), b"private").expect("private file");
    let counted: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let watched_root: PathBuf = copy.clone();
    let counted_by_watch: Rc<Cell<usize>> = Rc::clone(&counted);
    watch_folders_listed(Some(Box::new(move |listed| {
        if listed.starts_with(&watched_root) {
            counted_by_watch.set(counted_by_watch.get() + 1);
        }
    })));
    let result = set_aside_copies(&mut aside, &[PathBuf::from(relative)], 1);
    watch_folders_listed(None);
    result.expect("move the copy");
    assert_eq!(
        counted.get(),
        WORKTREE_FOLDERS_IN_ONE_COPY,
        "the sweep lists only the folder that holds the copy's worktrees"
    );
    assert_eq!(aside.count, 1, "the copy itself is set aside");
    assert!(!copy.exists(), "the copy moved into the trash");
    remove(&root);
}

/// A failure at the first name leaves later names and their pointers alone.
#[test]
fn a_failed_inspection_leaves_the_next_worktree_where_it_stands() {
    let root = fixture("nested-copy-stop");
    let mut aside = checkout(&root);
    let copies = [PathBuf::from("absent"), PathBuf::from("present")];
    fs::create_dir(root.join("present")).expect("later copy");
    fs::write(root.join("present/.git"), b"pointer").expect("later pointer");
    let error = set_aside_copies(&mut aside, &copies, 2).expect_err("a missing copy fails");
    assert!(error.contains("absent"), "{error}");
    assert!(root.join("present/.git").is_file());
    assert!(aside.entries.is_empty());
    remove(&root);
}
