//! Controls for judging an index file as whole,
//! cut or unjudged.
//! Real Git writes versions 2,
//! 3 and 4,
//! skipHash,
//! SHA-256 and split indexes;
//! every cut of a real index and hostile lengths keep the reader bounded and answer not-whole.

use super::*;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;
use crate::the_background_commit_helper::landing_commits::index_reset_support_probe::{
    extension_of,
    index_with_extensions,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git as fixture_git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// Writes `bytes` at `path` and judges that file with `known_hash_length`.
fn judged_bytes(
    path: &Path,
    bytes: &[u8],
    known_hash_length: Option<usize>,
) -> IndexContent {
    std::fs::write(path, bytes).expect("the index bytes");
    let mut file: std::fs::File = std::fs::File::open(path).expect("the index file opens");
    return judge_index_file(&mut file, known_hash_length);
}

/// A repository directory under `root` with one committed file and a staged change.
fn staged_repository(
    root: &Path,
    name: &str,
    extra_init: &[&str],
    extra_config: &[(&str, &str)],
) -> PathBuf {
    let repo: PathBuf = root.join(name);
    std::fs::create_dir_all(repo.as_path()).expect("the repository folder");
    let mut init_arguments: Vec<&str> = vec!["init", "--quiet", "--initial-branch=main"];
    init_arguments.extend_from_slice(extra_init);
    fixture_git(repo.as_path(), init_arguments.as_slice());
    for (key, value) in extra_config {
        fixture_git(repo.as_path(), &["config", key, value]);
    }
    std::fs::write(repo.join("a.txt"), b"one\n").expect("a.txt");
    fixture_git(repo.as_path(), &["add", "a.txt"]);
    fixture_git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    std::fs::write(repo.join("a.txt"), b"two\n").expect("changed a.txt");
    fixture_git(repo.as_path(), &["add", "a.txt"]);
    return repo;
}

/// Real Git's index file of `repo`.
fn index_bytes_of(repo: &Path) -> Vec<u8> {
    return std::fs::read(repo.join(".git").join("index")).expect("the repository index");
}

/// A whole index in each version with real extensions is judged whole.
#[test]
fn whole_indexes_of_versions_two_three_and_four_with_extensions_are_whole() {
    for version in ["2", "3", "4"] {
        let bytes: Vec<u8> = index_with_extensions(
            format!("whole-index-version-{version}").as_str(),
            version,
        );
        assert!(
            extension_of(bytes.as_slice(), b"UNTR", 20).is_some(),
            "version {version} carries the untracked-cache extension"
        );
        let root: PathBuf = fixture(format!("whole-index-version-file-{version}").as_str());
        let path: PathBuf = root.join("index");
        assert_eq!(
            judged_bytes(path.as_path(), bytes.as_slice(), Some(20)),
            IndexContent::WholeIndex,
            "version {version}"
        );
        remove(root.as_path());
    }
}

/// A whole index written with `index.skipHash` has an all-zero trailer and is judged by its structure.
#[test]
fn a_whole_index_with_skip_hash_is_whole() {
    let root: PathBuf = fixture("whole-index-skip-hash");
    let repo: PathBuf =
        staged_repository(root.as_path(), "repo", &[], &[("index.skipHash", "true")]);
    let bytes: Vec<u8> = index_bytes_of(repo.as_path());
    assert!(
        bytes.len() >= 20 && bytes[bytes.len() - 20..].iter().all(|byte| *byte == 0),
        "Git wrote the all-zero trailer"
    );
    let path: PathBuf = root.join("index-copy");
    assert_eq!(
        judged_bytes(path.as_path(), bytes.as_slice(), Some(20)),
        IndexContent::WholeIndex
    );
    remove(root.as_path());
}

/// A SHA-256 repository's whole index is judged whole,
/// both with its hash and with a skipped hash.
#[test]
fn a_whole_sha256_index_and_a_sha256_skip_hash_index_are_whole() {
    let root: PathBuf = fixture("whole-index-sha256");
    let repo: PathBuf = staged_repository(
        root.as_path(),
        "repo",
        &["--object-format=sha256"],
        &[],
    );
    let hashed: Vec<u8> = index_bytes_of(repo.as_path());
    let path: PathBuf = root.join("index-copy");
    assert_eq!(
        judged_bytes(path.as_path(), hashed.as_slice(), Some(32)),
        IndexContent::WholeIndex
    );
    assert_eq!(
        judged_bytes(path.as_path(), hashed.as_slice(), None),
        IndexContent::WholeIndex
    );
    fixture_git(repo.as_path(), &["config", "index.skipHash", "true"]);
    std::fs::write(repo.join("a.txt"), b"three\n").expect("changed a.txt");
    fixture_git(repo.as_path(), &["add", "a.txt"]);
    let skipped: Vec<u8> = index_bytes_of(repo.as_path());
    assert!(
        skipped.len() >= 32 && skipped[skipped.len() - 32..].iter().all(|byte| *byte == 0),
        "Git wrote the all-zero SHA-256 trailer"
    );
    assert_eq!(
        judged_bytes(path.as_path(), skipped.as_slice(), Some(32)),
        IndexContent::WholeIndex
    );
    assert_eq!(
        judged_bytes(path.as_path(), skipped.as_slice(), Some(20)),
        IndexContent::WholeIndex,
        "the other hash length is tried when the zero trailer fits it"
    );
    assert_eq!(
        judged_bytes(path.as_path(), skipped.as_slice(), None),
        IndexContent::WholeIndex
    );
    remove(root.as_path());
}

/// Every proper cut of a real index is not a whole index.
#[test]
fn every_cut_of_a_real_index_is_not_a_whole_index() {
    let root: PathBuf = fixture("cut-index-every-length");
    let path: PathBuf = root.join("index");
    for version in ["2", "4"] {
        let bytes: Vec<u8> = index_with_extensions(
            format!("cut-index-version-{version}").as_str(),
            version,
        );
        for cut in 1..bytes.len() {
            let content: IndexContent =
                judged_bytes(path.as_path(), &bytes[..cut], Some(20));
            assert_eq!(
                content,
                IndexContent::NotWholeIndex,
                "version {version}, cut at {cut} of {}",
                bytes.len()
            );
        }
    }
    remove(root.as_path());
}

/// Every proper cut of a skip-hash index is not a whole index either.
#[test]
fn every_cut_of_a_skip_hash_index_is_not_a_whole_index() {
    let root: PathBuf = fixture("cut-index-skip-hash");
    let repo: PathBuf =
        staged_repository(root.as_path(), "repo", &[], &[("index.skipHash", "true")]);
    let bytes: Vec<u8> = index_bytes_of(repo.as_path());
    let path: PathBuf = root.join("index-copy");
    for cut in 1..bytes.len() {
        let content: IndexContent = judged_bytes(path.as_path(), &bytes[..cut], Some(20));
        assert_eq!(
            content,
            IndexContent::NotWholeIndex,
            "skipHash cut at {cut}"
        );
    }
    remove(root.as_path());
}

/// Content that is not an index at all is not a whole index.
#[test]
fn non_index_content_is_not_a_whole_index() {
    let root: PathBuf = fixture("whole-index-foreign-content");
    let path: PathBuf = root.join("index");
    assert_eq!(
        judged_bytes(path.as_path(), b"a lock with content\n", Some(20)),
        IndexContent::NotWholeIndex
    );
    remove(root.as_path());
}

/// Counts larger than the file,
/// overflowing varints and impossible strip counts answer not-whole without panicking.
#[test]
fn hostile_bytes_are_not_a_whole_index() {
    let root: PathBuf = fixture("whole-index-hostile");
    let path: PathBuf = root.join("index");
    let mut huge_count: Vec<u8> = b"DIRC".to_vec();
    huge_count.extend_from_slice(&2u32.to_be_bytes());
    huge_count.extend_from_slice(&u32::MAX.to_be_bytes());
    huge_count.extend_from_slice(&[0u8; 64]);
    assert_eq!(
        judged_bytes(path.as_path(), huge_count.as_slice(), Some(20)),
        IndexContent::NotWholeIndex
    );
    let mut huge_extension: Vec<u8> = b"DIRC".to_vec();
    huge_extension.extend_from_slice(&2u32.to_be_bytes());
    huge_extension.extend_from_slice(&0u32.to_be_bytes());
    huge_extension.extend_from_slice(b"TREE");
    huge_extension.extend_from_slice(&u32::MAX.to_be_bytes());
    huge_extension.extend_from_slice(&[0u8; 24]);
    assert_eq!(
        judged_bytes(path.as_path(), huge_extension.as_slice(), Some(20)),
        IndexContent::NotWholeIndex
    );
    let mut overflowing_varint: Vec<u8> = b"DIRC".to_vec();
    overflowing_varint.extend_from_slice(&4u32.to_be_bytes());
    overflowing_varint.extend_from_slice(&1u32.to_be_bytes());
    overflowing_varint.extend_from_slice(&[0u8; 40]);
    overflowing_varint.extend_from_slice(&[0u8; 20]);
    overflowing_varint.extend_from_slice(&[0u8; 2]);
    overflowing_varint.extend_from_slice(&[0xffu8; 12]);
    assert_eq!(
        judged_bytes(path.as_path(), overflowing_varint.as_slice(), Some(20)),
        IndexContent::NotWholeIndex
    );
    let mut impossible_strip: Vec<u8> = b"DIRC".to_vec();
    impossible_strip.extend_from_slice(&4u32.to_be_bytes());
    impossible_strip.extend_from_slice(&1u32.to_be_bytes());
    impossible_strip.extend_from_slice(&[0u8; 40]);
    impossible_strip.extend_from_slice(&[0u8; 20]);
    impossible_strip.extend_from_slice(&[0u8; 2]);
    impossible_strip.push(5);
    impossible_strip.extend_from_slice(b"a\0");
    impossible_strip.extend_from_slice(&[0u8; 20]);
    assert_eq!(
        judged_bytes(path.as_path(), impossible_strip.as_slice(), Some(20)),
        IndexContent::NotWholeIndex
    );
    remove(root.as_path());
}

/// An unknown index version is unjudged,
/// with a reason a waiting notice can name.
#[test]
fn an_unknown_version_is_unjudged_with_its_reason() {
    let root: PathBuf = fixture("whole-index-unknown-version");
    let bytes: Vec<u8> = index_with_extensions("whole-index-unknown-version-source", "2");
    let mut changed: Vec<u8> = bytes.clone();
    changed[4..8].copy_from_slice(&9u32.to_be_bytes());
    let path: PathBuf = root.join("index");
    let content: IndexContent = judged_bytes(path.as_path(), changed.as_slice(), Some(20));
    let IndexContent::Unjudged(reason) = content else {
        panic!("an unknown version was not unjudged: {content:?}");
    };
    assert!(
        reason.contains("version"),
        "the reason names the version: {reason}"
    );
    remove(root.as_path());
}

/// A read error is unjudged rather than called a cut lock.
#[test]
fn a_read_error_is_unjudged_with_its_reason() {
    let root: PathBuf = fixture("whole-index-read-error");
    let mut directory: std::fs::File =
        std::fs::File::open(root.as_path()).expect("a directory opens read-only");
    let content: IndexContent = judge_index_file(&mut directory, Some(20));
    let IndexContent::Unjudged(reason) = content else {
        panic!("a directory was not unjudged: {content:?}");
    };
    assert!(
        reason.contains("read") || reason.contains("checked"),
        "the reason names the reading: {reason}"
    );
    remove(root.as_path());
}

/// A split index is not judged here,
/// and its reason names the split index.
#[test]
fn a_split_index_is_unjudged_with_its_reason() {
    let root: PathBuf = fixture("whole-index-split");
    let repo: PathBuf = staged_repository(root.as_path(), "repo", &[], &[]);
    fixture_git(repo.as_path(), &["update-index", "--split-index"]);
    let bytes: Vec<u8> = index_bytes_of(repo.as_path());
    assert!(
        extension_of(bytes.as_slice(), b"link", 20).is_some(),
        "Git wrote the split-index extension"
    );
    assert_eq!(
        repository_hash_length(repo.join(".git").as_path()),
        Some(20)
    );
    let path: PathBuf = root.join("index-copy");
    let content: IndexContent = judged_bytes(path.as_path(), bytes.as_slice(), Some(20));
    let IndexContent::Unjudged(reason) = content else {
        panic!("a split index was not unjudged: {content:?}");
    };
    assert!(
        reason.contains("split index"),
        "the reason names the split index: {reason}"
    );
    remove(root.as_path());
}
