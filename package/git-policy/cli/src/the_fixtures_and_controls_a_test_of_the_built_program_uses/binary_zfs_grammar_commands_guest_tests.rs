//! What:
//!  The two management words of the ZFS route through the built wrapper,
//!  against a real file-backed pool in the throwaway guest:
//!  the cancel command's refusals and its reversal of a removal a kill left,
//!  and the settling command's refusals and its two settlements.
//! Why:
//!  Both commands read `/dev/zfs` and this process's mount table,
//!  so no control on a person's machine may run them against a pool it did not build,
//!  and the words are the grammar's,
//!  so only a run through the wrapper shows what a person is told and what status they read
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 17").
//!  The states are the ones the two commands' own arms make:
//!  a removal the entry wrote and a kill left standing,
//!  a clone that stands,
//!  a clone a person destroyed outside the wrapper,
//!  and a slot a checkout has begun in.
//!  The handler answers the reversing request on its own sweep,
//!  which the arm starts as the wrapper waits for the receipt,
//!  so the mount the cancellation asks for is made by the shipped handler and not by a script.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = wrapperGit(checkout, ['monochromatic-git-policy-cli', 'cancel-worktree-removal', SLOT]);
//! expect(said.code).toBe(0); expect(said.stderr).toContain('cancelled the removal of');
//! ```

use super::zfs_origin_inventory_guest_fixture::write_the_origin_inventory;
use super::zfs_slot_state_guest_fixture::{
    Place,
    publish,
};
use super::zfs_sweep_guest::{
    NONCE,
    Run,
    clone_the_checkouts_snapshot,
    command_ok,
    make_the_designs_layout,
    mount_request,
    prepare_the_store,
    required,
    sweep,
    unmount_at,
    write_configuration,
    write_passing_probe_record,
    zfs,
    zfs_ok,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    intent_text,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
    plans_folder,
};
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::TheLiveClock;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::{
    RemovalEntry,
    enter_the_removal,
};
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::LiveRemovalReads;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// The variable naming the guest this arm may run in.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_GRAMMAR_GUEST";
/// The variable naming the file-backed pool the arm builds.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_GRAMMAR_POOL";
/// The variable naming the OpenZFS 2.4.4 prefix the guest carries.
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_GRAMMAR_SBIN";
/// The variable naming the checkout the design's layout mounts.
const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_GRAMMAR_CHECKOUT";

/// The slot both commands act on.
const SLOT: &str = "fix-flaky-test";
/// The clone's own snapshot,
/// which the kill's removal planned and the arm destroys.
const OWN_SNAPSHOT: &str = "sanoid-hourly-2026-11-27_03";

/// A process id no process can have on this kernel,
/// which is the owner a plan of a killed removal records.
const A_PID_NO_PROCESS_CAN_HAVE: i64 = 9_000_001;

/// How long the wrapper's own answer is waited for.
/// Why the wrapper's own answer ceiling:
///  the wrapper files one request and waits for the handler's receipt,
///  so its own promise is `waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING`
///  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs:34`),
///  twenty minutes.
///  A control that waited less than the program's own promise would fail work the program still allows.
const A_WRAPPER_ANSWER_CEILING: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING;

/// Whether this run is inside the guest.
fn in_the_guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// One checkout path as the argument Git takes.
fn shown(path: &Path) -> &str {
    return path.to_str().expect("the guest's paths are UTF-8");
}

/// What:
///  The built wrapper started the way a person's shell starts it,
///  with no environment of this arm's own reaching it.
/// Why:
///  The two words are the grammar's,
///  so what a person reads and the status they get are what this arm proves,
///  and a wrapper that inherited a runtime directory could reach a service manager the arm never meant to use.
fn the_wrapper() -> Command {
    let bin: PathBuf = PathBuf::from("/root/grammar-bin");
    std::fs::create_dir_all(bin.as_path()).expect("the wrapper's bin folder");
    let home: PathBuf = PathBuf::from("/root/grammar-home");
    std::fs::create_dir_all(home.as_path()).expect("the wrapper's home folder");
    let runtime: PathBuf = PathBuf::from("/root/grammar-runtime");
    std::fs::create_dir_all(runtime.as_path()).expect("the wrapper's runtime folder");
    let link: PathBuf = bin.join("git");
    let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
    std::os::unix::fs::symlink(
        crate::support_program_names_and_time_bound::built_wrapper(),
        link.as_path(),
    )
    .expect("the wrapper's git link");
    let mut command: Command = Command::new(link.as_path());
    command
        .env_clear()
        .env(
            "PATH",
            format!(
                "{}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin",
                bin.display()
            ),
        )
        .env("HOME", home.as_path())
        .env("XDG_RUNTIME_DIR", runtime.as_path())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("MONOCHROMATIC_VERBOSE", "true");
    return command;
}

/// One command's answer from the built wrapper,
/// both streams read.
fn said(
    checkout: &Path,
    arguments: &[&str],
) -> Output {
    let mut command: Command = the_wrapper();
    command.args(arguments).current_dir(checkout);
    // The wrapper is waited for within `A_WRAPPER_ANSWER_CEILING`, which is the window the program itself gives an
    //  answer, so a command that never answers fails this arm by name instead of holding the guest run.
    return output_of_within_bound(&mut command, A_WRAPPER_ANSWER_CEILING)
        .unwrap_or_else(|error| panic!("the wrapper `{arguments:?}` could not start: {error}"));
}

/// One answer's status,
/// which the words are read beside.
fn code_of(output: &Output) -> i32 {
    return output.status.code().unwrap_or_else(|| return -1);
}

/// One answer's two streams as text.
fn text_of(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// What:
///  The fixture the design's layout gives both commands:
///  a real repository whose slot Git registered,
///  the shape a sweep attaches,
///  and the add's records naming the clone.
/// Why:
///  Both commands read a slot below `.claude/worktrees`,
///  the records under the common directory and the pool,
///  and the state they act on is the add's own output rather than a record this arm wrote.
struct TheFixture {
    /// The checkout the design's layout mounts.
    checkout: PathBuf,
    /// The OpenZFS prefix's `sbin`.
    sbin: String,
    /// The clone's dataset.
    clone: String,
    /// The slot's place in the record grammar.
    place: Place,
}

impl TheFixture {
    /// What:
    ///  Build the layout,
    ///  the registration and the clone,
    ///  attach the clone at its slot,
    ///  make the add's own exchange of the clone's copied administration for the registration pointer,
    ///  and publish the add's records of it.
    /// Why:
    ///  The mount and the records are what both commands prove,
    ///  and the slot's underlay identity is read before the mount because the record holds it.
    ///  A slot whose clone is mounted shows the clone's copy of the checkout's `.git` until the exchange runs,
    ///  so a command that reads the slot's pointer would meet a directory rather
    ///  than the registration the add installed.
    fn build(
        checkout: PathBuf,
        pool: String,
        sbin: String,
    ) -> TheFixture {
        let slot: PathBuf = checkout.join(".claude").join("worktrees").join(SLOT);
        // One arm's fixtures are torn down before the next arm's, so a run that repeats an arm never meets it: a clone
        //  an earlier arm left mounted hides the underlay and holds the dataset a rebuild would destroy.
        if super::zfs_sweep_guest::mount_row(slot.as_path()).is_some() {
            unmount_at(slot.as_path());
        }
        let _previous: std::io::Result<()> = std::fs::remove_dir_all(checkout.as_path());
        std::fs::create_dir_all(checkout.as_path()).expect("the checkout folder is made");
        let (checkout_dataset, container): (String, String) =
            make_the_designs_layout(sbin.as_str(), pool.as_str(), checkout.as_path());
        let worktrees: PathBuf = checkout.join(".claude").join("worktrees");
        std::fs::create_dir_all(worktrees.as_path()).expect("the slot parent is made");
        command_ok("git", &["init", "--quiet", shown(checkout.as_path())]);
        command_ok(
            "git",
            &[
                "-c",
                "user.name=the arm",
                "-c",
                "user.email=arm@example.invalid",
                "-C",
                shown(checkout.as_path()),
                "commit",
                "--quiet",
                "--allow-empty",
                "--message",
                "the arm's base",
            ],
        );
        command_ok(
            "git",
            &[
                "-C",
                shown(checkout.as_path()),
                "worktree",
                "add",
                "--quiet",
                "--no-checkout",
                shown(slot.as_path()),
                "HEAD",
            ],
        );
        let slot_identity: FolderIdentity = FolderIdentity::of_folder(slot.as_path())
            .expect("the underlay's identity reads before the mount");
        let pointer: Vec<u8> =
            std::fs::read(slot.join(".git")).expect("the underlay pointer reads before the mount");
        write_passing_probe_record();
        prepare_the_store(checkout.as_path());
        write_configuration(checkout.as_path(), None, None);
        let clone: String = clone_the_checkouts_snapshot(
            sbin.as_str(),
            checkout_dataset.as_str(),
            container.as_str(),
            SLOT,
            NONCE,
            Some(mount_request(NONCE).as_str()),
        );
        zfs_ok(
            sbin.as_str(),
            &["snapshot", format!("{clone}@{OWN_SNAPSHOT}").as_str()],
        );
        let common: PathBuf = checkout.join(".git");
        let place: Place = Place {
            common: common.clone(),
            pool: pool.clone(),
            checkout_dataset: checkout_dataset.clone(),
            clone_dataset: clone.clone(),
            slot: slot.clone(),
            slot_identity,
            pointer,
            registration: common.join("worktrees").join(SLOT),
        };
        let attached: Run = sweep();
        assert_eq!(
            attached.status,
            Some(0),
            "the sweep attached the clone: {}",
            attached.said
        );
        // The add's own exchange, measured as item 1's order: the clone's copy of the checkout's administration moves
        //  aside under the mount and the registration's pointer is installed in its place, so the slot Git validates is
        //  the clone's root rather than the copied repository.
        std::fs::rename(slot.join(".git"), slot.join("git-administered-copy"))
            .expect("the copied administration moves aside");
        std::fs::write(
            slot.join(".git"),
            format!("gitdir: {}\n", place.registration.display()),
        )
        .expect("the registration pointer is installed under the mount");
        publish(&place, Phase::Filled, sbin.as_str(), SLOT);
        write_the_origin_inventory(&place, sbin.as_str(), SLOT);
        return TheFixture {
            checkout,
            sbin,
            clone,
            place,
        };
    }

    /// The clone's GUID,
    /// read from the pool the record answers with.
    fn guid(&self) -> DatasetGuid {
        return super::zfs_slot_state_guest_fixture::guid_of(
            self.sbin.as_str(),
            self.clone.as_str(),
        );
    }
}

/// The unmount answer the entry is given,
/// so the arm judges the words and never the mount work.
struct ADoneUnmount {
    /// The clone's GUID.
    clone_guid: DatasetGuid,
    /// The call the entry asked for,
    /// which the real unmount writes into the clone before it waits.
    asked: RefCell<Option<MountIntent>>,
}

impl RemovalUnmount for ADoneUnmount {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
    // What: the clone-local values a forced removal writes beside its intent, which this arm states as none.
    // Why:  this arm judges the words of a request and asks no handler for anything.
        _the_values: &monochromatic_zfs_request_to_openzfs_kernel_device::NvList,
        _the_pools_answer: DatasetGuid,
    ) -> Result<
        UnmountAnswer,
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop,
    >{
        self.asked.replace(Some(intent.clone()));
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

/// What:
///  The staging folder this arm's entry is given:
///  there is none,
///  because this arm asks no handler to bind a folder and its subject is the record a kill leaves.
/// Why:
///  The removal's order makes that folder before it asks for an unmount,
///  and the library's test fixtures are compiled into that crate's own test target and not into this one,
///  so the arm states the answer it owes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staging = { makeTheFolder() { /* nothing to make */ } };
/// ```
struct NoFolderTheHandlerBinds;

impl git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder
    for NoFolderTheHandlerBinds
{
    fn make_the_folder(
        &self,
        _clone_guid: DatasetGuid,
        _common_dir: &std::path::Path,
        _nonce: &str,
    ) -> Result<
        (),
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop,
    > {
        // What: `Ok(())` is the success variant of `Result`, saying this step owes nothing further.
        // Why: the arm binds no folder, so the entry goes on to ask this arm's own unmount answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// What:
///  The state a removal the wrapper was killed in leaves:
///  the entry's own plan,
///  the clone's own `unmount` request,
///  the clone unmounted,
///  and a plan whose owner no longer runs.
/// Why:
///  A live owner is a running removal,
///  which the cancel command refuses by design,
///  and a pid above `pid_max` cannot be alive,
///  so the record is the same one the entry wrote with a dead owner.
///  The request goes into the clone as well as into the plan,
///  because the real unmount writes the intent before it waits for the receipt,
///  and a kill after that write leaves both.
fn the_state_a_kill_leaves(fixture: &TheFixture) {
    let guid: DatasetGuid = fixture.guid();
    let entry: RemovalEntry<'_> = RemovalEntry {
        common_dir: fixture.place.common.as_path(),
        slot: SLOT,
    };
    let reads: LiveRemovalReads = LiveRemovalReads::open().expect("the guest has /dev/zfs");
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: guid,
        asked: RefCell::new(None),
    };
    enter_the_removal(
        &entry,
        &reads,
        &unmount,
        &TheLiveClock,
        &NoFolderTheHandlerBinds,
    )
    .expect("the removal's own entry writes its plan");
    let asked: MountIntent = unmount
        .asked
        .borrow()
        .clone()
        .expect("the entry asked for one unmount");
    zfs_ok(
        fixture.sbin.as_str(),
        &[
            "set",
            format!(
                "{DESIRED_STATE_PROPERTY}={}",
                intent_text(asked.operation, &asked.nonce)
            )
            .as_str(),
            fixture.clone.as_str(),
        ],
    );
    let mut plan: DestructionPlan =
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan(
            fixture.place.common.as_path(),
            guid,
        )
        .expect("the entry's plan reads")
        .expect("the entry wrote a plan");
    plan.facts.owner = format!("{A_PID_NO_PROCESS_CAN_HAVE}:linux:0");
    // The plan goes back through the writer's own publication, which reads it back through the grammar's parser, so the
    //  fixture cannot plant a record the reader would refuse for a reason other than the owner it replaced.
    let folder: PlanFolder =
        PlanFolder::open_or_create(fixture.place.common.as_path()).expect("the plan folder opens");
    folder
        .publish(&plan)
        .expect("the plan publishes with its owner dead");
    // The kill left the clone unmounted, because the entry's request was the last thing it wrote.
    unmount_at(fixture.place.slot.as_path());
    zfs_ok(
        fixture.sbin.as_str(),
        &[
            "destroy",
            format!("{}@{OWN_SNAPSHOT}", fixture.clone).as_str(),
        ],
    );
}

/// Whether the clone's request names an operation this arm did not write,
/// which is how it sees that the wrapper asked for the reversing mount.
fn the_request_changed(
    fixture: &TheFixture,
    was: &str,
) -> bool {
    let now: (bool, String, String) = zfs(
        fixture.sbin.as_str(),
        "zfs",
        &[
            "get",
            "-H",
            "-o",
            "value",
            DESIRED_STATE_PROPERTY,
            fixture.clone.as_str(),
        ],
        None,
    );
    return now.0 && now.1.trim() != was;
}

/// The clone's own request as text.
fn the_request(fixture: &TheFixture) -> String {
    let read: (bool, String, String) = zfs(
        fixture.sbin.as_str(),
        "zfs",
        &[
            "get",
            "-H",
            "-o",
            "value",
            DESIRED_STATE_PROPERTY,
            fixture.clone.as_str(),
        ],
        None,
    );
    return read.1.trim().to_string();
}

/// What:
///  That a slot no removal has touched is refused by the cancel word itself,
///  with the caller's status and a sentence naming the slot.
/// Why:
///  A slot whose records hold no plan,
///  no staged record and no `unmount` request,
///  is not a removal,
///  and a person who names it must not be told one was reversed:
///  the word proves the records it already reads,
///  answers its own sentence about this slot rather than the namespace's usage text,
///  and ends in the caller's status.
///  The slot is the one this fixture bound and mounted,
///  because a name no folder answers is a damaged pointer rather than a slot
///  whose records were read.
#[test]
fn the_cancel_word_refuses_a_slot_no_removal_has_touched() {
    if !in_the_guest() {
        return;
    }
    let fixture: TheFixture = TheFixture::build(
        PathBuf::from(required(CHECKOUT_VARIABLE)),
        required(POOL_VARIABLE),
        required(SBIN_VARIABLE),
    );
    let answer: Output = said(
        fixture.checkout.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            SLOT,
        ],
    );
    let text: String = text_of(&answer);
    assert_eq!(
        code_of(&answer),
        2,
        "a slot that is no removal is the caller's mistake: {text}"
    );
    assert!(
        text.contains("the slot `fix-flaky-test` is not being removed"),
        "{text}"
    );
    assert!(
        !text.contains("Usage: git monochromatic-git-policy-cli check"),
        "the word answers its own sentence rather than the namespace's usage: {text}"
    );
    println!("GRAMMAR cancel-untouched=refused status=2");
    println!("GRAMMAR done");
}

/// What:
///  That the settling word settles the two states its design gives it,
///  through the wrapper,
///  and refuses the clone that still stands.
/// Why:
///  The command removes evidence,
///  so a run that printed it removed nothing while the pool still held the
///  clone would be the worst answer it can give,
///  and the refusal beside the settlement shows the report is about the state it read.
#[test]
fn the_settling_word_settles_a_slot_whose_clone_is_gone() {
    if !in_the_guest() {
        return;
    }
    let fixture: TheFixture = TheFixture::build(
        PathBuf::from(required(CHECKOUT_VARIABLE)),
        required(POOL_VARIABLE),
        required(SBIN_VARIABLE),
    );
    let guid: DatasetGuid = fixture.guid();
    let digits: String =
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_words::the_last_four_digits(guid);
    let the_words: [&str; 6] = [
        "monochromatic-git-policy-cli",
        "settle-worktree-clone-record",
        SLOT,
        "--confirm-removal-of",
        SLOT,
        "--confirm-clone-guid",
    ];
    let mut arguments: Vec<&str> = the_words.to_vec();
    arguments.push(digits.as_str());
    let stands: Output = said(fixture.checkout.as_path(), arguments.as_slice());
    let said_standing: String = text_of(&stands);
    assert_eq!(
        code_of(&stands),
        1,
        "a clone that answers the pool refuses the settlement: {said_standing}"
    );
    assert!(
        said_standing.contains("so its absence is not proved"),
        "{said_standing}"
    );
    assert!(
        told(&fixture, &fixture.clone),
        "nothing was removed while the clone stands"
    );
    println!("GRAMMAR settling-stands=refused status=1");
    // A person takes the mount down and then destroys the clone outside the wrapper,
    // which is the state the command exists for: the pool refuses to destroy a dataset a mount holds.
    unmount_at(fixture.place.slot.as_path());
    zfs_ok(
        fixture.sbin.as_str(),
        &["destroy", "-r", fixture.clone.as_str()],
    );
    let gone: Output = said(fixture.checkout.as_path(), arguments.as_slice());
    let said_gone: String = text_of(&gone);
    assert_eq!(code_of(&gone), 0, "a gone clone settles: {said_gone}");
    assert!(
        said_gone.contains("the clone's absence is proved"),
        "{said_gone}"
    );
    assert!(
        !told(&fixture, &fixture.clone),
        "the clone's name no longer answers the pool"
    );
    assert!(
        !fixture.place.registration.exists(),
        "the registration went with the records"
    );
    println!("GRAMMAR settling-gone=settled status=0");
    println!("GRAMMAR done");
}

/// Whether the pool still answers a dataset by this name.
fn told(
    fixture: &TheFixture,
    dataset: &str,
) -> bool {
    let asked: (bool, String, String) = zfs(
        fixture.sbin.as_str(),
        "zfs",
        &["list", "-H", "-o", "name", dataset],
        None,
    );
    return asked.0 && asked.1.trim() == dataset;
}

/// What:
///  That the cancel word reverses a removal a kill left,
///  through the wrapper,
///  as the shipped handler answers its request.
/// Why:
///  This is the manual way back the project kept the command for,
///  and only a run shows the report a person reads and the mount it asks for.
///  The handler's sweep runs while the wrapper waits for the receipt,
///  which is the order a person's own run has when the handler's timer fires.
#[test]
fn the_cancel_word_reverses_a_removal_a_kill_left() {
    if !in_the_guest() {
        return;
    }
    let fixture: TheFixture = TheFixture::build(
        PathBuf::from(required(CHECKOUT_VARIABLE)),
        required(POOL_VARIABLE),
        required(SBIN_VARIABLE),
    );
    the_state_a_kill_leaves(&fixture);
    let before: String = the_request(&fixture);
    assert!(
        before.ends_with(":unmount"),
        "the kill left the clone's own `unmount` request: {before}"
    );
    // What: the wrapper's own answer, and whether the handler's sweep answered the request it wrote.
    // Why the sweeps run on a thread of their own:
    //  the command writes its `mount` request and then waits for the handler's receipt,
    //  so the sweep has to run while the wrapper waits, and it has to run only after the request changed,
    //  because a sweep started earlier would answer the `unmount` request the killed removal left and the arm would then
    //  prove nothing.
    //  With the sweeps on their own thread the wrapper itself is run in the foreground through `said`,
    //  whose wait carries `A_WRAPPER_ANSWER_CEILING` and keeps both of its streams.
    //  The two other shapes are not open here: `wait_within` answers a status alone while these assertions read the words
    //  the wrapper printed, and a `try_wait` loop followed by `wait_with_output` names no bound on the wait, which is
    //  the guard's own subject.
    let (output, answered): (Output, bool) = std::thread::scope(|scope| {
        let sweeping: std::thread::ScopedJoinHandle<bool> = scope.spawn(|| {
            for _look in 0..30 {
                if the_request_changed(&fixture, before.as_str()) {
                    let ran: Run = sweep();
                    assert_eq!(
                        ran.status,
                        Some(0),
                        "the handler's sweep answered the request: {}",
                        ran.said
                    );
                    return true;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            return false;
        });
        let answer: Output = said(
            fixture.checkout.as_path(),
            &[
                "monochromatic-git-policy-cli",
                "cancel-worktree-removal",
                SLOT,
            ],
        );
        let answered: bool = sweeping.join().expect("the sweeping thread ends");
        return (answer, answered);
    });
    let text: String = text_of(&output);
    assert!(
        answered,
        "the wrapper wrote a request the handler answered: {text}"
    );
    assert_eq!(
        code_of(&output),
        0,
        "the cancellation reverses the removal: {text}"
    );
    assert!(
        text.contains("cancelled the removal of `fix-flaky-test`"),
        "{text}"
    );
    assert!(
        text.contains("do not come back"),
        "the report names the snapshot the removal destroyed: {text}"
    );
    assert!(
        super::zfs_sweep_guest::mount_row(fixture.place.slot.as_path()).is_some(),
        "the clone stands at its slot again"
    );
    println!("GRAMMAR cancel-killed-removal=reversed status=0");
    println!("GRAMMAR done");
}

/// The path the stand-in's own private copy of the clone stands at,
/// outside the worktree folder the removal removes at once.
const STEAM_HOLDER_COPY: &str = "/root/grammar-steam-holder-copy";
/// The ceiling the stand-in's own end gets.
const HOLDER_END_CEILING: Duration = Duration::from_secs(10);

/// What:
///  A process shaped like Steam's container:
///  a user namespace and a mount namespace of its own,
///  made while the clone is mounted,
///  whose copy of the clone is locked and does not follow the host's unmount.
/// Why:
///  This is the holder a removal without force leaves the clone unmounted
///  for,
///  and it never touches a running Steam or runs outside the guest.
struct ASteamStandIn {
    /// The child running the stand-in,
    /// ended on drop.
    child: Option<std::process::Child>,
}

impl ASteamStandIn {
    /// Start the stand-in while the clone stands at its slot.
    fn started_while_mounted(slot: &Path) -> ASteamStandIn {
        std::fs::create_dir_all(STEAM_HOLDER_COPY).expect("the stand-in's copy folder is made");
        let mut command = Command::new("unshare");
        command.args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "sh",
            "-c",
            "mount --bind \"$1\" \"$2\" && exec sleep 600",
            "sh",
            shown(slot),
            STEAM_HOLDER_COPY,
        ]);
        let child: std::process::Child = spawn_owned(&mut command).expect("the stand-in starts");
        let pid: u32 = child.id();
        let mountinfo: PathBuf = PathBuf::from(format!("/proc/{pid}/mountinfo"));
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            let text: String = std::fs::read_to_string(mountinfo.as_path()).unwrap_or_default();
            if text.contains(STEAM_HOLDER_COPY) {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the stand-in's mount namespace never held its own copy of the clone"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        return ASteamStandIn {
            child: Some(child),
        };
    }

    /// End the stand-in and wait for it,
    /// so its copy is gone and its pid cannot be reused.
    fn ended(mut self) {
        self.end();
    }

    /// Kill and reap the stand-in within its ceiling.
    fn end(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _killed = child.kill();
        let _waited = wait_within(child, HOLDER_END_CEILING);
    }
}

impl Drop for ASteamStandIn {
    fn drop(&mut self) {
        self.end();
    }
}

/// What:
///  The account's `.cache` as a dataset of the guest's pool and the root-owned pin that records it.
/// Why:
///  The removal makes its staging folder under that cache and checks it against the pin
///  before it asks the handler for an unmount.
fn make_the_cache_and_pin(
    sbin: &str,
    pool: &str,
) {
    let cache_dataset: String = format!("{pool}/cache");
    let _destroyed: (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["destroy", "-r", "-f", cache_dataset.as_str()],
        None,
    );
    let cache_path: &str = "/root/.cache";
    let mountpoint: String = format!("mountpoint={cache_path}");
    zfs_ok(
        sbin,
        &[
            "create",
            "-p",
            "-o",
            mountpoint.as_str(),
            cache_dataset.as_str(),
        ],
    );
    let facts: std::fs::Metadata =
        std::fs::metadata(cache_path).expect("the cache's metadata reads");
    let pin: String = format!(
        "{{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"{cache_dataset}\",\"root-inode\":\"{}\",\"device\":\"{}\"}}\n",
        std::os::unix::fs::MetadataExt::ino(&facts),
        std::os::unix::fs::MetadataExt::dev(&facts)
    );
    let directory: PathBuf = PathBuf::from("/var/lib/monochromatic-git-policy-cli");
    std::fs::create_dir_all(directory.as_path()).expect("the pin's folder is made");
    let file: PathBuf = directory.join("user-cache-pin");
    std::fs::write(file.as_path(), pin).expect("the pin is written");
    std::fs::set_permissions(
        file.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o644),
    )
    .expect("the pin holds its mode");
}

/// Whether a clone or snapshot still answers the pool by this name.
fn pool_answers(
    fixture: &TheFixture,
    name: &str,
) -> bool {
    let asked: (bool, String, String) = zfs(
        fixture.sbin.as_str(),
        "zfs",
        &["list", "-H", "-o", "name", name],
        None,
    );
    return asked.0 && asked.1.trim() == name;
}

/// What:
///  The unforced removal of a clone a stand-in only holds a mount copy of:
///  the folder and Git entry go at once,
///  the clone stays unmounted and its destruction is owed,
///  the boot sweep leaves it unmounted,
///  the cancel command says it cannot be cancelled,
///  and the commit service's waiter destroys it when the stand-in ends.
/// Why:
///  Only a real pool,
///  a real namespace holder and the built wrapper show the whole path from the removal to the pool's dataset going,
///  and the guest is
///  where that may run.
#[test]
fn the_unforced_removal_owes_a_mount_only_holders_clone_and_later_destroys_it() {
    if !in_the_guest() {
        return;
    }
    make_the_cache_and_pin(
        required(SBIN_VARIABLE).as_str(),
        required(POOL_VARIABLE).as_str(),
    );
    let fixture: TheFixture = TheFixture::build(
        PathBuf::from(required(CHECKOUT_VARIABLE)),
        required(POOL_VARIABLE),
        required(SBIN_VARIABLE),
    );
    let slot: &Path = fixture.place.slot.as_path();
    std::fs::remove_dir_all(slot.join(".claude"))
        .expect("the clone's untracked copy of the checkout's slots goes");
    std::fs::remove_dir_all(slot.join("git-administered-copy"))
        .expect("the clone's copy of the checkout's administration goes");
    command_ok("git", &["-C", shown(slot), "reset", "--hard", "--quiet"]);
    let guid: DatasetGuid = fixture.guid();
    let snapshot: String = format!("{}@{OWN_SNAPSHOT}", fixture.clone);
    assert!(pool_answers(&fixture, snapshot.as_str()));
    let stand_in: ASteamStandIn = ASteamStandIn::started_while_mounted(slot);
    let before: String = the_request(&fixture);
    let (output, answered): (Output, bool) = std::thread::scope(|scope| {
        let sweeping: std::thread::ScopedJoinHandle<bool> = scope.spawn(|| {
            for _look in 0..60 {
                if the_request_changed(&fixture, before.as_str()) {
                    let ran: Run = sweep();
                    assert_eq!(
                        ran.status,
                        Some(0),
                        "the handler's sweep answered the unmount request: {}",
                        ran.said
                    );
                    return true;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            return false;
        });
        let answer: Output = said(
            fixture.checkout.as_path(),
            &["worktree", "remove", shown(fixture.place.slot.as_path())],
        );
        let answered: bool = sweeping.join().expect("the sweeping thread ends");
        return (answer, answered);
    });
    let text: String = text_of(&output);
    assert!(
        answered,
        "the wrapper wrote an unmount request the handler answered: {text}"
    );
    assert_eq!(
        code_of(&output),
        0,
        "the removal succeeds without force: {text}"
    );
    assert!(
        text.contains("freed later"),
        "one line says the space is freed later: {text}"
    );
    assert!(
        text.contains("waits for"),
        "the line says what it waits for: {text}"
    );
    assert!(
        text.contains("mnt:["),
        "the line names the holder's namespace: {text}"
    );
    assert!(
        !fixture.place.registration.exists(),
        "Git's registration went at once"
    );
    assert!(
        !fixture.place.slot.exists(),
        "the worktree folder went at once"
    );
    assert!(
        !home_folder(fixture.place.common.as_path())
            .join(binding_name(SLOT).as_str())
            .exists(),
        "the binding record went while the plan stays"
    );
    assert!(
        pool_answers(&fixture, fixture.clone.as_str()),
        "the clone remains in the pool"
    );
    assert!(
        pool_answers(&fixture, snapshot.as_str()),
        "no snapshot of the clone was destroyed"
    );
    let plan = read_an_existing_plan(fixture.place.common.as_path(), guid)
        .expect("the plan reads")
        .expect("the owed plan stands");
    assert_eq!(plan.head, HeadWord::Owed, "the plan's head says owed");
    assert!(
        plans_folder(fixture.place.common.as_path())
            .join(guid.file_name())
            .exists(),
        "the plan file stands under the clone's GUID"
    );
    let owed: Run = sweep();
    let line: &str = super::zfs_sweep_guest::line_about(owed.said.as_str(), fixture.clone.as_str())
        .unwrap_or_else(|| panic!("the sweep named the owed clone: {}", owed.said));
    assert!(
        line.contains("owed"),
        "the boot sweep leaves the owed clone unmounted: {line}"
    );
    let cancel: Output = said(
        fixture.checkout.as_path(),
        &[
            "monochromatic-git-policy-cli",
            "cancel-worktree-removal",
            SLOT,
        ],
    );
    let cancelled: String = text_of(&cancel);
    assert_ne!(
        code_of(&cancel),
        0,
        "an owed removal cannot be cancelled: {cancelled}"
    );
    assert!(cancelled.contains("cannot be cancelled"), "{cancelled}");
    println!("GRAMMAR owed-removal=owed status=0");
    let _finished: Vec<String> =
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finish_the_removal_plans_live_and_watch(
            fixture.place.common.as_path(),
        );
    assert!(
        pool_answers(&fixture, fixture.clone.as_str()),
        "the clone waits while the holder runs"
    );
    stand_in.ended();
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    loop {
        if !pool_answers(&fixture, fixture.clone.as_str())
            && read_an_existing_plan(fixture.place.common.as_path(), guid)
                .expect("the plan folder reads")
                .is_none()
        {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the waiter destroyed the clone and removed the plan once the holder ended"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(
        !pool_answers(&fixture, snapshot.as_str()),
        "the clone's own snapshot went with it"
    );
    println!("GRAMMAR owed-destroyed=gone status=0");
    println!("GRAMMAR done");
}
