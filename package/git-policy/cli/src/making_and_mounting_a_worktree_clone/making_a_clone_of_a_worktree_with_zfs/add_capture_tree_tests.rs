//! Controls for the shared walk of tracked paths:
//!  a file,
//!  a link,
//!  an absent path and a folder,
//!  each read below one held root,
//!  and the refusal a folder on the way earns.

use super::{
    FoundFacts,
    FoundKind,
    walk_paths,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// One fixture tree:
/// a file,
/// a link,
/// a folder and no `gone.txt`.
fn a_tree(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    std::fs::write(root.join("a.txt"), b"a\n").expect("the file");
    std::os::unix::fs::symlink("a.txt", root.join("link")).expect("the link");
    std::fs::create_dir(root.join("folder")).expect("the folder");
    return root;
}

#[test]
fn every_kind_the_walk_meets_is_read() {
    let root: PathBuf = a_tree("walk-kinds");
    let paths: Vec<&[u8]> = vec![b"a.txt", b"link", b"gone.txt"];
    let mut seen: Vec<(String, FoundFacts)> = Vec::new();
    walk_paths(
        root.as_path(),
        paths.iter(),
        |path| return path,
        |_item, path, found, _parent, _name| {
            seen.push((path.display().to_string(), found.clone()));
            return Ok(());
        },
    )
    .expect("the walk reads the tree");
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0].1.kind, FoundKind::Regular);
    assert_eq!(seen[0].1.size, 2);
    assert_eq!(seen[1].1.kind, FoundKind::Link);
    assert_eq!(seen[1].1.link_target.as_deref(), Some(b"a.txt".as_slice()));
    assert_eq!(
        seen[2].1.kind,
        FoundKind::Absent,
        "nothing at the path is a fact the proof compares"
    );
    remove(root.as_path());
}

#[test]
fn a_path_whose_folder_is_gone_is_absent_and_has_no_folder_to_open() {
    let root: PathBuf = a_tree("walk-missing-folder");
    // The second path shares the first's missing folder, which the walk holds on to.
    let paths: Vec<&[u8]> = vec![b"gone/first", b"gone/second", b"a.txt"];
    let mut seen: Vec<(FoundKind, bool)> = Vec::new();
    walk_paths(
        root.as_path(),
        paths.iter(),
        |path| return path,
        |_item, _path, found, parent, _name| {
            seen.push((found.kind, parent.is_some()));
            return Ok(());
        },
    )
    .expect("a folder that is not there is no refusal");
    assert_eq!(
        seen,
        vec![
            (FoundKind::Absent, false),
            (FoundKind::Absent, false),
            (FoundKind::Regular, true),
        ]
    );
    remove(root.as_path());
}

/// Only a folder that is not there leaves its paths absent.
/// A file standing where the folder was stays a refusal,
/// as a link does.
#[test]
fn a_folder_that_became_a_file_is_refused() {
    let root: PathBuf = a_tree("walk-file-parent");
    let through_file: Vec<&[u8]> = vec![b"a.txt/below"];
    let refusal: String = walk_paths(
        root.as_path(),
        through_file.iter(),
        |path| return path,
        |_item, _path, _found, _parent, _name| return Ok(()),
    )
    .expect_err("a file stands where the folder was");
    assert!(
        refusal.contains("cannot be opened without a link"),
        "{refusal}"
    );
    remove(root.as_path());
}

#[test]
fn a_folder_and_a_climbing_path_are_refused() {
    let root: PathBuf = a_tree("walk-refusals");
    let folders: Vec<&[u8]> = vec![b"folder"];
    let refusal: String = walk_paths(
        root.as_path(),
        folders.iter(),
        |path| return path,
        |_item, _path, _found, _parent, _name| return Ok(()),
    )
    .expect_err("a folder is no file the route proves");
    assert!(refusal.contains("is a folder"), "{refusal}");
    let climbing: Vec<&[u8]> = vec![b"../outside"];
    let climbs: String = walk_paths(
        root.as_path(),
        climbing.iter(),
        |path| return path,
        |_item, _path, _found, _parent, _name| return Ok(()),
    )
    .expect_err("a path that climbs out is no tracked path");
    assert!(climbs.contains("not a plain relative path"), "{climbs}");
    remove(root.as_path());
}

#[test]
fn a_visit_that_refuses_stops_the_walk() {
    let root: PathBuf = a_tree("walk-visit");
    let paths: Vec<&[u8]> = vec![b"a.txt", b"link"];
    let mut visited: usize = 0;
    let refusal: String = walk_paths(
        root.as_path(),
        paths.iter(),
        |path| return path,
        |_item, _path, _found, _parent, _name| {
            visited += 1;
            return Err(String::from("the control refused"));
        },
    )
    .expect_err("the visit refused");
    assert_eq!(refusal, "the control refused");
    assert_eq!(visited, 1, "the walk stopped at the first refusal");
    remove(root.as_path());
}

#[test]
fn the_shared_path_is_one_plain_name_at_a_time() {
    // A path whose parent is a link is refused rather than followed: the walk
    // opens each folder with `openat2`'s no-symlink rule.
    let root: PathBuf = a_tree("walk-link-parent");
    std::fs::create_dir(root.join("real")).expect("the real folder");
    std::fs::write(root.join("real").join("f.txt"), b"f\n").expect("the file");
    std::os::unix::fs::symlink("real", root.join("linked")).expect("the folder link");
    let through_link: Vec<&[u8]> = vec![b"linked/f.txt"];
    let refusal: String = walk_paths(
        root.as_path(),
        through_link.iter(),
        |path| return path,
        |_item, _path, _found, _parent, _name| return Ok(()),
    )
    .expect_err("a folder reached through a link is refused");
    assert!(
        refusal.contains("cannot be opened without a link"),
        "{refusal}"
    );
    let _kept: &Path = root.as_path();
    remove(root.as_path());
}

/// The walk owns a root and one open parent.
/// A visitor borrows the parent.
/// Duplicating it at every path can fail even when all the handles needed to read the path are open.
#[test]
fn tracked_names_do_not_need_a_spare_descriptor_for_every_visit() {
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::{
        child_directory,
        leave_free,
        restore_limit,
        set_soft_limit,
        started_this_test_in_a_child,
        open_descriptors,
    };
    let Some(root) = child_directory() else {
        started_this_test_in_a_child(
            module_path!(),
            "tracked_names_do_not_need_a_spare_descriptor_for_every_visit",
            Some(fixture("tracked-folder-borrow").as_path()),
        );
        return;
    };
    let paths = ["first", "second"];
    for name in paths {
        std::fs::write(root.join(name), b"tracked").expect("write a tracked file");
    }
    // Keep the open root and the cached parent, with no spare slot for a per-file duplicate.
    const ROOT_AND_CACHED_PARENT: usize = 2;
    let limit =
        u64::try_from(open_descriptors() + ROOT_AND_CACHED_PARENT).expect("a descriptor count");
    let before = set_soft_limit(limit);
    let filled = leave_free(ROOT_AND_CACHED_PARENT);
    let mut visits = Vec::new();
    let result = walk_paths(
        &root,
        paths.iter(),
        |item| return item.as_bytes(),
        |_item, path, found, parent, _name| {
            assert!(
                parent
                    .expect("the path stands in an open folder")
                    .metadata()
                    .expect("the borrowed parent is open")
                    .is_dir()
            );
            assert_eq!(found.kind, FoundKind::Regular);
            visits.push(path.to_path_buf());
            return Ok(());
        },
    );
    drop(filled);
    restore_limit(before);
    result.expect("reading sibling facts needs only the root and cached parent");
    assert_eq!(visits, paths.map(PathBuf::from));
    remove(&root);
}
