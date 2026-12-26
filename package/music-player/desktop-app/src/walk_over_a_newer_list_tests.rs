//! The rules by which a finished walk is compared with a list that changed meanwhile.

/// The parent module's function.
use super::*;

/// The folder the lists are under;
/// nothing is read from it.
const ROOT: &str = "/m";

/// The named files under the folder.
fn files(names: &[&str]) -> Vec<PathBuf> {
    return names
        .iter()
        .map(|name| return Path::new(ROOT).join(name))
        .collect();
}

/// Compare a walk that found `walked` and was asked about `base` with the list `current`.
fn compared(
    base: &[&str],
    walked: &[&str],
    current: &[&str],
) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let root: &Path = Path::new(ROOT);
    let relisted: Relisted =
        crate::folder_question::relist(Arc::new(files(base)), root, files(walked), &[]);
    let newer: Arc<Vec<PathBuf>> = Arc::new(files(current));
    let over: Relisted = over_a_newer_list(relisted, Arc::clone(&newer), root);
    assert!(
        Arc::ptr_eq(&over.base, &newer),
        "compared with the newer list"
    );
    let list: Vec<PathBuf> = match over.list {
        Some(found) => found.tracks.to_vec(),
        None => newer.to_vec(),
    };
    return (list, over.removed);
}

#[test]
fn what_arrived_since_the_walk_began_and_it_did_not_see_is_kept() {
    let (list, removed) = compared(
        &["a.flac", "c.flac"],
        &["a.flac", "c.flac"],
        &["a.flac", "b.flac", "c.flac"],
    );
    assert_eq!(list, files(&["a.flac", "b.flac", "c.flac"]));
    assert_eq!(removed, files(&[]));
}

#[test]
fn what_left_since_the_walk_began_and_it_still_saw_is_left_out() {
    let (list, removed) = compared(
        &["a.flac", "b.flac", "c.flac"],
        &["a.flac", "b.flac", "c.flac"],
        &["c.flac"],
    );
    assert_eq!(list, files(&["c.flac"]));
    assert_eq!(
        removed,
        files(&["a.flac", "b.flac"]),
        "their listings are forgotten"
    );
}

#[test]
fn what_only_the_walk_found_or_missed_is_taken_from_it() {
    let (list, removed) = compared(
        &["a.flac", "b.flac"],
        &["a.flac", "d.flac", "sub/e.flac"],
        &["a.flac", "b.flac", "c.flac"],
    );
    assert_eq!(list, files(&["a.flac", "c.flac", "d.flac", "sub/e.flac"]));
    assert_eq!(removed, files(&["b.flac"]));
}
