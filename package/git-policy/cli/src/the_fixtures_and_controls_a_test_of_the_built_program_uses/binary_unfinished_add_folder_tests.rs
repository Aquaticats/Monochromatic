//! What:
//!  A Git command typed in the folder of a `git worktree add` that is still at work,
//!  or in the folder a failed add left,
//!  given to the built program.
//! Why:
//!  Only the built program shows the whole answer a person gets:
//!  the exit code,
//!  the one line,
//!  and that Git changed nothing (issue 7300).
//!  The folders are made as the ZFS clone route leaves them when its own `git worktree add --no-checkout` has run:
//!  the registration without an index,
//!  the folder holding its `.git` alone,
//!  and the add's record.
//!  The clone itself needs ZFS,
//!  so what a mounted clone shows is left to the guest controls.

use super::commit::run_commit;
use crate::support::wrapped;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_observation_bound::REAPING;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_git_words::the_locked_add_words;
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
    SettleReason,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    read_binding,
    write_binding,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    open_or_create_home,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};

/// The slot name every control here uses.
const SLOT: &str = "topic";

/// The nonce of the fixture's add.
const NONCE: &str = "9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f";

/// Run real Git and answer what it printed.
fn real(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output = git(fixture, directory, arguments);
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// One repository with one slot a ZFS add has registered and not filled.
struct Registered {
    repo: PathBuf,
    slot: PathBuf,
}

/// Run the route's own Git words for a slot,
/// then publish its record at one phase.
fn registered(
    fixture: &Fixture,
    phase: Phase,
) -> Registered {
    let repo: PathBuf = repository(fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("kept.txt"), "kept\n").expect("a tracked file");
    real(fixture, repo.as_path(), &["add", "kept.txt"]);
    real(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=kept"],
    );
    let slot: PathBuf = repo.join(".claude").join("worktrees").join(SLOT);
    let typed: Vec<OsString> = ["worktree", "add", "-b", SLOT]
        .iter()
        .map(OsString::from)
        .chain(std::iter::once(slot.clone().into_os_string()))
        .collect();
    let nonce: RequestNonce = RequestNonce::parse(NONCE).expect("the nonce reads");
    let locked: Vec<OsString> =
        the_locked_add_words(typed.as_slice(), 2, &nonce).expect("the route's words");
    let words: Vec<&str> = locked
        .iter()
        .map(|word| return word.to_str().expect("UTF-8"))
        .collect();
    real(fixture, repo.as_path(), words.as_slice());
    publish(fixture, repo.as_path(), slot.as_path(), phase);
    return Registered {
        repo,
        slot,
    };
}

/// Publish the record the add holds at one phase.
fn publish(
    _fixture: &Fixture,
    repo: &Path,
    slot: &Path,
    phase: Phase,
) {
    let common: PathBuf = repo.join(".git");
    let registration: PathBuf = common.join("worktrees").join(SLOT);
    let identity = |path: &Path| return FolderIdentity::of_folder(path).expect("an identity");
    let guid = |text: &str| return DatasetGuid::parse(text).expect("a GUID");
    let has_registration: bool = !matches!(phase, Phase::Claimed | Phase::Slot);
    let has_snapshot: bool = has_registration && phase != Phase::Registered;
    let has_clone: bool = has_snapshot && phase != Phase::Snapshotted;
    let record: BindingRecord = BindingRecord {
        claim: 1,
        nonce: RequestNonce::parse(NONCE).expect("the nonce reads"),
        request: Request::with_argument(RequestForm::Branch, SLOT.as_bytes()),
        phase,
        settle_reason: (phase == Phase::Settling).then_some(SettleReason::Enospc),
        checkout_dataset: String::from("tank/checkout"),
        checkout_dataset_guid: guid("4815162342109876543"),
        repository: common.as_os_str().as_encoded_bytes().to_vec(),
        repository_identity: identity(common.as_path()),
        slot: slot.as_os_str().as_encoded_bytes().to_vec(),
        slot_identity: (phase != Phase::Claimed).then(|| return identity(slot)),
        registration: has_registration
            .then(|| return registration.as_os_str().as_encoded_bytes().to_vec()),
        registration_identity: has_registration.then(|| return identity(registration.as_path())),
        pool: String::from("tank"),
        pool_guid: guid("17293822569102704641"),
        origin_snapshot: format!("tank/checkout@git-worktree-clone-origin-{NONCE}"),
        origin_snapshot_guid: has_snapshot.then(|| return guid("16371409254608711923")),
        origin_snapshot_createtxg: has_snapshot.then_some(121_293),
        origin_dataset: has_snapshot.then(|| return String::from("tank/checkout")),
        origin_dataset_guid: has_snapshot.then(|| return guid("4815162342109876543")),
        clone_dataset: String::from("tank/monochromatic-git-worktree-clone-datasets/topic"),
        clone_guid: has_clone.then(|| return guid("4821193048571903102")),
        clone_createtxg: has_clone.then_some(121_294),
        pointer: has_registration
            .then(|| return std::fs::read(slot.join(".git")).expect("the pointer")),
    };
    let home: std::fs::File = open_or_create_home(common.as_path()).expect("the record folder");
    write_binding(&home, SLOT, &record).expect("the record is written");
}

/// Plant the claim a running process holds on the slot.
fn claimed_by(
    repo: &Path,
    pid: u32,
) {
    // `-` is how a claim writes "the reader's own container".
    claim_from(repo, pid, "-");
}

/// Plant the attempt record of a running try to settle this add.
/// The text is the `key=value` record `unfinished_add_attempt_record::write_attempt` writes
/// (`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/unfinished_add_attempt_record.rs`,
/// the `format!` in `write_attempt`).
fn try_running(
    repo: &Path,
    pid: u32,
) {
    let home: PathBuf = home_folder(repo.join(".git").as_path());
    let birth: String = process_birth_identity(i64::from(pid))
        .expect("the process table reads")
        .expect("the try's owner runs");
    std::fs::write(
        home.join(format!("{SLOT}.attempt")),
        format!("nonce={NONCE}\nstate=running\npid={pid}\nbirth={birth}\nseen=\nsaid=\n"),
    )
    .expect("the try record is planted");
}

/// Plant a claim naming the container its process number counts in.
fn claim_from(
    repo: &Path,
    pid: u32,
    namespace: &str,
) {
    let birth: String = process_birth_identity(i64::from(pid))
        .expect("the process table reads")
        .expect("the holder runs");
    let home: PathBuf = home_folder(repo.join(".git").as_path());
    std::fs::write(
        home.join(format!("{SLOT}.claim.1")),
        format!(
            "monochromatic-git-policy-cli owner-claim v1\npid={pid}\nbirth={birth}\nnamespace={namespace}\n"
        ),
    )
    .expect("the claim is planted");
}

/// A process that holds a claim and is no ancestor of the command under control.
struct Holder(Option<Child>);

impl Holder {
    fn start() -> Holder {
        let mut command: Command = Command::new("sleep");
        command
            .arg("60")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        return Holder(Some(spawn_owned(&mut command).expect("the holder starts")));
    }

    fn id(&self) -> u32 {
        return self.0.as_ref().expect("the holder runs").id();
    }
}

impl Drop for Holder {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _killed: std::io::Result<()> = child.kill();
            let _reaped = wait_within(child, REAPING);
        }
    }
}

/// Type one command in one folder.
fn typed(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> Observed {
    // A commit that lands goes to the commit service, so it runs under the commit's own bound.
    if arguments.contains(&"commit") {
        return run_commit(fixture, directory, arguments);
    }
    return observe(wrapped(fixture).current_dir(directory).args(arguments), b"");
}

/// The commands a person or an agent types to see whether a new folder is ready,
/// and one that would save work into it.
const TYPED: &[&[&str]] = &[
    &["rev-parse", "HEAD"],
    &["status", "--porcelain"],
    &["commit", "--all", "--message=typed"],
    &["config", "monochromatic.typed", "yes"],
];

/// Every typed command is refused with one line holding these words,
/// and the branch and the configuration stay as they were.
fn all_refused(
    fixture: &Fixture,
    case: &Registered,
    directory: &Path,
    prefix: &[&str],
    words: &[&str],
) {
    let before: String = real(fixture, case.repo.as_path(), &["rev-parse", SLOT]);
    for command in TYPED {
        let arguments: Vec<&str> = prefix.iter().chain(command.iter()).copied().collect();
        let ran: Observed = typed(fixture, directory, arguments.as_slice());
        let said: String = stderr_of(&ran);
        assert_ne!(ran.code, Some(0), "{arguments:?} ran: {said}");
        assert_eq!(ran.stdout, b"", "{arguments:?} answered");
        assert_eq!(said.lines().count(), 1, "{arguments:?}: {said}");
        for word in words {
            assert!(said.contains(word), "{arguments:?} lacks `{word}`: {said}");
        }
    }
    assert_eq!(
        real(fixture, case.repo.as_path(), &["rev-parse", SLOT]),
        before
    );
    assert!(
        !std::fs::read_to_string(case.repo.join(".git/config"))
            .expect("the configuration")
            .contains("typed")
    );
}

/// Every phase an add writes before it has filled its worktree.
const UNFILLED: &[Phase] = &[
    Phase::Registered,
    Phase::Snapshotted,
    Phase::Cloned,
    Phase::Mounted,
    Phase::Settling,
];

/// An add another process still holds:
/// the line names the process and says when the folder is ready.
#[test]
fn a_command_in_the_folder_of_an_add_still_at_work_is_refused() {
    for phase in UNFILLED {
        let fixture: Fixture = fixture("unfinished-add-folder-at-work");
        let case: Registered = registered(&fixture, *phase);
        let holder: Holder = Holder::start();
        claimed_by(case.repo.as_path(), holder.id());
        let process: String = format!("process {}", holder.id());
        let words: [&str; 4] = [
            "still being made",
            process.as_str(),
            "since 2",
            "ended with 0",
        ];
        all_refused(&fixture, &case, case.slot.as_path(), &[], &words);
        let named: String = case.slot.to_str().expect("UTF-8").to_string();
        all_refused(
            &fixture,
            &case,
            case.repo.as_path(),
            &["-C", named.as_str()],
            &words,
        );
    }
}

/// An add that ended without filling its folder:
/// the line names how to finish it,
/// and only a registered slot names the removal too.
/// A settling add's clone still stands and its unforced removal refuses,
/// so its line names only the add again.
#[test]
fn a_command_in_the_folder_a_failed_add_left_is_refused() {
    for phase in [Phase::Registered, Phase::Settling] {
        let fixture: Fixture = fixture("unfinished-add-folder-failed");
        let case: Registered = registered(&fixture, phase);
        let mut words: Vec<&str> = vec!["did not run", "same `git worktree add`"];
        if phase == Phase::Registered {
            words.push("git worktree remove");
        }
        all_refused(&fixture, &case, case.slot.as_path(), &[], words.as_slice());
        if phase == Phase::Settling {
            let said: String = stderr_of(&typed(
                &fixture,
                case.slot.as_path(),
                &["status", "--porcelain"],
            ));
            assert!(
                !said.contains("git worktree remove"),
                "a settling add's folder names only the rerun: {said}"
            );
        }
    }
}

/// The `git worktree remove --force -- <slot>` command the fallback's failure line prints works
/// over a slot whose clone was set aside before the checkout stopped:
/// the slot and its registration go and the set-aside copy's records stay.
#[test]
fn the_printed_forced_removal_leaves_a_set_aside_clone_and_removes_its_half_filled_slot() {
    let fixture: Fixture = fixture("unfinished-add-folder-set-aside-removal");
    let case: Registered = registered(&fixture, Phase::Settling);
    let common: PathBuf = case.repo.join(".git");
    let home_path: PathBuf = home_folder(common.as_path());
    let record: BindingRecord =
        read_binding(home_path.as_path(), SLOT).expect("the add's binding reads");
    let key: String = format!(
        "given-up-{}",
        record
            .clone_guid
            .expect("a settling record names its clone")
            .file_name()
    );
    let given_up: PathBuf = home_path.join("given-up-clones").join(key.as_str());
    std::fs::create_dir_all(given_up.as_path()).expect("the set-aside folder");
    let given_up_home: std::fs::File =
        std::fs::File::open(given_up.as_path()).expect("the set-aside folder opens");
    write_binding(&given_up_home, key.as_str(), &record).expect("the set-aside binding writes");
    let written: PathBuf = given_up.join("written-into-the-copy.txt");
    std::fs::write(written.as_path(), b"somebody's work\n").expect("the copy's written file");
    let lock: PathBuf = common.join("worktrees").join(SLOT).join("locked");
    let _unlocked: std::io::Result<()> = std::fs::remove_file(lock.as_path());
    std::fs::write(case.slot.join("half.txt"), b"the checkout did not finish\n")
        .expect("the half-filled slot");
    let slot: &str = case.slot.to_str().expect("a UTF-8 slot path");
    let unforced: Observed = typed(
        &fixture,
        case.repo.as_path(),
        &["worktree", "remove", "--", slot],
    );
    let unforced_said: String = stderr_of(&unforced);
    assert_ne!(
        unforced.code,
        Some(0),
        "without force the removal is refused: {unforced_said}"
    );
    assert!(
        unforced_said.contains("run the same `git worktree add` again"),
        "the refusal names the add again: {unforced_said}"
    );
    assert!(
        unforced_said.contains("git worktree remove --force"),
        "the refusal names the force: {unforced_said}"
    );
    assert!(
        home_path.join(format!("{SLOT}.binding")).exists(),
        "the binding stands after the unforced refusal: {unforced_said}"
    );
    let inside: Observed = typed(&fixture, case.slot.as_path(), &["status", "--porcelain"]);
    let inside_said: String = stderr_of(&inside);
    assert_ne!(
        inside.code,
        Some(0),
        "a command inside the folder is still refused: {inside_said}"
    );
    assert!(
        inside_said.contains("same `git worktree add`"),
        "the command names the add again: {inside_said}"
    );
    let ran: Observed = typed(
        &fixture,
        case.repo.as_path(),
        &["worktree", "remove", "--force", "--", slot],
    );
    let said: String = stderr_of(&ran);
    assert_eq!(ran.code, Some(0), "the printed command works: {said}");
    assert!(!case.slot.exists(), "the slot is removed: {said}");
    assert!(
        !home_path.join(format!("{SLOT}.binding")).exists(),
        "the add's binding is dropped so the service may look through the set-aside copy: {said}"
    );
    assert!(
        written.exists(),
        "the set-aside copy's records and written file stay: {said}"
    );
}

/// A cut-off add whose slot the commit service holds to settle:
/// the line says that,
/// and what the person can do meanwhile.
#[test]
fn a_command_in_the_folder_of_an_add_the_commit_service_is_settling_says_so() {
    let fixture: Fixture = fixture("unfinished-add-folder-service-settling");
    let case: Registered = registered(&fixture, Phase::Registered);
    let holder: Holder = Holder::start();
    claimed_by(case.repo.as_path(), holder.id());
    try_running(case.repo.as_path(), holder.id());
    let process: String = format!("process {}", holder.id());
    let words: [&str; 8] = [
        "cut-off",
        "commit service",
        process.as_str(),
        "type the same `git worktree add` again",
        "from",
        "worktree remove --force",
        "makes the try let go",
        "next level of folders or group of objects",
    ];
    all_refused(&fixture, &case, case.slot.as_path(), &[], &words);
    let said: String = stderr_of(&typed(
        &fixture,
        case.slot.as_path(),
        &["status", "--porcelain"],
    ));
    assert!(
        !said.contains("still being made"),
        "a try is not an add being made: {said}"
    );
}

/// An add that ended before Git registered anything leaves an empty folder,
/// where Git would act on the main checkout.
#[test]
fn a_command_in_the_empty_folder_of_a_failed_add_does_not_reach_the_main_checkout() {
    for phase in [Phase::Claimed, Phase::Slot] {
        let fixture: Fixture = fixture("unfinished-add-folder-empty");
        let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
        let slot: PathBuf = repo.join(".claude").join("worktrees").join(SLOT);
        std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
        publish(&fixture, repo.as_path(), slot.as_path(), phase);
        let ran: Observed = typed(
            &fixture,
            slot.as_path(),
            &["config", "monochromatic.typed", "yes"],
        );
        assert_ne!(ran.code, Some(0), "{}", stderr_of(&ran));
        assert!(
            stderr_of(&ran).contains("same `git worktree add`"),
            "{}",
            stderr_of(&ran)
        );
    }
}

/// The line a failed add's folder prints names a removal that works.
#[test]
fn the_removal_the_refusal_names_removes_what_a_failed_add_left() {
    let fixture: Fixture = fixture("unfinished-add-folder-removal");
    let case: Registered = registered(&fixture, Phase::Registered);
    let slot: &str = case.slot.to_str().expect("UTF-8");
    // The words the refusal prints.
    let ran: Observed = typed(
        &fixture,
        case.repo.as_path(),
        &["worktree", "remove", "--", slot],
    );
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
    assert!(!case.slot.exists(), "the folder stayed");
}

/// An add and a removal that name the slot answer for themselves,
/// also when typed inside it.
#[test]
fn an_add_and_a_removal_of_the_slot_are_not_answered_for_by_the_folder() {
    let fixture: Fixture = fixture("unfinished-add-folder-own-routes");
    let case: Registered = registered(&fixture, Phase::Registered);
    let holder: Holder = Holder::start();
    claimed_by(case.repo.as_path(), holder.id());
    let slot: &str = case.slot.to_str().expect("UTF-8");
    for command in [
        &["worktree", "add", slot][..],
        &["worktree", "remove", slot][..],
    ] {
        let ran: Observed = typed(&fixture, case.slot.as_path(), command);
        assert!(
            !stderr_of(&ran).contains("still being made"),
            "{command:?}: {}",
            stderr_of(&ran)
        );
    }
}

/// The add's own children are started under the process that holds the claim,
/// so they pass;
/// the test process holds it here.
#[test]
fn a_command_the_add_itself_started_passes() {
    for phase in UNFILLED {
        let fixture: Fixture = fixture("unfinished-add-folder-own-child");
        let case: Registered = registered(&fixture, *phase);
        claimed_by(case.repo.as_path(), std::process::id());
        // Git hands its own children the registration as their Git directory, so that spelling passes too.
        let registration: PathBuf = case.repo.join(".git").join("worktrees").join(SLOT);
        let named: &str = registration.to_str().expect("UTF-8");
        for command in [
            &["rev-parse", "--git-dir"][..],
            &["--git-dir", named, "rev-parse", "--git-dir"][..],
        ] {
            let ran: Observed = typed(&fixture, case.slot.as_path(), command);
            assert_eq!(
                ran.code,
                Some(0),
                "{phase:?} {command:?}: {}",
                stderr_of(&ran)
            );
        }
    }
}

/// The commit service holds the claim while its try runs,
/// and its own children in the folder pass.
#[test]
fn a_command_the_commit_service_itself_started_passes() {
    let fixture: Fixture = fixture("unfinished-add-folder-service-child");
    let case: Registered = registered(&fixture, Phase::Registered);
    claimed_by(case.repo.as_path(), std::process::id());
    try_running(case.repo.as_path(), std::process::id());
    let ran: Observed = typed(&fixture, case.slot.as_path(), &["rev-parse", "--git-dir"]);
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
}

/// A worktree listing in the folder is read-only about worktrees,
/// and no folder refusal stops it.
#[test]
fn a_worktree_listing_in_the_folder_is_not_stopped_by_the_refusal() {
    let fixture: Fixture = fixture("unfinished-add-folder-list");
    let case: Registered = registered(&fixture, Phase::Registered);
    let holder: Holder = Holder::start();
    claimed_by(case.repo.as_path(), holder.id());
    let ran: Observed = typed(&fixture, case.slot.as_path(), &["worktree", "list"]);
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
    assert!(
        !stderr_of(&ran).contains("still being made"),
        "{}",
        stderr_of(&ran)
    );
}

/// A removal typed in the folder goes to its own route,
/// and no folder refusal stops it.
#[test]
fn a_worktree_removal_in_the_folder_is_not_stopped_by_the_refusal() {
    let fixture: Fixture = fixture("unfinished-add-folder-remove");
    let case: Registered = registered(&fixture, Phase::Registered);
    let slot: &str = case.slot.to_str().expect("UTF-8");
    let ran: Observed = typed(
        &fixture,
        case.slot.as_path(),
        &["worktree", "remove", "--force", "--force", "--", slot],
    );
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
    assert!(!case.slot.exists(), "the folder stayed");
}

/// A claim written in another container names that container's process number,
/// so a process here with the same number is not the add.
#[test]
fn a_claim_from_another_container_is_not_taken_for_the_commands_own_add() {
    let fixture: Fixture = fixture("unfinished-add-folder-other-container");
    let case: Registered = registered(&fixture, Phase::Registered);
    claim_from(case.repo.as_path(), std::process::id(), "pid:[1]");
    let ran: Observed = typed(&fixture, case.slot.as_path(), &["rev-parse", "--git-dir"]);
    assert_ne!(ran.code, Some(0), "{}", stderr_of(&ran));
    assert!(
        stderr_of(&ran).contains("still being made"),
        "{}",
        stderr_of(&ran)
    );
}

/// Commands that are about no folder's contents,
/// and commands elsewhere,
/// go on while the add is at work.
#[test]
fn a_version_question_and_a_command_elsewhere_pass() {
    let fixture: Fixture = fixture("unfinished-add-folder-elsewhere");
    let case: Registered = registered(&fixture, Phase::Registered);
    let holder: Holder = Holder::start();
    claimed_by(case.repo.as_path(), holder.id());
    for (directory, command) in [
        (case.slot.as_path(), "--version"),
        (case.repo.as_path(), "status"),
    ] {
        let ran: Observed = typed(&fixture, directory, &[command]);
        assert_eq!(ran.code, Some(0), "{command}: {}", stderr_of(&ran));
    }
}

/// A record an earlier add left does not close a folder that holds a worktree Git can use.
#[test]
fn a_worktree_with_an_index_and_no_running_add_passes() {
    let fixture: Fixture = fixture("unfinished-add-folder-stale-record");
    let case: Registered = registered(&fixture, Phase::Registered);
    real(
        &fixture,
        case.slot.as_path(),
        &["reset", "--quiet", "--hard"],
    );
    let ran: Observed = typed(&fixture, case.slot.as_path(), &["status", "--porcelain"]);
    assert_eq!(ran.code, Some(0), "{}", stderr_of(&ran));
}

/// A filled record whose clone is not mounted is refused while a process holds its claim,
/// because the bare folder is not the worktree.
#[test]
fn a_filled_worktree_whose_clone_is_not_mounted_is_refused_while_a_process_holds_its_claim() {
    let fixture: Fixture = fixture("unfinished-add-folder-filled");
    let case: Registered = registered(&fixture, Phase::Filled);
    real(
        &fixture,
        case.slot.as_path(),
        &["reset", "--quiet", "--hard"],
    );
    let holder: Holder = Holder::start();
    claimed_by(case.repo.as_path(), holder.id());
    let ran: Observed = typed(&fixture, case.slot.as_path(), &["status", "--porcelain"]);
    let said: String = stderr_of(&ran);
    assert_ne!(ran.code, Some(0), "{said}");
    assert!(said.contains("is not mounted"), "{said}");
    assert!(said.contains("no file is lost"), "{said}");
}
