//! Controls for the second look:
//! a pack that arrives,
//! is replaced,
//! or takes the loose objects in after the reader listed the store,
//! a really missing object,
//! a changing alternate,
//! and what an ordinary read costs.

use super::*;
use std::time::Duration;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_no_further_than_a_short_object::ShortObject;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// The name of `revision` in `repo`,
/// as bytes.
fn name_of(
    repo: &Path,
    revision: &str,
) -> Vec<u8> {
    let hex: String = git_text(repo, &["rev-parse", revision]);
    return from_hex(hex.as_bytes(), ObjectFormat::Sha1).expect("an object name");
}

/// Commits a file of its own text,
/// and answers the name of its blob.
fn commit_file(
    repo: &Path,
    file: &str,
) -> Vec<u8> {
    std::fs::write(repo.join(file), format!("the text of {file}\n")).expect("write");
    git(repo, &["add", "--", file]);
    git(repo, &["commit", "--quiet", "--message", file]);
    return name_of(repo, &format!("HEAD:{file}"));
}

/// Packs everything into one pack and removes the loose copies and the packs it replaces.
fn repack(repo: &Path) {
    git(repo, &["repack", "-a", "-d", "-q"]);
    git(repo, &["prune-packed", "-q"]);
}

/// The reader of `repo`.
fn open(repo: &Path) -> ObjectDatabase {
    return ObjectDatabase::open(repo.join(".git").as_path(), None, ObjectFormat::Sha1)
        .expect("a plain database");
}

/// Whether the loose file of `name` stands in `repo`.
fn is_loose(
    repo: &Path,
    name: &[u8],
) -> bool {
    let hex: String =
        crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::to_hex(name);
    return repo
        .join(".git/objects")
        .join(&hex[..2])
        .join(&hex[2..])
        .exists();
}

/// An object made and packed after the reader was opened is read by every kind of lookup:
/// it is in no listed pack and has no loose file,
/// so only a second listing finds it.
#[test]
fn a_pack_that_arrives_after_the_opening_is_found() {
    let root = fixture("second-look-arrives");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let reading: ObjectDatabase = open(repo.as_path());
    let holding: ObjectDatabase = open(repo.as_path());
    let shortly: ObjectDatabase = open(repo.as_path());
    let blob: Vec<u8> = commit_file(repo.as_path(), "later.txt");
    repack(repo.as_path());
    assert!(
        !is_loose(repo.as_path(), &blob),
        "the fixture left a loose copy"
    );
    assert_eq!(
        reading.read(&blob).expect("read").bytes,
        b"the text of later.txt\n"
    );
    assert!(holding.contains(&blob), "contains");
    assert!(
        matches!(
            shortly.read_no_longer_than(&blob, 1024),
            Some(ShortObject::Whole(_))
        ),
        "read_no_longer_than"
    );
    remove(root.as_path());
}

/// An object that was loose when the reader was opened and is packed before it is read.
#[test]
fn a_loose_object_packed_in_between_is_found() {
    let root = fixture("second-look-packed");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let blob: Vec<u8> = commit_file(repo.as_path(), "loose.txt");
    assert!(is_loose(repo.as_path(), &blob), "the fixture starts loose");
    let database: ObjectDatabase = open(repo.as_path());
    repack(repo.as_path());
    assert!(
        !is_loose(repo.as_path(), &blob),
        "the repack left the loose copy"
    );
    assert!(database.read(&blob).is_some(), "the packed object");
    remove(root.as_path());
}

/// A repack removes the listed pack and writes another:
/// what only the new one holds is read,
/// and what the old one held still is.
#[test]
fn a_pack_replaced_by_another_is_found() {
    let root = fixture("second-look-replaced");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let old: Vec<u8> = commit_file(repo.as_path(), "old.txt");
    repack(repo.as_path());
    let database: ObjectDatabase = open(repo.as_path());
    let new: Vec<u8> = commit_file(repo.as_path(), "new.txt");
    repack(repo.as_path());
    let packs = std::fs::read_dir(repo.join(".git/objects/pack"))
        .expect("packs")
        .filter(|entry| {
            return entry.as_ref().expect("entry").path().extension()
                == Some(std::ffi::OsStr::new("pack"));
        })
        .count();
    assert_eq!(packs, 1, "the old pack is gone");
    assert!(database.read(&new).is_some(), "the new pack's object");
    assert!(database.read(&old).is_some(), "the old object");
    remove(root.as_path());
}

/// Sets the modification time of the pack folder of `repo`,
/// which is what a listing records.
fn stamp_pack_folder(
    repo: &Path,
    time: SystemTime,
) {
    std::fs::File::open(repo.join(".git/objects/pack"))
        .expect("the pack folder")
        .set_modified(time)
        .expect("its time");
}

/// An hour,
/// far from the present in either direction.
const AN_HOUR: Duration = Duration::from_secs(3600);

/// A pack that arrives within the tick of the recorded change leaves the folder's time as it was.
///  The time is put back by hand to stand for the tick,
///  and it lies ahead of the clock,
///  so it counts as young however slowly the control runs.
#[test]
fn a_pack_that_leaves_the_folder_time_as_it_was_is_found() {
    let root = fixture("second-look-tick");
    let repo: PathBuf = repository(root.as_path(), "repo");
    repack(repo.as_path());
    let database: ObjectDatabase = open(repo.as_path());
    let tick: SystemTime = SystemTime::now() + AN_HOUR;
    stamp_pack_folder(repo.as_path(), tick);
    assert!(database.read(&[0xee; 20]).is_none(), "the recording look");
    let blob: Vec<u8> = commit_file(repo.as_path(), "same-tick.txt");
    repack(repo.as_path());
    stamp_pack_folder(repo.as_path(), tick);
    assert!(database.read(&blob).is_some(), "the pack of the same tick");
    remove(root.as_path());
}

/// Puts a pack of a killed repack's name,
/// with the given index bytes,
/// beside the packs of `repo`.
fn leave_a_broken_pack(
    repo: &Path,
    index: &[u8],
) {
    let folder: PathBuf = repo.join(".git/objects/pack");
    std::fs::create_dir_all(&folder).expect("folder");
    let name: String = format!(".tmp-123-pack-{}", "a".repeat(40));
    std::fs::write(folder.join(format!("{name}.idx")), index).expect("index");
    std::fs::write(folder.join(format!("{name}.pack")), b"PACK").expect("pack");
}

/// An index Git cannot read is passed over,
/// by a reader already open and by a new one,
/// as Git passes over it.
#[test]
fn an_index_nobody_can_read_leaves_the_other_packs_read() {
    let root = fixture("second-look-broken-neighbor");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let first: Vec<u8> = commit_file(repo.as_path(), "first.txt");
    repack(repo.as_path());
    let database: ObjectDatabase = open(repo.as_path());
    let second: Vec<u8> = commit_file(repo.as_path(), "second.txt");
    git(repo.as_path(), &["repack", "-q"]);
    git(repo.as_path(), &["prune-packed", "-q"]);
    leave_a_broken_pack(repo.as_path(), b"\xfftOc\0\0\0\x02cut off");
    // The real Git reads past it, which is what the reader is held to.
    git(repo.as_path(), &["cat-file", "-e", "HEAD:second.txt"]);
    assert!(database.read(&second).is_some(), "the open reader");
    assert!(open(repo.as_path()).read(&first).is_some(), "a new reader");
    remove(root.as_path());
}

/// An index of version 1 is one Git reads and this reader does not,
/// so the store is still left to Git.
#[test]
fn an_index_only_git_can_read_still_declines() {
    let root = fixture("second-look-version-one");
    let repo: PathBuf = repository(root.as_path(), "repo");
    commit_file(repo.as_path(), "old-format.txt");
    git(
        repo.as_path(),
        &["-c", "pack.indexVersion=1", "repack", "-a", "-d", "-q"],
    );
    assert!(
        ObjectDatabase::open(repo.join(".git").as_path(), None, ObjectFormat::Sha1).is_none(),
        "a version 1 index declines"
    );
    remove(root.as_path());
}

/// Each of Git's checks refuses,
/// and a sound index of either version is not refused.
#[test]
fn an_index_is_refused_where_git_refuses_it() {
    let root = fixture("second-look-refusals");
    let file: PathBuf = root.join("pack-x.idx");
    let refused = |bytes: &[u8]| {
        std::fs::write(&file, bytes).expect("index");
        return git_refuses_the_index(&file, 20);
    };
    let fanout = 256 * 4;
    // No object: the table of zeros and the two checksums, with the header of version 2 or without.
    let one: Vec<u8> = vec![0; fanout + 40];
    let mut two: Vec<u8> = b"\xfftOc\0\0\0\x02".to_vec();
    two.extend_from_slice(&one);
    assert!(!refused(&one), "a sound version 1");
    assert!(!refused(&two), "a sound version 2");
    assert!(refused(b"not an index"), "too small");
    assert!(refused(&[one.as_slice(), b"x"].concat()), "version 1 size");
    assert!(
        refused(&[two.as_slice(), b"x"].concat()),
        "version 2 too long"
    );
    assert!(refused(&two[..two.len() - 1]), "version 2 too short");
    let mut three: Vec<u8> = two.clone();
    three[7] = 3;
    assert!(refused(&three), "another version");
    let mut falling: Vec<u8> = two.clone();
    falling[11] = 1;
    assert!(refused(&falling), "counts that go down");
    std::fs::remove_file(&file).expect("gone");
    assert!(git_refuses_the_index(&file, 20), "not there");
    remove(root.as_path());
}

/// Many objects that are really missing cost one more listing in all,
/// not one each,
/// and a pack that arrives after that is still found.
#[test]
fn many_missing_objects_cost_one_more_listing() {
    let root = fixture("second-look-missing");
    let repo: PathBuf = repository(root.as_path(), "repo");
    repack(repo.as_path());
    stamp_pack_folder(repo.as_path(), SystemTime::now() - AN_HOUR);
    let database: ObjectDatabase = open(repo.as_path());
    let listed: u64 = pack_folder_listings();
    let opened: u64 = pack_opens();
    for number in 0..50_u8 {
        assert!(database.read(&[number; 20]).is_none());
        assert!(!database.contains(&[number; 20]));
    }
    assert_eq!(pack_folder_listings() - listed, 1, "listings");
    assert_eq!(
        pack_opens() - opened,
        0,
        "the pack already held is not opened again"
    );
    let blob: Vec<u8> = commit_file(repo.as_path(), "after.txt");
    repack(repo.as_path());
    assert!(
        database.read(&blob).is_some(),
        "a change after a fruitless look"
    );
    assert_eq!(
        pack_folder_listings() - listed,
        2,
        "one listing for the change"
    );
    remove(root.as_path());
}

/// Opening lists each pack folder once and opens each pack once,
/// and reads of objects that are there list and open nothing.
#[test]
fn an_ordinary_read_lists_and_opens_nothing_more() {
    let root = fixture("second-look-ordinary");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let packed: Vec<u8> = commit_file(repo.as_path(), "packed.txt");
    repack(repo.as_path());
    let loose: Vec<u8> = commit_file(repo.as_path(), "loose.txt");
    let listed: u64 = pack_folder_listings();
    let opened: u64 = pack_opens();
    let database: ObjectDatabase = open(repo.as_path());
    assert_eq!(pack_folder_listings() - listed, 1, "the opening's listing");
    assert_eq!(pack_opens() - opened, 1, "the opening's pack");
    for name in [&packed, &loose] {
        assert!(database.read(name).is_some());
        assert!(database.contains(name));
        assert!(database.read_no_longer_than(name, 1024).is_some());
    }
    assert_eq!(pack_folder_listings() - listed, 1, "no listing for a read");
    assert_eq!(pack_opens() - opened, 1, "no open for a read");
    remove(root.as_path());
}

/// An alternate named after the opening is read,
/// and so is a pack that arrives in it later.
#[test]
fn an_alternate_that_changes_is_followed() {
    let root = fixture("second-look-alternate");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let other: PathBuf = repository(root.as_path(), "other");
    let first: Vec<u8> = commit_file(other.as_path(), "first.txt");
    let database: ObjectDatabase = open(repo.as_path());
    assert!(!database.contains(&first), "not reachable yet");
    std::fs::write(
        repo.join(".git/objects/info/alternates"),
        format!("{}\n", other.join(".git/objects").display()),
    )
    .expect("alternates");
    assert!(database.read(&first).is_some(), "the new alternate");
    let second: Vec<u8> = commit_file(other.as_path(), "second.txt");
    repack(other.as_path());
    assert!(database.read(&second).is_some(), "the alternate's new pack");
    remove(root.as_path());
}

/// An index listed with its pack gone,
/// which is what a repack between the listing and the opening leaves,
/// is passed over,
/// and so is one beside its pack that Git cannot read either.
#[test]
fn a_listed_pack_that_is_gone_is_passed_over() {
    let root = fixture("second-look-gone");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let blob: Vec<u8> = commit_file(repo.as_path(), "kept.txt");
    let folder: PathBuf = repo.join(".git/objects/pack");
    std::fs::create_dir_all(&folder).expect("folder");
    std::fs::write(folder.join("pack-gone.idx"), b"not an index").expect("index");
    assert!(
        open(repo.as_path()).read(&blob).is_some(),
        "the gone pack is passed over"
    );
    std::fs::write(folder.join("pack-gone.pack"), b"not a pack").expect("pack");
    assert!(
        open(repo.as_path()).read(&blob).is_some(),
        "the unreadable index is passed over"
    );
    remove(root.as_path());
}

/// The refusal names the object found nowhere and `git fsck`;
/// a read that succeeded leaves no name behind,
/// and a store that could not be listed calls nothing missing.
#[test]
fn a_missing_object_is_named_in_the_refusal() {
    let root = fixture("second-look-words");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let database: ObjectDatabase = open(repo.as_path());
    assert!(database.read(&[0xab; 20]).is_none());
    let words: String = database.unreadable_words("the tree of HEAD");
    assert!(
        words.starts_with("the tree of HEAD is unreadable: object "),
        "{words}"
    );
    assert!(
        words.contains(&"ab".repeat(20)) && words.contains("`git fsck`"),
        "{words}"
    );
    assert!(database.read(&name_of(repo.as_path(), "HEAD")).is_some());
    assert_eq!(database.unreadable_words("x"), "x is unreadable");
    std::fs::write(
        repo.join(".git/objects/info/alternates"),
        "/nowhere/at/all\n",
    )
    .expect("alternates");
    assert!(database.read(&[0xcd; 20]).is_none());
    assert_eq!(database.unreadable_words("x"), "x is unreadable");
    remove(root.as_path());
}
