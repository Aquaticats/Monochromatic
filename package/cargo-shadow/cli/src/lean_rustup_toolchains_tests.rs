//! The tests of the toolchain retirement:
//! an unpinned dated nightly goes,
//! and one a lock pins,
//! one a process runs or names,
//! one within the grace period,
//! and every name that is not a dated nightly stay.

use std::{
    cell::RefCell,
    collections::HashSet,
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
    },
    time::{
        Duration,
        Instant,
    },
};

use crate::constants::{
    TOOLCHAIN_ENVIRONMENT_NAME,
    TOOLCHAIN_LOCK_NAME,
};
use crate::lean_build_trees::{
    Tree,
    TreeKind,
};
use crate::lean_identity::Deadline;
use crate::lean_keyed_folder::workspace_key;
use crate::lean_run::retirement_of;
use crate::lean_rustup_toolchains::{
    Installed,
    Pins,
    ToolchainVerdict,
    Uninstaller,
    dated_nightly_name,
    installed_toolchains,
    pinned_by,
    retire_nightlies,
};
use crate::lean_test_support::{
    DAY,
    NOW,
    age_everything,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

/// The grace period of these tests.
const GRACE: i64 = 5 * DAY;

/// The nightly a checkout's `chromapm.lock.json` names.
const LOCKED: &str = "nightly-2026-11-71";

/// The nightly an environment record names.
const FROM_ENVIRONMENT: &str = "nightly-2026-11-72";

/// The nightly a `rust-toolchain` file names.
const FROM_FILE: &str = "nightly-2026-11-73";

/// The nightly a directory outside a workspace's members names.
const OUTSIDE_THE_MEMBERS: &str = "nightly-2026-11-74";

/// What:
/// `no_fallback` is the fallback settings file of a fixture,
/// which names no toolchain unless a test writes one.
/// Why:
/// rustup reads its fallback settings file after the user's,
/// and a test that is not about that file says so by handing the read an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noFallback = (root: string): string => join(root, 'no-fallback-settings.toml');
/// ```
fn no_fallback(root: impl AsRef<Path>) -> PathBuf {
    return root.as_ref().join("no-fallback-settings.toml");
}

/// The triple rustup adds to a directory name.
const TRIPLE: &str = "x86_64-unknown-linux-gnu";

/// An uninstaller that removes the directory and records the name.
struct Recording<'a> {
    /// The toolchains directory.
    directory: &'a Path,
    /// The names asked for.
    asked: RefCell<Vec<String>>,
}

impl Uninstaller for Recording<'_> {
    fn uninstall(
        &self,
        directory_name: &str,
    ) -> Result<(), String> {
        self.asked.borrow_mut().push(directory_name.to_string());
        return fs::remove_dir_all(self.directory.join(directory_name)).map_err(|error| {
            return error.to_string();
        });
    }
}

/// A child stopped when the guard drops.
struct Sleeper {
    /// The child.
    child: Child,
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Makes a toolchain directory aged by `idle` seconds.
fn toolchain(
    directory: &Path,
    name: &str,
    idle: i64,
) -> PathBuf {
    let path: PathBuf = directory.join(format!("{name}-{TRIPLE}"));
    fs::create_dir_all(path.join("bin")).expect("toolchain");
    fs::write(path.join("bin").join("rustc"), vec![3_u8; 8192]).expect("compiler");
    age_everything(&path, NOW - idle);
    return path;
}

/// Runs the retirement over a toolchains directory with a process table that holds no process,
/// so no real process of this machine (any of which may name a real nightly) decides a test.
fn retire(
    directory: &Path,
    pinned: &[&str],
) -> (Vec<(String, ToolchainVerdict)>, Vec<String>) {
    return retire_in(directory, pinned, &directory.join("no-processes"));
}

/// Runs the retirement over a toolchains directory against the given process table.
fn retire_in(
    directory: &Path,
    pinned: &[&str],
    proc_root: &Path,
) -> (Vec<(String, ToolchainVerdict)>, Vec<String>) {
    let installed: Vec<Installed> = installed_toolchains(directory);
    let pinned_set: HashSet<String> = pinned
        .iter()
        .map(|name| {
            return (*name).to_string();
        })
        .collect();
    let pins: Pins = Pins::from_names(&pinned_set);
    let uninstaller: Recording = Recording {
        directory,
        asked: RefCell::new(Vec::new()),
    };
    let mut log: Vec<String> = Vec::new();
    let verdicts = retire_nightlies(
        &installed,
        &pins,
        proc_root,
        i32::try_from(std::process::id()).expect("pid"),
        GRACE,
        NOW,
        false,
        &uninstaller,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    return (verdicts, uninstaller.asked.into_inner());
}

/// Runs the retirement with a pin set read the way a pass reads one,
/// so a pin file that could not be read keeps the toolchain it may name.
fn retire_with(
    directory: &Path,
    pins: &Pins,
) -> (Vec<(String, ToolchainVerdict)>, Vec<String>) {
    let installed: Vec<Installed> = installed_toolchains(directory);
    let uninstaller: Recording = Recording {
        directory,
        asked: RefCell::new(Vec::new()),
    };
    let mut log: Vec<String> = Vec::new();
    let verdicts = retire_nightlies(
        &installed,
        pins,
        &directory.join("no-processes"),
        i32::try_from(std::process::id()).expect("pid"),
        GRACE,
        NOW,
        false,
        &uninstaller,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    return (verdicts, uninstaller.asked.into_inner());
}

/// What:
/// `fn pins_of(root: &Path, checkout: &str, file: &str, text: &str) -> Pins` is the pin set of one checkout that holds one file.
/// Why:
/// Every form of a pin file is read into the same answer,
/// so one control per form needs one line each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinsOf = (root: string, checkout: string, file: string, text: string): Pins => { const c = join(root, checkout); mkdirSync(c, { recursive: true }); writeFileSync(join(c, file), text); return pinnedBy([c], join(root, 'no-settings.toml')); };
/// ```
fn pins_of(
    root: &Path,
    checkout: &str,
    file: &str,
    text: &str,
) -> Pins {
    let directory: PathBuf = root.join(checkout);
    fs::create_dir_all(&directory).expect("the checkout");
    fs::write(directory.join(file), text).expect("the pin file");
    return pinned_by(
        &[directory],
        &root.join("no-settings.toml"),
        None,
        &no_fallback(root),
    );
}

/// What:
/// `struct Refusing` is an uninstaller that answers the words a refused route leaves and removes nothing.
/// Why:
/// The words are the producer's own
/// (`RunError::RouteRefused`'s Display,
/// `bounded_run/bound_and_error.rs`),
/// and a log that said "retiring" for a toolchain nothing touched is the shape Low 1 of the alpha.20 read reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Refusing { uninstall(): never { throw new Error(ROUTE_REFUSED); } }
/// ```
struct Refusing;

/// The words a refused route leaves,
/// copied from `ROUTE_REFUSED_OPENING` and its sentence.
const ROUTE_REFUSED: &str = "no delegated control group can be had now: the user manager cannot start app.slice, and a job is still queued on app.slice; this call ran none of your command and left the lockfiles as it found them";

impl Uninstaller for Refusing {
    fn uninstall(
        &self,
        _directory_name: &str,
    ) -> Result<(), String> {
        return Err(String::from(ROUTE_REFUSED));
    }
}

#[test]
fn a_refused_uninstall_says_the_route_was_refused_and_never_that_the_toolchain_was_retired() {
    let root = scratch();
    let directory: PathBuf = root.path().join("toolchains");
    fs::create_dir_all(&directory).expect("toolchains");
    let path: PathBuf = toolchain(&directory, "nightly-2026-11-01", 30 * DAY);
    let installed: Vec<Installed> = installed_toolchains(&directory);
    let mut log: Vec<String> = Vec::new();
    let verdicts = retire_nightlies(
        &installed,
        &Pins::from_names(&HashSet::new()),
        &directory.join("no-processes"),
        i32::try_from(std::process::id()).expect("pid"),
        GRACE,
        NOW,
        false,
        &Refusing,
        &Deadline::after(Duration::from_secs(60)),
        &mut log,
    );
    assert!(
        path.exists(),
        "nothing removed a directory it could not uninstall"
    );
    assert!(
        matches!(&verdicts[0].1, ToolchainVerdict::Skip(why) if why.contains("no delegated control group can be had now")),
        "{verdicts:?}"
    );
    assert!(
        log.iter().any(|line| {
            return line.starts_with("asking rustup to uninstall toolchain nightly-2026-11-01-");
        }),
        "{log:?}"
    );
    assert!(
        log.iter().all(|line| {
            return !line.starts_with("retired toolchain ");
        }),
        "a toolchain no uninstall touched is never said to have been retired: {log:?}"
    );
}

#[test]
fn only_dated_nightlies_are_candidates() {
    // What: every name of this crate's copy of the list of names lean retires and names it leaves alone.
    // Why: `package/chromapm/cli` refuses to uninstall a name this function accepts and removes every other
    //  rustup toolchain with its row, so the two commands have to answer the same way about every name here.
    //  A copy of this file sits beside that crate's predicate, and a control there reads both copies and fails
    //  when either changes alone.
    let text: &str = include_str!("dates_lean_retires.txt");
    let mut names: usize = 0;
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (sign, name) = line.split_at(1);
        names += 1;
        match sign {
            // What: the date the toolchain's directory name begins with, which is the name lean returns.
            // Why: a directory name carries the host triple after the date, and the answer is the channel alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assertEquals(datedNightlyName(name), name.slice(0, 'nightly-'.length + 'YYYY-MM-DD'.length));
            // ```
            "+" => assert_eq!(
                dated_nightly_name(name),
                Some(
                    name.get(..18)
                        .expect("a dated name is long enough")
                        .to_string()
                ),
                "{name} is a dated nightly lean retires"
            ),
            "-" => assert_eq!(dated_nightly_name(name), None, "{name} is not"),
            other => panic!("{other:?} is not a sign this list knows"),
        }
    }
    assert!(names > 0, "the list names no toolchain");
}

#[test]
fn an_unpinned_old_nightly_is_uninstalled_and_the_names_that_are_not_nightlies_stay() {
    let root = scratch();
    let old: PathBuf = toolchain(root.path(), "nightly-2026-09-11", 40 * DAY);
    let stable: PathBuf = toolchain(root.path(), "stable", 90 * DAY);
    let release: PathBuf = toolchain(root.path(), "1.99.0", 90 * DAY);
    let channel: PathBuf = toolchain(root.path(), "nightly", 90 * DAY);
    let (verdicts, asked) = retire(root.path(), &[]);
    assert_eq!(
        asked,
        vec![format!("nightly-2026-09-11-{TRIPLE}")],
        "{verdicts:?}"
    );
    assert!(!old.exists() && stable.exists() && release.exists() && channel.exists());
}

#[test]
fn a_toolchain_directory_spelled_short_is_kept_while_a_long_pin_names_it() {
    let root = scratch();
    let directory: PathBuf = root.path().join("toolchains");
    let short: PathBuf = directory.join("nightly-2026-11-16");
    fs::create_dir_all(short.join("bin")).expect("the toolchain");
    fs::write(short.join("bin").join("rustc"), vec![3_u8; 8192]).expect("compiler");
    age_everything(&short, NOW - 30 * DAY);
    let long_pin: String = format!("nightly-2026-11-16-{TRIPLE}");
    let (kept, asked) = retire(&directory, &[long_pin.as_str()]);
    // What: a directory named exactly `nightly-2026-11-16` is kept when a checkout pins the same nightly with its triple.
    // Why: `rust-toolchain.toml` and rustup's settings may write either spelling, and the folder was retired although that nightly is
    // in use (Low 2 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // assert.ok(kept[0][1].keep.includes('pin')); assert.deepEqual(asked, []);
    // ```
    assert!(
        matches!(&kept[0].1, ToolchainVerdict::Keep(why) if why.contains("pin")),
        "{kept:?}"
    );
    assert!(asked.is_empty(), "{asked:?}");
    // The control: with no pin the same directory is asked for and removed, so the assertion above is about the pin.
    let (unpinned, removed) = retire(&directory, &[]);
    assert!(
        matches!(unpinned[0].1, ToolchainVerdict::Retired { .. }),
        "{unpinned:?}"
    );
    assert_eq!(removed, vec![String::from("nightly-2026-11-16")]);
}

#[test]
fn a_channel_line_with_a_comment_or_single_quotes_pins_its_nightly() {
    // What: `_own_state` is a state directory of this test's own, and a record a pass reads is in it.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own,
    // so a verdict that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    // What: three checkouts pin a nightly three ways `cargo` and `rustup` accept: a double-quoted channel with a trailing comment, a
    // single-quoted channel, and a plain `rust-toolchain` file whose line carries a comment.
    // Why: the reader trimmed quotes and spaces only, so `channel = "nightly-2026-11-02" # pinned for the gate` kept the comment,
    // `channel = 'nightly-2026-11-03'` kept its quotes, and both nightlies were judged unpinned although checkouts pin them
    // (Low 3 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // writeFileSync(join(a, 'rust-toolchain.toml'), '[toolchain]\nchannel = "nightly-2026-11-02" # pinned for the gate\n');
    // ```
    let double_quoted: PathBuf = root.path().join("double-quoted");
    fs::create_dir_all(&double_quoted).expect("the checkout");
    fs::write(
        double_quoted.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"nightly-2026-11-02\" # pinned for the gate\n",
    )
    .expect("toolchain file");
    let single_quoted: PathBuf = root.path().join("single-quoted");
    fs::create_dir_all(&single_quoted).expect("the checkout");
    fs::write(
        single_quoted.join("rust-toolchain.toml"),
        "[toolchain]\nchannel = 'nightly-2026-11-03'\n",
    )
    .expect("toolchain file");
    let plain: PathBuf = root.path().join("plain");
    fs::create_dir_all(&plain).expect("the checkout");
    fs::write(
        plain.join("rust-toolchain"),
        "nightly-2026-11-04 # the gate's\n",
    )
    .expect("toolchain file");
    let pinned: Pins = pinned_by(
        &[double_quoted, single_quoted, plain],
        &root.path().join("no-settings"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        pinned.files_not_read.is_empty(),
        "every pin file of this fixture was read: {:?}",
        pinned.files_not_read
    );
    for name in [
        "nightly-2026-11-02",
        "nightly-2026-11-03",
        "nightly-2026-11-04",
    ] {
        assert!(
            pinned.names.contains(name),
            "{name} is not in {:?}",
            pinned.names
        );
    }
    // The control: a channel that is commented out is not read as a pin, so the reader is not taking any line that mentions a nightly.
    let unrelated: PathBuf = root.path().join("unrelated");
    fs::create_dir_all(&unrelated).expect("the checkout");
    fs::write(
        unrelated.join("rust-toolchain.toml"),
        "[toolchain]\n# channel = \"nightly-2026-11-05\"\npath = \"/somewhere\"\n",
    )
    .expect("toolchain file");
    let second: Pins = pinned_by(
        &[unrelated],
        &root.path().join("no-settings"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        !second.names.contains("nightly-2026-11-05"),
        "a commented-out channel pins nothing: {:?}",
        second.names
    );
    assert!(
        second.files_not_read.is_empty(),
        "a channel that is commented out is a file this reader read whole: {:?}",
        second.files_not_read
    );
}

#[test]
fn a_nightly_a_checkouts_lock_pins_is_kept() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let kept: PathBuf = toolchain(root.path(), "nightly-2026-11-01", 30 * DAY);
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    fs::write(
        checkout.join("chromapm.lock.json"),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-11-01\"}}}",
    )
    .expect("lock");
    let pinned: Pins = pinned_by(
        &[checkout],
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(pinned.names.contains("nightly-2026-11-01"));
    let names: Vec<&str> = pinned.names.iter().map(String::as_str).collect();
    let (verdicts, asked) = retire(root.path(), &names);
    assert!(asked.is_empty(), "{verdicts:?}");
    assert!(kept.exists());
}

#[test]
fn a_nightly_only_a_checkouts_environment_file_names_is_kept_and_so_are_rustups_default_and_overrides()
 {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".cache")).expect("cache");
    fs::write(
        checkout.join(".cache").join("chromapm.env.json"),
        "{\"RUSTUP_TOOLCHAIN\":\"nightly-2026-10-31\"}",
    )
    .expect("environment file");
    let settings: PathBuf = root.path().join("settings.toml");
    fs::write(&settings, "default_toolchain = \"nightly-2026-10-12\"\n\n[overrides]\n\"/some/dir\" = \"nightly-2026-10-13\"\n").expect("settings");
    let pinned: Pins = pinned_by(&[checkout], &settings, None, &no_fallback(root.path()));
    for name in [
        "nightly-2026-10-31",
        "nightly-2026-10-12",
        "nightly-2026-10-13",
    ] {
        assert!(pinned.names.contains(name), "{name}");
    }
}

/// Medium 1 of the alpha.23 read:
/// rustup's fallback settings file is the last place a default toolchain is named,
/// and a nightly it names is one nothing may retire.
#[test]
fn a_nightly_rustups_fallback_settings_names_is_kept() {
    // What: `_own_state` is a state directory of this test's own, and a record a pass reads is in it.
    // Why: this tool's state directory is read from the environment, which in a test process is this account's own,
    // so a verdict that rested on it would rest on what a person's own passes left there (issue 6854).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let kept: PathBuf = toolchain(root.path(), "nightly-2026-11-02", 30 * DAY);
    let settings: PathBuf = root.path().join("no-settings.toml");
    // What: the fallback file names the nightly and the user's settings file names nothing.
    // Why: rustup reads the fallback file exactly when the user's has no default toolchain,
    // so this is the shape in which the fallback file decides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(fallback, 'default_toolchain = "nightly-2026-11-02"\n'); const pins = pinnedBy([], settings, undefined, fallback);
    // ```
    let fallback: PathBuf = root.path().join("fallback.toml");
    fs::write(&fallback, "default_toolchain = \"nightly-2026-11-02\"\n")
        .expect("the fallback settings file");
    let pinned: Pins = pinned_by(&[], &settings, None, &fallback);
    assert!(
        pinned.names.contains("nightly-2026-11-02"),
        "a nightly rustup's fallback settings names is a pin: {:?}",
        pinned.names
    );
    let names: Vec<&str> = pinned.names.iter().map(String::as_str).collect();
    let (verdicts, asked) = retire(root.path(), &names);
    assert!(asked.is_empty(), "{verdicts:?}");
    assert!(kept.exists(), "the nightly the fallback file names is kept");
    // The control: the same file empty leaves the nightly retired,
    // so the test can see the difference between reading the file and not reading it.
    let empty: PathBuf = root.path().join("empty-fallback.toml");
    fs::write(&empty, "").expect("an empty fallback settings file");
    let unpinned: Pins = pinned_by(&[], &settings, None, &empty);
    assert!(
        !unpinned.names.contains("nightly-2026-11-02"),
        "a fallback file naming nothing pins nothing: {:?}",
        unpinned.names
    );
}

#[test]
fn a_nightly_within_the_grace_period_is_kept() {
    let root = scratch();
    let young: PathBuf = toolchain(root.path(), "nightly-2026-11-07", DAY);
    let (verdicts, asked) = retire(root.path(), &[]);
    assert!(asked.is_empty() && young.exists(), "{verdicts:?}");
}

#[test]
fn a_nightly_a_process_runs_a_program_from_is_kept() {
    let root = scratch();
    let used: PathBuf = toolchain(root.path(), "nightly-2031-01-02", 40 * DAY);
    let program: PathBuf =
        crate::test_scratch::compile_sleep_program(&used.join("bin").join("fake-rustc"));
    let child: Child = Command::new(&program).arg("120").spawn().expect("run it");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let (verdicts, asked) = retire_in(root.path(), &[], Path::new("/proc"));
    assert!(asked.is_empty(), "{verdicts:?}");
    assert!(used.exists());
}

#[test]
fn a_nightly_a_process_names_in_its_environment_is_kept() {
    let root = scratch();
    let named: PathBuf = toolchain(root.path(), "nightly-2031-01-03", 40 * DAY);
    let child: Child = Command::new("sleep")
        .arg("120")
        .env("RUSTUP_TOOLCHAIN", "nightly-2031-01-03")
        .spawn()
        .expect("run it");
    let child_pid: u32 = child.id();
    let _holder: Sleeper = Sleeper {
        child,
    };
    // What: the path of the started child's environment in the kernel's process table.
    // Why: the scan reads that file, and this control reads the same file before it relies on it.
    let environ_path: String = format!("/proc/{child_pid}/environ");
    // What: how long the child is given to finish execing with the environment it was given.
    // Why: a run under a slower machine may return before the child's environment is visible, and the scan would then
    // find no name (issue 7132).
    let bound: Instant = Instant::now() + Duration::from_secs(10);
    loop {
        match fs::read(&environ_path) {
            Ok(bytes) => {
                let names_nightly: bool = bytes
                    .split(|byte| {
                        return *byte == 0;
                    })
                    .any(|pair| {
                        return pair == b"RUSTUP_TOOLCHAIN=nightly-2031-01-03".as_slice();
                    });
                if names_nightly {
                    break;
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                skip_or_fail(&format!(
                    "this account may not read the environment of a process it started ({environ_path}: {error}), so a process naming a toolchain cannot be seen"
                ));
            }
            Err(error) => panic!(
                "the environment of the started process at {environ_path} could not be read: {error}"
            ),
        }
        assert!(
            Instant::now() < bound,
            "the started process's environment at {environ_path} never names RUSTUP_TOOLCHAIN=nightly-2031-01-03: {:?}",
            fs::read(&environ_path).map(|bytes| {
                return String::from_utf8_lossy(&bytes).to_string();
            })
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let (verdicts, asked) = retire_in(root.path(), &[], Path::new("/proc"));
    assert!(asked.is_empty(), "{verdicts:?}");
    assert!(named.exists());
}

/// High 1 of the alpha.22 read,
/// the regression:
/// a nightly pinned in the TOML form of an extension-less `rust-toolchain` file is a pin,
/// because rustup reads a file of more than one line as TOML in that name too,
/// and the release that read only the legacy one-line form retired the toolchain and every tree keyed to it.
/// What pins a toolchain is what rustup reads
/// (`rust-lang/rustup` `03b443ad7504c455b276ba7234c8d256cb775082`,
/// `src/config.rs:713-745` chooses the file and its mode,
/// `:811-833` parses it,
/// `doc/how-rustup-reads-a-pin-file.md`).
/// Every form is one arm,
/// and the last arm is the control:
/// the same toolchain with no pin file at all is retired,
/// so each assertion above is about the file.
#[test]
fn every_form_rustup_reads_pins_its_nightly_including_the_toml_form_of_rust_toolchain() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let forms: [(&str, &str, &str); 6] = [
        ("legacy-one-line", "rust-toolchain", "nightly-2026-11-04\n"),
        (
            "toml-extension-less",
            "rust-toolchain",
            "[toolchain]\nchannel = \"nightly-2026-11-02\"\n",
        ),
        (
            "toml-named-toml",
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"nightly-2026-11-02\"\n",
        ),
        (
            "toml-extension-less-trailing-comment",
            "rust-toolchain",
            "[toolchain]\nchannel = \"nightly-2026-11-02\" # pinned for the gate\n",
        ),
        (
            "toml-named-toml-trailing-comment",
            "rust-toolchain.toml",
            "[toolchain]\nchannel = \"nightly-2026-11-03\" # pinned for the gate\n",
        ),
        (
            "toml-named-toml-single-quotes",
            "rust-toolchain.toml",
            "[toolchain]\nchannel = 'nightly-2026-11-03'\n",
        ),
    ];
    for (index, (what, file, text)) in forms.iter().enumerate() {
        let checkout: String = format!("checkout-{index}");
        let pins: Pins = pins_of(root.path(), &checkout, file, text);
        assert!(
            pins.files_not_read.is_empty(),
            "{what}: a file that is there and readable is not one this pass could not read: {:?}",
            pins.files_not_read
        );
        let directory: PathBuf = root.path().join(format!("toolchains-{index}"));
        fs::create_dir_all(&directory).expect("toolchains");
        let named: String = match *what {
            "legacy-one-line" => String::from("nightly-2026-11-04"),
            "toml-named-toml-trailing-comment" | "toml-named-toml-single-quotes" => {
                String::from("nightly-2026-11-03")
            }
            _ => String::from("nightly-2026-11-02"),
        };
        let path: PathBuf = toolchain(&directory, &named, 30 * DAY);
        let (verdicts, asked) = retire_with(&directory, &pins);
        assert!(
            matches!(&verdicts[0].1, ToolchainVerdict::Keep(why) if why.contains(&named)),
            "{what}: the pin this checkout writes names {named}, and the toolchain it names is kept: {verdicts:?}"
        );
        assert!(asked.is_empty(), "{what}: {asked:?}");
        assert!(path.exists(), "{what}: the toolchain directory stays");
    }
    // The control: the same nightly with no pin file at all is retired, so no arm above is kept by something else.
    let directory: PathBuf = root.path().join("toolchains-with-no-pin");
    fs::create_dir_all(&directory).expect("toolchains");
    let unpinned: PathBuf = toolchain(&directory, "nightly-2026-11-02", 30 * DAY);
    let nothing: Pins = pins_of(root.path(), "checkout-with-no-pin", "notes", "nothing\n");
    let (verdicts, asked) = retire_with(&directory, &nothing);
    assert!(
        matches!(verdicts[0].1, ToolchainVerdict::Retired { .. }),
        "{verdicts:?}"
    );
    assert_eq!(
        asked,
        vec![format!("nightly-2026-11-02-{TRIPLE}")],
        "a nightly no file pins is retired"
    );
    assert!(!unpinned.exists());
}

/// High 1 of the alpha.22 read,
/// the keep:
/// a pin file that is there and that this pass cannot read as rustup reads it may name any dated nightly,
/// so every dated nightly is kept and the line names the file.
/// rustup itself refuses such a file and selects no toolchain from it,
/// so this reader keeps what it could not prove unwanted rather than reading a refusal as "pins nothing".
#[test]
fn a_pin_file_this_pass_cannot_read_keeps_every_dated_nightly_and_the_line_names_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let unreadable: [(&str, &str, &str); 3] = [
        (
            "invalid-toml",
            "[toolchain\nchannel = nightly-2026-11-02\n",
            "toml",
        ),
        ("channel-not-a-string", "[toolchain]\nchannel = 3\n", "toml"),
        ("a-directory-at-the-name", "", "directory"),
    ];
    for (index, (what, text, kind)) in unreadable.iter().enumerate() {
        let checkout: String = format!("checkout-{index}");
        let directory: PathBuf = root.path().join(&checkout);
        fs::create_dir_all(&directory).expect("the checkout");
        let pin_file: PathBuf = directory.join("rust-toolchain");
        if *kind == "directory" {
            fs::create_dir_all(&pin_file).expect("a directory at the pin file's name");
        } else {
            fs::write(&pin_file, text).expect("the pin file");
        }
        let pins: Pins = pinned_by(
            &[directory],
            &root.path().join("no-settings.toml"),
            None,
            &no_fallback(root.path()),
        );
        assert_eq!(
            pins.files_not_read.len(),
            1,
            "{what}: the file is there and is not read: {:?}",
            pins.files_not_read
        );
        assert!(
            pins.files_not_read[0].contains("rust-toolchain"),
            "{what}: the line names the file: {:?}",
            pins.files_not_read
        );
        let toolchains: PathBuf = root.path().join(format!("toolchains-{index}"));
        fs::create_dir_all(&toolchains).expect("toolchains");
        let path: PathBuf = toolchain(&toolchains, "nightly-2026-11-02", 30 * DAY);
        let (verdicts, asked) = retire_with(&toolchains, &pins);
        assert!(
            matches!(&verdicts[0].1, ToolchainVerdict::Keep(why) if why.contains("rust-toolchain")),
            "{what}: the toolchain the file may pin is kept, and the reason names the file: {verdicts:?}"
        );
        assert!(asked.is_empty(), "{what}: {asked:?}");
        assert!(path.exists(), "{what}: nothing removed it");
    }
    // The control: the same nightly with the unreadable file gone is retired, so the keep above is about the file.
    let directory: PathBuf = root.path().join("toolchains-without-the-file");
    fs::create_dir_all(&directory).expect("toolchains");
    let retired: PathBuf = toolchain(&directory, "nightly-2026-11-02", 30 * DAY);
    let read: Pins = pins_of(root.path(), "checkout-4", "rust-toolchain", "stable\n");
    let (verdicts, asked) = retire_with(&directory, &read);
    assert!(
        matches!(verdicts[0].1, ToolchainVerdict::Retired { .. }),
        "{verdicts:?}"
    );
    assert_eq!(asked, vec![format!("nightly-2026-11-02-{TRIPLE}")]);
    assert!(!retired.exists());
}

/// Low 2 of the alpha.22 read:
/// a pin of another triple keeps a folder spelled short,
/// because the triple a short folder holds is whatever this host resolves the plain name to,
/// and this reader does not ask rustup.
/// The keep errs toward keeping and the comment beside `pinned_name_naming` says so;
/// the control is the same pin against a folder spelled with a triple,
/// which the pin leaves unpinned.
#[test]
fn a_pin_of_another_triple_keeps_a_folder_spelled_short_and_not_one_spelled_with_a_triple() {
    let root = scratch();
    let directory: PathBuf = root.path().join("toolchains");
    let short: PathBuf = directory.join("nightly-2026-11-05");
    fs::create_dir_all(short.join("bin")).expect("the toolchain");
    fs::write(short.join("bin").join("rustc"), vec![3_u8; 8192]).expect("compiler");
    age_everything(&short, NOW - 30 * DAY);
    let other_triple: String = String::from("nightly-2026-11-05-aarch64-apple-darwin");
    let (kept, asked) = retire(&directory, &[other_triple.as_str()]);
    assert!(
        matches!(&kept[0].1, ToolchainVerdict::Keep(why) if why.contains(&other_triple)),
        "a short folder is kept for a pin of any triple: {kept:?}"
    );
    assert!(asked.is_empty(), "{asked:?}");
    // The control: a folder spelled with a triple is not kept by a pin of another triple.
    let long: PathBuf = toolchain(&directory, "nightly-2026-11-05", 30 * DAY);
    let (gone, removed) = retire(&directory, &[other_triple.as_str()]);
    assert!(
        gone.iter().any(|(name, verdict)| {
            return name == &format!("nightly-2026-11-05-{TRIPLE}")
                && matches!(verdict, ToolchainVerdict::Retired { .. });
        }),
        "{gone:?}"
    );
    assert!(removed.contains(&format!("nightly-2026-11-05-{TRIPLE}")));
    assert!(!long.exists());
}

/// A legacy one-line pin that names an absolute path names a toolchain directory and no channel,
/// so it pins no dated nightly (rustup,
/// `config.rs:88-105`).
/// The control is the same line as a channel name,
/// which pins one.
#[test]
fn a_legacy_line_that_names_an_absolute_path_pins_no_nightly() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let pins: Pins = pins_of(
        root.path(),
        "checkout-path",
        "rust-toolchain",
        "/opt/toolchains/nightly-2026-11-02\n",
    );
    assert!(
        pins.names.is_empty() && pins.files_not_read.is_empty(),
        "an absolute path is a toolchain directory and not a channel: {:?} {:?}",
        pins.names,
        pins.files_not_read
    );
    let control: Pins = pins_of(
        root.path(),
        "checkout-channel",
        "rust-toolchain",
        "nightly-2026-11-02\n",
    );
    assert!(
        control.names.contains("nightly-2026-11-02"),
        "{:?}",
        control.names
    );
}

/// What:
/// `fn keyed_folder_of(records: &Path, nightly: &str, workspace: &Path) -> (PathBuf, Tree)` makes a base holding one keyed folder
/// with a ledger that names one workspace,
/// and answers the base and the tree as the collection names them.
/// Why:
/// A keyed folder's ledger is what tells a pass which workspace a nightly was used for,
/// and that is where rustup's own walk starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyedFolderOf = (records: string, nightly: string, workspace: string): [string, Tree] => { const base = join(records, 'base'); const [shard, key] = workspaceKey(workspace); const tree = join(base, 'toolchain', nightly, shard, key); mkdirSync(join(tree, 'debug'), { recursive: true }); writeFileSync(join(tree, '.cargo-shadow-workspace'), `${workspace}\n`); return [base, { path: tree, kind: { keyed: nightly } }]; };
/// ```
fn keyed_folder_of(
    records: &Path,
    nightly: &str,
    workspace: &Path,
) -> (PathBuf, Tree) {
    let base: PathBuf = records.join("base");
    let (shard, key) = workspace_key(workspace);
    let tree: PathBuf = base.join("toolchain").join(nightly).join(shard).join(key);
    fs::create_dir_all(tree.join("debug")).expect("the folder's profile directory");
    fs::write(
        tree.join(".cargo-shadow-workspace"),
        format!("{}\n", workspace.display()),
    )
    .expect("the ledger");
    return (
        base,
        Tree {
            path: tree,
            kind: TreeKind::Keyed(nightly.to_string()),
        },
    );
}

/// Medium 1 of the alpha.23 read:
/// a dated nightly counted as pinned only when a file in the root of a registered checkout named it,
/// while rustup walks up from the directory the build runs in and reads an override for that directory.
/// A nightly named in a workspace's own folder,
/// in a folder above a checkout,
/// in another repository,
/// or in an unregistered clone therefore looked unpinned,
/// and the tree and the toolchain of a live workspace went.
/// Each case is one workspace with one pin,
/// and the pass knows the workspace from the tree's ledger.
/// The controls are the same four shapes with a pin naming a nightly nothing has,
/// and no pin at all,
/// which are retired.
#[test]
fn a_pin_rustup_reads_outside_a_checkouts_root_keeps_the_nightly_it_names() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let pinned: &str = "nightly-2026-11-16";
    for (index, shape) in [
        "a-subfolder",
        "above-the-checkout",
        "another-repository",
        "an-unregistered-clone",
    ]
    .iter()
    .enumerate()
    {
        let case_scratch: tempfile::TempDir = scratch();
        let root: PathBuf = case_scratch.path().join(format!("case-{index}"));
        // What: `checkout` is the repository the pass was started in, which is one registered checkout.
        // Why: every shape but the second has a workspace the checkout list does not hold, and only a ledger names it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const checkout = join(root, 'repo'); mkdirSync(checkout, { recursive: true });
        // ```
        let checkout: PathBuf = root.join("repo");
        fs::create_dir_all(&checkout).expect("the checkout");
        let workspace: PathBuf = match *shape {
            "a-subfolder" => {
                let below: PathBuf = checkout.join("crates").join("foo");
                fs::create_dir_all(&below).expect("a workspace below the checkout root");
                fs::write(
                    below.join("rust-toolchain.toml"),
                    format!("[toolchain]\nchannel = \"{pinned}\"\n"),
                )
                .expect("a pin in the workspace's own folder");
                below
            }
            "above-the-checkout" => {
                fs::write(
                    checkout.join("rust-toolchain.toml"),
                    format!("[toolchain]\nchannel = \"{pinned}\"\n"),
                )
                .expect("a pin in the checkout root");
                // The pin above the checkout is the part of rustup's walk a pass reading the checkout root alone never saw.
                fs::write(root.join("rust-toolchain"), format!("{pinned}\n"))
                    .expect("a pin above the checkout");
                checkout.clone()
            }
            "another-repository" => {
                let other: PathBuf = root.join("other-repository");
                fs::create_dir_all(&other).expect("another repository");
                fs::write(
                    other.join("rust-toolchain.toml"),
                    format!("[toolchain]\nchannel = \"{pinned}\"\n"),
                )
                .expect("a pin in another repository");
                other
            }
            _ => {
                let clone: PathBuf = root.join("an-unregistered-clone");
                fs::create_dir_all(clone.join(".git")).expect("a clone with its own Git directory");
                fs::write(clone.join("rust-toolchain"), format!("{pinned}\n"))
                    .expect("a pin in the clone");
                clone
            }
        };
        let (base, tree) = keyed_folder_of(&root.join("records"), pinned, &workspace);
        let settings: PathBuf = root.join("no-settings.toml");
        let pins: Pins = pinned_by(
            std::slice::from_ref(&checkout),
            &settings,
            Some(&base),
            &no_fallback(&root),
        );
        assert!(
            pins.names.contains(pinned),
            "{shape}: rustup reads a pin here, so the pass has to: {:?}",
            pins.names
        );
        assert!(
            retirement_of(std::slice::from_ref(&tree), &pins)
                .names
                .is_empty(),
            "{shape}: a nightly rustup reads a pin for is not retired"
        );
        // What: the controls live in a tree of their own, because a folder above the case's checkout is above every workspace of
        // that case too.
        // Why: a control that shares an ancestor with the case would be kept by the case's own pin, and would hold nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const controlRoot = scratch().path().join(`case-${index}-control`); const controlCheckout = join(controlRoot, 'repo'); mkdirSync(controlCheckout, { recursive: true });
        // ```
        let control_scratch: tempfile::TempDir = scratch();
        let control_root: PathBuf = control_scratch.path().join(format!("case-{index}-control"));
        // What: the control's checkout holds a file, because a folder that holds nothing is a mount point of a file system that is not
        // mounted as much as it is a checkout.
        // Why: the rule keeps what it cannot tell apart, and this test is about where a pin is read.
        let control_checkout: PathBuf = control_root.join("repo");
        fs::create_dir_all(control_checkout.join("src")).expect("the control's checkout");
        fs::write(control_checkout.join("src").join("lib.rs"), "")
            .expect("a source in the control's checkout");
        // What: the workspace is a folder with a source in it, which is what a workspace with no pin of its own looks like.
        // Why: a folder that holds nothing is a mount point of a file system that is not mounted as much as it is a workspace, and
        // the pass keeps what it cannot tell apart (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quiet = join(controlRoot, 'workspace-with-no-pin'); mkdirSync(join(quiet, 'src'), { recursive: true }); writeFileSync(join(quiet, 'src', 'lib.rs'), '');
        // ```
        let quiet: PathBuf = control_root.join("workspace-with-no-pin");
        fs::create_dir_all(quiet.join("src")).expect("a workspace with no pin");
        let (quiet_base, quiet_tree) =
            keyed_folder_of(&control_root.join("records"), pinned, &quiet);
        assert_eq!(
            retirement_of(
                std::slice::from_ref(&quiet_tree),
                &pinned_by(
                    std::slice::from_ref(&control_checkout),
                    &settings,
                    Some(&quiet_base),
                    &no_fallback(&root),
                )
            )
            .names,
            HashSet::from([String::from(pinned)]),
            "{shape}: with no pin naming it, the nightly is retired"
        );
        let other: PathBuf = control_root.join("workspace-with-another-pin");
        fs::create_dir_all(&other).expect("a workspace naming another nightly");
        fs::write(
            other.join("rust-toolchain.toml"),
            "[toolchain]\nchannel = \"nightly-2026-11-97\"\n",
        )
        .expect("a pin naming another nightly");
        let (other_base, other_tree) =
            keyed_folder_of(&control_root.join("records-2"), pinned, &other);
        assert_eq!(
            retirement_of(
                std::slice::from_ref(&other_tree),
                &pinned_by(
                    std::slice::from_ref(&control_checkout),
                    &settings,
                    Some(&other_base),
                    &no_fallback(&root),
                )
            )
            .names,
            HashSet::from([String::from(pinned)]),
            "{shape}: a pin naming another nightly leaves this one retired"
        );
    }
}

/// Medium 1 of the alpha.23 read,
/// the pin rustup keeps in its own settings file:
/// an override is keyed by the directory it applies to,
/// and a directory name holding `=` was split at the first one,
/// so the value was read as the rest of a key and the nightly looked unpinned.
/// The control is the same file with a key holding no `=`.
#[test]
fn an_override_whose_directory_name_holds_an_equals_sign_pins_its_nightly() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let pinned: &str = "nightly-2026-11-16";
    // What: the workspace holds a source, so it is a folder on a mounted file system and not an empty folder a mount point of one that
    // is not mounted could be.
    // Why: the pass keeps what it cannot tell apart, and this test is about the key of an override.
    let workspace: PathBuf = root.path().join("repo").join("p26=x");
    fs::create_dir_all(workspace.join("src")).expect("the workspace");
    let (base, tree) = keyed_folder_of(&root.path().join("records"), pinned, &workspace);
    let settings: PathBuf = root.path().join("settings.toml");
    fs::write(
        &settings,
        format!(
            "version = \"12\"\n\n[overrides]\n\"{}\" = \"{pinned}\"\n",
            workspace.display()
        ),
    )
    .expect("an override keyed by a directory whose name holds an equals sign");
    let pins: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
    assert!(
        pins.names.contains(pinned),
        "the value of an override is the nightly it pins, whatever the key spells: {:?}",
        pins.names
    );
    assert!(
        retirement_of(std::slice::from_ref(&tree), &pins)
            .names
            .is_empty(),
        "an override rustup reads keeps its nightly"
    );
    // The control: the same file with no `=` in the key pins the same nightly, and a file naming another nightly leaves this one
    // retired.
    let plain: PathBuf = root.path().join("plain.toml");
    fs::write(
        &plain,
        format!("version = \"12\"\n\n[overrides]\n\"/somewhere/plain\" = \"{pinned}\"\n"),
    )
    .expect("an override with a plain key");
    assert!(
        pinned_by(&[], &plain, Some(&base), &no_fallback(root.path()))
            .names
            .contains(pinned),
        "the control pins the same nightly"
    );
    let other: PathBuf = root.path().join("other.toml");
    fs::write(
        &other,
        "version = \"12\"\n\n[overrides]\n\"/somewhere/plain\" = \"nightly-2026-11-97\"\n",
    )
    .expect("an override naming another nightly");
    assert_eq!(
        retirement_of(
            std::slice::from_ref(&tree),
            &pinned_by(&[], &other, Some(&base), &no_fallback(root.path()))
        )
        .names,
        HashSet::from([String::from(pinned)]),
        "a file naming another nightly leaves this one retired"
    );
}

/// Medium 2 of the alpha.23 read:
/// every pin file was read under one bound of 64 KiB,
/// and this repository's own `chromapm.lock.json` is 65,049 bytes at the release,
/// so the first tool entry added to it would put every dated nightly in the kept set for good and say so in one line a pass.
/// The bound is now sized from the four kinds of pin file the pass reads:
/// a lock is 65,049 bytes for 67 tools and grows with the tools,
/// and one lock file in one registered checkout decides the retirement of every checkout,
/// because the reason is asked of the whole pin set.
/// The control is a lock one byte past the new bound,
/// which is still refused and still keeps every nightly,
/// so the bound keeps doing what it is for.
#[test]
fn a_lock_between_the_old_bound_and_the_new_one_is_read_and_one_past_the_new_one_is_refused() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let pinned: &str = "nightly-2026-11-16";
    // What: `lock_of` is a real lock's shape padded with spaces to a chosen length.
    // Why: the reader's answer has to be about the length and nothing else, and a JSON document with trailing whitespace is the
    // same document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockOf = (size: number): string => { const text = `{"tools":{"rust":{"version":"${pinned}"}}}`; return text + ' '.repeat(size - text.length); };
    // ```
    let lock_of = |size: usize| -> String {
        let mut text: String = format!("{{\"tools\":{{\"rust\":{{\"version\":\"{pinned}\"}}}}}}");
        text.push_str(&" ".repeat(size - text.len()));
        return text;
    };
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("the checkout");
    let lock: PathBuf = checkout.join("chromapm.lock.json");
    let settings: PathBuf = root.path().join("no-settings.toml");
    // What: 65,049 bytes is the size this repository's own lock had at the release commit, 65,537 is the smallest lock the old
    // bound refused, and 1,048,576 is the bound the record kind has now.
    // Why: the three sizes are what the finding is about, and a bound that admits the first must admit the second and the third.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(lock, lockOf(65537)); assert(pinnedBy([checkout], settings).names.has(pinned));
    // ```
    for size in [65_049_usize, 65_537, 1_048_576] {
        fs::write(&lock, lock_of(size)).expect("the lock");
        let pins: Pins = pinned_by(
            std::slice::from_ref(&checkout),
            &settings,
            None,
            &no_fallback(root.path()),
        );
        assert!(
            pins.files_not_read.is_empty(),
            "a lock of {size} bytes is a lock this pass reads: {:?}",
            pins.files_not_read
        );
        assert!(
            pins.names.contains(pinned),
            "a lock of {size} bytes pins the nightly it names: {:?}",
            pins.names
        );
    }
    // The control: one byte past the bound is refused, and the line a person reads names the file, its size and the bound.
    fs::write(&lock, lock_of(1_048_577)).expect("the lock past the bound");
    let past: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &settings,
        None,
        &no_fallback(root.path()),
    );
    assert_eq!(
        past.files_not_read.len(),
        1,
        "a lock past the bound is one line: {:?}",
        past.files_not_read
    );
    let line: &String = &past.files_not_read[0];
    assert!(line.contains(&lock.display().to_string()), "{line}");
    assert!(line.contains("1048576"), "{line}");
    assert!(!past.names.contains(pinned), "{:?}", past.names);
}

/// What:
/// `fn keyed_for(base: &Path, toolchain: &str, workspace: &Path, ledger: Option<&str>) -> PathBuf` makes the keyed folder the
/// shadow would make for a workspace and answers it.
/// Why:
/// A keyed folder's name is the key of the workspace it was made for,
/// so a fixture that names a workspace is placed where the shadow places it,
/// and its record is what the pin reader follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyedFor = (base: string, toolchain: string, workspace: string, ledger?: string): string => { const [shard, key] = workspaceKey(workspace); const tree = join(base, 'toolchain', toolchain, shard, key); mkdirSync(join(tree, 'debug'), { recursive: true }); if (ledger !== undefined) writeFileSync(join(tree, '.cargo-shadow-workspace'), `${ledger}\n`); return tree; };
/// ```
fn keyed_for(
    base: &Path,
    toolchain: &str,
    workspace: &Path,
    ledger: Option<&str>,
) -> PathBuf {
    let (shard, key) = workspace_key(workspace);
    let tree: PathBuf = base.join("toolchain").join(toolchain).join(shard).join(key);
    fs::create_dir_all(tree.join("debug")).expect("the keyed folder");
    if let Some(text) = ledger {
        fs::write(tree.join(".cargo-shadow-workspace"), format!("{text}\n")).expect("the record");
    }
    return tree;
}

#[test]
fn a_workspace_a_ledger_names_pins_through_its_lock_and_its_environment_record() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: two workspaces no `git worktree add` registered, each known to the pass only through the ledger of its keyed folder:
    // the first pins its nightly in `chromapm.lock.json`, the second in `.cache/chromapm.env.json`.
    // Why: those two are the pins of an unregistered clone of this repository, and the pass read only the two `rust-toolchain` names
    // for a workspace a ledger names, so the clone's nightly was retired and its tree removed while the line said the workspace
    // exists (High 2 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locked = join(root, 'clone-lock'); writeFileSync(join(locked, 'chromapm.lock.json'), JSON.stringify({ tools: { rust: { version: LOCKED } } }));
    // ```
    let locked: PathBuf = root.path().join("clone-lock");
    fs::create_dir_all(&locked).expect("the clone");
    fs::write(
        locked.join("chromapm.lock.json"),
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{LOCKED}\"}}}}}}"),
    )
    .expect("the lock");
    keyed_for(
        &base,
        "nightly-2026-11-60",
        &locked,
        Some(&locked.display().to_string()),
    );
    let recorded: PathBuf = root.path().join("clone-env");
    fs::create_dir_all(recorded.join(".cache")).expect("the clone");
    fs::write(
        recorded.join(".cache").join("chromapm.env.json"),
        format!("{{\"RUSTUP_TOOLCHAIN\":\"{FROM_ENVIRONMENT}\"}}"),
    )
    .expect("the environment record");
    keyed_for(
        &base,
        "nightly-2026-11-61",
        &recorded,
        Some(&recorded.display().to_string()),
    );
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    assert!(pins.names.contains(LOCKED), "{:?}", pins.names);
    assert!(pins.names.contains(FROM_ENVIRONMENT), "{:?}", pins.names);
    assert_eq!(
        pins.named_by(LOCKED),
        vec![locked.join("chromapm.lock.json")]
    );
    assert_eq!(
        pins.named_by(FROM_ENVIRONMENT),
        vec![recorded.join(".cache").join("chromapm.env.json")]
    );
    // The control: the same shape with a `rust-toolchain.toml`, which the release read too.
    let named: PathBuf = root.path().join("clone-toml");
    fs::create_dir_all(&named).expect("the clone");
    fs::write(
        named.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n"),
    )
    .expect("the pin file");
    keyed_for(
        &base,
        "nightly-2026-11-62",
        &named,
        Some(&named.display().to_string()),
    );
    let second: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    assert!(second.names.contains(FROM_FILE), "{:?}", second.names);
}

#[test]
fn a_pin_in_a_member_directory_below_the_workspace_root_the_ledger_records_is_read() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: a workspace whose manifest names `crates/*` as its members, and a pin file in one member's directory.
    // Why: a build of a member runs in the member's directory, so rustup reads that pin and the pass did not, and the nightly it
    // names was retired (Medium 1 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workspace = join(root, 'workspace'); mkdirSync(join(workspace, 'crates', 'm'), { recursive: true }); writeFileSync(join(workspace, 'Cargo.toml'), '[workspace]\nmembers = ["crates/*"]\n');
    // ```
    let workspace: PathBuf = root.path().join("workspace");
    let member: PathBuf = workspace.join("crates").join("m");
    fs::create_dir_all(&member).expect("the member");
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\n",
    )
    .expect("the manifest");
    fs::write(member.join("Cargo.toml"), "[package]\nname = \"m\"\n")
        .expect("the member's manifest");
    fs::write(
        member.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n"),
    )
    .expect("the pin file");
    keyed_for(
        &base,
        "nightly-2026-11-63",
        &workspace,
        Some(&workspace.display().to_string()),
    );
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    assert!(pins.names.contains(FROM_FILE), "{:?}", pins.names);
    assert_eq!(
        pins.named_by(FROM_FILE),
        vec![member.join("rust-toolchain.toml")]
    );
    // The control: a directory the manifest does not name is not read, so the reader follows the manifest rather than the tree.
    let outside: PathBuf = workspace.join("vendor").join("x");
    fs::create_dir_all(&outside).expect("the directory outside the member list");
    fs::write(
        outside.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{OUTSIDE_THE_MEMBERS}\"\n"),
    )
    .expect("the pin file outside the members");
    let second: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    assert!(
        !second.names.contains(OUTSIDE_THE_MEMBERS),
        "{:?}",
        second.names
    );
    // A manifest that cannot be read names no member, so every dated nightly is kept and the line names it.
    fs::write(workspace.join("Cargo.toml"), "this is not toml [")
        .expect("a manifest that is not TOML");
    let third: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    let why: String = third
        .unread_reason()
        .expect("a manifest nothing could read");
    assert!(
        why.contains(&workspace.join("Cargo.toml").display().to_string()),
        "{why}"
    );
}

#[test]
fn a_ledger_that_cannot_be_read_keeps_every_dated_nightly_and_the_line_names_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: a keyed folder whose record is there and denies every read of it, and whose workspace's own pin file names a nightly.
    // Why: the pin files of a workspace are read through its record, so a record nothing could read hid the workspace's own pin and
    // the nightly was retired although the workspace still builds with it (Medium 2 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = keyedFor(base, 'nightly-2026-11-64', workspace, 'the workspace'); chmodSync(join(tree, '.cargo-shadow-workspace'), 0o000);
    // ```
    let workspace: PathBuf = root.path().join("hidden-workspace");
    fs::create_dir_all(&workspace).expect("the workspace");
    fs::write(
        workspace.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n"),
    )
    .expect("the pin file");
    let tree: PathBuf = keyed_for(
        &base,
        "nightly-2026-11-64",
        &workspace,
        Some(&workspace.display().to_string()),
    );
    let ledger: PathBuf = tree.join(".cargo-shadow-workspace");
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o000)).expect("mode");
    // What: whether this account reads the mode-000 ledger anyway occupies this control.
    // Why: a run as root does, and the ledger is then read instead of refused (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(ledger)) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if fs::read(&ledger).is_ok() {
        fs::set_permissions(&ledger, fs::Permissions::from_mode(0o600)).expect("mode");
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so the ledger cannot be shown unreadable",
        );
    }
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    fs::set_permissions(&ledger, fs::Permissions::from_mode(0o600)).expect("mode");
    let why: String = pins.unread_reason().expect("a record nothing could read");
    assert!(why.contains(&ledger.display().to_string()), "{why}");
    assert!(
        why.contains("the ledger of a keyed folder"),
        "the line says which kind of file it was: {why}"
    );
    let trees: Vec<Tree> = vec![Tree {
        path: tree,
        kind: TreeKind::Keyed(String::from("nightly-2026-11-64")),
    }];
    assert!(
        retirement_of(&trees, &pins).names.is_empty(),
        "no nightly is retired while a ledger may hide the pin file of its workspace"
    );
}

#[test]
fn the_line_that_keeps_a_nightly_names_the_file_that_wrote_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    // What: one checkout whose `rust-toolchain.toml` names a nightly.
    // Why: the keep line named the nightly alone, so a pin file left behind above a gone workspace was found only by searching four
    // kinds of place for it (Low 2 of the second-pass read of `0.1.5-alpha.24`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pins = pinsOf(root, 'checkout', 'rust-toolchain.toml', `[toolchain]\nchannel = "${FROM_FILE}"\n`);
    // ```
    let pins: Pins = pins_of(
        root.path(),
        "checkout",
        "rust-toolchain.toml",
        &format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n"),
    );
    assert_eq!(
        pins.named_by(FROM_FILE),
        vec![root.path().join("checkout").join("rust-toolchain.toml")]
    );
    assert!(pins.named_by("nightly-2026-11-99").is_empty());
}

/// The nightly a copy's lock in a folder above its ledger's workspace names.
const LOCKED_ABOVE_THE_LEDGER: &str = "nightly-2026-11-75";

/// The nightly a copy's environment record in a folder above its ledger's workspace names.
const RECORDED_ABOVE_THE_LEDGER: &str = "nightly-2026-11-76";

/// The nightly a folder above a copy of this repository names,
/// which the copy's own root ends the walk before.
const ABOVE_THE_COPY: &str = "nightly-2026-11-77";

/// The nightly a copy's lock names when the copy's tree was built under another one.
const ELSEWHERE_THAN_THE_TREE: &str = "nightly-2026-11-78";

/// High 1 of the second-pass read of `0.1.5-alpha.25`:
/// a copy of this repository that no `git worktree add` registered is built through this Cargo home,
/// and this repository has no `Cargo.toml` at its root,
/// so the ledger of a build inside a copy names `<copy>/package/<category>/<name>`
/// while the copy's `chromapm.lock.json` and `.cache/chromapm.env.json` sit at `<copy>`,
/// which is a folder above the ledger's workspace.
/// The pass read the four pin files at that workspace and only the two `rust-toolchain` names above it,
/// so the copy's nightly looked unpinned,
/// the toolchains pass asked for it to be uninstalled,
/// and the trees pass removed its trees on a line that said the workspace exists.
/// This repository's tooling sets `RUSTUP_TOOLCHAIN` from the lock
/// (`tools.rust.env` in `chromapm.lock.json`,
/// `src/lean_keyed_folder.rs` where the shim reads it),
/// so the pin a copy's build actually took is the lock's.
/// The controls are the four shapes the read built:
/// a ledger that names the copy's root,
/// a `rust-toolchain.toml` at the copy's root,
/// a registered checkout with the same layout,
/// and a copy whose lock names another nightly than its tree's folder.
#[test]
fn a_copy_whose_ledger_names_a_package_folder_pins_through_the_lock_and_the_record_above_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let settings: PathBuf = root.path().join("no-settings.toml");
    // What: `copy` is this repository's layout: a root with a `.git` and a `chromapm.lock.json`, and a package folder two levels
    // below it whose ledger is the only record of the build.
    // Why: the shape is the finding, and the `.git` is what bounds the walk in the fix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = join(root, 'copy'); mkdirSync(join(copy, '.git'), { recursive: true }); const package = join(copy, 'package', 'cat', 'name'); mkdirSync(package, { recursive: true });
    // ```
    let copy: PathBuf = root.path().join("copy");
    let package: PathBuf = copy.join("package").join("cat").join("name");
    fs::create_dir_all(&package).expect("the package folder of the copy");
    // What: the package folder holds its manifest, as a package folder does.
    // Why: a folder that holds nothing is a mount point of a file system that is not mounted as much as it is a package folder, and
    // the pass keeps what it cannot tell apart (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
    fs::write(package.join("Cargo.toml"), "").expect("the package's manifest");
    fs::create_dir_all(copy.join(".git")).expect("the copy's .git");
    fs::write(
        copy.join("chromapm.lock.json"),
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{LOCKED_ABOVE_THE_LEDGER}\"}}}}}}"),
    )
    .expect("the copy's lock");
    // What: the copy's tree is keyed under the nightly its lock names, which is the toolchain a build there takes.
    // Why: a tree kept while its toolchain is uninstalled is the cost the finding is about, so the assertion is about that nightly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locked = keyedFor(base, LOCKED_ABOVE_THE_LEDGER, package, package);
    // ```
    let locked: PathBuf = keyed_for(
        &base,
        LOCKED_ABOVE_THE_LEDGER,
        &package,
        Some(&package.display().to_string()),
    );
    let pins: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
    assert!(
        pins.names.contains(LOCKED_ABOVE_THE_LEDGER),
        "a copy's lock above the folder its ledger names is a pin of that workspace: {:?}",
        pins.names
    );
    assert_eq!(
        pins.named_by(LOCKED_ABOVE_THE_LEDGER),
        vec![copy.join("chromapm.lock.json")],
        "the line names the lock above the ledger's workspace"
    );
    assert!(
        retirement_of(
            &[Tree {
                path: locked,
                kind: TreeKind::Keyed(String::from(LOCKED_ABOVE_THE_LEDGER)),
            }],
            &pins
        )
        .names
        .is_empty(),
        "a nightly the copy's own lock names is not retired"
    );
    // What: the second copy pins its nightly in `.cache/chromapm.env.json` above its ledger's workspace.
    // Why: the environment record is the other pin such a copy has, and the read has to reach it the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = join(root, 'copy-env'); mkdirSync(join(recorded, 'package', 'cat', 'name'), { recursive: true }); mkdirSync(join(recorded, '.cache')); writeFileSync(join(recorded, '.cache', 'chromapm.env.json'), JSON.stringify({ RUSTUP_TOOLCHAIN: RECORDED }));
    // ```
    let recorded: PathBuf = root.path().join("copy-env");
    let recorded_package: PathBuf = recorded.join("package").join("cat").join("name");
    fs::create_dir_all(&recorded_package).expect("the second copy's package folder");
    fs::write(recorded_package.join("Cargo.toml"), "").expect("the package's manifest");
    fs::create_dir_all(recorded.join(".git")).expect("the second copy's .git");
    fs::create_dir_all(recorded.join(".cache")).expect("the second copy's cache folder");
    fs::write(
        recorded.join(".cache").join("chromapm.env.json"),
        format!("{{\"RUSTUP_TOOLCHAIN\":\"{RECORDED_ABOVE_THE_LEDGER}\"}}"),
    )
    .expect("the second copy's environment record");
    let recorded_tree: PathBuf = keyed_for(
        &base,
        RECORDED_ABOVE_THE_LEDGER,
        &recorded_package,
        Some(&recorded_package.display().to_string()),
    );
    let second: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
    assert!(
        second.names.contains(RECORDED_ABOVE_THE_LEDGER),
        "a copy's environment record above the folder its ledger names is a pin of that workspace: {:?}",
        second.names
    );
    assert_eq!(
        second.named_by(RECORDED_ABOVE_THE_LEDGER),
        vec![recorded.join(".cache").join("chromapm.env.json")],
        "the line names the record above the ledger's workspace"
    );
    assert!(
        retirement_of(
            &[Tree {
                path: recorded_tree,
                kind: TreeKind::Keyed(String::from(RECORDED_ABOVE_THE_LEDGER)),
            }],
            &second
        )
        .names
        .is_empty(),
        "a nightly the copy's own environment record names is not retired"
    );
    // What: a lock in a folder above a copy is not read, because the copy's own root holds the `.git` that ends the walk.
    // Why: the walk is bounded by the copy, so a record of another project above it can neither pin a nightly nor freeze the
    // retirement of every nightly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(root, 'chromapm.lock.json'), JSON.stringify({ tools: { rust: { version: ABOVE_THE_COPY } } })); assert(!pins.names.has(ABOVE_THE_COPY));
    // ```
    fs::write(
        root.path().join("chromapm.lock.json"),
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{ABOVE_THE_COPY}\"}}}}}}"),
    )
    .expect("a lock above the copy");
    let bounded: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
    assert!(
        !bounded.names.contains(ABOVE_THE_COPY),
        "the walk stops at the folder that holds the copy's `.git`: {:?}",
        bounded.names
    );
    // The first control: a ledger that names the copy's root, which `0.1.5-alpha.25` reads.
    let at_the_root: PathBuf = root.path().join("copy-at-root");
    fs::create_dir_all(at_the_root.join(".git")).expect("the third copy");
    fs::write(
        at_the_root.join("chromapm.lock.json"),
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{LOCKED_ABOVE_THE_LEDGER}\"}}}}}}"),
    )
    .expect("the third copy's lock");
    keyed_for(
        &base,
        "nightly-2026-11-72",
        &at_the_root,
        Some(&at_the_root.display().to_string()),
    );
    // The second control: a `rust-toolchain.toml` at the copy's root, which both releases read.
    let in_a_file: PathBuf = root.path().join("copy-in-a-file");
    let in_a_file_package: PathBuf = in_a_file.join("package").join("cat").join("name");
    fs::create_dir_all(&in_a_file_package).expect("the fourth copy's package folder");
    fs::write(in_a_file_package.join("Cargo.toml"), "").expect("the package's manifest");
    fs::create_dir_all(in_a_file.join(".git")).expect("the fourth copy's .git");
    fs::write(
        in_a_file.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n"),
    )
    .expect("the fourth copy's pin file");
    keyed_for(
        &base,
        "nightly-2026-11-73",
        &in_a_file_package,
        Some(&in_a_file_package.display().to_string()),
    );
    // The third control: a registered checkout with this repository's layout, whose root the pass reads as a checkout.
    let checkout: PathBuf = root.path().join("checkout");
    let checkout_package: PathBuf = checkout.join("package").join("cat").join("name");
    fs::create_dir_all(&checkout_package).expect("the checkout's package folder");
    fs::write(checkout_package.join("Cargo.toml"), "").expect("the package's manifest");
    fs::create_dir_all(checkout.join(".git")).expect("the checkout's .git");
    fs::write(
        checkout.join("chromapm.lock.json"),
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{FROM_ENVIRONMENT}\"}}}}}}"),
    )
    .expect("the checkout's lock");
    keyed_for(
        &base,
        "nightly-2026-11-74",
        &checkout_package,
        Some(&checkout_package.display().to_string()),
    );
    let controls: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &settings,
        Some(&base),
        &no_fallback(root.path()),
    );
    for name in [LOCKED_ABOVE_THE_LEDGER, FROM_FILE, FROM_ENVIRONMENT] {
        assert!(
            controls.names.contains(name),
            "the controls pin {name}, so the assertion above can see a pin: {:?}",
            controls.names
        );
    }
    // The fourth control: a copy whose lock names another nightly than the one its tree's folder does, so the pass still retires
    // the nightly nothing pins.
    let other: PathBuf = root.path().join("copy-other-lock");
    let other_package: PathBuf = other.join("package").join("cat").join("name");
    fs::create_dir_all(&other_package).expect("the fifth copy's package folder");
    fs::write(other_package.join("Cargo.toml"), "").expect("the package's manifest");
    fs::create_dir_all(other.join(".git")).expect("the fifth copy's .git");
    fs::write(
        other.join("chromapm.lock.json"),
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{ELSEWHERE_THAN_THE_TREE}\"}}}}}}"),
    )
    .expect("the fifth copy's lock");
    let unheld: PathBuf = keyed_for(
        &base,
        "nightly-2026-11-79",
        &other_package,
        Some(&other_package.display().to_string()),
    );
    let fifth: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
    assert_eq!(
        retirement_of(
            &[Tree {
                path: unheld,
                kind: TreeKind::Keyed(String::from("nightly-2026-11-79")),
            }],
            &fifth
        )
        .names,
        HashSet::from([String::from("nightly-2026-11-79")]),
        "a nightly no lock above the ledger names is retired: {:?}",
        fifth.names
    );
}

/// Medium 3 of the second-pass read of `0.1.5-alpha.25`:
/// `pins_in_workspaces_of` listed `<base>/toolchain`,
/// each toolchain folder and each shard folder with `directories_of`,
/// which answers an empty list for a folder it could not list,
/// so a ledger behind such a folder was never read and the pin of its workspace vanished with no line.
/// A nightly of a live workspace that nothing else pins was retired.
/// The direction the record already takes one folder down is that a folder the pass may not search may hide a pin file,
/// so the keeping direction wins.
#[test]
fn a_folder_of_the_base_that_cannot_be_listed_keeps_every_dated_nightly_and_the_line_names_it() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let settings: PathBuf = root.path().join("no-settings.toml");
    // What: a live workspace whose own `rust-toolchain.toml` names `FROM_FILE`, and its ledger behind a shard folder nothing can
    // list.
    // Why: the pin of that workspace is the file the unlistable folder hides, and the finding is that the pass retired a nightly
    // while it hid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hidden = join(root, 'hidden-workspace'); writeFileSync(join(hidden, 'rust-toolchain.toml'), `[toolchain]\nchannel = "${FROM_FILE}"\n`); const tree = keyedFor(base, 'nightly-2026-11-80', hidden, hidden);
    // ```
    let hidden: PathBuf = root.path().join("hidden-workspace");
    fs::create_dir_all(&hidden).expect("the workspace behind the unlistable folder");
    fs::write(
        hidden.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n"),
    )
    .expect("the workspace's pin file");
    let behind: PathBuf = keyed_for(
        &base,
        "nightly-2026-11-80",
        &hidden,
        Some(&hidden.display().to_string()),
    );
    let shard: PathBuf = behind.parent().expect("the shard folder").to_path_buf();
    // What: a second live workspace with a tree under a nightly nothing pins, in a shard the pass can list.
    // Why: it is the nightly the release retires, and the finding is that it went while the pass could not read the pin above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const victim = keyedFor(base, 'nightly-2026-11-81', join(root, 'victim-workspace'), join(root, 'victim-workspace'));
    // ```
    let victim_workspace: PathBuf = root.path().join("victim-workspace");
    fs::create_dir_all(victim_workspace.join("src")).expect("the second workspace");
    fs::write(victim_workspace.join("src").join("lib.rs"), "")
        .expect("a source in the second workspace");
    let victim: PathBuf = keyed_for(
        &base,
        "nightly-2026-11-81",
        &victim_workspace,
        Some(&victim_workspace.display().to_string()),
    );
    let victim_tree: Tree = Tree {
        path: victim,
        kind: TreeKind::Keyed(String::from("nightly-2026-11-81")),
    };
    // The control: with every folder of the base listable the two pins are read and the second nightly is retired.
    let readable: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
    assert!(readable.names.contains(FROM_FILE), "{:?}", readable.names);
    assert_eq!(
        retirement_of(std::slice::from_ref(&victim_tree), &readable).names,
        HashSet::from([String::from("nightly-2026-11-81")]),
        "the control retires a nightly nothing pins"
    );
    // What: the shard folder holding the first workspace's ledger is there and denies a listing of it.
    // Why: that is the state the finding is about, and only the file system's own absence may read as an empty answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(shard, 0o000);
    // ```
    let denied: (Pins, Vec<String>) = {
        fs::set_permissions(&shard, fs::Permissions::from_mode(0o000)).expect("mode");
        // What: whether this account lists the mode-000 shard anyway occupies this control.
        // Why: a run as root does, and the shard's ledger is then read instead of hidden (issue 7132).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (readdirSync(shard)) skipOrFail('this account may list a folder of mode 0o000...')
        // ```
        if fs::read_dir(&shard).is_ok() {
            fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).expect("mode");
            skip_or_fail(
                "this account may list a folder of mode 0o000, as a test run as root does, so the shard cannot be shown unlistable",
            );
        }
        let pins: Pins = pinned_by(&[], &settings, Some(&base), &no_fallback(root.path()));
        let retired: Vec<String> = retirement_of(std::slice::from_ref(&victim_tree), &pins)
            .names
            .into_iter()
            .collect();
        (pins, retired)
    };
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).expect("mode");
    assert!(
        denied.1.is_empty(),
        "no nightly is retired while a folder of the base could hide the pin file of its workspace: {:?}",
        denied.1
    );
    let why: String = denied
        .0
        .unread_reason()
        .expect("a folder of the base that could not be listed");
    assert!(
        why.contains(&shard.display().to_string()),
        "the line names the folder it could not list: {why}"
    );
    // The second control: a folder of the base that is not there is an empty answer, not a folder that could not be read, while
    // the base itself holds something that shows it is there.
    let without: PathBuf = root.path().join("base-without-toolchains");
    fs::create_dir_all(without.join("0a"))
        .expect("a base with a tree of the older layout and no keyed folders");
    let nothing: Pins = pinned_by(&[], &settings, Some(&without), &no_fallback(root.path()));
    assert!(
        nothing.files_not_read.is_empty(),
        "a folder that is not there is an empty answer: {:?}",
        nothing.files_not_read
    );
    // The third control: a base that exists and holds nothing is not an empty answer but the state a file system that is not
    // mounted leaves, so every dated nightly is kept for it and the line names the base
    // (Medium 1 of the second-pass read of `0.1.5-alpha.26`).
    let away: PathBuf = root.path().join("a-base-that-may-be-unmounted");
    fs::create_dir_all(&away).expect("an empty folder where the base would be mounted");
    let kept: Pins = pinned_by(&[], &settings, Some(&away), &no_fallback(root.path()));
    assert_eq!(kept.files_not_read.len(), 1, "{:?}", kept.files_not_read);
    assert!(
        kept.files_not_read[0].contains(&away.join("toolchain").display().to_string()),
        "the line names the folder of the base the pass could not read: {:?}",
        kept.files_not_read
    );
}

#[test]
fn a_members_own_lock_and_environment_record_pin_the_nightly_they_name() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    // What: a workspace whose members are `crates/*`, and in one member both records a build in that directory has: a
    // `chromapm.lock.json` and a `.cache/chromapm.env.json`.
    // Why: a registered checkout's root is read for four pin files and a member directory only for the two `rust-toolchain` names, so a
    // nightly a member's own record named was retired and its tree removed (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ws = join(root.path(), 'workspace'); mkdirSync(join(ws, 'crates', 'm'), { recursive: true }); writeFileSync(join(ws, 'Cargo.toml'), '[workspace]\nmembers = ["crates/*"]\n');
    // ```
    let workspace: PathBuf = root.path().join("workspace");
    let member: PathBuf = workspace.join("crates").join("m");
    fs::create_dir_all(member.join(".cache")).expect("the member");
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\n",
    )
    .expect("the manifest");
    fs::write(member.join("Cargo.toml"), "[package]\nname = \"m\"\n")
        .expect("the member's manifest");
    let lock: PathBuf = member.join("chromapm.lock.json");
    fs::write(
        &lock,
        format!("{{\"tools\":{{\"rust\":{{\"version\":\"{LOCKED}\"}}}}}}"),
    )
    .expect("the member's lock");
    let record: PathBuf = member.join(".cache").join("chromapm.env.json");
    fs::write(
        &record,
        format!("{{\"RUSTUP_TOOLCHAIN\":\"{FROM_ENVIRONMENT}\"}}"),
    )
    .expect("the member's environment record");
    keyed_for(
        &base,
        "nightly-2026-11-65",
        &workspace,
        Some(&workspace.display().to_string()),
    );
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    assert!(
        pins.names.contains(LOCKED),
        "a member's own lock names its nightly: {:?}",
        pins.names
    );
    assert_eq!(
        pins.named_by(LOCKED),
        vec![lock],
        "the line names the member's lock"
    );
    assert!(
        pins.names.contains(FROM_ENVIRONMENT),
        "a member's own environment record names its nightly: {:?}",
        pins.names
    );
    assert_eq!(
        pins.named_by(FROM_ENVIRONMENT),
        vec![record],
        "the line names the member's environment record"
    );
}

#[test]
fn a_registered_checkouts_member_directory_is_read_without_a_keyed_folder() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    // What: a registered checkout whose manifest lists `crates/m`, with the pin in the member's directory and no keyed folder anywhere.
    // Why: the member reading ran only for a workspace a keyed folder's ledger named, so a checkout built nowhere through this Cargo home
    // had its member's pin unread and its nightly retired (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checkout = join(root.path(), 'checkout'); mkdirSync(join(checkout, 'crates', 'm'), { recursive: true }); writeFileSync(join(checkout, 'Cargo.toml'), '[workspace]\nmembers = ["crates/m"]\n')
    // ```
    let checkout: PathBuf = root.path().join("checkout");
    let member: PathBuf = checkout.join("crates").join("m");
    fs::create_dir_all(&member).expect("the member");
    fs::write(
        checkout.join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/m\"]\n",
    )
    .expect("the manifest");
    fs::write(member.join("Cargo.toml"), "[package]\nname = \"m\"\n")
        .expect("the member's manifest");
    let pin: PathBuf = member.join("rust-toolchain.toml");
    fs::write(&pin, format!("[toolchain]\nchannel = \"{FROM_FILE}\"\n")).expect("the pin file");
    let pins: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        pins.names.contains(FROM_FILE),
        "a registered checkout's member directory is read: {:?}",
        pins.names
    );
    assert_eq!(
        pins.named_by(FROM_FILE),
        vec![pin],
        "the line names the member's pin file"
    );
    // The control: the same checkout, with the pin in a folder its manifest does not name.
    let outside: PathBuf = checkout.join("vendor").join("x");
    fs::create_dir_all(&outside).expect("the folder outside the members");
    fs::write(
        outside.join("rust-toolchain.toml"),
        format!("[toolchain]\nchannel = \"{OUTSIDE_THE_MEMBERS}\"\n"),
    )
    .expect("the pin file outside the members");
    let second: Pins = pinned_by(
        &[checkout],
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        !second.names.contains(OUTSIDE_THE_MEMBERS),
        "a folder the manifest does not name is not read: {:?}",
        second.names
    );
}

//region The three pin-side call sites, each held by a control that reddens when the reading goes back to `missing`

/// The call site in `pins_in` that reads a checkout whose folder is not confirmed gone as files the pass could not read.
/// A revert to reading its pin files straight away reads every one of them as absent,
/// and the nightly they name is retired.
#[test]
fn a_checkout_that_is_not_confirmed_gone_keeps_every_dated_nightly_with_a_line_that_names_it() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let empty: PathBuf = root.path().join("a-file-system-that-is-away");
    fs::create_dir_all(&empty).expect("an empty folder");
    let hidden: PathBuf = empty.join("a-checkout");
    let pins: Pins = pinned_by(
        std::slice::from_ref(&hidden),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    let why: String = pins
        .unread_reason()
        .expect("a checkout that cannot be shown to be gone keeps every dated nightly");
    assert!(
        why.contains(&hidden.display().to_string()),
        "the line names the folder the pass could not read: {why}"
    );
    assert!(
        why.contains("the folder of this checkout is not confirmed gone"),
        "the reading is the checkout's own, not each pin file's inside it: {why}"
    );
}

/// The call site in `pin_file_text` that answers a pin file which is not there inside a folder the pass could not qualify.
/// A revert to `Absent` reads `rust-toolchain.toml` of a workspace on a file system that is not mounted as a file that pins
/// nothing.
#[test]
fn a_pin_file_that_is_not_confirmed_gone_is_a_file_that_could_not_be_read() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let empty: PathBuf = root.path().join("a-file-system-that-is-away");
    fs::create_dir_all(&empty).expect("an empty folder");
    let lock: PathBuf = empty.join("chromapm.lock.json");
    match super::pins::pin_file_text(&lock, &mut super::pins::PinScan::new()) {
        super::pins::PinText::NotRead(why) => assert!(
            why.contains(&empty.display().to_string()),
            "the answer names the folder that may be away: {why}"
        ),
        super::pins::PinText::Absent => panic!(
            "a pin file inside a folder that may be the mount point of a file system that is not mounted is not a file that pins nothing"
        ),
        super::pins::PinText::Text(text) => panic!("a file that is not there was read: {text}"),
    }
}

/// The guard in `pins_in_workspaces_of` that keeps every dated nightly while the build base may be a file system that is not
/// mounted.
/// A revert to asking a register of mounts froze nothing on this account,
/// because a ZFS dataset mounts by its own property and `/etc/fstab` names no row for it,
/// so the nightly a ledger-named workspace pins was retired.
/// Medium 1 of the second-pass read of `0.1.5-alpha.27`:
/// the build base's dataset is not mounted and something has recreated the folder the ledgers live in,
/// so the question about that folder answers `Present` and the guard that asks it is silent.
/// The record is what tells the pass the base is a mount point nothing is mounted at now,
/// and this is the one state where only the question about the base itself can read it:
/// the record cannot be read either,
/// so the folder the ledgers live in is answered by no reading at all.
#[test]
fn a_build_base_whose_record_could_not_be_read_keeps_every_dated_nightly() {
    let root = scratch();
    let base: PathBuf = root.path().join("a-build-base");
    fs::create_dir_all(base.join("toolchain"))
        .expect("what a build wrote into the bare mount point");
    crate::lean_mounts::install(crate::lean_mounts::MountTable::from_parts(
        crate::lean_test_support::named(&[]),
        crate::lean_test_support::named(&[]),
        crate::lean_mounts::DeclaredMounts::NotRead(String::from(
            "lean-mount-points: Permission denied (os error 13)",
        )),
    ));
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    let why: String = pins
        .unread_reason()
        .expect("a base whose record could not be read keeps every dated nightly");
    assert!(
        why.contains(&base.display().to_string()),
        "the line names the base the pass asked about rather than only the folder the ledgers live in: {why}"
    );
    assert!(
        why.contains("the record of the mount points an earlier pass saw could not be read"),
        "the line says which reading left the base open: {why}"
    );
}

/// The control of the guard above:
/// the same base,
/// mounted now.
/// A machine whose base is mounted and in use retires what nothing pins,
/// and the pass adds no line about the base.
#[test]
fn a_build_base_a_file_system_is_mounted_at_is_judged_as_before() {
    let root = scratch();
    let base: PathBuf = root.path().join("a-build-base");
    fs::create_dir_all(base.join("toolchain")).expect("what a build writes into a mounted base");
    crate::lean_mounts::install(crate::lean_mounts::MountTable::from_parts(
        crate::lean_test_support::named(&[&base]),
        crate::lean_test_support::named(&[]),
        crate::lean_test_support::named(&[&base]),
    ));
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    assert_eq!(
        pins.unread_reason(),
        None,
        "a mounted base is not a file system that is not mounted"
    );
}

#[test]
fn a_build_base_that_is_not_confirmed_gone_keeps_every_dated_nightly() {
    crate::lean_mounts::install(crate::lean_test_support::no_mount_named());
    let root = scratch();
    let base: PathBuf = root.path().join("a-build-base");
    fs::create_dir_all(&base).expect("an empty folder where the base would be mounted");
    let pins: Pins = pinned_by(
        &[],
        &root.path().join("no-settings.toml"),
        Some(&base),
        &no_fallback(root.path()),
    );
    let why: String = pins
        .unread_reason()
        .expect("a base that may be a file system that is not mounted keeps every dated nightly");
    assert!(
        why.contains(&base.join("toolchain").display().to_string()),
        "the line names the folder of the base the pass could not read: {why}"
    );
}

//endregion

//region The toolchain lock's one name and the environment record's one name

/// The nightly a checkout's lock names.
const LOCKED_BY_THE_LOCK: &str = "nightly-2026-11-81";

/// The nightly a checkout's environment record names.
const NAMED_BY_THE_RECORD: &str = "nightly-2026-11-83";

/// The nightly no pin file of a control names,
/// so a control can show it is retired once nothing may keep it.
const PINNED_BY_NOTHING: &str = "nightly-2026-11-85";

/// An unrelated JSON file that must not pin a compiler.
const A_NAME_NOTHING_WRITES: &str = "other.lock.json";

/// An unrelated cache file that must not pin a compiler.
const A_RECORD_NAME_NOTHING_WRITES: &str = "other.env.json";

/// What:
/// `fn lock_text_naming(nightly: &str) -> String` is the text of a toolchain lock that pins one nightly.
/// Why:
/// Every control here writes the same shape and only the name it pins differs,
/// so one function keeps the shape from drifting between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockTextNaming = (nightly: string): string => JSON.stringify({ tools: { rust: { version: nightly } } });
/// ```
fn lock_text_naming(nightly: &str) -> String {
    return format!("{{\"tools\":{{\"rust\":{{\"version\":\"{nightly}\"}}}}}}");
}

/// What:
/// `fn record_text_naming(nightly: &str) -> String` is the text of a generated environment record that names one nightly.
/// Why:
/// The record is read as JSON with one key,
/// so one function writes the shape every control here needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTextNaming = (nightly: string): string => JSON.stringify({ RUSTUP_TOOLCHAIN: nightly });
/// ```
fn record_text_naming(nightly: &str) -> String {
    return format!("{{\"RUSTUP_TOOLCHAIN\":\"{nightly}\"}}");
}

/// What:
/// `a_nightly_a_checkouts_environment_record_names_is_kept` is the control for the environment record.
/// Why:
/// The generated record is `.cache/chromapm.env.json`,
/// and a checkout the install wrote it for names the one toolchain it builds with there and nowhere else,
/// so a pass that did not read it retired that toolchain and removed the trees built under it.
#[test]
fn a_nightly_a_checkouts_environment_record_names_is_kept() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let kept: PathBuf = toolchain(root.path(), NAMED_BY_THE_RECORD, 30 * DAY);
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".cache")).expect("cache");
    let record: PathBuf = checkout.join(".cache").join(TOOLCHAIN_ENVIRONMENT_NAME);
    fs::write(&record, record_text_naming(NAMED_BY_THE_RECORD)).expect("the record");
    let pins: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(pins.names.contains(NAMED_BY_THE_RECORD), "{:?}", pins.names);
    assert_eq!(pins.named_by(NAMED_BY_THE_RECORD), vec![record]);
    let names: Vec<&str> = pins.names.iter().map(String::as_str).collect();
    let (verdicts, asked) = retire(root.path(), &names);
    assert!(asked.is_empty(), "{verdicts:?}");
    assert!(kept.exists());
}

/// What:
/// `a_record_under_a_name_nothing_writes_keeps_no_nightly` is the control that the record has one name.
/// Why:
/// A record with a different file name is not a pin,
/// and the `.cache` folder holds records of other tools beside this one,
/// so reading a second name would keep a toolchain on the strength of a file no install of this tool made.
#[test]
fn a_record_under_a_name_nothing_writes_keeps_no_nightly() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".cache")).expect("cache");
    let leftover: PathBuf = checkout.join(".cache").join(A_RECORD_NAME_NOTHING_WRITES);
    fs::write(&leftover, record_text_naming(NAMED_BY_THE_RECORD)).expect("the leftover record");
    let pins: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        !pins.names.contains(NAMED_BY_THE_RECORD),
        "a file of another name names no toolchain: {:?}",
        pins.names
    );
    assert!(
        !pins
            .files_not_read
            .iter()
            .any(|line| return line.contains(&leftover.display().to_string())),
        "a name nothing writes is not read at all, so no line names it: {:?}",
        pins.files_not_read
    );
    // The control: the record's own name pins the nightly, and the same text under the other name does not, so the absence
    // above is about the name and not about the text or the folder.
    fs::write(
        checkout.join(".cache").join(TOOLCHAIN_ENVIRONMENT_NAME),
        record_text_naming(NAMED_BY_THE_RECORD),
    )
    .expect("the record under the name the installer writes");
    let named: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        named.names.contains(NAMED_BY_THE_RECORD),
        "{:?}",
        named.names
    );
    let toolchains: PathBuf = root.path().join("installed");
    fs::create_dir_all(&toolchains).expect("toolchains");
    let retired: PathBuf = toolchain(&toolchains, NAMED_BY_THE_RECORD, 30 * DAY);
    let (verdicts, asked) = retire_with(&toolchains, &pins);
    assert!(
        matches!(verdicts[0].1, ToolchainVerdict::Retired { .. }),
        "{verdicts:?}"
    );
    assert_eq!(asked, vec![format!("{NAMED_BY_THE_RECORD}-{TRIPLE}")]);
    assert!(!retired.exists());
}

/// What:
/// `a_lock_under_a_name_nothing_writes_keeps_no_nightly` is the control that the lock has one name.
/// Why:
/// The nightly is installed and the leftover file names it,
/// so a pass that read a second name would keep it and say the file pinned it:
/// the retirement below can only answer the way it does because the name is not read.
#[test]
fn a_lock_under_a_name_nothing_writes_keeps_no_nightly() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    let leftover = checkout.join(A_NAME_NOTHING_WRITES);
    fs::write(&leftover, lock_text_naming(LOCKED_BY_THE_LOCK)).expect("the unrelated lock");
    let pins: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        !pins.names.contains(LOCKED_BY_THE_LOCK),
        "a file of another name pins no toolchain: {:?}",
        pins.names
    );
    assert!(
        !pins
            .files_not_read
            .iter()
            .any(|line| return line.contains(&leftover.display().to_string())),
        "a name nothing writes is not read at all, so no line names it: {:?}",
        pins.files_not_read
    );
    // The control: the lock's own name keeps the nightly the same text names, so the absence above is about the name.
    fs::write(
        checkout.join(TOOLCHAIN_LOCK_NAME),
        lock_text_naming(LOCKED_BY_THE_LOCK),
    )
    .expect("the lock under the name the installer writes");
    let named: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    assert!(
        named.names.contains(LOCKED_BY_THE_LOCK),
        "{:?}",
        named.names
    );
    let toolchains: PathBuf = root.path().join("installed");
    fs::create_dir_all(&toolchains).expect("toolchains");
    let retired: PathBuf = toolchain(&toolchains, LOCKED_BY_THE_LOCK, 30 * DAY);
    let (verdicts, asked) = retire_with(&toolchains, &pins);
    assert!(
        matches!(verdicts[0].1, ToolchainVerdict::Retired { .. }),
        "{verdicts:?}"
    );
    assert_eq!(asked, vec![format!("{LOCKED_BY_THE_LOCK}-{TRIPLE}")]);
    assert!(!retired.exists());
}

/// What:
/// `a_lock_this_pass_cannot_read_keeps_every_dated_nightly` is the control that a lock nothing could read keeps what it may name.
/// Why:
/// A lock that is there and denies the read may name any dated nightly,
/// and the installed toolchain a control keeps here is one no file names,
/// so the keep can only be the unreadable lock's.
#[test]
fn a_lock_this_pass_cannot_read_keeps_every_dated_nightly() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    let lock: PathBuf = checkout.join(TOOLCHAIN_LOCK_NAME);
    fs::write(&lock, lock_text_naming(LOCKED_BY_THE_LOCK)).expect("the lock");
    // What: `from_mode(0o000)` is a permission set with no bit for anybody, so a read of the file fails with `EACCES`.
    // Why: a real failing read is the state a person meets, and no failpoint stands in for it here.
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o000)).expect("deny the read");
    // What: whether this account reads the mode-000 lock anyway occupies this control.
    // Why: a run as root does, and the lock is then read instead of refused (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(lock)) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if fs::read(&lock).is_ok() {
        fs::set_permissions(&lock, fs::Permissions::from_mode(0o600)).expect("allow the read again");
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so the lock cannot be shown unreadable",
        );
    }
    let pins: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    fs::set_permissions(&lock, fs::Permissions::from_mode(0o600)).expect("allow the read again");
    let why: String = pins
        .unread_reason()
        .expect("a lock nothing could read keeps every dated nightly");
    assert!(
        why.contains(&lock.display().to_string()),
        "the line names the file: {why}"
    );
    let toolchains: PathBuf = root.path().join("installed");
    fs::create_dir_all(&toolchains).expect("toolchains");
    let kept: PathBuf = toolchain(&toolchains, PINNED_BY_NOTHING, 30 * DAY);
    let (verdicts, asked) = retire_with(&toolchains, &pins);
    assert!(
        matches!(&verdicts[0].1, ToolchainVerdict::Keep(reason) if reason.contains(TOOLCHAIN_LOCK_NAME)),
        "the toolchain is kept and the reason names the lock: {verdicts:?}"
    );
    assert!(asked.is_empty(), "{asked:?}");
    assert!(kept.exists(), "nothing removed it");
    // The control: the same nightly with a readable lock that names another one is retired,
    // so the keep above is about the unreadable file and not about the shape of the fixture.
    let control_root = scratch();
    let control_checkout: PathBuf = control_root.path().join("checkout");
    fs::create_dir_all(&control_checkout).expect("checkout");
    fs::write(
        control_checkout.join(TOOLCHAIN_LOCK_NAME),
        lock_text_naming(LOCKED_BY_THE_LOCK),
    )
    .expect("the lock");
    let read: Pins = pinned_by(
        std::slice::from_ref(&control_checkout),
        &control_root.path().join("no-settings.toml"),
        None,
        &no_fallback(control_root.path()),
    );
    let control_toolchains: PathBuf = control_root.path().join("installed");
    fs::create_dir_all(&control_toolchains).expect("toolchains");
    let retired: PathBuf = toolchain(&control_toolchains, PINNED_BY_NOTHING, 30 * DAY);
    let (control_verdicts, control_asked) = retire_with(&control_toolchains, &read);
    assert!(
        matches!(control_verdicts[0].1, ToolchainVerdict::Retired { .. }),
        "{control_verdicts:?}"
    );
    assert_eq!(control_asked, vec![format!("{PINNED_BY_NOTHING}-{TRIPLE}")]);
    assert!(!retired.exists());
}

/// What:
/// `an_environment_record_this_pass_cannot_read_keeps_every_dated_nightly` is the control that an unreadable record keeps what it may
/// name.
/// Why:
/// A record whose write stopped inside its value is the state a half-written record leaves,
/// and it is there and unreadable rather than absent:
/// the record may name any dated nightly,
/// so every one is kept and the line names the file.
#[test]
fn an_environment_record_this_pass_cannot_read_keeps_every_dated_nightly() {
    // This test's own state directory, so the records the pass reads are its fixtures, never this account's.
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".cache")).expect("cache");
    let record: PathBuf = checkout.join(".cache").join(TOOLCHAIN_ENVIRONMENT_NAME);
    // What: the text stops inside the record's only value, so it is not the JSON a record is read as.
    // Why: a cut record is a state a write leaves, and it is unreadable in a way no permission can produce.
    fs::write(&record, "{\"RUSTUP_TOOLCHAIN\":").expect("a record cut inside its value");
    let pins: Pins = pinned_by(
        std::slice::from_ref(&checkout),
        &root.path().join("no-settings.toml"),
        None,
        &no_fallback(root.path()),
    );
    let why: String = pins
        .unread_reason()
        .expect("a record nothing could read keeps every dated nightly");
    assert!(
        why.contains(&record.display().to_string()),
        "the line names the file: {why}"
    );
    let toolchains: PathBuf = root.path().join("installed");
    fs::create_dir_all(&toolchains).expect("toolchains");
    let kept: PathBuf = toolchain(&toolchains, PINNED_BY_NOTHING, 30 * DAY);
    let (verdicts, asked) = retire_with(&toolchains, &pins);
    assert!(
        matches!(&verdicts[0].1, ToolchainVerdict::Keep(reason) if reason.contains(TOOLCHAIN_ENVIRONMENT_NAME)),
        "the toolchain is kept and the reason names the record: {verdicts:?}"
    );
    assert!(asked.is_empty(), "{asked:?}");
    assert!(kept.exists(), "nothing removed it");
}

/// A pin scan cut by the deadline keeps every dated nightly and retires no tree under one.
/// The complete scan of the same fixture is the control that the nightly would otherwise go.
#[test]
fn pins_cut_by_the_deadline_keep_every_dated_nightly_and_retire_no_tree() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    fs::write(
        checkout.join(TOOLCHAIN_LOCK_NAME),
        lock_text_naming(LOCKED_BY_THE_LOCK),
    )
    .expect("the lock");
    let settings: PathBuf = root.path().join("no-settings.toml");
    let fallback: PathBuf = no_fallback(root.path());
    let (cut, _): (Pins, Vec<String>) = crate::lean_rustup_toolchains::pins_and_blocked_folders(
        std::slice::from_ref(&checkout),
        &settings,
        None,
        &fallback,
        Some(&Deadline::after(Duration::from_secs(0))),
    );
    let why: String = cut
        .unread_reason()
        .expect("a deadline cut keeps every dated nightly");
    assert!(why.contains("deadline passed"), "{why}");
    let keyed_tree: Tree = Tree {
        path: root.path().join("tree"),
        kind: TreeKind::Keyed(String::from(PINNED_BY_NOTHING)),
    };
    assert!(
        retirement_of(std::slice::from_ref(&keyed_tree), &cut)
            .names
            .is_empty(),
        "a tree under a nightly the cut scan could not rule out is not retired"
    );
    let toolchains: PathBuf = root.path().join("installed");
    fs::create_dir_all(&toolchains).expect("toolchains");
    let kept: PathBuf = toolchain(&toolchains, PINNED_BY_NOTHING, 30 * DAY);
    let (verdicts, asked) = retire_with(&toolchains, &cut);
    assert!(
        matches!(&verdicts[0].1, ToolchainVerdict::Keep(reason) if reason.contains("deadline passed")),
        "{verdicts:?}"
    );
    assert!(asked.is_empty(), "{asked:?}");
    assert!(kept.exists(), "a deadline cut removed a nightly");
    let (whole, _): (Pins, Vec<String>) = crate::lean_rustup_toolchains::pins_and_blocked_folders(
        &[checkout],
        &settings,
        None,
        &fallback,
        Some(&Deadline::after(Duration::from_secs(60))),
    );
    assert_eq!(whole.unread_reason(), None, "{:?}", whole.files_not_read);
    assert!(
        retirement_of(std::slice::from_ref(&keyed_tree), &whole)
            .names
            .contains(PINNED_BY_NOTHING)
    );
    let (control_verdicts, control_asked) = retire_with(&toolchains, &whole);
    assert!(
        matches!(&control_verdicts[0].1, ToolchainVerdict::Retired { .. }),
        "{control_verdicts:?}"
    );
    assert_eq!(control_asked, vec![format!("{PINNED_BY_NOTHING}-{TRIPLE}")]);
}

/// A pin scan whose deadline passes after it read the checkout's lock stops before the later environment record.
/// The same fixture with no cut reads both and names the environment record's nightly.
#[test]
fn a_pin_scan_cut_after_some_reads_does_not_read_the_later_pin_file() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".cache")).expect("cache");
    let lock: PathBuf = checkout.join(TOOLCHAIN_LOCK_NAME);
    fs::write(&lock, "{").expect("malformed lock");
    let environment_file: PathBuf = checkout.join(".cache").join(TOOLCHAIN_ENVIRONMENT_NAME);
    fs::write(
        &environment_file,
        format!(
            "{{\"{}\":\"{FROM_ENVIRONMENT}\"}}",
            crate::lean_rustup_toolchains::TOOLCHAIN_VARIABLE
        ),
    )
    .expect("environment record");
    let settings: PathBuf = root.path().join("no-settings.toml");
    let fallback: PathBuf = no_fallback(root.path());
    let (whole, _): (Pins, Vec<String>) = crate::lean_rustup_toolchains::pins_and_blocked_folders(
        std::slice::from_ref(&checkout),
        &settings,
        None,
        &fallback,
        Some(&Deadline::after(Duration::from_secs(60))),
    );
    assert!(
        whole.names.contains(FROM_ENVIRONMENT),
        "the control reads the environment record: {:?}",
        whole.files_not_read
    );
    // The first three checks pass: the checkout loop, `pins_in`, and the lock read. The fourth, before the environment record, cuts.
    super::pins::arm_pin_scan_deadline_after_checks(3);
    let (cut, _): (Pins, Vec<String>) = crate::lean_rustup_toolchains::pins_and_blocked_folders(
        std::slice::from_ref(&checkout),
        &settings,
        None,
        &fallback,
        Some(&Deadline::after(Duration::from_secs(60))),
    );
    super::pins::disarm_pin_scan_deadline();
    let why: String = cut
        .unread_reason()
        .expect("a scan cut midway keeps every dated nightly");
    assert!(why.contains("deadline passed"), "{why}");
    assert!(
        cut.files_not_read
            .iter()
            .any(|line| return line.contains(&lock.display().to_string())),
        "the lock read before the cut stays recorded: {:?}",
        cut.files_not_read
    );
    assert!(
        !cut.names.contains(FROM_ENVIRONMENT),
        "the environment record after the cut was not read: {:?}",
        cut.names
    );
}

//endregion
