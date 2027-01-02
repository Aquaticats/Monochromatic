//! What:
//!  Controls of the shared closure folders:
//!  reuse of the lowest free number,
//!  separate folders for runs beside each other,
//!  a killed holder freeing its folder,
//!  cleanup of an old compiler's folders,
//!  and the cost of choosing a folder beside starting cargo.
//! Why:
//!  The folder choice is what makes sequential runs warm and parallel runs independent,
//!  and the cleanup is the only code that removes anything in the shared cache.
//!  A killed run must release its folder without a cleanup step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a killed holder frees its folder', () => { ... });
//! ```

use super::{
    LAST_USED_FILE,
    RUN_LOCK_FILE,
    UNUSED_RETENTION_SECONDS,
    choose_target_folder,
};
use crate::closure::closure_stub_support::stub_cargo;
use crate::test_scratch::scratch_root;
use std::{
    fs::{
        File,
        OpenOptions,
    },
    io::{
        BufRead,
        BufReader,
    },
    path::PathBuf,
    process::{
        Command,
        Stdio,
    },
    sync::{
        OnceLock,
        atomic::{
            AtomicU64,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
        SystemTime,
        UNIX_EPOCH,
    },
};

/// What:
///  The toolchain folder name the controls use.
/// Why:
///  Every case chooses a folder of one compiler name that no other test shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN = 'nightly-shared-fixture';
/// ```
const TOOLCHAIN: &str = "nightly-shared-fixture";

/// A process-wide sequence for unique fixture directory names.
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// What:
///  One fixed clock reading derived from the day constant.
/// Why:
///  The age check compares against the time its caller names,
///  so the tests need no real clock to wait a day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOW = new Date(2 * UNUSED_RETENTION_SECONDS * 1000);
/// ```
fn now() -> SystemTime {
    return UNIX_EPOCH + Duration::from_secs(UNUSED_RETENTION_SECONDS * 2);
}

/// What:
///  A directory owned by one test.
/// Why:
///  Each case needs its own cache root,
///  removed after it finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { constructor() { this.path = mkdtempSync(...); } }
/// ```
struct Fixture {
    /// The root directory of this case.
    path: PathBuf,
}

impl Fixture {
    /// Create an empty root under the test scratch folder.
    fn new() -> Fixture {
        let sequence: u64 = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path: PathBuf =
            scratch_root().join(format!("closure shared {}-{sequence}", std::process::id()));
        std::fs::create_dir_all(&path).expect("the shared fixture root is made");
        return Fixture {
            path,
        };
    }
}

impl Drop for Fixture {
    /// Remove this case's root,
    /// also after a failed assertion.
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(&self.path);
    }
}

/// What:
///  The helper program that holds one lock until it is killed.
/// Why:
///  A real second process is what shows that the kernel frees a lock held by a process that dies,
///  rather than the Rust destructor of this process's own value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockHolder(): Path;
/// ```
fn lock_holder() -> &'static PathBuf {
    static HOLDER: OnceLock<PathBuf> = OnceLock::new();
    return HOLDER.get_or_init(compile_lock_holder);
}

/// What:
///  Compile the lock-holding helper once per test process.
/// Why:
///  The compile takes less than a second and every case shares the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileLockHolder(): Path { ... }
/// ```
fn compile_lock_holder() -> PathBuf {
    let directory: PathBuf =
        scratch_root().join(format!("closure shared lock holder {}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("the lock holder directory is made");
    let source: PathBuf = directory.join("hold.rs");
    let program: PathBuf = directory.join(if cfg!(windows) { "hold.exe" } else { "hold" });
    std::fs::write(
        &source,
        "use std::fs::OpenOptions;\nuse std::io::Write;\nfn main() {\n    let path = std::env::args().nth(1).expect(\"a lock path\");\n    let file = OpenOptions::new().create(true).read(true).write(true).open(&path).expect(\"the lock opens\");\n    file.lock().expect(\"the lock is held\");\n    let mut out = std::io::stdout();\n    writeln!(out, \"locked\").expect(\"the ready line\");\n    out.flush().expect(\"the ready line flushes\");\n    std::thread::sleep(std::time::Duration::from_secs(60));\n}\n",
    )
    .expect("the lock holder source is written");
    let status = Command::new("rustc")
        .args(["--edition=2024", "--crate-name=closure_shared_lock_holder"])
        .arg(&source)
        .arg("-o")
        .arg(&program)
        .status()
        .expect("rustc starts");
    assert!(status.success(), "the lock holder compiles");
    return program;
}

/// What:
///  Two runs one after another take the same folder,
///  and a second run beside the first takes the next number.
/// Why:
///  Sequential runs must share a warm folder,
///  while runs at once must not wait for each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('sequential runs share a folder and side-by-side runs differ', () => { ... });
/// ```
#[test]
fn sequential_runs_share_a_folder_and_side_by_side_runs_get_another() {
    let fixture: Fixture = Fixture::new();
    let root: PathBuf = fixture.path.join("closure");
    let first = choose_target_folder(&root, TOOLCHAIN, now()).expect("first lease");
    assert_eq!(first.folder, root.join(TOOLCHAIN).join("0"));
    let second = choose_target_folder(&root, TOOLCHAIN, now()).expect("second lease");
    assert_eq!(second.folder, root.join(TOOLCHAIN).join("1"));
    drop(first);
    drop(second);
    let again = choose_target_folder(&root, TOOLCHAIN, now()).expect("third lease");
    assert_eq!(again.folder, root.join(TOOLCHAIN).join("0"));
}

/// What:
///  A process that holds a folder's lock is killed and the next run gets that folder.
/// Why:
///  The lease is an operating-system lock,
///  so the kernel frees it when the process ends without running any cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a killed holder frees its folder', () => { ... });
/// ```
#[test]
fn a_killed_holder_frees_its_folder() {
    let fixture: Fixture = Fixture::new();
    let root: PathBuf = fixture.path.join("closure");
    let folder: PathBuf = root.join(TOOLCHAIN).join("0");
    std::fs::create_dir_all(&folder).expect("the numbered folder is made");
    let lock_path: PathBuf = folder.join(RUN_LOCK_FILE);
    let mut child = Command::new(lock_holder())
        .arg(&lock_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the lock holder starts");
    let stdout = child.stdout.take().expect("a pipe");
    let mut reader = BufReader::new(stdout);
    let mut ready = String::new();
    reader.read_line(&mut ready).expect("the ready line");
    assert_eq!(ready.trim(), "locked");
    let beside = choose_target_folder(&root, TOOLCHAIN, now()).expect("lease beside holder");
    assert_eq!(beside.folder, root.join(TOOLCHAIN).join("1"));
    drop(beside);
    child.kill().expect("the holder is killed");
    let _status = child.wait().expect("the holder ends");
    let freed = choose_target_folder(&root, TOOLCHAIN, now()).expect("lease after kill");
    assert_eq!(freed.folder, folder);
}

/// What:
///  Write a last-used marker with one clock reading.
/// Why:
///  The cleanup cases set the exact age they want to test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markUsed(folder: Path, at: Date): void;
/// ```
fn mark_used(
    folder: &std::path::Path,
    at: SystemTime,
) {
    std::fs::create_dir_all(folder).expect("the compiler folder is made");
    let seconds: u64 = at
        .duration_since(UNIX_EPOCH)
        .expect("after the Unix epoch")
        .as_secs();
    std::fs::write(folder.join(LAST_USED_FILE), seconds.to_string())
        .expect("the last-used marker is written");
}

/// What:
///  Another compiler's folder goes only when no run used it for more than a day and no run holds it.
/// Why:
///  The cache must not grow for ever,
///  and cleanup must leave any folder a run still uses alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('old compiler folders go only when unused and unheld', () => { ... });
/// ```
#[test]
fn an_old_compiler_folder_goes_only_when_unused_and_unheld() {
    let fixture: Fixture = Fixture::new();
    let root: PathBuf = fixture.path.join("closure");
    let day: Duration = Duration::from_secs(UNUSED_RETENTION_SECONDS);
    let now_time: SystemTime = now();
    let old_time: SystemTime = now_time - day - Duration::from_secs(1);
    let gone: PathBuf = root.join("compiler-gone");
    mark_used(&gone, old_time);
    std::fs::create_dir_all(gone.join("library-old")).expect("an old library folder");
    let fresh: PathBuf = root.join("compiler-fresh");
    mark_used(&fresh, now_time);
    let held: PathBuf = root.join("compiler-held");
    mark_used(&held, old_time);
    let numbered: PathBuf = held.join("0");
    std::fs::create_dir_all(&numbered).expect("the held numbered folder");
    let lock_path: PathBuf = numbered.join(RUN_LOCK_FILE);
    let held_lock: File = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .expect("the numbered lock opens");
    held_lock.try_lock().expect("the numbered lock is held");
    let current = choose_target_folder(&root, "compiler-new", now_time).expect("the current lease");
    assert!(!gone.exists(), "the old unused compiler folder goes");
    assert!(fresh.exists(), "a compiler used within a day stays");
    assert!(
        held.exists(),
        "a compiler folder with a held numbered lock stays"
    );
    drop(held_lock);
    drop(current);
    let _next = choose_target_folder(&root, "compiler-new", now_time + day + day)
        .expect("a later lease removes the formerly held folder");
    assert!(!held.exists(), "once nobody holds it the old folder goes");
}

/// What:
///  Choosing a folder costs next to nothing beside starting cargo.
/// Why:
///  The shared folder must not add a visible wait beside the Cargo process it starts,
///  and the timing compares the two in taking turns on the same machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('choosing a folder is cheaper than starting cargo', () => { ... });
/// ```
#[test]
fn choosing_a_folder_costs_less_than_starting_cargo() {
    let fixture: Fixture = Fixture::new();
    let root: PathBuf = fixture.path.join("closure");
    let cargo: &std::path::Path = stub_cargo();
    let rounds: usize = 20;
    let mut choosing: Duration = Duration::ZERO;
    let mut starting: Duration = Duration::ZERO;
    for _ in 0..rounds {
        let choosing_begun: Instant = Instant::now();
        let lease = choose_target_folder(&root, TOOLCHAIN, now()).expect("a folder lease");
        choosing += choosing_begun.elapsed();
        drop(lease);
        let starting_begun: Instant = Instant::now();
        let _status = Command::new(cargo)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("the stub cargo starts");
        starting += starting_begun.elapsed();
    }
    assert!(
        choosing < starting,
        "choosing a folder took {choosing:?} while {rounds} cargo starts took {starting:?}"
    );
}
