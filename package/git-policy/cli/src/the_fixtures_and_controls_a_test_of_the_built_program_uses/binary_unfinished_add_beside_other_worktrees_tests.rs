//! What:
//!  The built program beside an unfinished ZFS add that cannot be finished,
//!  in a repository whose commit service it starts itself:
//!  a command in the main checkout reads none of the add's folders,
//!  the service makes one try,
//!  no later command makes a second,
//!  a `git log` says nothing about it,
//!  a `git worktree list` says one short line,
//!  and `doctor` says the reason.
//! Why:
//!  Every command of the repository once made the whole try itself.
//!  The fixture's add needs no pool to refuse:
//!  its exchange is prepared as far as the published index says,
//!  and the copied administration has no trash to finish it with,
//!  so no run of this test opens `/dev/zfs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a command elsewhere reads nothing of an unfinished add and a second makes no second try', ...);
//! ```

use crate::support::wrapped;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_start::service_runtime;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DatasetGuid,
    RequestNonce,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    FolderIdentity,
    Request,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    RequestForm,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    open_or_create_home,
};
use monochromatic_quoting_a_word_for_every_shell::shell_quotes::{
    operand_after_the_end_of_options,
    operand_under_a_dot_slash,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::{
    CString,
    OsStr,
    OsString,
};
use std::os::fd::{
    AsRawFd as _,
    FromRawFd as _,
    OwnedFd,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// Standard error as text.
fn stderr_of(output: &Output) -> String {
    return String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
}

/// How long the service may take to make its try.
const SERVICE_BOUND: Duration = Duration::from_secs(120);

/// One dataset identity of the fixture.
fn guid(value: &str) -> DatasetGuid {
    return DatasetGuid::parse(value).expect("the fixture guid reads");
}

/// One folder identity of the fixture.
fn identity() -> FolderIdentity {
    return FolderIdentity::decode("131074:1763750400:123456789").expect("the identity reads");
}

/// The record of an add stopped after its clone was mounted and its index published.
fn a_mounted_record(
    slot: &Path,
    registration: &Path,
) -> BindingRecord {
    let nonce: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";
    return BindingRecord {
        claim: 1,
        nonce: RequestNonce::parse(nonce).expect("the nonce reads"),
        request: Request::with_argument(RequestForm::Branch, b"topic"),
        phase: Phase::Mounted,
        settle_reason: None,
        checkout_dataset: String::from("tank/checkout"),
        checkout_dataset_guid: guid("4815162342109876543"),
        repository: b"/fixture/.git".to_vec(),
        repository_identity: identity(),
        slot: slot.as_os_str().as_bytes().to_vec(),
        slot_identity: Some(identity()),
        registration: Some(registration.as_os_str().as_bytes().to_vec()),
        registration_identity: Some(identity()),
        pool: String::from("tank"),
        pool_guid: guid("17293822569102704641"),
        origin_snapshot: format!("tank/checkout@git-worktree-clone-origin-{nonce}"),
        origin_snapshot_guid: Some(guid("16371409254608711923")),
        origin_snapshot_createtxg: Some(121_293),
        origin_dataset: Some(String::from("tank/checkout")),
        origin_dataset_guid: Some(guid("4815162342109876543")),
        clone_dataset: String::from("tank/clones/topic"),
        clone_guid: Some(guid("4821193048571903102")),
        clone_createtxg: Some(121_294),
        pointer: Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    };
}

/// A kernel watch that records every open and every read of the given folders.
fn watching(folders: &[PathBuf]) -> OwnedFd {
    // SAFETY: `inotify_init1` takes flags only and answers a descriptor this process owns.
    let raw: libc::c_int = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
    assert!(raw >= 0, "the watch is made");
    // SAFETY: nothing else owns the descriptor yet.
    let watch: OwnedFd = unsafe { OwnedFd::from_raw_fd(raw) };
    for folder in folders {
        let name: CString = CString::new(folder.as_os_str().as_bytes()).expect("a plain path");
        // SAFETY: the name is a NUL-terminated string that outlives the call.
        let added: libc::c_int = unsafe {
            libc::inotify_add_watch(
                watch.as_raw_fd(),
                name.as_ptr(),
                libc::IN_OPEN | libc::IN_ACCESS,
            )
        };
        assert!(added >= 0, "{} is watched", folder.display());
    }
    return watch;
}

/// Whether the watch recorded anything since it was last asked.
fn something_was_read(watch: &OwnedFd) -> bool {
    let mut events: [u8; 4096] = [0; 4096];
    // SAFETY: the buffer is writable for its whole length.
    let read: isize =
        unsafe { libc::read(watch.as_raw_fd(), events.as_mut_ptr().cast(), events.len()) };
    return read > 0;
}

/// Wait until `met` answers true,
/// or fail with `what`.
fn wait_until(
    what: &str,
    met: &dyn Fn() -> bool,
) {
    let began: Instant = Instant::now();
    while !met() {
        assert!(began.elapsed() < SERVICE_BOUND, "{what} did not happen");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The command a person types to read why an add stays.
const DOCTOR: &str = "git monochromatic-git-policy-cli doctor";

/// How the reason of the fixture's add begins,
/// in the words of the try.
const WHY: &str = "the unfinished ZFS add at `topic` cannot be settled (";

/// One command of the wrapper in the main checkout,
/// with the session's runtime directory stated,
/// and whether it opened or read a watched folder.
fn a_command(
    fixture: &Fixture,
    repo: &Path,
    runtime: &Path,
    watch: &OwnedFd,
    words: &[&str],
) -> (Output, bool) {
    // Not through the harness's observation, which lists the fixture's folders itself and would trip the watch.
    let mut command: std::process::Command = wrapped(fixture);
    command
        .current_dir(repo)
        .env("CLI_GIT_TEST_ONLY_SESSION_RUNTIME_DIRECTORY", runtime)
        .args(words);
    // What this test's own fixture support read while the command was built is not the command's.
    let _drained: bool = something_was_read(watch);
    let output: Output = output_of_within_bound(&mut command, SERVICE_BOUND)
        .expect("the command answers within its bound");
    return (output, something_was_read(watch));
}

/// A command elsewhere reads none of the add's folders,
/// also the first one;
/// the service tries once;
/// `git log` says nothing about the add;
/// `git worktree list` names it in one short line once the try has ended;
/// `doctor` says why;
/// and no command makes a second try.
#[test]
fn a_command_elsewhere_reads_nothing_of_an_unfinished_add_and_no_second_try_is_made() {
    let fixture: Fixture = fixture("unfinished-add-elsewhere");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a file");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    let common: PathBuf = repo.join(".git");
    let slot: PathBuf = repo.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join(".git")).expect("the copied administration");
    std::fs::create_dir_all(slot.join(".claude").join("cli-git-trash")).expect("folders");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(registration.join("index"), b"DIRC").expect("the published index");
    write_binding(
        &open_or_create_home(common.as_path()).expect("the record home"),
        "topic",
        &a_mounted_record(slot.as_path(), registration.as_path()),
    )
    .expect("the record writes");
    let release: PathBuf = fixture.root.join("release");
    // The fixture's own service holds its try until this test releases it.
    fixture
        .service_environment
        .lock()
        .expect("the service environment")
        .extend([
            (
                OsString::from("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP"),
                OsString::from("unfinished-attempt"),
            ),
            (
                OsString::from("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL"),
                release.clone().into_os_string(),
            ),
        ]);
    let runtime: PathBuf = service_runtime(&fixture).expect("the fixture serves");
    let waiting: PathBuf = release.with_extension("waiting");
    let record: PathBuf = home_folder(common.as_path()).join("topic.attempt");
    let watch: OwnedFd = watching(&[
        slot.clone(),
        slot.join(".git"),
        slot.join(".claude"),
        slot.join(".claude").join("cli-git-trash"),
    ]);
    let log: [&str; 2] = ["log", "--oneline"];
    let list: [&str; 2] = ["worktree", "list"];

    let (first, read): (Output, bool) = a_command(&fixture, &repo, &runtime, &watch, &list);
    assert_eq!(first.status.code(), Some(0), "{}", stderr_of(&first));
    assert!(
        !read,
        "the first command read a folder of the add: {}",
        stderr_of(&first)
    );
    let first_said: String = stderr_of(&first);
    assert!(
        first_said.contains("asked the commit service to settle the unfinished ZFS add at `topic`"),
        "a git worktree command asks the service once: {first_said}"
    );
    // The first command asked the service, which holds its try before it reads anything.
    wait_until("the service's try", &|| return waiting.exists());
    for words in [&log, &list] {
        let (during, read_during): (Output, bool) =
            a_command(&fixture, &repo, &runtime, &watch, words);
        assert_eq!(stderr_of(&during), "", "{words:?} beside a running try");
        assert!(!read_during, "a command beside a running try read the add");
    }
    std::fs::write(release.as_path(), b"").expect("the try is released");
    wait_until("the try's end", &|| {
        return std::fs::read_to_string(record.as_path())
            .is_ok_and(|text| return text.contains("state=stays"));
    });
    let tried: Vec<u8> = std::fs::read(record.as_path()).expect("the record of the try");

    let (logged, read_logging): (Output, bool) = a_command(&fixture, &repo, &runtime, &watch, &log);
    assert_eq!(
        stderr_of(&logged),
        "",
        "a git log says nothing about the add"
    );
    assert!(!read_logging, "a later command read the add");

    let (listed, read_listing): (Output, bool) =
        a_command(&fixture, &repo, &runtime, &watch, &list);
    assert!(!read_listing, "a later command read the add");
    let line: String = stderr_of(&listed);
    let checkout: PathBuf = std::fs::canonicalize(repo.as_path()).expect("the checkout");
    let removal: String = format!(
        "git -C {} worktree remove --force {}",
        operand_under_a_dot_slash(checkout.as_os_str().as_bytes()),
        operand_after_the_end_of_options(slot.as_os_str().as_bytes())
    );
    let parts: usize = "topic".len() + removal.len() + DOCTOR.len();
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("`topic`"), "{line}");
    assert!(line.contains(removal.as_str()), "{line}");
    assert!(line.contains(DOCTOR), "{line}");
    assert!(
        !line.contains("cannot be settled"),
        "the reason is left to doctor: {line}"
    );
    assert!(
        line.len() - parts < parts,
        "the words around the line's parts are shorter than the parts: {line}"
    );

    let (doctor, _read_by_doctor): (Output, bool) = a_command(
        &fixture,
        &repo,
        &runtime,
        &watch,
        &["monochromatic-git-policy-cli", "doctor"],
    );
    assert!(
        stderr_of(&doctor).contains(WHY),
        "doctor says why the add stays: {}",
        stderr_of(&doctor)
    );
    assert_eq!(
        std::fs::read(record.as_path()).expect("the record of the try"),
        tried,
        "no second try was made"
    );
}

/// What:
///  A cut-off add whose running record names a process number that was given again
///  is asked for and tried by the real commit service,
///  while a command that asks does not wait for it.
/// Why:
///  The record of a dead try keeps its number after the owner ended,
///  and only the birth identity tells the stranger from the owner.
///  Without the owner's identity the next command stays silent,
///  queues nothing and no try is made.
#[test]
fn a_running_record_of_a_reused_process_number_gets_the_service_try_made() {
    let fixture: Fixture = fixture("unfinished-add-reused-number");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join("a.txt"), "base\n").expect("a file");
    git(&fixture, &repo, &["add", "a.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    let common: PathBuf = repo.join(".git");
    let slot: PathBuf = repo.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join(".git")).expect("the copied administration");
    std::fs::create_dir_all(slot.join(".claude").join("cli-git-trash")).expect("folders");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(registration.join("index"), b"DIRC").expect("the published index");
    write_binding(
        &open_or_create_home(common.as_path()).expect("the record home"),
        "topic",
        &a_mounted_record(slot.as_path(), registration.as_path()),
    )
    .expect("the record writes");
    let record: PathBuf = home_folder(common.as_path()).join("topic.attempt");
    // The record an earlier release wrote, with no birth line: this process has its number now,
    // and it started an hour after the record's write time.
    let nonce: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";
    std::fs::write(
        record.as_path(),
        format!(
            "nonce={nonce}\nstate=running\npid={}\nseen=\nsaid=\ntries=0\n",
            std::process::id()
        ),
    )
    .expect("the old record writes");
    let old: SystemTime = SystemTime::now() - Duration::from_secs(3600);
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(record.as_path())
        .expect("the old record opens");
    file.set_modified(old)
        .expect("the record's write time is before this process started");
    drop(file);
    let runtime: PathBuf = service_runtime(&fixture).expect("the fixture serves");
    let watch: OwnedFd = watching(&[slot.clone()]);
    let (first, _read): (Output, bool) = a_command(
        &fixture,
        &repo,
        &runtime,
        &watch,
        &["worktree", "list"],
    );
    assert_eq!(first.status.code(), Some(0), "{}", stderr_of(&first));
    let said: String = stderr_of(&first);
    assert!(
        said.contains("asked the commit service to settle the unfinished ZFS add at `topic`"),
        "the command asks for the try after the reused number: {said}"
    );
    wait_until("the service's try", &|| {
        return std::fs::read_to_string(record.as_path())
            .is_ok_and(|text| return text.contains("state=stays"));
    });
}
