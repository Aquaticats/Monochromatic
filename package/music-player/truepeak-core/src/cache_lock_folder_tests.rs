//! One lock folder for each unit,
//! whatever changes,
//! and at every moment one that opens.

/// Import the cache under test and its rows.
use crate::cache_flow::{
    Cache,
    Listed,
    Opened,
    StopAfter,
};
/// Import the identity every cache test uses.
use crate::policy::CacheIdentity;

/// Import sorted sets for comparing folder names.
use std::collections::BTreeSet;
/// Import filesystem helpers for the disposable folder.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// The secret the tests' keystore answers.
const SECRET: [u8; 32] = [0x3C_u8; 32];
/// The identity of the measurements,
/// which the locks do not depend on.
const IDENTITY: CacheIdentity = CacheIdentity {
    policy_id: 1,
    meter_id: 2,
    decoder_stack_id: 3,
    schema_version: 2,
};
/// Files of one unit.
const FILES: u64 = 20;
/// Renewals each after one changed file.
const CHANGES: u64 = 30;

/// A disposable folder under the crate's build folder,
/// removed when dropped.
struct Scratch(PathBuf);

/// Making the folder.
impl Scratch {
    /// Make the folder anew.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("lock-folders-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch folder");
        return Scratch(dir);
    }
}

/// Cleaning up.
impl Drop for Scratch {
    /// Remove the folder again.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A unit of `FILES` files whose lengths start at `base`.
fn unit(base: u64) -> Vec<Listed> {
    return (0..FILES)
        .map(|index| {
            return Listed {
                folder: Vec::new(),
                name: format!("{index:02}.flac"),
                size: base + index * 13,
                mtime_ns: i128::from(1_700_000_000_000_000_123_u64 + index * 7_000_000_001),
                btime_ns: None,
            };
        })
        .collect();
}

/// The cache under `root`,
/// opened by the keystore's answer.
fn open(root: &Path) -> Cache {
    let mut cache = Cache::open(root, IDENTITY, 16 << 20, 4 << 20).expect("cache opens");
    cache
        .unlock(&[], Some(Some(SECRET)), &mut |_| return None)
        .expect("cache unlocks");
    return cache;
}

/// Renew the locks of `view`,
/// marking the rows in `fresh`.
fn renew(
    cache: &mut Cache,
    view: &[Listed],
    fresh: &[usize],
) -> std::io::Result<u64> {
    let marks: Vec<bool> = (0..view.len()).map(|index| return fresh.contains(&index)).collect();
    return cache.relock(view, &marks, &vec![None; view.len()]);
}

/// Names of the folders under `locks/`.
fn folders(root: &Path) -> BTreeSet<String> {
    return fs::read_dir(root.join("locks"))
        .expect("locks folder")
        .map(|entry| return entry.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
}

/// Whether the cache opens with no keystore from `view`'s lengths and times.
fn opens(
    root: &Path,
    view: &[Listed],
) -> bool {
    let mut cache = Cache::open(root, IDENTITY, 16 << 20, 4 << 20).expect("cache opens");
    return cache
        .unlock(view, None, &mut |_| return None)
        .expect("unlock answers")
        == Opened::TimeLock;
}

/// Change the time of one file,
/// a different one and a different time at each `step`.
fn change(
    view: &mut [Listed],
    step: u64,
) -> usize {
    let index = usize::try_from(step % FILES).expect("small");
    view[index].mtime_ns = i128::from(1_800_000_000_000_000_123_u64 + step * 1_000_000_007);
    return index;
}

/// Changes of single files rename the unit many times and leave one folder.
#[test]
fn a_unit_renamed_by_changes_keeps_one_folder() {
    let scratch = Scratch::new("renamed");
    let mut view = unit(1000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first renewal");
    let first = folders(&scratch.0);
    for step in 0..CHANGES {
        let changed = change(&mut view, step);
        let mut reopened = open(&scratch.0);
        renew(&mut reopened, &view, &[changed]).expect("renewal");
        assert_eq!(folders(&scratch.0), first, "after change {step}");
    }
    assert!(opens(&scratch.0, &view), "the folder opens the cache");
}

/// A change no caller marks is still renewed.
#[test]
fn changes_without_a_mark_renew_the_folder() {
    let scratch = Scratch::new("unmarked");
    let mut view = unit(1000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first renewal");
    for step in 0..FILES / 2 {
        change(&mut view, step);
        let written = renew(&mut cache, &view, &[]).expect("renewal");
        assert!(written > 0, "change {step} was not renewed");
    }
    assert!(opens(&scratch.0, &view), "half the files changed one by one");
}

/// Another unit's folder stays.
#[test]
fn another_units_folder_stays() {
    let scratch = Scratch::new("other");
    let mut view = unit(1000);
    let other = unit(9000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first unit");
    renew(&mut cache, &other, &[]).expect("other unit");
    for step in 0..CHANGES {
        let changed = change(&mut view, step);
        renew(&mut cache, &view, &[changed]).expect("renewal");
    }
    assert_eq!(folders(&scratch.0).len(), 2);
    assert!(opens(&scratch.0, &view) && opens(&scratch.0, &other));
}

/// A folder left beside the unit's own,
/// as earlier renewals left them,
/// goes at the next renewal.
/// The table names it no longer,
/// which is also how a kill leaves a folder the table lost.
#[test]
fn a_folder_left_from_before_goes() {
    let scratch = Scratch::new("left");
    let view = unit(1000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first renewal");
    let own = folders(&scratch.0).into_iter().next().expect("one folder");
    let left = scratch.0.join("locks").join("00000000000000aa");
    fs::create_dir_all(&left).expect("left folder");
    for entry in fs::read_dir(scratch.0.join("locks").join(&own)).expect("own folder") {
        let entry = entry.expect("entry");
        fs::copy(entry.path(), left.join(entry.file_name())).expect("copied");
    }
    let mut changed_view = view.clone();
    let changed = change(&mut changed_view, 1);
    renew(&mut open(&scratch.0), &changed_view, &[changed]).expect("renewal");
    assert_eq!(folders(&scratch.0), BTreeSet::from([own]));
}

/// A table written before units had samples is read,
/// and its folders of this unit become one.
#[test]
fn folders_of_an_old_table_become_one() {
    let scratch = Scratch::new("old-table");
    let mut view = unit(1000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first renewal");
    // Forgetting the table leaves the folder as an earlier renewal under another name would.
    fs::remove_file(scratch.0.join("units")).expect("table removed");
    let changed = change(&mut view, 1);
    renew(&mut open(&scratch.0), &view, &[changed]).expect("renewal");
    assert_eq!(folders(&scratch.0).len(), 1, "the folder is taken over, not doubled");
    assert!(opens(&scratch.0, &view));
}

/// Two views of the same files with different times,
/// each with Opus locks from the same contents,
/// keep a folder each also when the table is lost.
#[test]
fn another_views_folder_of_the_same_contents_stays() {
    let scratch = Scratch::new("views");
    let mut first = unit(1000);
    for row in &mut first {
        row.name = row.name.replace(".flac", ".opus");
    }
    let mut second = first.clone();
    for row in &mut second {
        row.mtime_ns += 5_000_000_000;
    }
    let contents: Vec<Option<u128>> = (0..first.len()).map(|index| return Some(index as u128 + 1)).collect();
    let marks: Vec<bool> = vec![true; first.len()];
    let mut cache = open(&scratch.0);
    cache.relock(&first, &marks, &contents).expect("first view");
    fs::remove_file(scratch.0.join("units")).expect("table removed");
    open(&scratch.0).relock(&second, &marks, &contents).expect("second view");
    assert!(opens(&scratch.0, &first), "the first view's time locks stay");
    assert!(opens(&scratch.0, &second));
}

/// Stopped between any two steps,
/// a folder opens the cache,
/// and the next renewal finishes the work.
#[test]
fn a_renewal_stopped_between_steps_leaves_a_folder_that_opens() {
    for stop in [StopAfter::Written, StopAfter::Removed] {
        let scratch = Scratch::new(&format!("stopped-{stop:?}"));
        let mut view = unit(1000);
        let mut cache = open(&scratch.0);
        renew(&mut cache, &view, &[]).expect("first renewal");
        // A folder from before, so there is something to remove.
        let own = folders(&scratch.0).into_iter().next().expect("one folder");
        let left = scratch.0.join("locks").join("00000000000000aa");
        fs::create_dir_all(&left).expect("left folder");
        for entry in fs::read_dir(scratch.0.join("locks").join(&own)).expect("own folder") {
            let entry = entry.expect("entry");
            fs::copy(entry.path(), left.join(entry.file_name())).expect("copied");
        }
        let changed = change(&mut view, 1);
        let mut stopped = open(&scratch.0);
        stopped.stop_after = Some(stop);
        renew(&mut stopped, &view, &[changed]).expect_err("the renewal stops");
        assert!(opens(&scratch.0, &view), "stopped after {stop:?}");
        renew(&mut open(&scratch.0), &view, &[changed]).expect("next renewal");
        assert_eq!(folders(&scratch.0).len(), 1, "after {stop:?}");
        assert!(opens(&scratch.0, &view));
    }
}
