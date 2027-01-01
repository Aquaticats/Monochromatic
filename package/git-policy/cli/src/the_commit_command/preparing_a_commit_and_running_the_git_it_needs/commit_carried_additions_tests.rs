//! Controls for the in-process write of a commit's carried additions.
//! Why:
//!  the private index that write lands is a scratch file of the commit that writes it,
//!  so it is published whole without a flush of its own by `publish_unsynced` in `index_reset_publish.rs`,
//!  and a private index a power cut left empty,
//!  torn or absent is not trusted:
//!  the carry declines,
//!  and the command goes on through Git's own `update-index`,
//!  which `carry_selected_staged_additions` in `commit_index_checks.rs` reaches.
//!  The real index the person staged into keeps its bytes,
//!  which `package/git-policy/cli/SPEC.md` states as the baseline.
//!  The published file takes the times of the index its records came from,
//!  so Git's racy rule judges the files the same way it judges them through the person's own index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const whole = writeCarriedAdditions(privateIndex, additions, realIndexTimes); // true: the file parses whole
//! ```

use super::*;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

/// The length of one object name in a SHA-1 repository.
const SHA1_NAME_LENGTH: usize = 20;

/// The bytes a fixture's whole index and its carried entry are compared against.
const THE_CARRIED_PATH: &[u8] = b"carried.txt";

/// The stat data one index entry records,
/// all of it made up:
/// a control reads the numbers back,
/// and nothing here is a claim about a file on this machine.
fn made_up_stat(size: u32) -> StatData {
    return StatData {
        ctime_sec: 1_700_000_000,
        ctime_nsec: 1,
        mtime_sec: 1_700_000_000,
        mtime_nsec: 2,
        dev: 6,
        ino: 7,
        uid: 1000,
        gid: 1000,
        size,
    };
}

/// One resolved entry at `path`,
/// its object name made up.
fn entry_at(
    path: &[u8],
    object_byte: u8,
) -> FullEntry {
    return FullEntry {
        stat: made_up_stat(4),
        mode: 0o100_644,
        id: vec![object_byte; SHA1_NAME_LENGTH],
        flags: 0,
        extended: 0,
        path: path.to_vec(),
        monitor_valid: false,
    };
}

/// An index file holding one resolved entry,
/// which is what a commit's private copy starts as.
fn index_holding(path: &[u8]) -> Vec<u8> {
    let index: FullIndex = FullIndex {
        version: 2,
        entries: vec![entry_at(path, 0x11)],
        cache_tree: None,
        resolve_undo: None,
        untracked: None,
        fsmonitor: None,
    };
    let hash: fn(&[u8]) -> Vec<u8> = checksum_of(ObjectFormat::Sha1);
    return write_full_index(&index, &hash, Trailer::Hashed).expect("an index file");
}

/// One addition to carry,
/// with the stat data the real index would have recorded for it.
fn one_addition(path: &[u8]) -> CarriedAdditions {
    return CarriedAdditions {
        format: ObjectFormat::Sha1,
        entries: vec![CarriedAddition {
            stat: made_up_stat(4),
            mode: 0o100_644,
            id: vec![0x22; SHA1_NAME_LENGTH],
            path: path.to_vec(),
        }],
    };
}

/// The times the carry is given,
/// which are the times of the index the records it writes were read from:
/// one made-up instant,
/// as nothing here is a claim about the clock.
fn the_one_tick() -> (std::time::SystemTime, std::time::SystemTime) {
    // What: the epoch plus the made-up seconds, which is one absolute instant.
    // Why:  a publication sets absolute times, and every file time counts from the epoch.
    let moment: std::time::SystemTime =
        std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    // What: one pair holding that instant as both times, which is the answer.
    // Why:  the carry takes the access and modification times in one value.
    return (moment, moment);
}

/// The names in a folder,
/// sorted,
/// so a file a publication left beside its target shows.
fn names(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root)
        .expect("the fixture folder")
        .map(|entry| {
            return entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    found.sort();
    return found;
}

/// The private index the carry writes lands whole without a flush,
/// and a private index a power cut left empty,
/// torn or absent is not trusted.
/// Why:
///  the whole-or-nothing property is what a flush of that file was thought to guard,
///  and the publication keeps it by writing the bytes beside the name and renaming them over it:
///  a torn file is never the one the next step reads,
///  a torn or absent one the power cut left is declined,
///  and the real index the person staged into is touched by neither.
#[test]
fn an_index_the_carry_writes_lands_whole_and_a_torn_one_is_not_trusted() {
    let root: PathBuf = fixture("carried-additions-whole");
    let private_index: PathBuf = root.join("index.cli-git-3");
    let real_index: PathBuf = root.join("index");
    let started: Vec<u8> = index_holding(b"a.txt");
    std::fs::write(&private_index, started.as_slice()).expect("the private index");
    let real: Vec<u8> = index_holding(b"a.txt");
    std::fs::write(&real_index, real.as_slice()).expect("the real index");
    // What: the carry writes, with the private copy this command holds as the file it lands.
    assert!(
        write_carried_additions(
            private_index.as_path(),
            &one_addition(THE_CARRIED_PATH),
            the_one_tick()
        ),
        "the carry wrote the private index"
    );
    // What: the published file's own modification time, which Git compares with every record it holds.
    // Why:  the write takes the times of the index the records came from, so a file rewritten inside the record's
    //  tick is still one Git hashes rather than trusts.
    assert_eq!(
        std::fs::metadata(&private_index)
            .expect("the private index")
            .modified()
            .expect("its modification time"),
        the_one_tick().1,
        "the published index carries the times the records were taken under"
    );
    let written: Vec<u8> = std::fs::read(&private_index).expect("the private index");
    let whole: FullIndex = parse_full_index(written.as_slice(), SHA1_NAME_LENGTH)
        .expect("the file the carry wrote parses as a whole index");
    let paths: Vec<Vec<u8>> = whole
        .entries
        .iter()
        .map(|entry| {
            return entry.path.clone();
        })
        .collect();
    assert_eq!(
        paths,
        vec![b"a.txt".to_vec(), THE_CARRIED_PATH.to_vec()],
        "the whole file holds the entry that was there and the carried one"
    );
    let carried: &FullEntry = whole
        .entries
        .iter()
        .find(|entry| {
            return entry.path == THE_CARRIED_PATH;
        })
        .expect("the carried entry");
    assert_eq!(
        carried.stat.size, 4,
        "the carried entry keeps the stat data the real index recorded"
    );
    // What: the file ends with the checksum of its own bytes, which is how a reader knows no tail was lost.
    let (body, trailer): (&[u8], &[u8]) = written.split_at(written.len() - SHA1_NAME_LENGTH);
    assert_eq!(
        trailer,
        checksum_of(ObjectFormat::Sha1)(body).as_slice(),
        "the trailer is the checksum of the bytes before it"
    );
    assert_eq!(
        names(root.as_path()),
        vec!["index".to_string(), "index.cli-git-3".to_string()],
        "the publication left no file beside its target"
    );
    // What: a power cut's empty copy, which is a file with nothing in it at all.
    std::fs::write(&private_index, b"").expect("an empty private index");
    assert!(
        !write_carried_additions(
            private_index.as_path(),
            &one_addition(THE_CARRIED_PATH),
            the_one_tick()
        ),
        "an empty private index is not trusted"
    );
    assert_eq!(
        std::fs::read(&private_index).expect("the private index"),
        Vec::<u8>::new(),
        "an empty private index is left as the power cut left it"
    );
    // What: a power cut's torn copy, which is a file whose tail is gone.
    let torn: Vec<u8> = started
        .get(..started.len() / 2)
        .expect("half of an index file")
        .to_vec();
    std::fs::write(&private_index, torn.as_slice()).expect("a torn private index");
    assert!(
        !write_carried_additions(
            private_index.as_path(),
            &one_addition(THE_CARRIED_PATH),
            the_one_tick()
        ),
        "a torn private index is not trusted"
    );
    assert_eq!(
        std::fs::read(&private_index).expect("the private index"),
        torn,
        "a torn private index is left as the power cut left it"
    );
    // What: the same cut with nothing left of the file.
    std::fs::remove_file(&private_index).expect("the private index goes");
    assert!(
        !write_carried_additions(
            private_index.as_path(),
            &one_addition(THE_CARRIED_PATH),
            the_one_tick()
        ),
        "an absent private index is not trusted"
    );
    assert!(
        !private_index.exists(),
        "the carry writes no index over one that is not there"
    );
    assert_eq!(
        std::fs::read(&real_index).expect("the real index"),
        real,
        "the real index the person staged into is the same bytes"
    );
    remove(root.as_path());
}
