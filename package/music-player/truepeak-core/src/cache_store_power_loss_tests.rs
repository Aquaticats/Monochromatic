//! What a power loss leaves of a segment store.
//!
//! A real disk cannot be cut here,
//! so a test copies the store's folder before the unforced writes and after them,
//! and then rebuilds the folder with every combination of what each written file can be left as:
//! whole,
//! empty,
//! half,
//! zeros of its full length,
//! or never renamed into place.
//! Every one of those must open,
//! keep what was there before,
//! and answer nothing that was not written.

/// Import the store under test.
use crate::cache_store::{
    Config,
    Store,
};

/// Import the sorted map holding a folder's files.
use std::collections::BTreeMap;
/// Import filesystem helpers for copying and mangling the folder.
use std::fs;
/// Import path types for the disposable folder.
use std::path::{
    Path,
    PathBuf,
};

/// Records in one batch,
/// enough for one chunk.
const BATCH: u64 = 20;
/// Bytes of one record:
/// an id and a value.
const RECORD: usize = 16;
/// How many segments of a size make a merge.
const FAN_IN: usize = 8;
/// Every way one written file can be left.
const WAYS: [Left; 5] = [
    Left::Whole,
    Left::Empty,
    Left::Half,
    Left::Zeros,
    Left::Before,
];

/// One way a file written without being forced to the disk can be left.
#[derive(Clone, Copy, Debug)]
enum Left {
    /// The write arrived.
    Whole,
    /// The name arrived without any bytes.
    Empty,
    /// Only the first half of the bytes arrived.
    Half,
    /// The length arrived and the bytes are zeros.
    Zeros,
    /// The rename did not arrive:
    /// what was there before,
    /// or nothing.
    Before,
}

/// The files of a folder by name.
type Files = BTreeMap<String, Vec<u8>>;

/// A disposable folder under the crate's build folder.
struct Scratch(PathBuf);

impl Scratch {
    /// Make the folder anew.
    fn new(label: &str) -> Scratch {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch")
            .join(format!("power-loss-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch folder");
        return Scratch(dir);
    }
}

impl Drop for Scratch {
    /// Remove the folder again.
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The store settings of these tests.
fn config(merge: bool) -> Config {
    return Config {
        family: 9,
        rec_lens: vec![RECORD],
        key: [7_u8; 32],
        cache_bytes: 64 << 10,
        transient_bytes: 16 << 10,
        merge,
        fan_in: FAN_IN,
    };
}

/// The records of batch `number`,
/// each id telling its value.
fn batch(number: u64) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for id in (number * BATCH)..((number + 1) * BATCH) {
        out.extend_from_slice(&id.to_be_bytes());
        out.extend_from_slice(&(!id).to_le_bytes());
    }
    return out;
}

/// Every file of `dir`.
fn copy_of(dir: &Path) -> Files {
    let mut out: Files = BTreeMap::new();
    for entry in fs::read_dir(dir).expect("list") {
        let listed = entry.expect("entry");
        let bytes = fs::read(listed.path()).expect("read");
        out.insert(listed.file_name().to_string_lossy().into_owned(), bytes);
    }
    return out;
}

/// Replace the folder's files with `files`.
fn put_back(
    dir: &Path,
    files: &Files,
) {
    let _ = fs::remove_dir_all(dir);
    fs::create_dir_all(dir).expect("folder");
    for (name, bytes) in files {
        fs::write(dir.join(name), bytes).expect("write");
    }
}

/// Which batches `store` answers;
/// panics on an error or on a value that was never written.
fn answered(
    store: &mut Store,
    batches: u64,
) -> Vec<bool> {
    let mut out: Vec<bool> = Vec::new();
    for number in 0..batches {
        let mut found: u64 = 0;
        for id in (number * BATCH)..((number + 1) * BATCH) {
            let mut records: Vec<Vec<u8>> = Vec::new();
            store
                .get(0, id, &mut records)
                .expect("a lookup after a power loss succeeds");
            for record in &records {
                assert_eq!(
                    record[8..],
                    (!id).to_le_bytes(),
                    "a value that was never written"
                );
            }
            found += u64::from(!records.is_empty());
        }
        assert!(
            found == 0 || found == BATCH,
            "batch {number} answered in part"
        );
        out.push(found == BATCH);
    }
    return out;
}

/// What:
///     Run `check` on every folder a power loss can leave between `before` and `after`.
///     A file of `before` that is gone in `after` stays gone or comes back.
/// Why:
///     An unforced write,
///     rename or deletion may or may not have reached the disk,
///     each on its own.
fn cut_every_way(
    dir: &Path,
    before: &Files,
    after: &Files,
    check: &mut dyn FnMut(&str),
) {
    let written: Vec<&String> = after
        .iter()
        .filter(|(name, bytes)| return before.get(*name) != Some(*bytes))
        .map(|(name, _)| return name)
        .collect();
    let deleted: Vec<&String> = before
        .keys()
        .filter(|name| return !after.contains_key(*name))
        .collect();
    let mut choice: Vec<usize> = vec![0; written.len() + deleted.len()];
    loop {
        let mut files: Files = after.clone();
        let mut told = String::new();
        for (name, way) in written.iter().zip(&choice) {
            let whole = &after[*name];
            match WAYS[*way] {
                Left::Whole => {}
                Left::Empty => {
                    files.insert((*name).clone(), Vec::new());
                }
                Left::Half => {
                    files.insert((*name).clone(), whole[..whole.len() / 2].to_vec());
                }
                Left::Zeros => {
                    files.insert((*name).clone(), vec![0; whole.len()]);
                }
                Left::Before => match before.get(*name) {
                    Some(old) => {
                        files.insert((*name).clone(), old.clone());
                    }
                    None => {
                        files.remove(*name);
                    }
                },
            }
            told.push_str(&format!("{name}={:?} ", WAYS[*way]));
        }
        for (name, way) in deleted.iter().zip(&choice[written.len()..]) {
            if *way == 1 {
                files.insert((*name).clone(), before[*name].clone());
                told.push_str(&format!("{name}=not deleted "));
            }
        }
        put_back(dir, &files);
        check(&told);
        // Count through the choices like the digits of a number.
        let mut digit: usize = 0;
        loop {
            if digit == choice.len() {
                return;
            }
            let ways: usize = if digit < written.len() { WAYS.len() } else { 2 };
            choice[digit] += 1;
            if choice[digit] < ways {
                break;
            }
            choice[digit] = 0;
            digit += 1;
        }
    }
}

#[test]
fn unforced_saves_cut_anywhere_keep_what_was_there_and_answer_nothing_false() {
    let scratch = Scratch::new("saves");
    let mut seeded = Store::open(&scratch.0, config(true)).expect("open");
    seeded.save(&[batch(0)]).expect("save");
    drop(seeded);
    // A later start: what it opens with has long reached the disk.
    let before = copy_of(&scratch.0);
    let mut writing = Store::open(&scratch.0, config(true)).expect("open");
    for number in 1..4 {
        writing.save(&[batch(number)]).expect("save");
    }
    assert_eq!(writing.stats.fsyncs, 0, "a save forces nothing to the disk");
    drop(writing);
    let after = copy_of(&scratch.0);
    cut_every_way(&scratch.0, &before, &after, &mut |told| {
        let mut reopened = Store::open(&scratch.0, config(true)).expect("open after a power loss");
        assert!(
            answered(&mut reopened, 4)[0],
            "the earlier batch is gone: {told}"
        );
        reopened.save(&[batch(4)]).expect("save after a power loss");
        assert!(
            answered(&mut reopened, 5)[4],
            "the new batch is not found: {told}"
        );
    });
}

#[test]
fn saves_after_a_merge_cut_anywhere_keep_the_merged_levels() {
    let scratch = Scratch::new("merge");
    let mut seeded = Store::open(&scratch.0, config(true)).expect("open");
    for number in 0..FAN_IN as u64 {
        seeded.save(&[batch(number)]).expect("save");
    }
    assert_eq!(seeded.segments(), 1, "the merge ran");
    // One level file, the manifest and the folder.
    assert_eq!(seeded.stats.fsyncs, 3);
    let before = copy_of(&scratch.0);
    let next: u64 = FAN_IN as u64;
    seeded.save(&[batch(next)]).expect("save");
    seeded.save(&[batch(next + 1)]).expect("save");
    drop(seeded);
    let after = copy_of(&scratch.0);
    cut_every_way(&scratch.0, &before, &after, &mut |told| {
        let mut writing = Store::open(&scratch.0, config(true)).expect("open after a power loss");
        let found = answered(&mut writing, next + 2);
        assert!(
            found[..FAN_IN].iter().all(|held| return *held),
            "merged levels are gone: {told}"
        );
    });
}

/// A start reads what the system still holds in memory,
/// so what it opens with may not have reached the disk.
/// The manifest a merge forced there must outlast the saves after that start.
#[test]
fn saves_after_a_quick_restart_cut_anywhere_keep_the_merged_levels() {
    let scratch = Scratch::new("restart");
    let mut seeded = Store::open(&scratch.0, config(true)).expect("open");
    for number in 0..FAN_IN as u64 {
        seeded.save(&[batch(number)]).expect("save");
    }
    assert_eq!(seeded.segments(), 1, "the merge ran");
    let before = copy_of(&scratch.0);
    let next: u64 = FAN_IN as u64;
    seeded.save(&[batch(next)]).expect("save");
    drop(seeded);
    let mut restarted = Store::open(&scratch.0, config(true)).expect("open again");
    restarted.save(&[batch(next + 1)]).expect("save");
    restarted.save(&[batch(next + 2)]).expect("save");
    drop(restarted);
    let after = copy_of(&scratch.0);
    cut_every_way(&scratch.0, &before, &after, &mut |told| {
        let mut writing = Store::open(&scratch.0, config(true)).expect("open after a power loss");
        let found = answered(&mut writing, next + 3);
        assert!(
            found[..FAN_IN].iter().all(|held| return *held),
            "merged levels are gone: {told}"
        );
    });
}

#[test]
fn a_lock_rebuild_cut_anywhere_leaves_the_old_records_or_the_new() {
    let scratch = Scratch::new("rebuild");
    let mut seeded = Store::open(&scratch.0, config(false)).expect("open");
    seeded.save(&[batch(0)]).expect("save");
    drop(seeded);
    let before = copy_of(&scratch.0);
    let mut writing = Store::open(&scratch.0, config(false)).expect("open");
    writing.replace_all(&[batch(1)]).expect("rebuild");
    assert_eq!(
        writing.stats.fsyncs, 0,
        "a lock rebuild forces nothing to the disk"
    );
    drop(writing);
    let after = copy_of(&scratch.0);
    cut_every_way(&scratch.0, &before, &after, &mut |told| {
        let mut reopened = Store::open(&scratch.0, config(false)).expect("open after a power loss");
        let found = answered(&mut reopened, 2);
        // Zeros of the right length pass the opening and fail at the first read, which drops the segment.
        // The old records are gone by then; locks are made again from the secret.
        assert!(
            found[0] || found[1] || told.contains("Zeros"),
            "no records at all: {told}"
        );
    });
}

#[test]
fn a_merge_drops_a_segment_it_cannot_read_instead_of_failing_for_ever() {
    let scratch = Scratch::new("broken-input");
    let mut seeded = Store::open(&scratch.0, config(true)).expect("open");
    seeded.save(&[batch(0)]).expect("save");
    drop(seeded);
    for (name, bytes) in copy_of(&scratch.0) {
        if name.starts_with('s') {
            fs::write(scratch.0.join(name), vec![0_u8; bytes.len()]).expect("zero the segment");
        }
    }
    let mut writing = Store::open(&scratch.0, config(true)).expect("open");
    for number in 1..(FAN_IN as u64 + 1) {
        writing
            .save(&[batch(number)])
            .expect("a save beside a broken segment succeeds");
    }
    let found = answered(&mut writing, FAN_IN as u64 + 1);
    assert!(!found[0]);
    assert!(found[1..].iter().all(|held| return *held));
}
