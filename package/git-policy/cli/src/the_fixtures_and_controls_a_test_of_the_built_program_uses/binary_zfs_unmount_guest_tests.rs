//! What:
//!  Plan step 9's arms in the throwaway guest,
//! on the design's dataset layout:
//!  a clone attached by the built sweep and unmounted by a handler process that did not attach it,
//!  a holder that makes the unmount busy and the checked reattach,
//!  two removals at once,
//!  and the receipt the plain unmount files.
//! Why:
//!  Every claim about a ZFS clone's unmount rests on the guest until this runs,
//!  and the design's M1 and M2 arms are the same scenes at the descriptor level.
//!  The arm runs only where `CLI_GIT_ZFS_UNMOUNT_GUEST` names a disposable guest
//!  and prints `SKIP` everywhere else,
//! so a host run that ran nothing says so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await sweep(); // attached
//! await unmount(); // a fresh handler process unmounts and files done
//! ```

use super::zfs_sweep_guest::{
    CONFIGURATION,
    DESIRED_STATE,
    NONCE,
    PROBE_RECORD_DIRECTORY,
    Run,
    STORE,
    clone_the_checkouts_snapshot,
    command_ok,
    line_about,
    make_the_designs_layout,
    make_the_slot,
    mount_request,
    mount_the_clone_where_no_service_has_a_copy,
    prepare_the_store,
    printed_line_about,
    required,
    sweep,
    write_configuration,
    write_passing_probe_record,
    zfs,
    zfs_ignored,
    zfs_ok,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record::write_record;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_record_reading::{
    RecordReading,
    read_staged_record,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls::LiveStagingCalls;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::passwd_home_of;
use git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::{
    LiveRemovalStagingFolder,
    RemovalStagingFolder,
};
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

/// The variable the guest driver sets for these arms.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_UNMOUNT_GUEST";

/// The pool variable the driver prepared.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_POOL";

/// The OpenZFS userspace variable the driver prepared.
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_SBIN";

/// The checkout variable the driver prepared.
const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_SWEEP_CHECKOUT";

/// The delegated account's user id in the guest image.
const ACCOUNT: u32 = 1000;

/// The account's home,
/// read from the guest's passwd database.
fn account_home() -> String {
    return passwd_home_of(ACCOUNT)
        .expect("the delegated account has a home")
        .to_string_lossy()
        .into_owned();
}

/// The account's `.cache` folder,
/// reached from that home.
fn account_cache() -> String {
    return format!("{}/.cache", account_home());
}

/// The pin's root-owned file.
const PIN: &str = "/var/lib/monochromatic-git-policy-cli/user-cache-pin";

/// The receipts folder.
const RECEIPTS: &str = "/run/git-worktree-clone-mount-results";

/// How long a holder this arm killed may take to be reaped.
/// Why the crate's stop grace:
///  the holder is a `sh` this arm killed one line before,
///  and `STOP_GRACE` is the crate's own bound for a child that was asked to go
///  (`push::watch_clock_marks_and_stopping::STOP_GRACE`,
///  `package/git-policy/cli/src/push/child_watch_clock_marks_and_stopping.rs:79`),
///  five seconds.
///  A `SIGKILL`ed child is reaped at once,
///  so the window covers the kernel and the scheduler alone.
const A_STOPPED_HOLDERS_END_CEILING: Duration =
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;

/// How long one handler of this arm is given to answer.
/// Why the crate's own backstop:
///  a handler is one sweep of the slots and the staging folders of the fixture,
///  and the crate's bound for one command is the supervisor's shared backstop
///  (`supervisor_limits::SHARED.backstop`,
///  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_supervisor_limits.rs:60` to `:64`),
///  ten minutes,
///  which is the figure `NATIVE_GIT_BOUND_SECONDS` names
///  (`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_program_names_and_time_bound.rs:93`).
///  A handler that never answers then fails this arm by name instead of holding the guest run.
const A_HANDLERS_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

/// Whether this run is inside the guest.
fn guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
        );
        return false;
    };
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// One clone's GUID.
fn guid_of(
    sbin: &str,
    clone: &str,
) -> String {
    let (ok, said, _error) = zfs(
        sbin,
        "zfs",
        &["get", "-H", "-o", "value", "guid", clone],
        None,
    );
    assert!(ok, "the GUID of {clone} is read: {said}");
    return said.trim().to_string();
}

/// The staging folder's name for one GUID.
fn staging_name(guid: &str) -> String {
    return format!("monochromatic-git-policy-cli-staging-{guid}");
}

/// Make the account's `.cache` a dataset and record the pin the handler checks.
fn make_the_cache_and_pin(
    sbin: &str,
    pool: &str,
) -> String {
    let cache_dataset: String = format!("{pool}/cache");
    zfs_ignored(sbin, &["destroy", "-r", "-f", cache_dataset.as_str()]);
    std::fs::create_dir_all(account_home()).expect("the account's home is made");
    let cache_mountpoint: String = format!("mountpoint={}", account_cache());
    zfs_ok(
        sbin,
        &[
            "create",
            "-p",
            "-o",
            cache_mountpoint.as_str(),
            cache_dataset.as_str(),
        ],
    );
    // The cache is the account's, whose commands make their staging folders in it.
    command_ok("chown", &["ubuntu:ubuntu", account_cache().as_str()]);
    let facts: std::fs::Metadata =
        std::fs::metadata(account_cache()).expect("the cache's metadata reads");
    let pin: String = format!(
        "{{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"{cache_dataset}\",\"root-inode\":\"{}\",\"device\":\"{}\"}}\n",
        facts.ino(),
        facts.dev()
    );
    let directory: &Path = Path::new(PIN).parent().expect("the pin has a folder");
    std::fs::create_dir_all(directory).expect("the pin's folder is made");
    std::fs::write(PIN, pin).expect("the pin is written");
    std::fs::set_permissions(PIN, std::fs::Permissions::from_mode(0o644))
        .expect("the pin holds its mode");
    return cache_dataset;
}

/// One clone's staging folder.
fn staging_folder_of(guid: &str) -> PathBuf {
    return Path::new(account_cache().as_str()).join(staging_name(guid));
}

/// What:
///  Run one step as the account that owns the checkout.
/// Why:
///  A command of that account makes the staging folder and the claim,
///  and both sides check that they belong to it,
///  while this arm runs as root.
///  The group goes first and comes back last,
///  because only root may change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.setegid(account); process.seteuid(account); try { return run(); } finally { process.seteuid(0); process.setegid(0); }
/// ```
fn as_the_account<T>(run: impl FnOnce() -> T) -> T {
    // What: the groups this process has beside its own one,
    //  read into a list as long as the kernel says it needs.
    // Why:  root's shell gives the group `root` along,
    //  and root's home grants that group nothing.
    //  The kernel reads the group's rights before those of all others,
    //  so a process that kept the group could not pass where the account can.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootsGroups = process.getgroups();
    // ```
    // SAFETY: a size of zero asks for the count alone, and the list then handed over has that many places.
    let roots_groups: Vec<libc::gid_t> = unsafe {
        let count: i32 = libc::getgroups(0, std::ptr::null_mut());
        let places: usize = usize::try_from(count).expect("the groups are counted");
        let mut groups: Vec<libc::gid_t> = vec![0; places];
        assert_eq!(
            libc::getgroups(count, groups.as_mut_ptr()),
            count,
            "the groups are read"
        );
        groups
    };
    let accounts_groups: [libc::gid_t; 1] = [ACCOUNT];
    // SAFETY: the list outlives the call, its length is handed over with it, and the other two calls take plain numbers.
    unsafe {
        assert_eq!(
            libc::setgroups(accounts_groups.len(), accounts_groups.as_ptr()),
            0,
            "root's other groups are laid down"
        );
        assert_eq!(libc::setegid(ACCOUNT), 0, "the account's group is taken");
        assert_eq!(libc::seteuid(ACCOUNT), 0, "the account's user is taken");
    }
    let answer: T = run();
    // SAFETY: as for the calls before.
    unsafe {
        assert_eq!(libc::seteuid(0), 0, "root's user is taken back");
        assert_eq!(libc::setegid(0), 0, "root's group is taken back");
        assert_eq!(
            libc::setgroups(roots_groups.len(), roots_groups.as_ptr()),
            0,
            "root's other groups are taken back"
        );
    }
    return answer;
}

/// What:
///  A command of the account that waits for one clone's unmount:
///  its staging folder and its claim,
///  which stand for a waiting command until the answered value is dropped.
/// Why:
///  The root handler answers no unmount that neither such a claim nor a destruction plan stands for
///  (`sweep_unmount_request_may_be_answered.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waiting = aWaitingCommand(checkout, guid, nonce); // drop it once the handler answered
/// ```
fn a_waiting_command(
    checkout: &Path,
    guid: &str,
    nonce: &str,
) -> LiveRemovalStagingFolder {
    let _gone: std::io::Result<()> = std::fs::remove_dir_all(staging_folder_of(guid));
    let waiting: LiveRemovalStagingFolder = LiveRemovalStagingFolder::new();
    it_waits_for(&waiting, checkout, guid, nonce);
    return waiting;
}

/// Let one waiting command ask for its clone's unmount under a request number.
fn it_waits_for(
    waiting: &LiveRemovalStagingFolder,
    checkout: &Path,
    guid: &str,
    nonce: &str,
) {
    let clone: DatasetGuid = DatasetGuid::parse(guid).expect("the clone GUID parses");
    let common: PathBuf = checkout.join(".git");
    as_the_account(|| return waiting.make_the_folder(clone, common.as_path(), nonce))
        .expect("the account's command makes its staging folder and its claim");
}

/// What:
///  Let the account reach the checkout,
///  which these arms keep under root's home.
/// Why:
///  A command of the account opens the checkout's Git folder for its claim,
///  and root's home lets no other account through.
fn let_the_account_reach(checkout: &Path) {
    let parent: &Path = checkout.parent().expect("the checkout has a parent");
    command_ok("chmod", &["o+x", parent.display().to_string().as_str()]);
}

/// Write the unmount intent on one clone.
fn ask_to_unmount(
    sbin: &str,
    clone: &str,
    nonce: &str,
) {
    zfs_ok(
        sbin,
        &[
            "set",
            format!("{DESIRED_STATE}=v1:{nonce}:unmount").as_str(),
            clone,
        ],
    );
}

/// One receipt's text,
/// or nothing when the handler filed none.
fn receipt(guid: &str) -> Option<String> {
    return std::fs::read_to_string(Path::new(RECEIPTS).join(guid)).ok();
}

/// A source row at the slot,
/// as the guest's mount table prints it.
fn row_at(folder: &Path) -> Option<String> {
    let text: String =
        std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table reads");
    return text
        .lines()
        .find(|line| return line.split(' ').nth(4) == Some(folder.to_string_lossy().as_ref()))
        .map(String::from);
}

/// Whether any line begins with `prefix` and names `dataset`,
/// which a concurrent handler's later line about the same clone does not hide.
fn any_line(
    said: &str,
    prefix: &str,
    dataset: &str,
) -> bool {
    return said
        .lines()
        .any(|line| return line.starts_with(prefix) && printed_line_about(line, dataset));
}

/// Start a holder whose working directory is inside `folder`,
/// and wait until it is there.
fn hold_inside(folder: &Path) -> Child {
    let script: String = format!("cd {} && exec sleep 60", folder.display());
    // What: the holder, started in a group of its own and ended with this test thread however the arm ends.
    // Why:  a holder a failed assertion never reached the end of would keep the clone's mount busy past the arm,
    //  and the guest's own ZFS keeps a reference a lost holder leaves.
    let mut command: Command = Command::new("sh");
    command.args(["-c", script.as_str()]);
    let mut holder: Child = spawn_owned(&mut command).expect("the holder starts");
    let wanted: PathBuf = std::fs::canonicalize(folder).expect("the folder resolves");
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let link: PathBuf = PathBuf::from(format!("/proc/{}/cwd", holder.id()));
        if std::fs::read_link(link).ok() == Some(wanted.clone()) {
            return holder;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = holder.kill();
    // The holder is this arm's own child, so its reap is waited for within `A_STOPPED_HOLDERS_END_CEILING`.
    let _waited: std::io::Result<ExitStatus> = wait_within(holder, A_STOPPED_HOLDERS_END_CEILING);
    panic!("the holder never reached {}", folder.display());
}

/// What:
///  The whole step 9 guest run:
///  the design's layout,
///  one plain unmount by a fresh handler,
///  one busy unmount that reattaches,
///  and two removals at once.
/// Why:
///  Each arm owns its clones and slots for the whole run,
///  and the driver's markers say which arm ran.
#[test]
fn zfs_unmount_guest() {
    if !guest() {
        return;
    }
    let sbin: String = required(SBIN_VARIABLE);
    let pool: String = required(POOL_VARIABLE);
    let checkout: PathBuf = PathBuf::from(required(CHECKOUT_VARIABLE));
    let _ = std::fs::remove_dir_all(checkout.as_path());
    std::fs::create_dir_all(checkout.as_path()).expect("the checkout folder is made");
    let (checkout_dataset, container): (String, String) =
        make_the_designs_layout(sbin.as_str(), pool.as_str(), checkout.as_path());
    // The handler finds the account's home from the checkout's owner, so the fixture checkout is the account's, as the design's repository is.
    command_ok(
        "chown",
        &[
            "--recursive",
            "ubuntu:ubuntu",
            checkout.display().to_string().as_str(),
        ],
    );
    write_configuration(
        checkout.as_path(),
        Some(container.as_str()),
        Some(checkout_dataset.as_str()),
    );
    let_the_account_reach(checkout.as_path());
    write_passing_probe_record();
    prepare_the_store(checkout.as_path());
    // The account makes it, as its Git would: a command of the account puts its claim there, and one that root made
    // refuses it.
    as_the_account(|| return std::fs::create_dir_all(checkout.join(".git/worktrees").as_path()))
        .expect("the Git administration folder is made");
    let cache: String = make_the_cache_and_pin(sbin.as_str(), pool.as_str());

    // M1's positive arm and M2's covered-folder arm: one clone, attached by the sweep, then unmounted by a fresh handler.
    let one: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        "one",
        "nine-one",
        Some(mount_request(NONCE).as_str()),
    );
    make_the_slot(checkout.as_path(), "one");
    let attached: Run = sweep();
    assert!(
        line_about(attached.said.as_str(), one.as_str())
            .is_some_and(|line| return line.starts_with("attached ")),
        "the built sweep attaches the design's clone: {}",
        attached.said
    );
    println!("UNMOUNT attached clone={one}");
    let one_guid: String = guid_of(sbin.as_str(), one.as_str());
    let one_folder: PathBuf = staging_folder_of(one_guid.as_str());
    let one_nonce: &str = "11111111111111111111111111111111";
    let one_waits: LiveRemovalStagingFolder =
        a_waiting_command(checkout.as_path(), one_guid.as_str(), one_nonce);
    ask_to_unmount(sbin.as_str(), one.as_str(), one_nonce);
    let unmounted: Run = sweep();
    drop(one_waits);
    assert!(
        line_about(unmounted.said.as_str(), one.as_str())
            .is_some_and(|line| return line.starts_with("unmounted ")),
        "a fresh handler process unmounts the clone: {}",
        unmounted.said
    );
    let done: String = receipt(one_guid.as_str()).expect("the unmount files its done receipt");
    assert!(done.contains("outcome done"), "the receipt is done: {done}");
    assert!(
        done.contains("operation unmount"),
        "the receipt answers an unmount: {done}"
    );
    assert!(
        row_at(checkout.join(".claude/worktrees/one").as_path()).is_none(),
        "no row is left at the slot"
    );
    assert!(
        std::fs::read_dir(one_folder.as_path())
            .expect("the staging folder lists")
            .next()
            .is_none(),
        "the staging folder is empty"
    );
    zfs_ok(sbin.as_str(), &["destroy", one.as_str()]);
    println!("UNMOUNT plain=unmounted receipt=done destroy=ok");

    // M1's busy arm and the checked reattach: a holder in the clone keeps the unmount busy, and the handler moves the same mount back to its slot.
    let two: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        "two",
        "nine-two",
        Some(mount_request(NONCE).as_str()),
    );
    make_the_slot(checkout.as_path(), "two");
    let two_attached: Run = sweep();
    assert!(
        line_about(two_attached.said.as_str(), two.as_str())
            .is_some_and(|line| return line.starts_with("attached ")),
        "the second clone attaches: {}",
        two_attached.said
    );
    let two_guid: String = guid_of(sbin.as_str(), two.as_str());
    let two_nonce: &str = "22222222222222222222222222222222";
    let two_waits: LiveRemovalStagingFolder =
        a_waiting_command(checkout.as_path(), two_guid.as_str(), two_nonce);
    let two_slot: PathBuf = checkout.join(".claude/worktrees/two");
    let mut holder: Child = hold_inside(two_slot.as_path());
    ask_to_unmount(sbin.as_str(), two.as_str(), two_nonce);
    let busy: Run = sweep();
    assert!(
        line_about(busy.said.as_str(), two.as_str())
            .is_some_and(|line| return line.starts_with("reattached ")),
        "the busy unmount moves the same mount back: {}",
        busy.said
    );
    assert!(
        row_at(two_slot.as_path()).is_some(),
        "the clone's row is back at its slot"
    );
    let cancelled: String =
        receipt(two_guid.as_str()).expect("a busy reattach files its cancelled answer");
    assert!(
        cancelled.contains("operation unmount"),
        "the answer answers the unmount: {cancelled}"
    );
    assert!(
        cancelled.contains("outcome cancelled"),
        "the answer is cancelled: {cancelled}"
    );
    assert!(
        cancelled.contains("failed-step bind-gone"),
        "the answer names the bind gone: {cancelled}"
    );
    let _ = holder.kill();
    // The holder is this arm's own child, so its reap is waited for within `A_STOPPED_HOLDERS_END_CEILING`.
    let _waited: std::io::Result<ExitStatus> = wait_within(holder, A_STOPPED_HOLDERS_END_CEILING);
    println!("UNMOUNT busy=reattached holder=ended");
    let two_again: &str = "33333333333333333333333333333333";
    it_waits_for(&two_waits, checkout.as_path(), two_guid.as_str(), two_again);
    ask_to_unmount(sbin.as_str(), two.as_str(), two_again);
    let after: Run = sweep();
    drop(two_waits);
    assert!(
        line_about(after.said.as_str(), two.as_str())
            .is_some_and(|line| return line.starts_with("unmounted ")),
        "the clone unmounts after its holder ends: {}",
        after.said
    );
    zfs_ok(sbin.as_str(), &["destroy", two.as_str()]);
    println!("UNMOUNT reattach-then-unmounted=true");

    // Two removals at once: each handler removes only its own clone.
    let three: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        "three",
        "nine-three",
        Some(mount_request(NONCE).as_str()),
    );
    let four: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        "four",
        "nine-four",
        Some(mount_request(NONCE).as_str()),
    );
    make_the_slot(checkout.as_path(), "three");
    make_the_slot(checkout.as_path(), "four");
    let both: Run = sweep();
    assert!(
        line_about(both.said.as_str(), three.as_str())
            .is_some_and(|line| return line.starts_with("attached ")),
        "the third clone attaches: {}",
        both.said
    );
    assert!(
        line_about(both.said.as_str(), four.as_str())
            .is_some_and(|line| return line.starts_with("attached ")),
        "the fourth clone attaches: {}",
        both.said
    );
    let three_guid: String = guid_of(sbin.as_str(), three.as_str());
    let four_guid: String = guid_of(sbin.as_str(), four.as_str());
    let three_nonce: &str = "44444444444444444444444444444444";
    let four_nonce: &str = "55555555555555555555555555555555";
    let three_waits: LiveRemovalStagingFolder =
        a_waiting_command(checkout.as_path(), three_guid.as_str(), three_nonce);
    let four_waits: LiveRemovalStagingFolder =
        a_waiting_command(checkout.as_path(), four_guid.as_str(), four_nonce);
    ask_to_unmount(sbin.as_str(), three.as_str(), three_nonce);
    ask_to_unmount(sbin.as_str(), four.as_str(), four_nonce);
    let binary: PathBuf = crate::support_installed_name::installed_name("unmount");
    crate::support_installed_name::install_root_half(binary.as_path());
    let first_link: PathBuf = binary.clone();
    let second_link: PathBuf = binary.clone();
    let first: std::thread::JoinHandle<Output> = std::thread::spawn(move || {
        let mut command: Command = crate::support_installed_name::installed_handler_command();
        // Each concurrent handler is waited for within `A_HANDLERS_CEILING`, so one that never answers ends this arm
        //  by name instead of holding the guest run.
        return output_of_within_bound(&mut command, A_HANDLERS_CEILING)
            .expect("the first concurrent handler starts");
    });
    let second: std::thread::JoinHandle<Output> = std::thread::spawn(move || {
        let _ = &second_link;
        let mut command: Command = crate::support_installed_name::installed_handler_command();
        // The second concurrent handler runs under the same window as the first.
        return output_of_within_bound(&mut command, A_HANDLERS_CEILING)
            .expect("the second concurrent handler starts");
    });
    let first_output: Output = first.join().expect("the first handler ends");
    let second_output: Output = second.join().expect("the second handler ends");
    drop(three_waits);
    drop(four_waits);
    let said: String = format!(
        "{}{}{}{}",
        String::from_utf8_lossy(first_output.stdout.as_slice()),
        String::from_utf8_lossy(first_output.stderr.as_slice()),
        String::from_utf8_lossy(second_output.stdout.as_slice()),
        String::from_utf8_lossy(second_output.stderr.as_slice())
    );
    assert!(
        any_line(said.as_str(), "unmounted ", three.as_str()),
        "the first removal unmounts: {said}"
    );
    assert!(
        any_line(said.as_str(), "unmounted ", four.as_str()),
        "the second removal unmounts: {said}"
    );
    zfs_ok(sbin.as_str(), &["destroy", three.as_str()]);
    zfs_ok(sbin.as_str(), &["destroy", four.as_str()]);
    println!("UNMOUNT two-at-once=both-unmounted");

    zfs_ignored(sbin.as_str(), &["destroy", "-r", "-f", cache.as_str()]);
    let _ = std::fs::remove_file(PIN);
    let _ = std::fs::remove_file(CONFIGURATION);
    let _ = std::fs::remove_dir_all(PROBE_RECORD_DIRECTORY);
    let _ = std::fs::remove_dir_all(STORE);
    let _ = std::fs::remove_dir_all(RECEIPTS);
    println!("UNMOUNT done");
}

/// A fixture folder under `/root`,
/// cleared first.
fn folder(name: &str) -> PathBuf {
    let path: PathBuf = Path::new("/root").join(name);
    let _ = std::fs::remove_dir_all(path.as_path());
    std::fs::create_dir_all(path.as_path()).expect("the fixture folder is made");
    return path;
}

/// The record one handle arm writes before its reopen.
fn record(
    guid: DatasetGuid,
    folder_path: &Path,
    _cache: &std::fs::File,
    boot: &str,
) -> StagedFolderRecord {
    return record_of(guid, folder_path, "tmpfs", boot);
}

/// The record one handle or kill-point arm writes,
/// for a named dataset.
fn record_of(
    guid: DatasetGuid,
    folder_path: &Path,
    dataset: &str,
    boot: &str,
) -> StagedFolderRecord {
    let held: std::fs::File = std::fs::File::open(folder_path).expect("the staging folder opens");
    let identity: StagedFolderIdentity =
        StagedFolderIdentity::of(&held).expect("the staging folder's identity is read");
    let (handle_type, handle): (i32, Vec<u8>) = LiveStagingCalls
        .name_handle(&held)
        .expect("the folder's handle is read");
    let (namespace_device, namespace_inode): (u64, u64) = LiveStagingCalls
        .namespace_pair()
        .expect("the namespace pair is read");
    return StagedFolderRecord {
        component: staging_name(guid.file_name().as_str()),
        dataset: String::from(dataset),
        guid,
        identity,
        handle_type,
        handle,
        nonce: String::from("00112233445566778899aabbccddeeff"),
        namespace_device,
        namespace_inode,
        boot: String::from(boot),
    };
}

/// What:
///  The handle one process writes is reopened from the record by another process.
/// Why:
///  The kernel's `name_to_handle_at` and `open_by_handle_at` are one pair,
///  and only a fresh process can show the record alone is enough to reopen the folder;
///  a host control's recording calls cannot see the kernel's own handle.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "starts this test binary, not the wrapper, for the fresh-process reopen control"
)]
fn zfs_unmount_guest_handle_round_trip() {
    if !guest() {
        return;
    }
    let cache_path: PathBuf = folder("unmount-handle");
    let cache: std::fs::File =
        std::fs::File::open(cache_path.as_path()).expect("the handle cache opens");
    let guid: DatasetGuid = DatasetGuid::parse("9002").expect("the handle GUID parses");
    let folder_path: PathBuf = cache_path.join(staging_name("9002"));
    std::fs::create_dir_all(folder_path.as_path()).expect("the handle folder is made");
    std::fs::set_permissions(
        folder_path.as_path(),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("the handle folder holds 0700");
    let boot: String = LiveStagingCalls.boot().expect("this boot is read");
    let written: StagedFolderRecord = record(guid, folder_path.as_path(), &cache, boot.as_str());
    write_record(&cache, &written).expect("the handle record is written");
    let environment: [(&str, &std::ffi::OsStr); 3] = [
        ("STEP9_HANDLE_CACHE", cache_path.as_os_str()),
        ("STEP9_HANDLE_GUID", std::ffi::OsStr::new("9002")),
        ("STEP9_HANDLE_BOOT", std::ffi::OsStr::new(boot.as_str())),
    ];
    let child: std::process::Output =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "zfs_unmount_guest::zfs_unmount_guest_handle_child",
            environment: environment.as_slice(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        });
    let said: String = String::from_utf8_lossy(child.stdout.as_slice()).to_string()
        + String::from_utf8_lossy(child.stderr.as_slice()).as_ref();
    assert!(
        said.contains("HANDLE reopened=true"),
        "the child reopened the folder from the record: {said}"
    );
    println!("UNMOUNT handle-reopened=true");
}

/// The child half of the handle round trip:
///  it reads only the record,
/// the cache descriptor and the boot.
#[test]
fn zfs_unmount_guest_handle_child() {
    let Ok(cache_path) = std::env::var("STEP9_HANDLE_CACHE") else {
        return;
    };
    let cache_folder: PathBuf = PathBuf::from(cache_path);
    let guid: DatasetGuid = DatasetGuid::parse(
        std::env::var("STEP9_HANDLE_GUID")
            .expect("the child GUID")
            .as_str(),
    )
    .expect("the child GUID parses");
    let boot: String = std::env::var("STEP9_HANDLE_BOOT").expect("the child boot");
    let cache: std::fs::File =
        std::fs::File::open(cache_folder.as_path()).expect("the child cache opens");
    let calls = LiveStagingCalls;
    let reading = read_staged_record(
        &cache,
        guid,
        boot.as_str(),
        cache_folder
            .join(staging_name(guid.file_name().as_str()))
            .as_path(),
        &calls,
    );
    assert!(
        matches!(reading, RecordReading::Current { .. }),
        "the child reads a current record: {}",
        reading.word()
    );
    println!("HANDLE reopened=true");
}

/// What:
///  The four states a killed handler leaves,
/// each finished by a later handler run.
/// Why:
///  The record's whole point is that a later run finishes what an interrupted one left;
///  the states are built directly,
/// because the shipped handler carries no pause seam a kill could be aimed at,
///  and each state is exactly what the pass measured a kill leaving:
///  a staged clone,
/// a left bind,
/// a bind over the slot's clone,
/// and nothing mounted but the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const state of ['staged','between-unmounts','bind-over-slot','none']) { build(state); expect(sweep()).toContain('unmounted'); }
/// ```
#[test]
fn zfs_unmount_guest_kill_points() {
    if !guest() {
        return;
    }
    let sbin: String = required(SBIN_VARIABLE);
    let pool: String = required(POOL_VARIABLE);
    let checkout: PathBuf = PathBuf::from(required(CHECKOUT_VARIABLE));
    let (checkout_dataset, container): (String, String) =
        make_the_designs_layout(sbin.as_str(), pool.as_str(), checkout.as_path());
    command_ok(
        "chown",
        &[
            "--recursive",
            "ubuntu:ubuntu",
            checkout.display().to_string().as_str(),
        ],
    );
    write_configuration(
        checkout.as_path(),
        Some(container.as_str()),
        Some(checkout_dataset.as_str()),
    );
    let_the_account_reach(checkout.as_path());
    write_passing_probe_record();
    prepare_the_store(checkout.as_path());
    // The account makes it, as its Git would: a command of the account puts its claim there, and one that root made
    // refuses it.
    as_the_account(|| return std::fs::create_dir_all(checkout.join(".git/worktrees").as_path()))
        .expect("the Git administration folder is made");
    let _ = make_the_cache_and_pin(sbin.as_str(), pool.as_str());
    let _wall: std::path::PathBuf = std::path::PathBuf::from(account_cache());
    let cache: std::fs::File =
        git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache(
            Path::new(account_home().as_str()),
        )
        .expect("the cache opens");
    let boot: String = LiveStagingCalls.boot().expect("this boot is read");
    // Every staging folder an earlier run left: its bind keeps the folder from being removed, so each folder's mounts go
    // first and the folder with them.
    if let Ok(entries) = std::fs::read_dir(account_cache().as_str()) {
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if !path.file_name().is_some_and(|name| {
                return name
                    .to_string_lossy()
                    .starts_with("monochromatic-git-policy-cli-staging-");
            }) {
                continue;
            }
            // A folder can carry several stacked binds, so each is taken down until nothing is left at the path.
            for _attempt in 0..8 {
                let mut command: Command = Command::new("umount");
                command.arg(path.as_path());
                // The unmount is waited for within `A_HANDLERS_CEILING`; a refusal ends the loop, and a mount the kernel
                //  will not let go still names the window rather than holding the arm.
                let done: std::io::Result<Output> =
                    output_of_within_bound(&mut command, A_HANDLERS_CEILING);
                if done.is_err() || !done.is_ok_and(|answer| return answer.status.success()) {
                    break;
                }
            }
            let _ = std::fs::remove_dir_all(path.as_path());
        }
    }
    for (label, slot) in [
        ("staged", "five"),
        ("between-unmounts", "six"),
        ("bind-over-slot", "seven"),
        ("none", "eight"),
    ] {
        let clone: String = clone_the_checkouts_snapshot(
            sbin.as_str(),
            checkout_dataset.as_str(),
            container.as_str(),
            slot,
            format!("nine-{slot}").as_str(),
            Some(mount_request(NONCE).as_str()),
        );
        make_the_slot(checkout.as_path(), slot);
        let attached: Run = sweep();
        assert!(
            line_about(attached.said.as_str(), clone.as_str())
                .is_some_and(|line| return line.starts_with("attached ")),
            "the {label} clone attaches: {}",
            attached.said
        );
        let guid: DatasetGuid = DatasetGuid::parse(guid_of(sbin.as_str(), clone.as_str()).as_str())
            .expect("the clone GUID parses");
        let folder_path: PathBuf = _wall.join(staging_name(guid.file_name().as_str()));
        // A folder an earlier run left a bind on cannot be removed, so its mounts go first.
        for _attempt in 0..3 {
            let mut command: Command = Command::new("umount");
            command.arg(folder_path.as_path());
            // Each unmount is waited for within `A_HANDLERS_CEILING`, and a refusal is this arm's to ignore.
            let _unmounted: std::io::Result<Output> =
                output_of_within_bound(&mut command, A_HANDLERS_CEILING);
        }
        // The command that finishes the interrupted unmount has its claim before the state is built, because the folder's
        // mounts would hide the folder from it afterwards.
        let nonce: &str = "77777777777777777777777777777777";
        let waits: LiveRemovalStagingFolder =
            a_waiting_command(checkout.as_path(), guid.file_name().as_str(), nonce);
        let slot_path: PathBuf = checkout.join(".claude/worktrees").join(slot);
        let written: StagedFolderRecord =
            record_of(guid, folder_path.as_path(), clone.as_str(), boot.as_str());
        write_record(&cache, &written).expect("the record is written");
        let folder: std::fs::File =
            std::fs::File::open(folder_path.as_path()).expect("the staging folder opens");
        // Every state begins with the bind and its propagation change; the last two also move the clone or take both mounts
        // down, which is what a kill at each of the four points leaves.
        let bind: std::fs::File = LiveStagingCalls
            .bind_the_folder(
                &folder,
                &cache,
                std::ffi::OsStr::new(staging_name(guid.file_name().as_str()).as_str()),
            )
            .expect("the folder binds");
        LiveStagingCalls
            .make_private(&bind)
            .expect("the bind is private");
        drop(bind);
        if label != "bind-over-slot" {
            // The release that left this state kept the checkout's mount private, and the kernel moves no mount whose
            // parent is shared (`man 2 mount`, `MS_MOVE`).
            mount_the_clone_where_no_service_has_a_copy(
                checkout.as_path(),
                slot_path.as_path(),
                clone.as_str(),
            );
            let clone_at_slot: std::fs::File =
                std::fs::File::open(slot_path.as_path()).expect("the clone's slot opens");
            let bind_again: std::fs::File = LiveStagingCalls
                .open_by_name(
                    &cache,
                    std::ffi::OsStr::new(staging_name(guid.file_name().as_str()).as_str()),
                )
                .expect("the bind opens");
            LiveStagingCalls
                .move_clone(&clone_at_slot, &bind_again)
                .expect("the clone moves onto the bind");
            command_ok(
                "mount",
                &["--make-shared", checkout.display().to_string().as_str()],
            );
            drop(clone_at_slot);
            drop(bind_again);
            if label == "between-unmounts" || label == "none" {
                LiveStagingCalls
                    .unmount_top(&folder)
                    .expect("the clone's unmount works");
            }
        }
        if label == "none" {
            // The state a kill between the second unmount and the receipt leaves: nothing mounted, the record standing.
            LiveStagingCalls
                .unmount_top(&folder)
                .expect("the bind's unmount works");
        }
        ask_to_unmount(sbin.as_str(), clone.as_str(), nonce);
        let finished: Run = sweep();
        drop(waits);
        let line: &str = line_about(finished.said.as_str(), clone.as_str()).unwrap_or("");
        assert!(
            line.starts_with("unmounted "),
            "the later run finishes the {label} state: {}",
            finished.said
        );
        assert!(
            receipt(guid.file_name().as_str())
                .is_some_and(|text| return text.contains("outcome done")),
            "the later run files done for {label}"
        );
        assert!(
            row_at(slot_path.as_path()).is_none(),
            "the {label} state leaves no row at the slot"
        );
        zfs_ok(sbin.as_str(), &["destroy", clone.as_str()]);
        println!("UNMOUNT kill={label} finished=unmounted");
    }
    println!("UNMOUNT kill-points=done");
}
