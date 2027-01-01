//! Controls for the shared walk of tracked paths:
//!  a file,
//!  a link,
//!  an absent path and a folder,
//!  each read below one held root,
//!  and the refusal a folder on the way earns.

use super::{
    FoundFacts,
    FoundKind,
    PathWalk,
    examine_one_path,
    open_walk_root,
};
use super::super::add_capture_tree_parallel_walk::{
    walk_paths_through_visitor_with_workers,
    walk_workers,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    PARALLEL_BREAK_EVEN_ENTRIES,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
use std::time::Duration;

/// What:
///  Walk one item per tracked path in one turn with two closures,
///  the form the small-tree controls below use.
/// Why:
///  The controls keep a borrowed closure state,
///  and the serial loop shares every path read with the shipped walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// walkPaths(root, items, (item) => item.path, (item, path, found, parent, name) => { ... });
/// ```
fn visit_with_closure<T, F>(
    state: (&T, &mut F),
    path: &Path,
    found: &FoundFacts,
    parent: Option<&std::fs::File>,
    name: &OsStr,
) -> Result<(), String>
where
    F: FnMut(&T, &Path, &FoundFacts, Option<&std::fs::File>, &OsStr) -> Result<(), String>,
{
    let (item, visit) = state;
    return visit(item, path, found, parent, name);
}

fn walk_paths<'a, T: 'a>(
    root_path: &Path,
    items: impl IntoIterator<Item = &'a T>,
    path_of: impl for<'i> Fn(&'i T) -> &'i [u8],
    mut visit: impl FnMut(&T, &Path, &FoundFacts, Option<&std::fs::File>, &OsStr) -> Result<(), String>,
) -> Result<(), String> {
    let root: std::fs::File = open_walk_root(root_path)?;
    let mut cached: Option<(PathBuf, Option<std::fs::File>)> = None;
    for item in items {
        let visited: Result<(), String> = examine_one_path(
            &root,
            &mut cached,
            path_of(item),
            (item, &mut visit),
            visit_with_closure,
        )?;
        visited?;
    }
    return Ok(());
}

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

/// One entry of a walk a control drives by its index.
struct TestItem {
    index: usize,
    path: Vec<u8>,
}

/// The items a control walk reads,
/// each a missing file in the root.
fn test_items(count: usize) -> Vec<TestItem> {
    return (0..count)
        .map(|index| {
            return TestItem {
                index,
                path: format!("p{index:02}").into_bytes(),
            };
        })
        .collect();
}

/// What the two-refusal control waits on.
#[derive(Default)]
struct TwoRefusalState {
    later_refused: bool,
}

/// The walker of the two-refusal control:
/// the later entry refuses before the earlier one does.
struct TwoRefusalWalk {
    state: Arc<(Mutex<TwoRefusalState>, Condvar)>,
    later: usize,
    earlier: usize,
}

impl PathWalk for TwoRefusalWalk {
    type Item = TestItem;
    type Slice = Vec<usize>;
    type Output = Vec<usize>;

    fn path_of<'a>(
        &self,
        item: &'a Self::Item,
    ) -> &'a [u8] {
        return item.path.as_slice();
    }

    fn new_slice(&self) -> Vec<usize> {
        return Vec::new();
    }

    fn visit(
        &self,
        slice: &mut Vec<usize>,
        item: &Self::Item,
        _path: &Path,
        _found: &FoundFacts,
        _parent: Option<&std::fs::File>,
        _name: &OsStr,
    ) -> Result<(), String> {
        if item.index == self.later {
            let mut state = self.state.0.lock().expect("the gate's lock");
            state.later_refused = true;
            self.state.1.notify_all();
            drop(state);
            return Err(String::from("the later refusal"));
        }
        if item.index == self.earlier {
            let held = self.state.0.lock().expect("the gate's lock");
            let (state, timeout) = self
                .state
                .1
                .wait_timeout_while(held, Duration::from_secs(5), |waiting| {
                    return !waiting.later_refused;
                })
                .expect("the gate's wait");
            if timeout.timed_out() || !state.later_refused {
                return Err(String::from(
                    "the walk ran in one turn, so the later refusal was never met first",
                ));
            }
            return Err(String::from("the earlier refusal"));
        }
        slice.push(item.index);
        return Ok(());
    }

    fn finish(
        &self,
        slice: Vec<usize>,
    ) -> Vec<usize> {
        return slice;
    }
}

#[test]
fn the_first_refusal_in_entry_order_is_named_although_a_later_part_met_one_first() {
    let root: PathBuf = fixture("walk-two-refusals");
    let items: Vec<TestItem> = test_items(PARALLEL_BREAK_EVEN_ENTRIES * 2);
    let later: usize = items.len() / 2 + items.len() / 8;
    let earlier: usize = items.len() / 8;
    let walker = TwoRefusalWalk {
        state: Arc::new((Mutex::new(TwoRefusalState::default()), Condvar::new())),
        later,
        earlier,
    };
    let refusal: String = walk_paths_through_visitor_with_workers(root.as_path(), items, walker, 2)
        .expect_err("the walk refused");
    assert_eq!(refusal, "the earlier refusal");
    remove(root.as_path());
}

/// What the refusal-ends-others control waits on.
#[derive(Default)]
struct StopState {
    later_started: bool,
    refusing_part_ended: bool,
}

/// How long either part of the refusal-ends-others control waits for the other.
/// It only ends a walk that hangs;
/// a walk that works never reaches it,
/// however slow the machine is.
const A_HANGING_PART_ENDS_AFTER: Duration = Duration::from_secs(60);

/// The entries one part of the refusal-ends-others control kept,
/// and the word that the part ended.
/// The walk drops this only after it told the other parts to stop,
/// so whoever waits for the word looks after the stop was given and not in the moment before.
struct PartThatTellsItsEnd {
    kept: Vec<usize>,
    refused: bool,
    state: Arc<(Mutex<StopState>, Condvar)>,
}

impl Drop for PartThatTellsItsEnd {
    fn drop(&mut self) {
        if !self.refused {
            return;
        }
        self.state
            .0
            .lock()
            .expect("the gate's lock")
            .refusing_part_ended = true;
        self.state.1.notify_all();
    }
}

/// The walker of the refusal-ends-others control:
/// the first slice refuses once the later slice has begun,
/// and the later slice waits until the refusing slice has ended.
struct StopWalk {
    state: Arc<(Mutex<StopState>, Condvar)>,
    seen: Arc<Mutex<Vec<usize>>>,
    earlier: usize,
    later_start: usize,
}

impl PathWalk for StopWalk {
    type Item = TestItem;
    type Slice = PartThatTellsItsEnd;
    type Output = Vec<usize>;

    fn path_of<'a>(
        &self,
        item: &'a Self::Item,
    ) -> &'a [u8] {
        return item.path.as_slice();
    }

    fn new_slice(&self) -> PartThatTellsItsEnd {
        return PartThatTellsItsEnd {
            kept: Vec::new(),
            refused: false,
            state: Arc::clone(&self.state),
        };
    }

    fn visit(
        &self,
        slice: &mut PartThatTellsItsEnd,
        item: &Self::Item,
        _path: &Path,
        _found: &FoundFacts,
        _parent: Option<&std::fs::File>,
        _name: &OsStr,
    ) -> Result<(), String> {
        self.seen.lock().expect("the seen lock").push(item.index);
        if item.index == self.later_start {
            let mut held = self.state.0.lock().expect("the gate's lock");
            held.later_started = true;
            self.state.1.notify_all();
            let (state, timeout) = self
                .state
                .1
                .wait_timeout_while(held, A_HANGING_PART_ENDS_AFTER, |waiting| {
                    return !waiting.refusing_part_ended;
                })
                .expect("the gate's wait");
            if timeout.timed_out() || !state.refusing_part_ended {
                return Err(String::from("the earlier part never refused"));
            }
            return Ok(());
        }
        if item.index == self.earlier {
            let held = self.state.0.lock().expect("the gate's lock");
            let (state, timeout) = self
                .state
                .1
                .wait_timeout_while(held, A_HANGING_PART_ENDS_AFTER, |waiting| {
                    return !waiting.later_started;
                })
                .expect("the gate's wait");
            if timeout.timed_out() || !state.later_started {
                return Err(String::from("the other part never started"));
            }
            slice.refused = true;
            return Err(String::from("the first refusal"));
        }
        slice.kept.push(item.index);
        return Ok(());
    }

    fn finish(
        &self,
        mut slice: PartThatTellsItsEnd,
    ) -> Vec<usize> {
        return std::mem::take(&mut slice.kept);
    }
}

#[test]
fn a_refusal_in_one_part_ends_the_other_parts_soon() {
    let root: PathBuf = fixture("walk-refusal-ends-others");
    let items: Vec<TestItem> = test_items(PARALLEL_BREAK_EVEN_ENTRIES * 4);
    let seen: Arc<Mutex<Vec<usize>>> = Arc::new(Mutex::new(Vec::new()));
    let later_start: usize = items.len() / 2;
    let walker = StopWalk {
        state: Arc::new((Mutex::new(StopState::default()), Condvar::new())),
        seen: Arc::clone(&seen),
        earlier: 2,
        later_start,
    };
    let refusal: String = walk_paths_through_visitor_with_workers(root.as_path(), items, walker, 2)
        .expect_err("the walk refused");
    assert_eq!(refusal, "the first refusal");
    let visited: Vec<usize> = seen.lock().expect("the seen lock").clone();
    let later_visits: usize = visited
        .iter()
        .filter(|index| return **index >= later_start)
        .count();
    assert_eq!(
        later_visits, 1,
        "the later slice visits the entry it held when the refusal came, and none after it"
    );
    remove(root.as_path());
}

#[test]
fn a_small_tree_uses_one_worker_and_a_large_one_uses_the_host_budget() {
    let host = HostResources {
        parallelism: 64,
        memory_available: None,
    };
    assert_eq!(
        walk_workers(PARALLEL_BREAK_EVEN_ENTRIES - 1, &host),
        1,
        "a small tree starts no thread"
    );
    assert!(
        walk_workers(PARALLEL_BREAK_EVEN_ENTRIES * 8, &host) > 1,
        "a large tree uses more than one worker on a host with room"
    );
    let one_cpu = HostResources {
        parallelism: 1,
        memory_available: None,
    };
    assert_eq!(
        walk_workers(PARALLEL_BREAK_EVEN_ENTRIES * 8, &one_cpu),
        1,
        "a host with one processor gives one worker"
    );
}
