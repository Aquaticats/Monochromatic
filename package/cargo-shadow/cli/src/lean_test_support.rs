//! Fixtures for the lean-folder tests:
//! disposable Cargo profile directories in both layouts,
//! with the compiler of each unit and its times set.
//! Why:
//! Every test of a removal needs a build folder that nothing real depends on.

/// Files,
/// times,
/// and the pipes and channels the controls of a call that must answer need.
use std::{
    fs,
    fs::File,
    path::{
        Path,
        PathBuf,
    },
    sync::mpsc,
    time::{
        Duration,
        UNIX_EPOCH,
    },
};

/// The pipe a name is given.
use rustix::fs::{
    CWD,
    FileType,
    Mode,
    mknodat,
};

/// The times an entry's own record is dated with, and the flags that keep the call from following a link to the file it names.
use rustix::fs::{
    AtFlags,
    Timespec,
    Timestamps,
    utimensat,
};

/// The three times a fixture states for the files it writes.
use crate::lean_identity::FileTimes;

/// The lock file name of a profile directory.
pub const BUILD_LOCK: &str = ".cargo-build-lock";

/// One hour in seconds.
pub const HOUR: i64 = 3_600;

/// One day in seconds.
pub const DAY: i64 = 86_400;

/// A moment well after the epoch so ages are positive.
pub const NOW: i64 = 1_800_000_000;

/// The longest a call that must answer at once may take in these tests:
/// a call that waits for the other end of a pipe never answers.
/// Ten seconds is far longer than the answers these fixtures take and short enough that a control that hangs fails
/// the suite rather than holding it.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(10);

/// What:
/// `pub fn within<F, T>(work: F) -> T` is the work's answer,
/// and a failure when the work has not answered inside `ANSWER_WITHIN`.
/// Why:
/// The defect these controls guard is a call that never returns,
/// so the control cannot wait for it in the test's own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function within<T>(work: () => T, limitMs: number): Promise<T>
/// ```
pub fn within<F, T>(work: F) -> T
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(work());
    });
    return receiver
        .recv_timeout(ANSWER_WITHIN)
        .expect("the call answered instead of waiting for the other end of a pipe");
}

/// What:
/// `pub fn make_pipe(path: &Path)` makes a named pipe with no reader and no writer.
/// Why:
/// A pipe at one of the names a pass opens is the shape that holds a blocking open forever,
/// and only a pipe tests what a symbolic link or another file cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makePipe = (path: string): void => execFileSync('mkfifo', [path]);
/// ```
pub fn make_pipe(path: &Path) {
    mknodat(CWD, path, FileType::Fifo, Mode::from_raw_mode(0o600), 0).expect("a pipe at the name");
}

/// What:
/// `pub struct DescriptorLimit` holds the limit on open files this test process had before a control took it away,
/// and puts it back when the value is dropped.
/// Why:
/// A read that fails because the process is out of descriptors is a failure of the moment and not of the file,
/// and no other way of making `open` answer that failure exists in a control.
/// A value that is dropped cannot forget to put the limit back,
/// and a limit of zero left behind would fail every later open of the test binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DescriptorLimit { constructor(readonly saved: Rlimit) {} [Symbol.dispose]() { setrlimit(RLIMIT_NOFILE, this.saved) } }
/// ```
pub struct DescriptorLimit {
    /// What:
    /// `saved` is the limit this process had before the control took it away.
    /// Why:
    /// The value that puts the limit back needs the two numbers the kernel answered at the start.
    saved: rustix::process::Rlimit,
}

/// What:
/// `impl Drop for DescriptorLimit` puts this process's limit on open files back.
/// Why:
/// The test binary starts other work after the control that used this value,
/// and one failing open of that work would be a failure of a control that never ran.
impl Drop for DescriptorLimit {
    /// What:
    /// `fn drop(&mut self)` puts this process's limit on open files back as the value holds it.
    /// Why:
    /// Every test that takes the limit away runs this on the way out,
    /// including one that failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // A finalizer: the runtime calls it when the value goes out of scope.
    /// setRlimit(RLIMIT_NOFILE, saved);
    /// ```
    fn drop(&mut self) {
        // What: `rustix::process::setrlimit` asks the kernel for the saved limit, and `.expect` panics with the kernel's reason
        // when it refuses.
        // Why: a limit that cannot be put back leaves every later open of this test binary failing, which must not pass silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // setrlimit(RLIMIT_NOFILE, this.saved)
        // ```
        rustix::process::setrlimit(rustix::process::Resource::Nofile, self.saved)
            .expect("put this process's limit on open files back");
    }
}

/// What:
/// `pub fn a_descriptor_limit_nothing_may_open_past() -> DescriptorLimit` sets this process's working limit on open files to zero,
/// and answers the value that puts it back.
/// Why:
/// One read of one file needs one descriptor,
/// and a working limit of zero refuses that read whatever else the process holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aDescriptorLimitNothingMayOpenPast = (): DescriptorLimit => { const saved = getrlimit(RLIMIT_NOFILE); setrlimit(RLIMIT_NOFILE, { current: 0, maximum: saved.maximum }); return new DescriptorLimit(saved) }
/// ```
pub fn a_descriptor_limit_nothing_may_open_past() -> DescriptorLimit {
    // What: `saved` is the limit this process has now, which is what the value puts back.
    // Why: a control may not leave the test binary unable to open a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const saved = getrlimit(RLIMIT_NOFILE)
    // ```
    let saved: rustix::process::Rlimit =
        rustix::process::getrlimit(rustix::process::Resource::Nofile);
    // What: `setrlimit` gives the kernel both numbers of the limit at once, so the hard maximum is handed back unchanged and
    // the working limit is set to zero.
    // Why: only the working limit is a control's to take away, and zero is a number no open can be had past.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setrlimit(RLIMIT_NOFILE, { current: 0, maximum: saved.maximum })
    // ```
    rustix::process::setrlimit(
        rustix::process::Resource::Nofile,
        rustix::process::Rlimit {
            current: Some(0),
            maximum: saved.maximum,
        },
    )
    .expect("take this process's limit on open files away");
    // What: the value is the tail expression, so it is the answer, and the caller holds it while its read has to fail.
    // Why: the limit is put back when that value is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new DescriptorLimit(saved)
    // ```
    return DescriptorLimit {
        saved,
    };
}

/// What:
/// `pub fn set_time(path: &Path, seconds: i64)` sets the modification time of a file or directory.
/// Why:
/// Age rules read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const setTime = (path: string, seconds: number): void => utimesSync(path, seconds, seconds);
/// ```
pub fn set_time(
    path: &Path,
    seconds: i64,
) {
    let file: File = File::open(path).expect("open to set the time");
    file.set_modified(
        UNIX_EPOCH + Duration::from_secs(u64::try_from(seconds).expect("positive time")),
    )
    .expect("set the time");
}

/// What:
/// `pub fn set_the_links_own_time(link: &Path, seconds: i64)` sets the access and modification time of a symbolic link itself,
/// and leaves the record of the file it names as it was.
/// Why:
/// `set_time` opens the path, and an open follows a link,
/// so a fixture whose age must be the link's own, such as a link the pass is asked to read a time from, is dated by this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const setTheLinksOwnTime = (link: string, seconds: number): void => lutimesSync(link, seconds, seconds);
/// ```
pub fn set_the_links_own_time(
    link: &Path,
    seconds: i64,
) {
    // What: `Timespec` is a moment as whole seconds plus nanoseconds, and `moment` is the one moment both times of the entry are
    // set to.
    // Why: `utimensat` takes a moment per time it writes, and the nanosecond count must be under a second, so a whole second is
    // stated rather than left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moment = { sec: seconds, nsec: 0 };
    // ```
    let moment: Timespec = Timespec {
        tv_sec: seconds,
        tv_nsec: 0,
    };
    // What: `Timestamps` is the pair `utimensat` writes, the entry's last access and its last modification.
    // Why: the pass reads modification times, and a pair keeps the access time from being left at now by a call that is about the
    // other time.
    let times: Timestamps = Timestamps {
        last_access: moment,
        last_modification: moment,
    };
    // What: `utimensat(CWD, link, &times, AtFlags::SYMLINK_NOFOLLOW)` writes those two times on the entry that path names, where
    // an open would have written the file the link names, and `.expect(..)` ends the test naming the call if the kernel refuses.
    // Why: this is the one way a fixture dates a link itself, and no reader here may follow a link whose age is what it is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // utimensat(CWD, link, times, AtFlags.SYMLINK_NOFOLLOW);
    // ```
    utimensat(CWD, link, &times, AtFlags::SYMLINK_NOFOLLOW).expect("set the link's own time");
}

/// What:
/// `pub fn set_accessed(path: &Path, seconds: i64)` sets the access time of a file and leaves its modification time as it was.
/// Why:
/// The case that tells an old access time from an old status-change time is made by dating the access time back,
/// and the call that does it moves the status-change time to now,
/// which is exactly the state the floor reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const setAccessed = (path: string, seconds: number): void => { const file = openSync(path); futimesSync(file, seconds, undefined); };
/// ```
pub fn set_accessed(
    path: &Path,
    seconds: i64,
) {
    let file: File = File::open(path).expect("open to set the access time");
    let times = fs::FileTimes::new().set_accessed(
        UNIX_EPOCH + Duration::from_secs(u64::try_from(seconds).expect("positive time")),
    );
    file.set_times(times).expect("set the access time");
}

/// What:
/// `pub fn make_profile(root: &Path, name: &str) -> PathBuf` makes an empty profile directory with its build lock.
/// Why:
/// The lock file marks a directory Cargo has built in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function makeProfile(root: string, name: string): string
/// ```
pub fn make_profile(
    root: &Path,
    name: &str,
) -> PathBuf {
    let profile: PathBuf = root.join(name);
    fs::create_dir_all(profile.join(".fingerprint")).expect("fingerprint directory");
    fs::create_dir_all(profile.join("deps")).expect("deps directory");
    fs::create_dir_all(profile.join("build")).expect("build directory");
    fs::create_dir_all(profile.join("incremental")).expect("incremental directory");
    fs::write(profile.join(BUILD_LOCK), b"").expect("lock file");
    return profile;
}

/// What:
/// `pub fn state_the_times(path: &Path, times: FileTimes)` makes every later read of exactly this path on this thread answer these three
/// times.
/// Why:
/// No fixture can give a file an old status-change time,
/// so the cases that tell one day from two are stated rather than made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stateTheTimes(path: string, times: FileTimes): void
/// ```
pub fn state_the_times(
    path: &Path,
    times: FileTimes,
) {
    crate::lean_identity::age_times::state_the_times(path, times);
}

/// What:
/// `pub fn forget_stated_times()` drops every time this thread stated,
/// so a later read of the same paths answers the file system's own times.
/// Why:
/// The arm that shows what real files can show must not read a statement a fixture made for another arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forgetStatedTimes(): void
/// ```
pub fn forget_stated_times() {
    crate::lean_identity::age_times::forget_stated_times();
}

/// What:
/// `pub fn the_same_three_times(seconds: i64) -> FileTimes` is one moment written as all three times a file carries.
/// Why:
/// A fixture that dates a whole unit to one moment says it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const theSameThreeTimes = (seconds: number): FileTimes => ({ accessed: seconds, modified: seconds, changed: seconds });
/// ```
pub fn the_same_three_times(seconds: i64) -> FileTimes {
    return FileTimes {
        accessed: seconds,
        modified: seconds,
        changed: seconds,
    };
}

/// What:
/// `fn state_a_unit(files: &[&Path], invoked: i64)` states the three times of every file of a unit as the moment it was invoked.
/// Why:
/// A fixture cannot make a status-change time old,
/// and the rules read the status-change time as a floor,
/// so an unstated fixture would read as written a moment ago.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateAUnit = (files: string[], invoked: number): void => { for (const file of files) stateTheTimes(file, theSameThreeTimes(invoked)); };
/// ```
fn state_a_unit(
    files: &[&Path],
    invoked: i64,
) {
    for file in files {
        state_the_times(file, the_same_three_times(invoked));
    }
}

/// What:
/// `pub fn add_old_unit(profile: &Path, package: &str, hash: &str, compiler: u64, invoked: i64) -> Vec<PathBuf>` writes a unit in the old layout.
/// Why:
/// It has a fingerprint directory,
/// a `deps/` artifact and a `build/` directory,
/// all with one hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function addOldUnit(profile: string, pkg: string, hash: string, compiler: bigint, invoked: number): string[]
/// ```
pub fn add_old_unit(
    profile: &Path,
    package: &str,
    hash: &str,
    compiler: u64,
    invoked: i64,
) -> Vec<PathBuf> {
    return add_old_unit_with(profile, package, hash, compiler, invoked, true);
}

/// What:
/// `pub fn add_old_unit_as_written(profile: &Path, package: &str, hash: &str, compiler: u64, invoked: i64) -> Vec<PathBuf>` writes the
/// same unit as `add_old_unit` and leaves the three times of its files to the file system.
/// Why:
/// An arm that shows what real files can show must not read a time a fixture stated,
/// because a stated time answers every read of that path for the whole thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const addOldUnitAsWritten = (profile, pkg, hash, compiler, invoked) => addOldUnitWith(profile, pkg, hash, compiler, invoked, false);
/// ```
pub fn add_old_unit_as_written(
    profile: &Path,
    package: &str,
    hash: &str,
    compiler: u64,
    invoked: i64,
) -> Vec<PathBuf> {
    return add_old_unit_with(profile, package, hash, compiler, invoked, false);
}

/// What:
/// `fn add_old_unit_with(profile, package, hash, compiler, invoked, stated) -> Vec<PathBuf>` writes one old-layout unit and says whether
/// the three times of its files are stated or left to the file system.
/// Why:
/// One writer keeps the two arms' units the same in every other way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addOldUnitWith = (profile, pkg, hash, compiler, invoked, stated) => { ... };
/// ```
fn add_old_unit_with(
    profile: &Path,
    package: &str,
    hash: &str,
    compiler: u64,
    invoked: i64,
    stated: bool,
) -> Vec<PathBuf> {
    let fingerprint: PathBuf = profile
        .join(".fingerprint")
        .join(format!("{package}-{hash}"));
    fs::create_dir_all(&fingerprint).expect("unit fingerprint");
    fs::write(
        fingerprint.join(format!("lib-{package}.json")),
        format!("{{\"rustc\":{compiler},\"features\":\"[]\"}}"),
    )
    .expect("fingerprint json");
    fs::write(fingerprint.join("invoked.timestamp"), b"").expect("invoked");
    set_time(&fingerprint.join("invoked.timestamp"), invoked);
    // What: the extensionless file Cargo writes beside the fingerprint is what a reusing build reads.
    // Why: the age rule judges that file, so a unit without one is a unit nothing can tell the use of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(fingerprint, `lib-${pkg}`), '0123456789abcdef');
    // ```
    fs::write(
        fingerprint.join(format!("lib-{package}")),
        b"0123456789abcdef",
    )
    .expect("hash file");
    if stated {
        state_a_unit(
            &[
                &fingerprint.join(format!("lib-{package}.json")),
                &fingerprint.join("invoked.timestamp"),
                &fingerprint.join(format!("lib-{package}")),
            ],
            invoked,
        );
    }
    let artifact: PathBuf = profile
        .join("deps")
        .join(format!("lib{package}-{hash}.rlib"));
    fs::write(&artifact, vec![7_u8; 4096]).expect("artifact");
    let build: PathBuf = profile.join("build").join(format!("{package}-{hash}"));
    fs::create_dir_all(&build).expect("build unit");
    fs::write(build.join("output"), b"x").expect("build output");
    return vec![fingerprint, build, artifact];
}

/// What:
/// `pub fn add_new_unit(profile: &Path, package: &str, hash: &str, compiler: u64, invoked: i64) -> PathBuf` writes a unit in the new layout.
/// Why:
/// `build/<package>/<hash>/` is the whole unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function addNewUnit(profile: string, pkg: string, hash: string, compiler: bigint, invoked: number): string
/// ```
pub fn add_new_unit(
    profile: &Path,
    package: &str,
    hash: &str,
    compiler: u64,
    invoked: i64,
) -> PathBuf {
    let unit: PathBuf = profile.join("build").join(package).join(hash);
    fs::create_dir_all(unit.join("fingerprint")).expect("new unit fingerprint");
    fs::create_dir_all(unit.join("out")).expect("new unit out");
    fs::write(
        unit.join("fingerprint").join(format!("lib-{package}.json")),
        format!("{{\"rustc\":{compiler}}}"),
    )
    .expect("json");
    fs::write(unit.join("fingerprint").join("invoked.timestamp"), b"").expect("invoked");
    set_time(&unit.join("fingerprint").join("invoked.timestamp"), invoked);
    fs::write(
        unit.join("fingerprint").join(format!("lib-{package}")),
        b"0123456789abcdef",
    )
    .expect("hash file");
    state_a_unit(
        &[
            &unit.join("fingerprint").join(format!("lib-{package}.json")),
            &unit.join("fingerprint").join("invoked.timestamp"),
            &unit.join("fingerprint").join(format!("lib-{package}")),
        ],
        invoked,
    );
    fs::write(unit.join("out").join("artifact"), vec![9_u8; 4096]).expect("artifact");
    return unit;
}

/// What:
/// `pub fn add_incremental(profile: &Path, name: &str, modified: i64) -> PathBuf` writes an incremental directory.
/// Why:
/// The sweep removes those last written before the newest compiler first built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function addIncremental(profile: string, name: string, modified: number): string
/// ```
pub fn add_incremental(
    profile: &Path,
    name: &str,
    modified: i64,
) -> PathBuf {
    let directory: PathBuf = profile.join("incremental").join(name);
    fs::create_dir_all(&directory).expect("incremental directory");
    fs::write(directory.join("dep-graph.bin"), vec![1_u8; 4096]).expect("incremental file");
    set_time(&directory, modified);
    return directory;
}

/// What:
/// `pub fn length_bytes(metadata: &fs::Metadata) -> u64` counts an entry by the bytes its length says it holds.
/// Why:
/// A control that sizes what it wrote a moment ago needs a number no file system has to settle first.
/// On this host's ZFS a fresh file reports one 512-byte block until the pool's transaction group commits,
/// and once it has,
/// the same 8192-byte file of one repeated byte reports nine blocks (4608 bytes),
/// because the pool compresses it (measured 2026-11-27,
/// issue 6552).
/// So the length is the one size that is the same at both moments and on a file system that accounts blocks differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const lengthBytes = (s: Stats): number => s.size;
/// ```
pub fn length_bytes(metadata: &fs::Metadata) -> u64 {
    return metadata.len();
}

/// A guard environment on the real `/proc` for a test of an idle fixture.
pub fn real_environment() -> crate::lean_guard::GuardEnvironment {
    return crate::lean_guard::GuardEnvironment::real();
}

/// What:
/// `pub fn copy_a_program(directory: &Path) -> PathBuf` copies the `sleep` program the search path names into the directory,
/// with its execute bits,
/// and answers where it now is.
/// Why:
/// A control of "a process is running a program from this entry" needs the program itself inside the entry,
/// and `sleep` is the one program these fixtures already start.
/// The file is copied and not linked,
/// so removing the entry cannot leave the program reachable somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const copyAProgram = (directory: string): string => { const from = (process.env.PATH ?? '').split(':').map((one) => join(one, 'sleep')).find((one) => existsSync(one)); const to = join(directory, 'fixture-program'); copyFileSync(from, to); return to; };
/// ```
pub fn copy_a_program(directory: &Path) -> PathBuf {
    let searched: std::ffi::OsString = std::env::var_os("PATH").unwrap_or_default();
    let mut found: Option<PathBuf> = None;
    for entry in std::env::split_paths(&searched) {
        let candidate: PathBuf = entry.join("sleep");
        if candidate.is_file() {
            found = Some(candidate);
            break;
        }
    }
    let program: PathBuf = directory.join("fixture-program");
    fs::copy(
        found.expect("the search path names a sleep program"),
        &program,
    )
    .expect("copy the program into the fixture");
    return program;
}

/// What:
/// `pub fn age_everything(path: &Path, seconds: i64)` sets the modification time of a tree and everything in it.
/// Why:
/// Idleness is read from file times,
/// and a fixture is made old in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ageEverything(path: string, seconds: number): void
/// ```
pub fn age_everything(
    path: &Path,
    seconds: i64,
) {
    if fs::symlink_metadata(path).expect("metadata").is_dir() {
        for entry in fs::read_dir(path).expect("read the directory") {
            age_everything(&entry.expect("entry").path(), seconds);
        }
    }
    set_time(path, seconds);
}

/// What:
/// `pub fn make_tree(base: &Path, relative: &str, ledger: Option<&Path>) -> PathBuf` makes a build tree with one profile
/// directory holding one unit,
/// and a ledger naming the workspace when one is given.
/// Why:
/// The idle-tree tests start from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function makeTree(base: string, relative: string, ledger?: string): string
/// ```
pub fn make_tree(
    base: &Path,
    relative: &str,
    ledger: Option<&Path>,
) -> PathBuf {
    let tree: PathBuf = base.join(relative);
    let profile: PathBuf = make_profile(&tree, "debug");
    add_old_unit(&profile, "alpha", "00000000000000aa", 111, NOW - 100 * DAY);
    if let Some(root) = ledger {
        fs::write(
            tree.join(".cargo-shadow-workspace"),
            format!("{}\n", root.display()),
        )
        .expect("ledger");
    }
    return tree;
}

/// What:
/// `pub fn no_mount_named() -> MountTable` is a mount table,
/// a register and a record that name no mount point,
/// which a control installs so that the only fact about a fixture's absent path is the folder it is missing from.
/// Why:
/// A control of the absence rule must not read this machine's mounts,
/// and a fixture folder this account's `findmnt` has no row for would make the test's answer depend on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noMountNamed = (): MountTable => fromParts(names([]), names([]), names([]));
/// ```
pub fn no_mount_named() -> crate::lean_mounts::MountTable {
    return crate::lean_mounts::MountTable::from_parts(named(&[]), named(&[]), named(&[]));
}

/// What:
/// `pub fn named(points: &[&Path]) -> DeclaredMounts` is one of the three readings,
/// naming exactly these mount points.
/// Why:
/// A control of the rule that keeps a nightly for a folder a pass saw mounted hands in the record itself,
/// because no test may write this account's record or mount anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const named = (points: string[]): DeclaredMounts => ({ kind: 'names', names: points });
/// ```
pub fn named(points: &[&Path]) -> crate::lean_mounts::DeclaredMounts {
    return crate::lean_mounts::DeclaredMounts::Names(
        points
            .iter()
            .map(|point| {
                return (*point).to_path_buf();
            })
            .collect(),
    );
}
