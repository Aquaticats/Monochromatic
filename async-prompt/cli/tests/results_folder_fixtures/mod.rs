#![allow(dead_code)]
//! What:
//! Shared fixtures for the results-folder tests:
//! disposable folders under the package's build folder and a private runtime folder inside each.
//! Why:
//! No test may write under `/tmp` or the real runtime folder,
//! so every case gets its own runtime folder that is removed when the test ends.

/// Import the file functions.
/// What:
/// `fs` is the standard library part that makes,
/// reads and removes files and folders.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// Each fixture makes its own disposable folder and removes it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the way to state a folder's permission bits.
/// What:
/// `PermissionsExt` is a trait that adds numeric modes such as `0o700`
/// to the standard library's file and folder permissions.
/// It is under `os::unix` because Windows has no such modes.
/// Why:
/// The fixture's runtime folder is made owner-only like the design's `$XDG_RUNTIME_DIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Tests borrow the fixture's path to join names onto or hand to the code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Each fixture keeps its disposable folder's path and returns runtime folder paths kept by the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the integer that names each disposable folder.
/// What:
/// `AtomicU64` is a whole number of 64 bits that can be changed safely from several threads at once,
/// unlike a plain `u64`,
/// and without a lock unlike `Mutex<u64>`.
/// Why:
/// Each test gets a folder number of its own even when the tests run beside each other in one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// let nextFolderNumber: bigint = 0n;
/// ```
use std::sync::atomic::AtomicU64;

/// Import the memory-order choice for that shared number.
/// What:
/// `Ordering` says how strictly an atomic operation orders other memory operations;
/// `Relaxed` only guarantees that the operation itself is one indivisible step.
/// Why:
/// The folder number only has to be different for each test,
/// so no other memory needs ordering around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS changes numbers on one thread.
/// ```
use std::sync::atomic::Ordering;

/// Import the clock.
/// What:
/// `SystemTime` is the computer's wall clock.
/// Why:
/// A scratch folder name adds the current time so a run in another process does not collide with this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Date.now() gives milliseconds.
/// ```
use std::time::SystemTime;

/// Import the epoch constant.
/// What:
/// `UNIX_EPOCH` is the moment from which `SystemTime` counts.
/// Why:
/// Converting the current time to a number needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() already counts from the epoch.
/// ```
use std::time::UNIX_EPOCH;

/// What:
/// The mode the fixture's runtime folder gets,
/// matching the design's `0700`.
/// `u32` is the whole number type `Permissions::from_mode` takes;
/// its siblings `u64` and `i32` would need a conversion first.
/// Why:
/// The runtime folder stands in for `$XDG_RUNTIME_DIR`,
/// which the XDG standard says only its owner may enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FOLDER_MODE = 0o700;
/// ```
pub const PRIVATE_FOLDER_MODE: u32 = 0o700;

/// What:
/// The first folder number a test can get in a process.
/// Why:
/// The counter starts at its first whole number,
/// named here instead of written in the static's initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_FIXTURE_NUMBER = 0n;
/// ```
const FIRST_FIXTURE_NUMBER: u64 = 0;

/// What:
/// How much the folder number grows for each new test folder.
/// Why:
/// Each test must get the next number,
/// so the step is one and is named beside the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXT_FIXTURE_NUMBER_STEP = 1n;
/// ```
const NEXT_FIXTURE_NUMBER_STEP: u64 = 1;

/// What:
/// The last folder number given to a test in this process.
/// Why:
/// Two tests running beside each other must never share a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFixtureNumber = FIRST_FIXTURE_NUMBER;
/// ```
static NEXT_FIXTURE_NUMBER: AtomicU64 = AtomicU64::new(FIRST_FIXTURE_NUMBER);

/// What:
/// One fresh folder under the build output that is removed when the test ends.
/// Why:
/// Tests use disposable folders,
/// never a real home or the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DisposableFolder {
///   readonly path: string;
///   constructor(name: string) { /* make a unique folder under target/test-scratch */ }
/// }
/// ```
pub struct DisposableFolder {
    /// Where the test's folders and files live.
    path: PathBuf,
}

impl DisposableFolder {
    /// What:
    /// Makes a new empty folder whose name includes the test name,
    /// this process's number and a number of its own.
    /// Why:
    /// The name shows which test left a folder behind,
    /// and no two tests can remove each other's folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function makeDisposableFolder(name: string): DisposableFolder
    /// ```
    pub fn new(name: &str) -> DisposableFolder {
        // What:
        // `.fetch_add(NEXT_FIXTURE_NUMBER_STEP, Ordering::Relaxed)` returns the old number
        // and adds the named step in one indivisible step.
        // Why:
        // Each call gets a number no other call in this process got.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = nextFixtureNumber;
        // nextFixtureNumber += NEXT_FIXTURE_NUMBER_STEP;
        // ```
        let number: u64 =
            NEXT_FIXTURE_NUMBER.fetch_add(NEXT_FIXTURE_NUMBER_STEP, Ordering::Relaxed);
        // `std::process::id()` gives this test process's number.
        let process_number: u32 = std::process::id();
        // What:
        // `SystemTime::now()` reads the clock and `.duration_since(UNIX_EPOCH)` gives the time since the epoch.
        // `.expect(...)` takes the duration out and ends the test if the clock is before the epoch.
        // Why:
        // The clock keeps a run in another process from sharing this folder's name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const timeNumber = Date.now();
        // ```
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        // `format!` puts the test name and all three numbers into one folder name.
        let folder_name: String = format!("{name}-{process_number}-{number}-{time_number}");
        // What:
        // `PathBuf::from(env!("CARGO_MANIFEST_DIR"))` starts at this package's folder,
        // and `join` adds one path part at a time.
        // `env!` is a macro that inserts the value while the test is compiled.
        // Why:
        // The folder sits in the build directory,
        // never under the system temporary folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(packageFolder, 'target', 'test-scratch');
        // ```
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-scratch");
        // `create_dir_all` makes the scratch root and the new folder inside it,
        // also when some of them already exist.
        fs::create_dir_all(&root).expect("make the test scratch root");
        // `join` adds this test's own folder name under the scratch root.
        let path: PathBuf = root.join(folder_name);
        // `create_dir_all` makes the new folder; `.expect` ends the test with a message if that fails.
        fs::create_dir_all(&path).expect("make the disposable test folder");
        // `return DisposableFolder { path };` builds the struct value and hands it back to the caller.
        return DisposableFolder {
            path,
        };
    }

    /// What:
    /// Borrows the fixture's root folder for a test to join names onto.
    /// Why:
    /// The test does not own or remove the path;
    /// the disposable folder does that when it drops.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.path; }
    /// ```
    pub fn path(&self) -> &Path {
        // `&self.path` borrows the path field as a `&Path`.
        return &self.path;
    }

    /// What:
    /// Makes a private runtime folder inside the fixture and returns its path.
    /// Why:
    /// Each test stands in for `$XDG_RUNTIME_DIR` with a folder only its owner may enter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runtime(): string {
    ///   const runtimeFolder = join(this.path, 'runtime');
    ///   mkdirSync(runtimeFolder, { recursive: true, mode: 0o700 });
    ///   chmodSync(runtimeFolder, 0o700);
    ///   return runtimeFolder;
    /// }
    /// ```
    pub fn runtime(&self) -> PathBuf {
        // `join("runtime")` names the stand-in runtime folder under the fixture.
        let runtime_folder: PathBuf = self.path.join("runtime");
        // `create_dir_all` makes that folder and any missing parents.
        fs::create_dir_all(&runtime_folder).expect("make fixture runtime folder");
        // What:
        // `fs::Permissions::from_mode(PRIVATE_FOLDER_MODE)` builds `0700` permission bits
        // and `fs::set_permissions` applies them to the runtime folder.
        // Why:
        // The umask could otherwise leave the folder readable to others,
        // unlike the real runtime folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chmodSync(runtimeFolder, PRIVATE_FOLDER_MODE);
        // ```
        fs::set_permissions(
            &runtime_folder,
            fs::Permissions::from_mode(PRIVATE_FOLDER_MODE),
        )
        .expect("keep fixture runtime folder private");
        // `return runtime_folder;` hands the folder's path to the test.
        return runtime_folder;
    }

    /// What:
    /// Makes a folder at a relative path under the fixture and returns its path.
    /// Why:
    /// Tests need a place beside the runtime folder or a file where a folder belongs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dir(relative: string): string {
    ///   const folder = join(this.path, relative);
    ///   mkdirSync(folder, { recursive: true });
    ///   return folder;
    /// }
    /// ```
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `join(relative)` builds the folder path under the fixture root.
        let folder: PathBuf = self.path.join(relative);
        // `create_dir_all` makes every missing part of that path.
        fs::create_dir_all(&folder).expect("make test folder");
        // `return folder;` hands the new folder's path to the test.
        return folder;
    }
}

impl Drop for DisposableFolder {
    /// What:
    /// Removes the disposable folder and everything inside it when it leaves scope.
    /// Why:
    /// A failed assertion still unwinds and drops the fixture,
    /// so no test leaves folders under the build output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct TS equivalent; a finalizer removes the folder
    /// ```
    fn drop(&mut self) {
        // A cleanup failure must not hide the test's own failure, so its result is left unused.
        let _ = fs::remove_dir_all(&self.path);
    }
}
