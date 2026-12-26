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
    let marks: Vec<bool> = (0..view.len())
        .map(|index| return fresh.contains(&index))
        .collect();
    return cache.relock(view, &marks, &vec![None; view.len()]);
}

/// Names of the folders under `locks/`.
fn folders(root: &Path) -> BTreeSet<String> {
    return fs::read_dir(root.join("locks"))
        .expect("locks folder")
        .map(|entry| {
            return entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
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

/// Copy the files of one lock folder into another.
fn copy_folder(
    from: &Path,
    to: &Path,
) {
    for found in fs::read_dir(from).expect("folder to copy") {
        let file = found.expect("entry");
        fs::copy(file.path(), to.join(file.file_name())).expect("copied");
    }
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
    assert!(
        opens(&scratch.0, &view),
        "half the files changed one by one"
    );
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

/// Put a copy of the one folder there is under another name,
/// which no table names.
fn add_unnamed_folder(root: &Path) -> PathBuf {
    let own = folders(root).into_iter().next().expect("one folder");
    let left = root.join("locks").join("00000000000000aa");
    fs::create_dir_all(&left).expect("left folder");
    copy_folder(&root.join("locks").join(own), &left);
    return left;
}

/// A folder no entry of the table names goes once the next renewal has written the table.
#[test]
fn a_folder_the_table_does_not_name_goes() {
    let scratch = Scratch::new("unnamed");
    let mut view = unit(1000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first renewal");
    let own = folders(&scratch.0);
    add_unnamed_folder(&scratch.0);
    let changed = change(&mut view, 1);
    renew(&mut open(&scratch.0), &view, &[changed]).expect("renewal");
    assert_eq!(folders(&scratch.0), own);
}

/// A table in another form counts as empty:
/// the folders it named go,
/// also another unit's,
/// which is opened by its locks again only once it is renewed.
#[test]
fn a_table_in_another_form_counts_as_empty() {
    let scratch = Scratch::new("other-form");
    let view = unit(1000);
    let other = unit(9000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first unit");
    renew(&mut cache, &other, &[]).expect("other unit");
    let before = folders(&scratch.0);
    // Bytes no key opens stand for any other form.
    fs::write(scratch.0.join("units"), [7_u8; 92]).expect("table replaced");
    renew(&mut open(&scratch.0), &view, &[]).expect("renewal");
    let after = folders(&scratch.0);
    assert_eq!(after.len(), 1, "one folder for the unit renewed");
    assert!(
        after.is_disjoint(&before),
        "a new folder, the named ones are gone"
    );
    assert!(opens(&scratch.0, &view));
    assert!(
        !opens(&scratch.0, &other),
        "the other unit's locks are missing"
    );
    renew(&mut open(&scratch.0), &other, &[]).expect("the other unit again");
    assert!(opens(&scratch.0, &other) && opens(&scratch.0, &view));
}

/// A table that cannot be read removes nothing,
/// and is read again at the next renewal.
#[test]
fn a_table_that_cannot_be_read_removes_nothing() {
    let scratch = Scratch::new("unread");
    let mut view = unit(1000);
    let other = unit(9000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first unit");
    renew(&mut cache, &other, &[]).expect("other unit");
    let before = folders(&scratch.0);
    let table = scratch.0.join("units");
    let aside = scratch.0.join("units.aside");
    let mut reopened = open(&scratch.0);
    // Reading a folder as a file is an input/output error other than "not found".
    fs::rename(&table, &aside).expect("table set aside");
    fs::create_dir(&table).expect("a folder in its place");
    let changed = change(&mut view, 1);
    renew(&mut reopened, &view, &[changed]).expect_err("the renewal is refused");
    assert_eq!(folders(&scratch.0), before);
    fs::remove_dir(&table).expect("folder removed");
    fs::rename(&aside, &table).expect("table back");
    renew(&mut reopened, &view, &[changed]).expect("next renewal");
    assert_eq!(folders(&scratch.0), before, "both units keep their folders");
    assert!(opens(&scratch.0, &view) && opens(&scratch.0, &other));
}

/// A table that cannot be written removes nothing.
#[test]
fn a_table_that_cannot_be_written_removes_nothing() {
    let scratch = Scratch::new("unwritten");
    let mut view = unit(1000);
    let mut cache = open(&scratch.0);
    renew(&mut cache, &view, &[]).expect("first renewal");
    let left = add_unnamed_folder(&scratch.0);
    // The table is written to this name first.
    let in_the_way = scratch.0.join("units.tmp");
    fs::create_dir(&in_the_way).expect("a folder in the way");
    let changed = change(&mut view, 1);
    renew(&mut cache, &view, &[changed]).expect_err("the table is not written");
    assert!(left.is_dir(), "nothing is removed");
    fs::remove_dir(&in_the_way).expect("folder removed");
    renew(&mut cache, &view, &[changed]).expect("next renewal");
    assert!(!left.is_dir(), "removed once the table is written");
}

/// The folder a stopped run wrote for a new unit,
/// before its table,
/// goes at the next renewal.
#[test]
fn a_folder_of_a_run_stopped_before_its_table_goes() {
    let scratch = Scratch::new("stopped-new");
    let view = unit(1000);
    let mut stopped = open(&scratch.0);
    stopped.stop_after = Some(StopAfter::Written);
    renew(&mut stopped, &view, &[]).expect_err("the renewal stops");
    let left = folders(&scratch.0);
    assert_eq!(left.len(), 1);
    renew(&mut open(&scratch.0), &view, &[]).expect("next renewal");
    let after = folders(&scratch.0);
    assert_eq!(after.len(), 1, "the stopped run's folder is gone");
    assert!(after.is_disjoint(&left));
    assert!(opens(&scratch.0, &view));
}

/// Stopped between any two steps,
/// a folder opens the cache,
/// and the next renewal finishes the work.
#[test]
fn a_renewal_stopped_between_steps_leaves_a_folder_that_opens() {
    for stop in [StopAfter::Written, StopAfter::Tabled] {
        let scratch = Scratch::new(&format!("stopped-{stop:?}"));
        let mut view = unit(1000);
        let mut cache = open(&scratch.0);
        renew(&mut cache, &view, &[]).expect("first renewal");
        // A folder no table names, so there is something to remove.
        add_unnamed_folder(&scratch.0);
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
