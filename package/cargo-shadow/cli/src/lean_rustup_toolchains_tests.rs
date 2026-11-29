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
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
    },
    time::Duration,
};

use crate::lean_identity::Deadline;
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
use crate::test_scratch::scratch;

/// The grace period of these tests.
const GRACE: i64 = 5 * DAY;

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
    return pinned_by(&[directory], &root.join("no-settings.toml"));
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
    // Why: `package/mpm-shadow/cli` refuses to uninstall a name this function accepts and removes every other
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
                Some(name.get(..18).expect("a dated name is long enough").to_string()),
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
    let second: Pins = pinned_by(&[unrelated], &root.path().join("no-settings"));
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
    let root = scratch();
    let kept: PathBuf = toolchain(root.path(), "nightly-2026-11-01", 30 * DAY);
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(&checkout).expect("checkout");
    fs::write(
        checkout.join("toolchain.lock.json"),
        "{\"tools\":{\"rust\":{\"version\":\"nightly-2026-11-01\"}}}",
    )
    .expect("lock");
    let pinned: Pins = pinned_by(&[checkout], &root.path().join("no-settings.toml"));
    assert!(pinned.names.contains("nightly-2026-11-01"));
    let names: Vec<&str> = pinned.names.iter().map(String::as_str).collect();
    let (verdicts, asked) = retire(root.path(), &names);
    assert!(asked.is_empty(), "{verdicts:?}");
    assert!(kept.exists());
}

#[test]
fn a_nightly_only_a_checkouts_environment_file_names_is_kept_and_so_are_rustups_default_and_overrides()
 {
    let root = scratch();
    let checkout: PathBuf = root.path().join("checkout");
    fs::create_dir_all(checkout.join(".cache")).expect("cache");
    fs::write(
        checkout.join(".cache").join("toolchain.env.json"),
        "{\"RUSTUP_TOOLCHAIN\":\"nightly-2026-10-31\"}",
    )
    .expect("environment file");
    let settings: PathBuf = root.path().join("settings.toml");
    fs::write(&settings, "default_toolchain = \"nightly-2026-10-12\"\n\n[overrides]\n\"/some/dir\" = \"nightly-2026-10-13\"\n").expect("settings");
    let pinned: Pins = pinned_by(&[checkout], &settings);
    for name in [
        "nightly-2026-10-31",
        "nightly-2026-10-12",
        "nightly-2026-10-13",
    ] {
        assert!(pinned.names.contains(name), "{name}");
    }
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
    let program: PathBuf = used.join("bin").join("fake-rustc");
    fs::copy("/usr/bin/sleep", &program).expect("copy a program in");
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
    let _holder: Sleeper = Sleeper {
        child,
    };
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
    let root = scratch();
    let forms: [(&str, &str, &str); 6] = [
        (
            "legacy-one-line",
            "rust-toolchain",
            "nightly-2026-11-04\n",
        ),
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
        let pins: Pins = pinned_by(&[directory], &root.path().join("no-settings.toml"));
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
