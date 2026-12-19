//! The controls of the freshness stamp:
//! an untouched workspace answers fresh,
//! a file rewritten or replaced under the same size and modification time answers stale,
//! and a stamp written before the identity keys existed requires a fresh check.
//! Why:
//! A wrong `true` lets the next plain `cargo` run resolve through cargo's own resolver,
//! past the release-age and trust policy the authoritative check applied,
//! which is the whole loss the stamp exists to prevent.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

use serde_json::Value;

use super::{
    is_fresh,
    record,
    stamp_file,
};
use crate::test_scratch::scratch;

/// The lockfile every fixture records,
/// which the check passed on.
const LOCK: &str = "# satisfied\nversion = 4\n";
/// The manifest as the pass read it.
const MANIFEST_BEFORE: &str = "[package]\nname = \"y\"\nversion = \"0.1.0\"\n";
/// The same manifest with the version changed to another of exactly the same length,
/// so only the content moved and neither the size nor the modification time can see it.
const MANIFEST_AFTER: &str = "[package]\nname = \"y\"\nversion = \"0.2.0\"\n";

/// One fixture workspace:
/// its folder guard first so it lives as long as the paths,
/// then the lockfile,
/// the manifest,
/// and the stamp file beside them.
struct Fixture {
    /// Holds the folder alive;
    /// a dropped guard removes the folder under the paths below.
    _root: tempfile::TempDir,
    /// The lockfile the stamp lists.
    lock: PathBuf,
    /// The one manifest the stamp lists.
    manifest: PathBuf,
    /// Where the stamp is written.
    stamp: PathBuf,
}

/// Builds an unstamped fixture:
/// the lockfile and the manifest before the change written,
/// no stamp yet.
fn fixture() -> Fixture {
    let root: tempfile::TempDir = scratch();
    let lock: PathBuf = root.path().join("Cargo.lock");
    let manifest: PathBuf = root.path().join("Cargo.toml");
    let stamp: PathBuf = root.path().join("stamp.json");
    fs::write(&lock, LOCK).expect("write the lockfile");
    fs::write(&manifest, MANIFEST_BEFORE).expect("write the manifest");
    return Fixture {
        _root: root,
        lock,
        manifest,
        stamp,
    };
}

/// A file's modification time in nanoseconds since 1970,
/// which is the value the stamp stores as `mtimeNanos`.
fn modification_nanos(path: &Path) -> u128 {
    let metadata: fs::Metadata = fs::metadata(path).expect("read the file's status");
    return metadata
        .modified()
        .expect("a modification time")
        .duration_since(UNIX_EPOCH)
        .expect("a modification time after 1970")
        .as_nanos();
}

/// A file's length in bytes.
fn length(path: &Path) -> u64 {
    return fs::metadata(path).expect("read the file's status").len();
}

/// Puts a file's modification time back to a value read before it was rewritten,
/// the way `touch --reference` does.
fn put_the_time_back(
    path: &Path,
    nanos: u128,
) {
    // What:     `u64::try_from` and `u32::try_from` convert a wider number to a narrower one and answer a
    //           `Result`, because the value may not fit. `Duration::new(seconds, nanos)` builds a span from
    //           two whole numbers, and `SystemTime::UNIX_EPOCH + span` is a wall-clock moment after 1970.
    // Why:      The stamp's nanosecond value is a `u128`, and the standard library's time types take
    //           whole seconds plus a sub-second part that is a `u32`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(nanos / 1_000_000_000n);
    // const subsecond = Number(nanos % 1_000_000_000n);
    // const moment = new Date(0 + seconds * 1000 + subsecond / 1_000_000);
    // ```
    let seconds: u64 = u64::try_from(nanos / 1_000_000_000).expect("whole seconds since 1970");
    let subsecond: u32 =
        u32::try_from(nanos % 1_000_000_000).expect("nanoseconds below one second");
    // What:     `fs::FileTimes::new().set_modified(moment)` is the pair of times a file write can be given,
    //           with only the modification time named. `File::options().write(true).open(path)` opens the
    //           file for writing without truncating it, and `.set_times(times)` applies the pair.
    // Why:      Rewriting a file changes its modification time, so a rewrite that wants to look untouched
    //           has to put that time back afterwards, exactly as `touch --reference` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.utimesSync(path, atime, new Date(moment));
    // ```
    let times: fs::FileTimes = fs::FileTimes::new()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::new(seconds, subsecond));
    let file: fs::File = fs::File::options()
        .write(true)
        .open(path)
        .expect("open the file whose time is put back");
    file.set_times(times)
        .expect("put the modification time back");
}

/// An untouched workspace answers fresh:
/// the control that keeps the fix below from answering stale for everything.
#[test]
fn an_untouched_workspace_is_fresh() {
    let place: Fixture = fixture();
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );
    assert!(
        is_fresh(&place.stamp, &place.lock),
        "a workspace nothing touched, with a stamp this pass wrote, was answered stale"
    );
}

/// The defect the fix closes:
/// rewriting a manifest to a version of the same length and putting the modification time back must not answer fresh,
/// because the lockfile no longer satisfies it and the next plain `cargo` run would resolve past the trust policy.
#[test]
fn a_manifest_rewritten_to_the_same_length_and_time_is_not_fresh() {
    let place: Fixture = fixture();
    let before_nanos: u128 = modification_nanos(&place.manifest);
    let before_length: u64 = length(&place.manifest);
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );
    assert!(
        is_fresh(&place.stamp, &place.lock),
        "the untouched fixture was not fresh before the rewrite, so this control cannot show anything"
    );

    fs::write(&place.manifest, MANIFEST_AFTER).expect("rewrite the manifest");
    put_the_time_back(&place.manifest, before_nanos);

    assert_eq!(
        length(&place.manifest),
        before_length,
        "the rewrite changed the size, so the size alone would have caught it and this control proves nothing"
    );
    assert_eq!(
        modification_nanos(&place.manifest),
        before_nanos,
        "the rewrite left another modification time, so the time alone would have caught it and this control proves nothing"
    );
    assert!(
        !is_fresh(&place.stamp, &place.lock),
        "a manifest rewritten to a version of the same length, with its modification time put back, was stamped fresh: the next plain cargo run resolves through cargo's own resolver, past the release-age and trust policy the authoritative check applied"
    );
}

/// A file replaced by another that has the same length and the same modification time is not fresh either:
/// the swap is a `rename` over the path,
/// so the inode is another one even where a time can be put back.
#[test]
fn a_file_replaced_by_another_of_the_same_length_and_time_is_not_fresh() {
    let place: Fixture = fixture();
    let before_nanos: u128 = modification_nanos(&place.manifest);
    let before_length: u64 = length(&place.manifest);
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );

    let other: PathBuf = place.manifest.with_file_name("other.toml");
    fs::write(&other, MANIFEST_AFTER).expect("write the file that takes the manifest's place");
    put_the_time_back(&other, before_nanos);
    fs::rename(&other, &place.manifest).expect("replace the manifest");

    assert_eq!(
        length(&place.manifest),
        before_length,
        "the replacement changed the size, so the size alone would have caught it and this control proves nothing"
    );
    assert_eq!(
        modification_nanos(&place.manifest),
        before_nanos,
        "the replacement left another modification time, so the time alone would have caught it and this control proves nothing"
    );
    assert!(
        !is_fresh(&place.stamp, &place.lock),
        "a manifest replaced by another file of the same length and modification time was stamped fresh"
    );
}

/// A stamp written before the identity keys existed holds only the path,
/// the modification time and the length,
/// so it needs one check before its replacement can safely answer fresh.
#[test]
fn a_stamp_without_identity_requires_one_recheck() {
    let place: Fixture = fixture();
    let mut files: Vec<Value> = Vec::new();
    for path in [&place.lock, &place.manifest] {
        let mut entry: serde_json::Map<String, Value> = serde_json::Map::new();
        entry.insert(
            "path".to_string(),
            Value::String(path.display().to_string()),
        );
        entry.insert(
            "mtimeNanos".to_string(),
            Value::String(modification_nanos(path).to_string()),
        );
        entry.insert(
            "length".to_string(),
            Value::String(length(path).to_string()),
        );
        files.push(Value::Object(entry));
    }
    let mut stamp = serde_json::Map::new();
    stamp.insert("files".to_owned(), Value::Array(files));
    fs::write(&place.stamp, Value::Object(stamp).to_string()).expect("write the older stamp");

    assert!(
        !is_fresh(&place.stamp, &place.lock),
        "an old stamp has no way to recognize a file replaced at the same size and time"
    );
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );
    assert!(
        is_fresh(&place.stamp, &place.lock),
        "a refreshed stamp is usable"
    );
}

/// What:
///     `fn distinct_crate_paths_get_distinct_stamp_files()` checks that crate directories whose old names
///     collided each get a different stamp file,
///     and that escaping `%` does not create a new collision.
/// Why:
///     Sharing one stamp file made each cargo call in either crate overwrite the other's stamp
///     and take the authoritative check,
///     so the fast path was lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nested = stampFile(root, 'package/a/b');
/// const underscored = stampFile(root, 'package/a__b');
/// expect(nested).not.toBe(underscored);
/// ```
#[test]
fn distinct_crate_paths_get_distinct_stamp_files() {
    let root: tempfile::TempDir = scratch();
    // What:     The four crate dirs include the pair whose old names both became `package__a__b.json` and a
    //           literal `%2F` that must not collide with a folder separator once `%` is escaped.
    // Why:      Each relation names a way an encoding could lose uniqueness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateDirs = ['package/a/b', 'package/a__b', 'package/a%2Fb', 'package/a%25b'];
    // ```
    let crate_dirs: [&str; 4] = [
        "package/a/b",
        "package/a__b",
        "package/a%2Fb",
        "package/a%25b",
    ];
    // What:     `Vec::new()` builds an empty owned growable list for the stamp files seen so far; the siblings
    //           are `&[PathBuf]`, a borrowed view, and `[PathBuf; 4]`, a fixed-size array.
    // Why:      The loop below pushes each stamp as it reads it so later crate dirs can be compared with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamps: string[] = [];
    // ```
    let mut stamps: Vec<PathBuf> = Vec::new();
    for crate_dir in crate_dirs {
        let stamp: PathBuf = stamp_file(root.path(), crate_dir);
        // What:     `!stamps.contains(&stamp)` borrows the stamp read-only and answers whether an equal path
        //           was pushed before; `!` negates that answer.
        // Why:      A match here is the defect this control exists to catch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stamps.includes(stamp)) throw new Error(`${crateDir} shared ${stamp}`);
        // ```
        assert!(
            !stamps.contains(&stamp),
            "crate dirs {crate_dirs:?} shared the stamp file {}",
            stamp.display()
        );
        // Short form: pushes the owned path onto the list.
        stamps.push(stamp);
    }
}

/// A listed file that is gone is not fresh.
#[test]
fn a_listed_file_that_is_gone_is_not_fresh() {
    let place: Fixture = fixture();
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );
    fs::remove_file(&place.manifest).expect("remove the manifest");
    assert!(
        !is_fresh(&place.stamp, &place.lock),
        "a stamp whose manifest is gone was answered fresh"
    );
}

/// A stamp that does not list the lockfile is not fresh,
/// because the check that passed was about another file.
#[test]
fn a_stamp_that_does_not_list_the_lockfile_is_not_fresh() {
    let place: Fixture = fixture();
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );
    let other_lock: PathBuf = place.lock.with_file_name("Another.lock");
    fs::write(&other_lock, LOCK).expect("write the other lockfile");
    assert!(
        !is_fresh(&place.stamp, &other_lock),
        "a stamp that lists no lockfile at the path it was asked about was answered fresh"
    );
}

/// The bytes are the deciding evidence when a filesystem returns the exact same metadata twice.
/// Simulate that state deterministically by giving the stale digest the current file's metadata.
#[test]
fn a_content_change_invalidates_a_stamp_even_with_all_the_current_metadata() {
    let place = fixture();
    for path in [&place.lock, &place.manifest] {
        record(
            &place.stamp,
            &place.lock,
            std::slice::from_ref(&place.manifest),
        );
        let mut saved: Value = serde_json::from_slice(&fs::read(&place.stamp).expect("read stamp"))
            .expect("decode stamp");
        let rows = saved["files"].as_array_mut().expect("input files");
        let row = rows
            .iter_mut()
            .find(|entry| return entry["path"].as_str() == path.to_str())
            .expect("file row");
        row["sha256"] = Value::String("0".repeat(64));
        fs::write(&place.stamp, saved.to_string()).expect("replace only the digest");
        assert!(!is_fresh(&place.stamp, &place.lock), "{}", path.display());
    }
}

/// The startup path must never wait for a writer to connect to a pipe.
#[test]
fn a_nonregular_stamp_input_is_not_fresh() {
    let place = fixture();
    record(
        &place.stamp,
        &place.lock,
        std::slice::from_ref(&place.manifest),
    );
    fs::remove_file(&place.manifest).expect("remove manifest");
    rustix::fs::mknodat(
        rustix::fs::CWD,
        &place.manifest,
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::RUSR,
        0,
    )
    .expect("pipe at manifest");
    assert!(!is_fresh(&place.stamp, &place.lock));
}
