//! What:
//! Controls that `install` places launchers over two file systems without copying a starter that already stands,
//! mends a starter another file replaced,
//! and replaces every starter from a newer program with one copy.
//! Why:
//! A checkout's launcher folder is on its own file system (a ZFS clone here),
//! so the home toolchain and the launcher are never hard links of one file,
//! and an install that rewrites every launcher copied the whole program once per bin.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

use super::ensure_launcher_from;
use crate::test_scratch::scratch;
use crate::toolchain::scope::{
    EnvMap,
    Scope,
    repo_scope,
};

// Counts the copies one test thread made while placing launchers.
std::thread_local! {
    /// How many times this thread copied a program into a launcher.
    static COPIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// How many times this thread renamed a placed launcher into place.
    static RENAMES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Adds one copy to this test thread's count.
pub(super) fn count_a_copy() {
    COPIES.with(|count| count.set(count.get() + 1));
}

/// Adds one rename to this test thread's count.
pub(super) fn count_a_rename() {
    RENAMES.with(|count| count.set(count.get() + 1));
}

/// Puts this test thread's counts back to zero.
pub(super) fn reset_placement_counts() {
    COPIES.with(|count| count.set(0));
    RENAMES.with(|count| count.set(0));
}

/// The copies and renames this test thread made since its last reset.
pub(super) fn placement_counts() -> (usize, usize) {
    let copies: usize = COPIES.with(|count| return count.get());
    let renames: usize = RENAMES.with(|count| return count.get());
    return (copies, renames);
}

/// The names of the launchers one fixture installs.
const NAMES: [&str; 3] = ["alpha", "beta", "gamma"];

/// The files of one test:
/// a home and a source file on this machine's root file system,
/// and a checkout on `/dev/shm`,
/// another file system.
struct Fixture {
    /// Keeps the `/dev/shm` checkout alive until the test ends.
    _checkout: tempfile::TempDir,
    /// Keeps the scratch home and the source files alive until the test ends.
    _scratch: tempfile::TempDir,
    /// The repository scope whose launcher folder lies on `/dev/shm`.
    scope: Scope,
    /// The folder holding the programs a launcher is made from.
    sources: PathBuf,
}

impl Fixture {
    /// Makes the fixture and writes `program` as the first source file.
    fn new(program: &[u8]) -> Fixture {
        let scratch = scratch();
        let home: PathBuf = scratch.path().join("home");
        let sources: PathBuf = scratch.path().join("sources");
        fs::create_dir_all(&home).expect("make the home");
        fs::create_dir_all(&sources).expect("make the source folder");
        let shared: &Path = Path::new("/dev/shm");
        let checkout =
            tempfile::tempdir_in(shared).expect("make a checkout on the second file system");
        let root: PathBuf = checkout.path().join("work");
        fs::create_dir_all(&root).expect("make the checkout");
        assert_ne!(
            fs::metadata(&root).expect("checkout metadata").dev(),
            fs::metadata(&sources).expect("source metadata").dev(),
            "the checkout must lie on a second file system"
        );
        let env = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8 text"))]);
        let scope = repo_scope(&root, &env).expect("a repository scope");
        let fixture = Fixture {
            _checkout: checkout,
            _scratch: scratch,
            scope,
            sources,
        };
        fixture.write_source("program", program);
        return fixture;
    }

    /// Writes `bytes` as a new source file named `name` and answers its path.
    fn write_source(
        &self,
        name: &str,
        bytes: &[u8],
    ) -> PathBuf {
        let path: PathBuf = self.sources.join(name);
        fs::write(&path, bytes).expect("write the source program");
        return path;
    }

    /// The path a launcher of `name` has in this fixture.
    fn launcher(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.scope.launcher_dir.join(name);
    }

    /// The real program path recorded for `name` (the fixture never starts it).
    fn real(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.scope.root.join("real").join(name);
    }

    /// Places the launcher of every name in `names` from `source`.
    fn install(
        &self,
        names: &[&str],
        source: &Path,
    ) {
        for name in names {
            ensure_launcher_from(&self.scope, "tool", name, &self.real(name), source)
                .expect("place the launcher");
        }
    }
}

#[test]
fn a_second_install_over_two_file_systems_copies_and_renames_nothing() {
    let fixture = Fixture::new(b"payload of the first program\n");
    let source: PathBuf = fixture.sources.join("program");
    reset_placement_counts();
    fixture.install(&NAMES, &source);
    let (copies, _renames) = placement_counts();
    assert_eq!(
        copies, 1,
        "the install copies the program once for the whole folder"
    );
    let launchers_before: Vec<(u64, u64)> = NAMES
        .iter()
        .map(|name| {
            let metadata = fs::metadata(fixture.launcher(name)).expect("the launcher exists");
            return (metadata.dev(), metadata.ino());
        })
        .collect();
    let records_before: Vec<u64> = NAMES
        .iter()
        .map(|name| {
            return fs::metadata(crate::toolchain::launcher::record_path(
                &fixture.launcher(name),
            ))
            .expect("the record exists")
            .ino();
        })
        .collect();
    reset_placement_counts();
    fixture.install(&NAMES, &source);
    let (second_copies, renames) = placement_counts();
    assert_eq!(second_copies, 0, "a second install copies no starter");
    assert_eq!(renames, 0, "a second install renames no starter");
    for (index, name) in NAMES.iter().enumerate() {
        let launcher: PathBuf = fixture.launcher(name);
        let metadata = fs::metadata(&launcher).expect("the launcher exists");
        assert_eq!(
            (metadata.dev(), metadata.ino()),
            launchers_before[index],
            "the launcher {} keeps its inode",
            launcher.display()
        );
        let record = crate::toolchain::launcher::record_path(&launcher);
        assert_eq!(
            fs::metadata(&record).expect("the record exists").ino(),
            records_before[index],
            "the record {} is not rewritten",
            record.display()
        );
        assert_eq!(
            fs::read(&launcher).expect("read the launcher"),
            fs::read(&source).expect("read the source"),
            "the launcher holds the program"
        );
    }
}

#[test]
fn a_starter_somebody_replaced_is_mended_with_at_most_one_copy() {
    let fixture = Fixture::new(b"payload of the first program\n");
    let source: PathBuf = fixture.sources.join("program");
    let names: [&str; 2] = ["alpha", "beta"];
    fixture.install(&names, &source);
    let other: PathBuf = fixture.scope.launcher_dir.join("another-file");
    fs::write(&other, b"somebody else's file\n").expect("write the other file");
    fs::rename(&other, fixture.launcher("alpha")).expect("replace the starter with another file");
    reset_placement_counts();
    fixture.install(&names, &source);
    let (copies, _renames) = placement_counts();
    assert!(
        copies <= 1,
        "mending the starters copies the program at most once: {copies}"
    );
    let wanted: Vec<u8> = fs::read(&source).expect("read the source");
    for name in names {
        assert_eq!(
            fs::read(fixture.launcher(name)).expect("read the launcher"),
            wanted,
            "the starter {} is mended",
            fixture.launcher(name).display()
        );
    }
}

#[test]
fn a_newer_program_replaces_all_starters_with_one_copy() {
    let fixture = Fixture::new(b"payload of the first program\n");
    let old_source: PathBuf = fixture.sources.join("program");
    fixture.install(&NAMES, &old_source);
    let new_source: PathBuf =
        fixture.write_source("newer-program", b"payload of the newer program\n");
    reset_placement_counts();
    fixture.install(&NAMES, &new_source);
    let (copies, _renames) = placement_counts();
    assert_eq!(
        copies, 1,
        "replacing every starter copies the newer program once for the folder"
    );
    let wanted: Vec<u8> = fs::read(&new_source).expect("read the newer program");
    let mut inodes: Vec<(u64, u64)> = Vec::new();
    for name in NAMES {
        let launcher: PathBuf = fixture.launcher(name);
        assert_eq!(
            fs::read(&launcher).expect("read the launcher"),
            wanted,
            "the starter {} is replaced",
            launcher.display()
        );
        let metadata = fs::metadata(&launcher).expect("the launcher exists");
        inodes.push((metadata.dev(), metadata.ino()));
    }
    assert!(
        inodes.windows(2).all(|pair| return pair[0] == pair[1]),
        "every starter shares the one copy: {inodes:?}"
    );
}
