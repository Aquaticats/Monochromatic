//! Controls for the scan beside large files that are no pointer,
//! and for the length at which a blob stops being a pointer,
//! against real Git and real `git-lfs`.

use super::*;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    INFLATE_INPUT_LIMIT,
    ObjectKind,
    bytes_read,
    from_hex,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::reading_no_further_than_a_short_object::ShortObject;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// A blob of this many bytes compresses to more than the inflater reads,
/// because its bytes are noise that does not compress.
const LARGE_BYTES: usize = INFLATE_INPUT_LIMIT + INFLATE_INPUT_LIMIT / 4;

/// Longer than any scan of a fixture takes in a debug build,
/// so no case here declines for its budget.
const AMPLE: Duration = Duration::from_secs(120);

/// `length` bytes that do not compress,
/// the same on every run for one `seed` (a xorshift generator).
pub(crate) fn noise(
    seed: u64,
    length: usize,
) -> Vec<u8> {
    let mut state: u64 = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut bytes: Vec<u8> = Vec::with_capacity(length + 8);
    while bytes.len() < length {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend_from_slice(&state.to_le_bytes());
    }
    bytes.truncate(length);
    return bytes;
}

/// The shortest pointer `git-lfs` accepts for the object `number`:
/// the oldest version address,
/// a one-digit size and no final line feed.
fn shortest_pointer(number: usize) -> String {
    return format!("version http://git-media.io/v/2\noid sha256:{number:064x}\nsize 1");
}

/// The pointer of the object `number` padded with empty lines to `length` bytes.
fn pointer_of_length(
    number: usize,
    length: usize,
) -> Vec<u8> {
    let mut text: Vec<u8> = shortest_pointer(number).into_bytes();
    text.resize(length, b'\n');
    return text;
}

/// Every file of the mixed fixture as (path,
/// bytes),
/// and the object names its pointers hold.
fn mixed_files() -> (Vec<(String, Vec<u8>)>, BTreeSet<String>) {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut pointed: BTreeSet<String> = BTreeSet::new();
    for length in shortest_pointer(0).len()..BLOB_SIZE_CUTOFF {
        files.push((
            format!("pointers/{length}.bin"),
            pointer_of_length(length, length),
        ));
        pointed.insert(format!("{length:064x}"));
    }
    for length in [BLOB_SIZE_CUTOFF, BLOB_SIZE_CUTOFF + 1] {
        files.push((
            format!("over/{length}.bin"),
            pointer_of_length(length, length),
        ));
    }
    files.push((String::from("empty.bin"), Vec::new()));
    // Two versions of each large file,
    // alike enough that a repack stores one as a delta of the other.
    let mut like_a_pointer: Vec<u8> = pointer_of_length(7_000, BLOB_SIZE_CUTOFF - 1);
    like_a_pointer.extend(noise(1, LARGE_BYTES));
    let mut again: Vec<u8> = like_a_pointer.clone();
    again.extend_from_slice(b"one more line\n");
    files.push((String::from("large/like-a-pointer.bin"), like_a_pointer));
    files.push((String::from("large/like-a-pointer-again.bin"), again));
    let plain: Vec<u8> = noise(2, LARGE_BYTES);
    let mut edited: Vec<u8> = plain.clone();
    edited.extend_from_slice(b"one more line\n");
    files.push((String::from("large/plain.bin"), plain));
    files.push((String::from("large/plain-edited.bin"), edited));
    return (files, pointed);
}

/// A repository of one commit holding `files`,
/// with a bare repository as `origin`.
fn repository_of(
    root: &Path,
    files: &[(String, Vec<u8>)],
) -> PathBuf {
    let bare: PathBuf = root.join("origin.git");
    std::fs::create_dir(&bare).expect("dir");
    git(bare.as_path(), &["init", "--quiet", "--bare"]);
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(repo.as_path(), &["config", "gc.auto", "0"]);
    // Several threads share the list of objects out by who is quickest,
    // and the first object of a share finds no base,
    // so which files become deltas changed from one repack to the next.
    // One thread always answers the same.
    git(repo.as_path(), &["config", "pack.threads", "1"]);
    git(
        repo.as_path(),
        &["remote", "add", "origin", bare.to_str().expect("UTF-8")],
    );
    for (path, bytes) in files {
        let target: PathBuf = repo.join(path);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("directories");
        std::fs::write(target, bytes).expect("file");
    }
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=mixed"]);
    return repo;
}

/// The name Git gives what `revision` stands for.
fn name_of(
    repo: &Path,
    revision: &str,
) -> String {
    return String::from_utf8(git_output(repo, &["rev-parse", revision]).stdout)
        .expect("UTF-8")
        .trim()
        .to_owned();
}

/// The wrapper's answer for every commit reachable from `HEAD`.
fn wrapper_answer(repo: &Path) -> Option<Vec<String>> {
    let format: ObjectFormat = ObjectFormat::Sha1;
    let database: ObjectDatabase =
        ObjectDatabase::open(repo.join(".git").as_path(), None, format).expect("database");
    let tip: Vec<u8> = from_hex(name_of(repo, "HEAD").as_bytes(), format).expect("name");
    return new_pointer_objects(&database, format, &[tip], &[], AMPLE);
}

/// The object name of no bytes at all,
/// which an empty file decodes to.
const EMPTY_OBJECT: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// The objects `git-lfs` itself would upload,
/// read from `git lfs push --dry-run`.
/// `None` where this run has no `git-lfs` and need not.
/// The dry run also lists the object of an empty file,
/// which a real push leaves out (git-lfs 3.8.1 `commands/uploader.go`,
/// `prepareUpload` skips `p.Size == 0`,
/// and `UploadPointers` prints every pointer before it under `DryRun`),
/// so that one name is dropped here.
pub(crate) fn git_lfs_would_upload(
    repo: &Path,
    arguments: &[&str],
) -> Option<BTreeSet<String>> {
    let program: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::real_git_lfs_the_run_requires::required(
        "the comparison with what `git-lfs` would upload",
    )?;
    let mut command: std::process::Command = std::process::Command::new(program);
    command
        .current_dir(repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["push", "--dry-run"])
        .args(arguments);
    let output = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        FIXTURE_GIT_BOUND,
    )
    .expect("git-lfs starts");
    assert!(
        output.status.success(),
        "git-lfs push --dry-run {arguments:?}: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let mut objects: BTreeSet<String> = BTreeSet::new();
    for line in String::from_utf8(output.stdout).expect("UTF-8").lines() {
        let mut words = line.split(' ');
        if words.next() == Some("push") {
            objects.insert(words.next().expect("an object name").to_owned());
        }
    }
    objects.remove(EMPTY_OBJECT);
    return Some(objects);
}

/// Whether the pack of `repo` stores the blob at `path` as a delta.
fn stored_as_a_delta(
    repo: &Path,
    path: &str,
) -> bool {
    return stored_as_a_delta_at(repo, &format!("HEAD:{path}"));
}

/// Whether the pack of `repo` stores what `revision` names as a delta.
fn stored_as_a_delta_at(
    repo: &Path,
    revision: &str,
) -> bool {
    let name: String = name_of(repo, revision);
    let mut indexes: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(repo.join(".git/objects/pack")).expect("packs") {
        let file: PathBuf = entry.expect("an entry").path();
        if file.extension() == Some(std::ffi::OsStr::new("idx")) {
            indexes.push(file.to_str().expect("UTF-8").to_owned());
        }
    }
    let listing: String = String::from_utf8(
        git_output(repo, &["verify-pack", "--verbose", indexes[0].as_str()]).stdout,
    )
    .expect("UTF-8");
    // A delta entry's line ends with the depth and the base: seven words instead of five.
    return listing.lines().any(|line| {
        return line.starts_with(name.as_str()) && line.split_whitespace().count() == 7;
    });
}

/// Compare the wrapper's answer over the mixed fixture with `git-lfs`'s own.
fn agrees_with_git_lfs(
    repo: &Path,
    pointed: &BTreeSet<String>,
    form: &str,
) {
    let answered: BTreeSet<String> = wrapper_answer(repo)
        .unwrap_or_else(|| panic!("{form}: the scan declined"))
        .into_iter()
        .collect();
    assert_eq!(&answered, pointed, "{form}: the pointers the fixture holds");
    let Some(uploaded) = git_lfs_would_upload(repo, &["--all", "origin", "main"]) else {
        return;
    };
    assert_eq!(answered, uploaded, "{form}: what git-lfs would upload");
}

/// Pointers of every length,
/// files just over the cutoff,
/// an empty file and large files,
/// loose,
/// packed whole and packed as deltas named both ways,
/// are answered as `git-lfs` answers them.
#[test]
fn every_pointer_is_found_beside_large_files_in_every_form() {
    let root = fixture("lfs-scan-mixed");
    let (files, pointed) = mixed_files();
    let repo: PathBuf = repository_of(root.as_path(), files.as_slice());
    agrees_with_git_lfs(repo.as_path(), &pointed, "loose");
    git(
        repo.as_path(),
        &["repack", "-a", "-d", "-f", "--quiet", "--depth=0"],
    );
    assert!(!stored_as_a_delta(repo.as_path(), "large/plain.bin"));
    assert!(!stored_as_a_delta(repo.as_path(), "large/plain-edited.bin"));
    agrees_with_git_lfs(repo.as_path(), &pointed, "packed whole");
    for by_offset in ["true", "false"] {
        git(
            repo.as_path(),
            &[
                "-c",
                &format!("repack.useDeltaBaseOffset={by_offset}"),
                "repack",
                "-a",
                "-d",
                "-f",
                "--quiet",
                "--window=50",
                "--depth=50",
            ],
        );
        for (one, other) in [
            ("large/plain.bin", "large/plain-edited.bin"),
            ("large/like-a-pointer.bin", "large/like-a-pointer-again.bin"),
        ] {
            assert!(
                stored_as_a_delta(repo.as_path(), one) || stored_as_a_delta(repo.as_path(), other),
                "a delta of {one} or {other}"
            );
        }
        for length in [BLOB_SIZE_CUTOFF - 1, BLOB_SIZE_CUTOFF + 1] {
            let path: String = match length < BLOB_SIZE_CUTOFF {
                true => format!("pointers/{length}.bin"),
                false => format!("over/{length}.bin"),
            };
            assert!(
                stored_as_a_delta(repo.as_path(), &path),
                "a delta of {path}"
            );
        }
        agrees_with_git_lfs(repo.as_path(), &pointed, "deltas");
    }
    remove(root.as_path());
}

/// A commit that changes only a large file that is no pointer introduces nothing,
/// loose or packed,
/// and one that adds a pointer beside it names that pointer.
#[test]
fn a_large_ordinary_file_does_not_decline_the_scan() {
    let root = fixture("lfs-scan-large");
    let repo: PathBuf = repository_of(
        root.as_path(),
        &[(String::from("SPEC.md"), noise(3, LARGE_BYTES))],
    );
    assert_eq!(wrapper_answer(repo.as_path()), Some(Vec::new()), "loose");
    git(repo.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
    assert_eq!(wrapper_answer(repo.as_path()), Some(Vec::new()), "packed");
    std::fs::write(repo.join("one.bin"), shortest_pointer(1)).expect("pointer");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=pointer"]);
    assert_eq!(
        wrapper_answer(repo.as_path()),
        Some(vec![format!("{:064x}", 1)])
    );
    remove(root.as_path());
}

/// The most bytes one bounded read of a large blob may take from disk:
/// one index bucket,
/// an entry header or two and one chunk of the compressed stream,
/// against a blob of more than half a mebibyte.
const MOST_BYTES_FOR_ONE_LARGE_BLOB: u64 = 2048;

/// What the bounded read and then the whole read of the blob `revision` take from disk,
/// each from a database opened before the count begins.
fn bytes_bounded_and_whole(
    repo: &Path,
    revision: &str,
) -> (u64, u64) {
    let name: Vec<u8> =
        from_hex(name_of(repo, revision).as_bytes(), ObjectFormat::Sha1).expect("name");
    let open = || -> ObjectDatabase {
        return ObjectDatabase::open(repo.join(".git").as_path(), None, ObjectFormat::Sha1)
            .expect("database");
    };
    let database: ObjectDatabase = open();
    let before: u64 = bytes_read();
    assert_eq!(
        database.read_no_longer_than(name.as_slice(), BLOB_SIZE_CUTOFF - 1),
        Some(ShortObject::Longer(ObjectKind::Blob)),
        "{revision}"
    );
    let bounded: u64 = bytes_read() - before;
    let other: ObjectDatabase = open();
    let start: u64 = bytes_read();
    // The answer does not matter here: a stream over the inflater's input limit is read and then refused.
    let _whole = other.read(name.as_slice());
    return (bounded, bytes_read() - start);
}

/// Assert that the bounded read of the blob `revision` stays under the bound while the whole read,
/// the control,
/// takes all of it.
fn bytes_stay_bounded(
    repo: &Path,
    revision: &str,
    form: &str,
) {
    let (bounded, whole) = bytes_bounded_and_whole(repo, revision);
    assert!(
        bounded <= MOST_BYTES_FOR_ONE_LARGE_BLOB,
        "{form}: {bounded}"
    );
    assert!(whole >= LARGE_BYTES as u64, "{form} control: {whole}");
}

/// The bytes read for a large blob do not grow with it,
/// loose,
/// packed whole or packed as a delta;
/// reading the same blob whole,
/// the control of the count,
/// reads all of it.
#[test]
fn a_large_blob_costs_a_bounded_number_of_bytes() {
    let root = fixture("lfs-scan-bytes");
    let plain: Vec<u8> = noise(5, LARGE_BYTES);
    let mut edited: Vec<u8> = plain.clone();
    edited.extend_from_slice(b"one more line\n");
    let repo: PathBuf = repository_of(root.as_path(), &[(String::from("SPEC.md"), plain)]);
    bytes_stay_bounded(repo.as_path(), "HEAD:SPEC.md", "loose");
    git(repo.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
    bytes_stay_bounded(repo.as_path(), "HEAD:SPEC.md", "packed whole");
    std::fs::write(repo.join("SPEC.md"), edited).expect("file");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=edited"]);
    git(repo.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
    let delta: &str = match stored_as_a_delta(repo.as_path(), "SPEC.md") {
        true => "HEAD:SPEC.md",
        false => "HEAD~1:SPEC.md",
    };
    assert!(stored_as_a_delta_at(repo.as_path(), delta), "a delta");
    bytes_stay_bounded(repo.as_path(), delta, "delta");
    remove(root.as_path());
}

/// A pointer and a large file that stand only in an alternate object directory are answered like the repository's own.
#[test]
fn objects_of_an_alternate_are_answered() {
    let root = fixture("lfs-scan-alternate");
    let source: PathBuf = repository_of(
        root.as_path(),
        &[
            (String::from("SPEC.md"), noise(6, LARGE_BYTES)),
            (String::from("one.bin"), shortest_pointer(1).into_bytes()),
        ],
    );
    let borrower: PathBuf = root.join("borrower");
    git(
        root.as_path(),
        &[
            "clone",
            "--quiet",
            "--shared",
            source.to_str().expect("UTF-8"),
            borrower.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(
        wrapper_answer(borrower.as_path()),
        Some(vec![format!("{:064x}", 1)]),
        "loose in the alternate"
    );
    git(source.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
    assert_eq!(
        wrapper_answer(borrower.as_path()),
        Some(vec![format!("{:064x}", 1)]),
        "packed in the alternate"
    );
    remove(root.as_path());
}

/// Where the loose file of `name` is.
fn loose_file(
    repo: &Path,
    name: &str,
) -> PathBuf {
    return repo.join(".git/objects").join(&name[..2]).join(&name[2..]);
}

/// Replace the loose file of `name`,
/// which Git writes read-only,
/// by `bytes`.
fn overwrite_loose(
    repo: &Path,
    name: &str,
    bytes: &[u8],
) {
    std::fs::remove_file(loose_file(repo, name)).expect("a loose object");
    std::fs::write(loose_file(repo, name), bytes).expect("file");
}

/// A large blob that is missing,
/// or whose file does not begin as an object,
/// declines the scan:
/// only "longer than a pointer can be" is an answer.
#[test]
fn a_missing_or_damaged_blob_still_declines() {
    let root = fixture("lfs-scan-damaged");
    let repo: PathBuf = repository_of(
        root.as_path(),
        &[(String::from("SPEC.md"), noise(4, LARGE_BYTES))],
    );
    let blob: String = name_of(repo.as_path(), "HEAD:SPEC.md");
    let whole: Vec<u8> = std::fs::read(loose_file(repo.as_path(), &blob)).expect("loose");
    for (damaged, what) in [
        (b"not a zlib stream at all".to_vec(), "garbage"),
        (whole[..4].to_vec(), "cut before its header ends"),
        (Vec::new(), "empty"),
    ] {
        overwrite_loose(repo.as_path(), &blob, damaged.as_slice());
        assert_eq!(wrapper_answer(repo.as_path()), None, "{what}");
    }
    std::fs::remove_file(loose_file(repo.as_path(), &blob)).expect("remove");
    assert_eq!(wrapper_answer(repo.as_path()), None, "missing");
    remove(root.as_path());
}

/// A tree entry of a file's mode that names a long commit is damage,
/// not a long blob,
/// loose or packed.
#[test]
fn a_long_object_that_is_no_blob_still_declines() {
    let root = fixture("lfs-scan-not-a-blob");
    let repo: PathBuf = repository_of(root.as_path(), &[(String::from("a.txt"), b"a\n".to_vec())]);
    let message: String = format!("--message={}", "long words ".repeat(BLOB_SIZE_CUTOFF / 4));
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", &message],
    );
    let long: Vec<u8> = from_hex(
        name_of(repo.as_path(), "HEAD").as_bytes(),
        ObjectFormat::Sha1,
    )
    .expect("name");
    let mut entry: Vec<u8> = b"100644 a.txt\0".to_vec();
    entry.extend_from_slice(long.as_slice());
    std::fs::write(repo.join("raw-tree"), entry).expect("file");
    let tree: String = String::from_utf8(
        git_output(
            repo.as_path(),
            &["hash-object", "-t", "tree", "--literally", "-w", "raw-tree"],
        )
        .stdout,
    )
    .expect("UTF-8")
    .trim()
    .to_owned();
    let top: String = String::from_utf8(
        git_output(
            repo.as_path(),
            &["commit-tree", "-p", "HEAD", "-m", "damaged", &tree],
        )
        .stdout,
    )
    .expect("UTF-8")
    .trim()
    .to_owned();
    let sound: String = name_of(repo.as_path(), "HEAD");
    git(repo.as_path(), &["update-ref", "HEAD", &top]);
    assert_eq!(wrapper_answer(repo.as_path()), None, "loose");
    // Git refuses to pack the damaged tree, so the pack is made while the branch names the commit before it.
    git(repo.as_path(), &["update-ref", "HEAD", &sound]);
    // No reflog entry keeps the damaged commit reachable while the pack is made.
    git(
        repo.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    git(repo.as_path(), &["repack", "-a", "-d", "-f", "--quiet"]);
    git(repo.as_path(), &["update-ref", "HEAD", &top]);
    assert_eq!(wrapper_answer(repo.as_path()), None, "packed");
    remove(root.as_path());
}
