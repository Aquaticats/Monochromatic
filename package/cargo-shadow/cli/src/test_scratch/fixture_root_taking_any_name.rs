//! What:
//! Whether a control's fixture root takes a name that is not valid UTF-8,
//! and the re-execution that puts the control on a tmpfs where the root refuses such a name.
//! Why:
//! `journal::journal_tests::a_manifest_path_that_is_not_utf8_is_recovered_exactly` makes a directory whose name is not UTF-8,
//! and a file system may refuse that name:
//! the dataset behind this crate's build folder does,
//! under `utf8only=on`,
//! answering `EILSEQ`,
//! and the tests make their fixtures in `test-scratch` beside the test executable (`src/test_scratch.rs`),
//! which is on that dataset (issue 6550).
//! A tmpfs takes any name,
//! so this file asks the fixture root whether it already takes the name,
//! and only where it does not starts the same test binary again for the same test
//! inside a user and mount namespace of its own,
//! with a tmpfs mounted at the fixture root
//! (`in_a_private_mount_namespace.rs` owns that re-execution,
//! which the control of a bind mount below a claimed tree uses too).
//! That mount lives only inside the namespace:
//! no other namespace sees it,
//! nothing on the host is mounted,
//! and the fixture root stays the run's own rather than `/tmp` or `/dev/shm`,
//! whose backing device and quota this suite does not choose.
//! The Git wrapper (`package/git-policy/cli/src/native/testing/fixture_root_taking_any_name.rs`)
//! and the forbidden-strings scanner (`package/forbidden-strings/cli/tests/support/fixture_root_taking_any_name.rs`)
//! answered the same refusal this way,
//! for issues 6448 and 6491;
//! this is the shadow's own copy,
//! because this crate depends on neither.
//! Gotcha:
//! Where the root refuses the name and this host lets no unprivileged user namespace either,
//! the control panics with this package's own line for a test that did not run
//! (`cargo-shadow tests: not run [<name>]: ...`,
//! which the `test` task reads),
//! so no run counts it as one that passed.

/// What:
/// `this_process_is_the_inner_half` and `start_the_same_test_inside_a_namespace` are the re-execution this file needs
/// and the questions around it,
/// which `in_a_private_mount_namespace.rs` owns.
/// Why:
/// The control of a bind mount below a claimed tree needs the same re-execution,
/// so it stands in one file and each control differs only in what it mounts and why.
use super::in_a_private_mount_namespace::{
    start_the_same_test_inside_a_namespace,
    this_process_is_the_inner_half,
};
/// What:
/// `CStr` is borrowed C text:
/// bytes that end with one zero byte,
/// which the kernel reads.
/// The siblings a reader might expect are `CString` (the owned one) and `&str` (text with no trailing zero).
/// Why:
/// The mount takes its options as this type,
/// and this file gives it none.
use std::ffi::CStr;
/// What:
/// `OsStrExt` adds `OsStr::from_bytes`,
/// which makes a name out of raw bytes.
/// The sibling a reader might expect is `OsString::from`,
/// which takes text and so could not name this probe.
/// Why:
/// The probe's last byte starts no character,
/// so the name cannot come from a string literal alone.
use std::os::unix::ffi::OsStrExt as _;
/// What:
/// `Path` is a borrowed file-system path and `PathBuf` an owned one.
/// Why:
/// The fixture root is lent to this file,
/// and the probe path it makes is owned here and taken away again.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The variable the outer half sets for the child it starts,
/// so the re-executed test knows which half of itself it is.
/// Why:
/// One name serves this control,
/// because the child is started with `--exact` for exactly one test,
/// so no other test of the same binary ever reads it,
/// and the kernel's own user-id mapping is asked too before anything is mounted.
const INSIDE_VARIABLE: &str = "CARGO_SHADOW_FIXTURE_ROOT_ANY_NAME";

/// What:
/// The phrase this file gives the re-execution as the reason a namespace is needed,
/// which its failure lines and its own line carry.
/// Why:
/// The reason is the file system refusing a name,
/// and the reader of a log needs to know what the mount was for.
const WHY: &str =
    "a tmpfs at the fixture root, because the file system there refuses a name that is not UTF-8";

/// What:
/// Whether the caller may go on to make a fixture under `root` whose name is not UTF-8,
/// starting the same test inside a namespace of its own and mounting a tmpfs at `root` when it may not.
/// `false` means this run is the outer half and the inner one has already run and passed.
/// Why:
/// `false` is returned only once the inner half passed,
/// because a control that passed without running would claim coverage it does not have;
/// a host with no unprivileged user namespace panics here with this package's line for a test that did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inAFixtureRootTakingAnyName(root: string): boolean;
/// ```
pub(crate) fn in_a_fixture_root_taking_any_name(root: &Path) -> bool {
    // What: this process is the half the outer one started, inside a namespace of its own.
    // Why: only there may a tmpfs be mounted, and only there does this file mount one.
    if this_process_is_the_inner_half(INSIDE_VARIABLE) {
        mount_a_tmpfs(root);
        // What: `assert!` stops the run unless its condition holds.
        // Why: a tmpfs that refused the name too would let the control fail later for a reason that reads as a tool defect.
        assert!(
            a_name_that_is_not_utf8_can_be_made(root),
            "the control mounted a tmpfs at {} because the file system there refused a name that is not UTF-8, and the \
             tmpfs refused it too",
            root.display()
        );
        // What: `true` is the answer "make the fixture here".
        // Why: inside the namespace the root takes the name now.
        return true;
    }
    if a_name_that_is_not_utf8_can_be_made(root) {
        return true;
    }
    start_the_same_test_inside_a_namespace(INSIDE_VARIABLE, WHY);
    // What: `false` is the answer "the inner half ran this control".
    // Why: this half must not make the fixture too, or the control would run twice.
    return false;
}

/// What:
/// The name written and removed again to learn whether a root takes a name that is not UTF-8:
/// `odd-name-<this process>-` followed by a byte that starts no character.
/// Why:
/// The scratch root is shared by every test of this binary,
/// so a fixed name could be a file another run made;
/// the process number makes the probe this run's,
/// and its last byte is still the byte string this host's `utf8only` dataset refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probeName(): Uint8Array { return concat(utf8(`odd-name-${process.pid}-`), Uint8Array.of(0xff)); }
/// ```
fn probe_name() -> Vec<u8> {
    // What: `format!(...).into_bytes()` builds the text of the name and takes the bytes behind it.
    // Why: the byte appended next is not text, so the name cannot stay a `String`.
    let mut name: Vec<u8> = format!("odd-name-{}-", std::process::id()).into_bytes();
    // What: `push` appends one byte, `0xFF`, which starts no UTF-8 character.
    // Why: this is the byte the file system refuses, and the one the control's own directory name holds.
    name.push(0xFF);
    return name;
}

/// What:
/// Whether a file whose name is not valid UTF-8 can be made in `root`,
/// which the probe removes again so the fixture root is left as it was found.
/// Why:
/// A refusal other than `EILSEQ` is not the file system declining this name:
/// it is a fixture root this control cannot use,
/// and it is stated rather than read as "this root takes the name".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNameThatIsNotUtf8CanBeMade(root: string): boolean;
/// ```
fn a_name_that_is_not_utf8_can_be_made(root: &Path) -> bool {
    // What: `join` appends the probe's bytes to the root, and `OsStr::from_bytes` builds a name from them.
    // Why: the probe path is the only place a name that is not text is made here.
    let probe: PathBuf = root.join(std::ffi::OsStr::from_bytes(probe_name().as_slice()));
    // What: `File::create_new` is the kernel's `O_CREAT | O_EXCL`: it makes the file and fails instead of truncating
    //  one that is already there.
    // Why: a probe left behind by a run that had this very process number must fail this control,
    //  never be overwritten and then removed as though this run had made it.
    let made: std::io::Result<std::fs::File> = std::fs::File::create_new(probe.as_path());
    match made {
        // What: `Ok(_made)` is the success variant of `Result`, its file dropped at the end of the arm.
        // Why: the name was made, which is the answer; the probe is taken away before the answer goes out.
        Ok(_made) => {
            std::fs::remove_file(probe.as_path()).expect("the probe name is taken away again");
            return true;
        }
        // What: `Err(error)` is the failure variant, `raw_os_error` the kernel's own number behind it, and
        //  `Errno::ILSEQ` the number the kernel gives a byte string the file system's name encoding refuses.
        // Why: that refusal is the one this whole file is about, told apart from a root this control cannot use.
        Err(error) if error.raw_os_error() == Some(rustix::io::Errno::ILSEQ.raw_os_error()) => {
            return false;
        }
        Err(error) => panic!(
            "the fixture root {} was asked whether it takes a name that is not UTF-8, with the probe {}: {error}",
            root.display(),
            probe.display()
        ),
    }
}

/// What:
/// Mount one tmpfs at `root`,
/// with the options the kernel gives a tmpfs nobody sized:
/// `rw`,
/// the size the file system gives it,
/// and the mode the kernel gives a tmpfs root.
/// Why:
/// It is called only inside the namespace a control was re-executed in,
/// where this process is root and may mount,
/// and the mount lives in that namespace alone;
/// a fixture that holds one directory,
/// one manifest and one journal needs no size of its own.
/// Gotcha:
/// `None::<&CStr>` is the mount's options argument:
/// the kernel reads that argument as C text,
/// and this mount asks for the default options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountATmpfs(root: string): void; // throws when the mount is refused
/// ```
fn mount_a_tmpfs(root: &Path) {
    // What: `rustix::mount::mount` is the kernel's `mount`: the file-system type, the folder it goes on, the same type
    //  again, its flags, and its options.
    // Why: it is the safe wrapper this crate already depends on, so no raw pointer is written here.
    let mounted: Result<(), rustix::io::Errno> = rustix::mount::mount(
        "tmpfs",
        root,
        "tmpfs",
        rustix::mount::MountFlags::empty(),
        None::<&CStr>,
    );
    assert!(
        mounted.is_ok(),
        "a tmpfs is mounted at the fixture root {}: {:?}",
        root.display(),
        mounted.err()
    );
}
