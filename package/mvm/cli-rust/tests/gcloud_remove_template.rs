//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend gcloud remove-template <name>`,
//!     against a small stateful HTTP stand-in for Compute Engine,
//!     comparing both programs' streams and exit status byte for byte,
//!     the requests each sent and the disks left.
//! Why:
//!     The Rust program removes a kept template disk or a leftover disk over HTTPS without starting Node,
//!     refuses a disk a machine holds or a live run locks,
//!     and hands over before any change when the sign-in cannot be read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud-remove-template.test.ts: start a local HTTP stand-in, run both programs with one environment and compare.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the trap script, the stand-in server and symbolic links are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts;
/// the shared helpers use it.
#[allow(dead_code)]
mod file_sink_off;
/// Declares the shared stand-in server and sandbox helpers.
#[allow(dead_code)]
mod gcloud_remove_template_support;

/// Import the checkout path of today's TypeScript program,
/// to name its lock module.
use gcloud_remove_template_support::cli_path_text;
/// Import the shared helpers.
use gcloud_remove_template_support::{
    BIN,
    DeleteAction,
    RecordedRequest,
    SECOND_ZONE,
    Sandbox,
    TRAP_NODE_STATUS,
    TestServer,
    WorldSeed,
    ZONE,
    check_both,
    check_both_prepared,
    count_requests,
    empty_seed,
    has_disk,
    labelled_disk,
    labelled_instance,
    listings_overlapped,
    make_sandbox,
    node_on_path,
    program_command,
    start_server,
    template_disk,
};
/// Import the C string type the Unix time call reads.
/// What:
///     `CString` owns bytes ending in a nul,
///     as C functions expect;
///     its sibling `String` carries no nul terminator.
/// Why:
///     `utimensat` reads the lock link's path as a C string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No C string in TS; the path passes as text.
/// ```
use std::ffi::CString;
/// Import the filesystem calls the lock cases use.
/// What:
///     `std::fs` is the standard library's filesystem module;
///     its sibling `std::io` holds streams and errors instead.
/// Why:
///     The test plants a lock link and ages it through a Unix call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, mkdir, symlink } from 'node:fs/promises';
/// ```
use std::fs;
use std::fs::OpenOptions;
/// Import the buffered reader that waits for a holder's ready line.
use std::io::{
    BufRead,
    BufReader,
};
/// Import the Unix extension that lends a path's raw bytes.
/// What:
///     `OsStrExt::as_bytes` answers the bytes of a path without copying them;
///     its sibling `to_string_lossy` converts text and replaces invalid bytes.
/// Why:
///     The libc time call wants a nul-terminated byte string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(path).
/// ```
use std::os::unix::ffi::OsStrExt as _;
/// Import the Unix symbolic link call that plants a live lock.
use std::os::unix::fs::symlink;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process types that hold and probe today's TypeScript lock.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the channel that catches a holder's ready line under a deadline.
use std::sync::mpsc;
/// Import the thread that reads a holder's output beside the test.
use std::thread;
/// Import the clock and span types used to age a lock link.
/// What:
///     `SystemTime` is a moment on the wall clock and `Duration` is a span;
///     their sibling `Instant` is monotonic rather than tied to a date.
/// Why:
///     A foreign namespace lock older than one day may be taken over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() minus a day.
/// ```
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Write the lock file a live local run of one name would hold.
/// What:
///     `fn write_live_lock(sandbox, name)` opens `<home>/.local/share/mvm/run-commit-locks/<name>.lock`,
///     takes its kernel lock and keeps the file open for this test process.
///     Its sibling is today's `acquireRunCommitLock`.
/// Why:
///     Both programs must refuse to remove a leftover disk while a live run holds its lock.
fn write_live_lock(
    sandbox: &Sandbox,
    name: &str,
) {
    let directory: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("run-commit-locks");
    fs::create_dir_all(directory.as_path()).expect("the lock folder must be creatable");
    let path: PathBuf = directory.join(format!("{name}.lock"));
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.as_path())
        .expect("the lock file must be openable");
    file.try_lock().expect("the lock must be free to take");
    std::mem::forget(file);
}

/// Process id no live process holds,
/// copied from `DEAD_PID` in `package/mvm/cli/src/backend/gcloud/a-killed-run-commit-leaves-no-machine-of-any-worktree.unit.test.ts:124`.
const DEAD_PID: i64 = 2_147_483_647;

/// A namespace identity that differs from this test process's own,
/// copied from `FOREIGN_NAMESPACE` in `package/mvm/cli/src/backend/gcloud/a-killed-run-commit-leaves-no-machine-of-any-worktree.unit.test.ts:129`.
const FOREIGN_NAMESPACE: &str = "pid:[another-namespace]";

/// Milliseconds in a minute,
/// derived from the second and millisecond units.
const MS_PER_MINUTE: u64 = 60_000;

/// Milliseconds in a day,
/// derived from the hour and minute units.
const MS_PER_DAY: u64 = 24 * 60 * MS_PER_MINUTE;

/// Age one lock link's modification time by the given span.
/// What:
///     `fn age_lock_link(path, age)` calls Unix `utimensat` with `AT_SYMLINK_NOFOLLOW`
///     so the symbolic link's own modification time moves back by `age`.
///     Its sibling is the TS test's `lutimes` call.
/// Why:
///     The old foreign namespace lock must look older than one day without waiting.
fn age_lock_link(
    path: &Path,
    age: Duration,
) {
    let when: SystemTime = SystemTime::now() - age;
    let since: Duration = when
        .duration_since(UNIX_EPOCH)
        .expect("the aged moment must lie after 1970");
    let times: libc::timespec = libc::timespec {
        tv_sec: libc::time_t::try_from(since.as_secs())
            .expect("the seconds must fit the C time type"),
        tv_nsec: libc::c_long::from(since.subsec_nanos()),
    };
    let c_path: CString =
        CString::new(path.as_os_str().as_bytes()).expect("a path must carry no nul byte");
    let moments: [libc::timespec; 2] = [times, times];
    // What: `unsafe` calls the foreign C function `utimensat`, which no Rust borrow can check.
    // Why:  the standard library exposes no way to set a symbolic link's own modification time.
    let result: libc::c_int = unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            c_path.as_ptr(),
            moments.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    assert_eq!(result, 0, "the lock link's time must be settable");
}

/// Write the lock link whose owner lives in another process namespace.
/// What:
///     `fn write_foreign_namespace_lock(sandbox, name, age)` links
///     `<home>/.local/share/mvm/run-commit-locks/<name>.lock`
///     to one dead owner record tagged with a foreign namespace,
///     aging the link when `age` is given.
///     Its sibling is `write_live_lock` for an owner of this namespace.
/// Why:
///     Both programs must refuse a fresh foreign lock and take over an old one.
fn write_foreign_namespace_lock(
    sandbox: &Sandbox,
    name: &str,
    age: Option<Duration>,
) {
    let directory: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("run-commit-locks");
    fs::create_dir_all(directory.as_path()).expect("the lock folder must be creatable");
    let owner: String =
        format!("mvm-run-commit-lock pid={DEAD_PID} start= token=test@ns={FOREIGN_NAMESPACE}");
    let path: PathBuf = directory.join(format!("{name}.lock"));
    symlink(owner.as_str(), path.as_path()).expect("the lock link must be creatable");
    if let Some(span) = age {
        age_lock_link(path.as_path(), span);
    }
}

/// List the names left in a sandbox's run-commit lock folder.
/// What:
///     `fn lock_entries(sandbox) -> Vec<String>` reads the lock folder's file names.
///     Its sibling is today's lock link path under the vendor folder.
/// Why:
///     A removal must release the lock it held once it ends.
fn lock_entries(sandbox: &Sandbox) -> Vec<String> {
    let directory: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("run-commit-locks");
    let entries = match fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let item = entry.expect("a lock folder entry must be readable");
        names.push(item.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    return names;
}

/// The node script that holds or probes one name's TypeScript lock.
/// What:
///     `TS_LOCK_SCRIPT` imports the lock module named by `LOCK_MODULE_URL` and tries `LOCK_NAME`
///     in the folder `LOCK_DIRECTORY`,
///     printing `locked` and staying alive when `HOLD` is `1`,
///     or printing `held` after releasing it,
///     or `refused:<error name>` when the name is busy.
/// Why:
///     The Rust test drives the real TypeScript lock implementation across the two programs.
const TS_LOCK_SCRIPT: &str = r#"
const mod = await import(process.env.LOCK_MODULE_URL);
try {
  const lock = await mod.acquireRunCommitLock({ lockDirectory: process.env.LOCK_DIRECTORY, name: process.env.LOCK_NAME });
  if (process.env.HOLD === '1') {
    process.stdout.write('locked\n');
    await new Promise(() => {});
  }
  await lock[Symbol.asyncDispose]();
  process.stdout.write('held\n');
} catch (error) {
  process.stdout.write(`refused:${error.name}\n`);
}
"#;

/// Build the command running a node script against today's TypeScript lock.
/// What:
///     `fn ts_lock_command(sandbox, name, hold)` names the checkout's lock module,
///     the sandbox lock folder and one name,
///     and clears the environment except `HOME` and those settings.
/// Why:
///     A trap `node` on the sandbox `PATH` must not answer this real lock case.
fn ts_lock_command(
    sandbox: &Sandbox,
    name: &str,
    hold: bool,
) -> Command {
    let cli: PathBuf = PathBuf::from(cli_path_text());
    let module: PathBuf = cli
        .parent()
        .expect("today's program path must have a folder")
        .join("backend")
        .join("run-commit")
        .join("run-commit-lock.ts");
    let module_url: String = format!("file://{}", module.display());
    let lock_directory: PathBuf = sandbox
        .home
        .join(".local")
        .join("share")
        .join("mvm")
        .join("run-commit-locks");
    let mut command = Command::new(node_on_path());
    command.args(["--input-type=module", "--eval", TS_LOCK_SCRIPT]);
    command.env_clear();
    command.env("HOME", sandbox.home.as_os_str());
    command.env("LOCK_MODULE_URL", module_url);
    command.env("LOCK_DIRECTORY", lock_directory.as_os_str());
    command.env("LOCK_NAME", name);
    command.env("HOLD", if hold { "1" } else { "0" });
    return command;
}

/// Start a node process that holds one name's TypeScript lock and wait for its ready line.
/// What:
///     `fn start_ts_lock_holder(sandbox, name)` spawns the holder script
///     and waits up to ten seconds for `locked` on its standard output.
/// Why:
///     The test knows the lock is held before it probes it from the Rust program.
fn start_ts_lock_holder(
    sandbox: &Sandbox,
    name: &str,
) -> Child {
    let mut child: Child = ts_lock_command(sandbox, name, true)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the TypeScript lock holder must start");
    let stdout = child
        .stdout
        .take()
        .expect("the holder's standard output must be piped");
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let read = reader.read_line(&mut line);
        let _ = sender.send((read, line));
    });
    let (read, line) = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the TypeScript lock holder must report its lock within ten seconds");
    read.expect("the holder's ready line must be readable");
    assert_eq!(
        line.trim(),
        "locked",
        "the TypeScript lock holder must take the name"
    );
    return child;
}

/// Try one name's TypeScript lock once and answer what the script printed.
/// What:
///     `fn try_ts_lock_once(sandbox, name) -> String` runs the probe script
///     and returns its first output line.
/// Why:
///     The test reads `held` or `refused:RunCommitMachineBusyError` from the real TypeScript lock.
fn try_ts_lock_once(
    sandbox: &Sandbox,
    name: &str,
) -> String {
    let output = ts_lock_command(sandbox, name, false)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .expect("the TypeScript lock probe must start");
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
}

/// Wait until the stand-in recorded one DELETE of a disk,
/// under a ten second bound.
/// What:
///     `fn wait_for_one_delete(server)` polls the recorded request count every ten milliseconds.
/// Why:
///     A Rust holder has taken the lock by the time it deletes,
/// so the test probes after that.
fn wait_for_one_delete(server: &TestServer) {
    let started: Instant = Instant::now();
    loop {
        if count_requests(server, "DELETE", "/disks/") >= 1 {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the Rust holder never sent its DELETE"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// One kept template disk is removed and today's line is printed.
#[test]
fn removes_the_kept_template_disk_and_says_what_it_removed() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    let compared = check_both(
        "one kept template disk",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-keep"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-keep"),
        1
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 1);
    assert_eq!(count_requests(&compared.rust_server, "GET", "/disks"), 3);
    assert_eq!(
        count_requests(&compared.rust_server, "GET", "/instances"),
        1
    );
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(
            "removed the Google Cloud run-commit template disk mvm-wt-keep in us-central1-a (mvm-template=wt-keep)"
        ),
        "{stdout:?}"
    );
    assert_eq!(compared.rust_output.stderr, b"");
}

/// A template disk a machine still attaches is refused and left whole.
#[test]
fn refuses_a_disk_a_living_machine_still_holds() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-busy", ZONE, "wt-busy"));
    let mut machine = labelled_instance("mvm-wt-e1a2b3c4", ZONE);
    machine.attached_disks.push("mvm-wt-busy".to_owned());
    seed.instances.push(machine);
    let compared = check_both(
        "a template disk a machine attaches",
        &["remove-template", "wt-busy"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-busy"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 0);
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "the run-commit template wt-busy is still used by Google Cloud machine mvm-wt-e1a2b3c4: disk mvm-wt-busy is attached to it, so nothing was removed; end that machine with `mvm --backend gcloud destroy wt-e1a2b3c4` first"
        ),
        "{stderr:?}"
    );
}

/// A disk another data folder left behind is removed as today's program removes it.
#[test]
fn removes_a_leftover_disk_another_data_folder_left() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-left", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-left".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let compared = check_both(
        "a leftover disk another data folder made",
        &["remove-template", "wt-left"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-left"));
    assert_eq!(
        lock_entries(&compared.sandbox),
        vec!["wt-left.lock".to_owned()]
    );
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(
            "removed the Google Cloud disk mvm-wt-left in us-central1-a, which a run-commit left before saving it (mvm-run-commit=wt-left)"
        ),
        "{stdout:?}"
    );
}

/// A leftover disk whose live local run holds the lock is refused and left whole.
#[test]
fn refuses_a_leftover_disk_a_live_run_locks() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-locked", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-locked".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let compared = check_both_prepared(
        "a locked leftover disk",
        &["remove-template", "wt-locked"],
        &seed,
        ZONE,
        &[],
        &|sandbox| {
            write_live_lock(sandbox, "wt-locked");
        },
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice())
            .contains("mvm run-commit: machine wt-locked is already running another command")
    );
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-locked"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(
        lock_entries(&compared.sandbox),
        vec!["wt-locked.lock".to_owned()]
    );
}

/// A leftover disk whose fresh foreign namespace lock stands is refused and left whole.
#[test]
fn refuses_a_leftover_disk_a_fresh_foreign_namespace_lock_holds() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-foreign", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-foreign".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let compared = check_both_prepared(
        "a fresh foreign namespace lock",
        &["remove-template", "wt-foreign"],
        &seed,
        ZONE,
        &[],
        &|sandbox| {
            write_foreign_namespace_lock(sandbox, "wt-foreign", None);
        },
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice())
            .contains("mvm run-commit: machine wt-foreign is already running another command")
    );
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-foreign"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(
        lock_entries(&compared.sandbox),
        vec!["wt-foreign.lock".to_owned()]
    );
}

/// A leftover disk whose foreign namespace lock is older than a day is removed.
#[test]
fn removes_a_leftover_disk_an_old_foreign_namespace_lock_does_not_hold() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-foreign", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-foreign".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let aged: Duration = Duration::from_millis(MS_PER_DAY + MS_PER_MINUTE);
    let compared = check_both_prepared(
        "an old foreign namespace lock",
        &["remove-template", "wt-foreign"],
        &seed,
        ZONE,
        &[],
        &|sandbox| {
            write_foreign_namespace_lock(sandbox, "wt-foreign", Some(aged));
        },
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-foreign"));
    assert_eq!(
        lock_entries(&compared.sandbox),
        vec!["wt-foreign.lock".to_owned()]
    );
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains(
            "removed the Google Cloud disk mvm-wt-foreign in us-central1-a, which a run-commit left before saving it (mvm-run-commit=wt-foreign)"
        ),
        "{stdout:?}"
    );
}

/// One name held by today's TypeScript program refuses the Rust program,
/// and killing that holder frees it at once.
#[test]
fn a_killed_typescript_holder_frees_the_name_for_the_rust_program_at_once() {
    let mut seed: WorldSeed = empty_seed();
    let mut disk = labelled_disk("mvm-wt-cross", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-cross".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let server: TestServer = start_server(&seed);
    let sandbox: Sandbox = make_sandbox("mvm-lock-ts-holder-");
    let mut holder: Child = start_ts_lock_holder(&sandbox, "wt-cross");
    let refused = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-cross"],
        &sandbox,
        server.api_url.as_str(),
        ZONE,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(refused.stderr.as_slice())
            .contains("mvm run-commit: machine wt-cross is already running another command"),
        "{:?}",
        String::from_utf8_lossy(refused.stderr.as_slice())
    );
    assert!(has_disk(&server, ZONE, "mvm-wt-cross"));
    assert_eq!(count_requests(&server, "DELETE", "/disks/"), 0);
    holder
        .kill()
        .expect("the TypeScript holder must be killable");
    holder
        .wait()
        .expect("the killed TypeScript holder must end");
    let removed = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-cross"],
        &sandbox,
        server.api_url.as_str(),
        ZONE,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(removed.status.code(), Some(0));
    assert!(!has_disk(&server, ZONE, "mvm-wt-cross"));
    assert_eq!(lock_entries(&sandbox), vec!["wt-cross.lock".to_owned()]);
}

/// A living Rust holder refuses both another Rust caller and today's TypeScript lock,
/// and killing it frees the name at once.
#[test]
fn a_living_rust_holder_refuses_the_other_program_and_a_killed_one_frees_the_name() {
    let mut seed: WorldSeed = empty_seed();
    seed.wait_polls = 3;
    let mut disk = labelled_disk("mvm-wt-rust-holder", ZONE);
    disk.labels
        .push(("mvm-run-commit".to_owned(), "wt-rust-holder".to_owned()));
    disk.labels
        .push(("mvm-run-host".to_owned(), "ffffffffffffffff".to_owned()));
    seed.disks.push(disk);
    let server: TestServer = start_server(&seed);
    let sandbox: Sandbox = make_sandbox("mvm-lock-rust-holder-");
    let extra_env: &[(&str, &str)] = &[("MVM_GCLOUD_DESTROY_POLL_MS", "1500")];
    let mut holder: Child = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-rust-holder"],
        &sandbox,
        server.api_url.as_str(),
        ZONE,
        extra_env,
    )
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("the Rust holder must start");
    wait_for_one_delete(&server);
    assert_eq!(
        try_ts_lock_once(&sandbox, "wt-rust-holder"),
        "refused:RunCommitMachineBusyError"
    );
    let second = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-rust-holder"],
        &sandbox,
        server.api_url.as_str(),
        ZONE,
        &[],
    )
    .output()
    .expect("the second Rust caller must start");
    assert_eq!(second.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(second.stderr.as_slice())
            .contains("mvm run-commit: machine wt-rust-holder is already running another command"),
        "{:?}",
        String::from_utf8_lossy(second.stderr.as_slice())
    );
    holder.kill().expect("the Rust holder must be killable");
    holder.wait().expect("the killed Rust holder must end");
    assert_eq!(try_ts_lock_once(&sandbox, "wt-rust-holder"), "held");
}

/// Two zones holding the template name are both removed.
#[test]
fn removes_the_template_disk_in_every_zone_holding_the_name() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks.push(template_disk("mvm-wt-two", ZONE, "wt-two"));
    seed.disks
        .push(template_disk("mvm-wt-two", SECOND_ZONE, "wt-two"));
    let zones: String = format!("{ZONE},{SECOND_ZONE}");
    let compared = check_both(
        "a template name in two zones",
        &["remove-template", "wt-two"],
        &seed,
        zones.as_str(),
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-two"));
    assert!(!has_disk(&compared.rust_server, SECOND_ZONE, "mvm-wt-two"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-two"),
        2
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 2);
    let stdout: String =
        String::from_utf8_lossy(compared.rust_output.stdout.as_slice()).into_owned();
    assert_eq!(
        stdout
            .matches("removed the Google Cloud run-commit template disk")
            .count(),
        2
    );
}

/// A name no disk holds is refused with today's sentence and deletes nothing.
#[test]
fn refuses_when_no_disk_holds_the_name() {
    let seed: WorldSeed = empty_seed();
    let compared = check_both(
        "no disk of the name",
        &["remove-template", "wt-missing"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    assert_eq!(count_requests(&compared.rust_server, "GET", "/disks"), 1);
    assert_eq!(
        count_requests(&compared.rust_server, "GET", "/instances"),
        1
    );
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "no kept run-commit template named wt-missing exists in Google Cloud; nothing was removed"
        ),
        "{stderr:?}"
    );
}

/// A disk without the template label is refused and named as an unlabelled disk.
#[test]
fn refuses_a_disk_without_the_template_label() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks.push(labelled_disk("mvm-plain", ZONE));
    let compared = check_both(
        "an unlabelled disk named as a template",
        &["remove-template", "plain"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "no kept run-commit template named plain exists in Google Cloud: a disk named mvm-plain in us-central1-a is not labelled both mvm=true and mvm-template=plain, so it is not a run-commit template mvm made; nothing was removed"
        ),
        "{stderr:?}"
    );
}

/// A name a machine holds is refused and names the destroy command instead.
#[test]
fn refuses_a_name_a_machine_holds_and_names_destroy() {
    let mut seed: WorldSeed = empty_seed();
    seed.instances.push(labelled_instance("mvm-dev", ZONE));
    let compared = check_both(
        "a machine named as a template",
        &["remove-template", "dev"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/"),
        0
    );
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "no kept run-commit template named dev exists in Google Cloud: a machine named mvm-dev stands instead, not a run-commit template, so nothing was removed; end that machine with `mvm --backend gcloud destroy dev`"
        ),
        "{stderr:?}"
    );
}

/// A disk delete Google refuses keeps the disk and prints today's failure sentence.
#[test]
fn reports_a_disk_delete_google_refuses() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    seed.delete_actions.push(DeleteAction::Fail(403));
    let compared = check_both(
        "a disk delete Google refuses",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(1));
    assert!(has_disk(&compared.rust_server, ZONE, "mvm-wt-keep"));
    assert_eq!(
        count_requests(&compared.rust_server, "DELETE", "/disks/mvm-wt-keep"),
        1
    );
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 0);
    let stderr: String =
        String::from_utf8_lossy(compared.rust_output.stderr.as_slice()).into_owned();
    assert!(
        stderr.contains(
            "deleting the Google Cloud disk mvm-wt-keep in us-central1-a failed: exited 1"
        ),
        "{stderr:?}"
    );
}

/// A disk delete whose operation answers RUNNING twice is waited for until DONE.
#[test]
fn waits_for_a_running_disk_delete_operation_until_it_is_done() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    seed.wait_polls = 2;
    let compared = check_both(
        "a running disk delete operation",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert!(!has_disk(&compared.rust_server, ZONE, "mvm-wt-keep"));
    assert_eq!(count_requests(&compared.rust_server, "POST", "/wait"), 3);
}

/// An unreadable sign-in hands the whole call over to today's program.
#[test]
fn hands_over_when_the_sign_in_cannot_be_read() {
    let seed: WorldSeed = empty_seed();
    let server: TestServer = start_server(&seed);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-remove-signin-");
    let output = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-keep"],
        &sandbox,
        "",
        ZONE,
        &[],
    )
    .output()
    .expect("the Rust program must start");
    assert_eq!(
        output.status.code(),
        Some(TRAP_NODE_STATUS),
        "the Rust program must hand the call over to Node when the sign-in is unreadable"
    );
    assert!(
        sandbox.node_marker.exists(),
        "the Rust program must start the trap node"
    );
    assert!(
        server
            .requests
            .lock()
            .expect("the request log must lock")
            .is_empty(),
        "no request may leave before the hand-over"
    );
}

/// Both programs ask for the disks once and for the machines once,
/// at the same time.
#[test]
fn asks_for_the_disks_once_and_the_machines_once_at_the_same_time() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    seed.listings_overlap = true;
    let compared = check_both(
        "one kept template disk with overlapping listings",
        &["remove-template", "wt-keep"],
        &seed,
        ZONE,
        &[],
    );
    assert_eq!(compared.rust_output.status.code(), Some(0));
    assert_eq!(count_requests(&compared.rust_server, "GET", "/disks"), 3);
    assert_eq!(
        count_requests(&compared.rust_server, "GET", "/instances"),
        1
    );
    assert!(
        listings_overlapped(&compared.rust_server),
        "the Rust program must ask for the disks and the machines at the same time"
    );
    assert!(
        listings_overlapped(&compared.ts_server),
        "today's program must ask for the disks and the machines at the same time"
    );
}

/// The unnamed every-zone listing asks one aggregated disks request and one aggregated machines request.
#[test]
fn unnamed_zones_list_with_one_aggregated_request_each() {
    let mut seed: WorldSeed = empty_seed();
    seed.disks
        .push(template_disk("mvm-wt-keep", ZONE, "wt-keep"));
    let mut machine = labelled_instance("mvm-wt-e1a2b3c4", ZONE);
    machine.attached_disks.push("mvm-wt-keep".to_owned());
    seed.instances.push(machine);
    let server: TestServer = start_server(&seed);
    let sandbox: Sandbox = make_sandbox("mvm-gcloud-remove-aggregated-");
    let output = program_command(
        Path::new(BIN),
        &[],
        &["remove-template", "wt-keep"],
        &sandbox,
        server.api_url.as_str(),
        "",
        &[],
    )
    .output()
    .expect("the Rust program must start");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(output.status.code(), Some(1), "{stderr:?}");
    assert!(
        stderr.contains(
            "the run-commit template wt-keep is still used by Google Cloud machine mvm-wt-e1a2b3c4"
        ),
        "{stderr:?}"
    );
    let requests = server.requests.lock().expect("the request log must lock");
    let aggregated_disks: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.method == "GET" && request.target.contains("/aggregated/disks");
        })
        .collect();
    let aggregated_machines: Vec<&RecordedRequest> = requests
        .iter()
        .filter(|request| {
            return request.method == "GET" && request.target.contains("/aggregated/instances");
        })
        .collect();
    let shown: Vec<String> = requests
        .iter()
        .map(|request| {
            return format!("{} {}", request.method, request.target);
        })
        .collect();
    assert_eq!(
        aggregated_disks.len(),
        1,
        "one aggregated disks listing: {shown:?}"
    );
    assert_eq!(
        aggregated_machines.len(),
        1,
        "one aggregated machines listing: {shown:?}"
    );
}
