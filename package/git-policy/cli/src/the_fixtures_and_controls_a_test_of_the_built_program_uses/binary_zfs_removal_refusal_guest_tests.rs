//! What:
//!  The removal a person's `git worktree remove` makes through the built wrapper,
//!  on a real file-backed pool,
//!  with the mount handler answering the unmount it asks for:
//!  the clone,
//!  its own snapshots,
//!  its binding and plan and its registration all gone,
//!  and the loss printed in the same invocation;
//!  beside the refusals that stay refusals.
//! Why:
//!  The proof reads `/dev/zfs`,
//!  and a promotion is a real pool's own lineage change:
//!  a promoted clone's transferred snapshots are history the checkout still depends on,
//!  and item 11 measured that destroying one is a loss no promotion restores
//!  (`doc/planning/cli-git-zfs-measurements-owed-before-acceptance.md`,
//!  items 11,
//!  12 and 13).
//!  The host controls answer every seam with a scripted value,
//!  so only this arm shows the order's own writes on the answers a kernel gives,
//!  and the removal's readiness proof is the handler's own:
//!  a sweeper runs beside the wrapper and files the `unmount` receipt the removal waits for,
//!  and the fixture gives the handler what it opens before that receipt:
//!  the account's `.cache` as a dataset of the guest's pool and the root-owned `user-cache` pin that records it,
//!  because the handler opens the checkout owner's `.cache` and checks the pin
//!  before it moves the clone.
//!  It runs where `CLI_GIT_ZFS_REMOVAL_REFUSAL_GUEST` names a disposable guest,
//!  printing `SKIP` everywhere else.
//!  A refusing scene asserts what a refusal leaves:
//!  the plan folder holds no entry,
//!  the clone's intent property still holds what it held,
//!  the binding record's bytes are the ones the add wrote,
//!  and every snapshot and bookmark still stands.
//!  Each scene is about one refusal and carries the force count that reaches it:
//!  the clone stands unmounted from its slot until the last scene attaches it,
//!  so a removal with no force refuses before any proof runs
//!  (`SPEC.md`,
//!  "and it refuses the removal of a clone unmounted from its slot";
//!  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "An unforced removal of an unmounted clone refuses,
//! where no run of the removal read it while it was mounted"),
//!  and a scene that means to reach a proof's own refusal carries one force,
//!  which is the force that refusal names,
//!  because it passes only the states the removal answers for itself.
//!  The way not taken is mounting the clone at its slot before those scenes:
//!  it costs a mount handler's sweep for a clone the arm would have to put back between scenes,
//!  and it reaches no proof either while the slot's registration holds no index
//!  for Git's cleanliness proof to read,
//!  because the slot is added with `--no-checkout`.
//!  The proofs these arms assert refuse at every count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const unmounted = wrapperGit(checkout, ['worktree', 'remove', slot]);
//! expect(unmounted).toContain('is unmounted from its slot');
//! const promoted = wrapperGit(checkout, ['worktree', 'remove', '--force', slot]);
//! expect(promoted).toContain('cannot be proved');
//! ```

use super::zfs_slot_state_guest_fixture::{
    Place,
    guid_of,
    pool_guid_of,
    publish,
};
use super::zfs_sweep_guest::{
    CHECKOUT_VARIABLE,
    NONCE,
    ORIGIN_PREFIX,
    POOL_VARIABLE,
    SBIN_VARIABLE,
    clone_the_checkouts_snapshot,
    command_ok,
    make_the_designs_layout,
    mount_request,
    prepare_the_store,
    required,
    write_configuration,
    write_passing_probe_record,
    zfs,
    zfs_ok,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::{
    EntryKind,
    InventoryEntry,
    InventoryKind,
    InventoryRecord,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::publish_inventory;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    open_or_create_home,
    plans_folder,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
use std::os::unix::fs::PermissionsExt;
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
use std::time::Duration;

/// The variable the guest driver sets for these arms.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_REMOVAL_REFUSAL_GUEST";

/// The slot this arm registers and clones.
const SLOT: &str = "fix-flaky-test";

/// The clone's own snapshot,
/// which is the design's example name for the loss a removal prints.
const OWN_SNAPSHOT: &str = "worktree-own";

/// The account's home,
/// which is the checkout owner's in this guest and the home the handler reads.
const ACCOUNT_HOME: &str = "/root";

/// The root-owned pin the handler checks the account's `.cache` against.
const PIN: &str = "/var/lib/monochromatic-git-policy-cli/user-cache-pin";

/// What:
///  The forces a scene's command carries,
///  in Git's own spelling.
/// Why:
///  A scene is about one refusal,
///  and the force count is what decides which refusals a command reaches,
///  so the count stands at the scene's own call and never inside this helper.
const NO_FORCE: &[&str] = &[];

/// One force,
///  which is what passes the states this removal answers for itself.
const ONE_FORCE: &[&str] = &["--force"];

/// How long one wrapper command of this arm is given to answer.
/// Why the wrapper's own answer ceiling:
///  the removal files one `unmount` request and waits for the handler's receipt,
///  so the command's own promise is the longest a client waits for an answer,
///  `waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING`
///  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs:34`),
///  which is twenty minutes and 3.9 times the longest answer wait measured.
///  A control that waits less than the program's own promise would fail a removal the program still allows,
///  and one that waits for ever holds the whole guest run,
///  so the window is the crate's figure and not a number this arm picks.
const A_WRAPPER_ANSWER_CEILING: Duration = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING;

/// How long a sweeper this arm killed may take to be reaped.
/// Why the crate's stop grace:
///  the sweeper is a `sh` this arm killed a line before,
///  and `STOP_GRACE` is the crate's own bound for a child that was asked to go
///  (`push::watch_clock_marks_and_stopping::STOP_GRACE`,
///  `package/git-policy/cli/src/push/child_watch_clock_marks_and_stopping.rs:79`),
///  five seconds.
///  A `SIGKILL`ed child is reaped at once,
///  so the window covers the kernel and the scheduler alone.
const A_SWEEPERS_END_CEILING: Duration =
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;

/// Whether this run is inside the guest.
fn in_the_guest() -> bool {
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "SKIP worktree_clone_removal_proof_and_plan::refusal_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway mvm guest"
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
///  Run one Git command through the built wrapper,
///  the way a person's shell starts it.
/// Why:
///  Plan step 14's wiring is the removal's command path itself,
///  so the arm proves the refusal a person meets rather than the function behind it.
fn wrapper_git(
    checkout: &Path,
    arguments: &[&str],
) -> Output {
    let bin: PathBuf = PathBuf::from("/root/removal-refusal-bin");
    std::fs::create_dir_all(bin.as_path()).expect("the wrapper's bin folder");
    let home: PathBuf = PathBuf::from("/root/removal-refusal-home");
    std::fs::create_dir_all(home.as_path()).expect("the wrapper's home folder");
    let runtime: PathBuf = PathBuf::from("/root/removal-refusal-runtime");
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
        .args(arguments)
        .current_dir(checkout)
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
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("MONOCHROMATIC_VERBOSE", "true")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid");
    // The wrapper is waited for within `A_WRAPPER_ANSWER_CEILING`, which is the window the program itself gives an
    //  answer, so a command that never answers fails this arm by name instead of holding the guest run.
    return output_of_within_bound(&mut command, A_WRAPPER_ANSWER_CEILING).unwrap_or_else(
        |error| {
            panic!("the wrapper `git {arguments:?}` could not start or did not answer: {error}")
        },
    );
}

/// One command's whole answer as text.
fn said_of(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// What:
///  The wrapper's removal of the bound slot with the forces the scene names,
///  which the removal's own checks must stop,
///  with the lines it printed.
/// Why:
///  Every refusing scene asks the same command and reads a different stop,
///  and a command that ran Git instead would have changed the slot.
///  A scene about the removal's proof carries one force,
///  because the clone stands unmounted from its slot until the last scene attaches it,
///  and an unforced removal refuses there before any proof runs;
///  one force passes exactly the states the removal answers for itself
///  (`SPEC.md`,
///  "No force refuses Git's cleanliness refusal and the two states the answers added,
///  and it refuses the removal of a clone unmounted from its slot").
///  The owner's answer of 2026-11-28 makes the count a person's choice,
///  and this arm picks the one the refusals name.
///  A proof's own refusal refuses at every count,
///  and the scene that meets the unmounted refusal carries none.
fn the_stopped_removal(
    checkout: &Path,
    slot: &Path,
    forces: &[&str],
) -> String {
    let mut arguments: Vec<&str> = vec!["worktree", "remove"];
    arguments.extend_from_slice(forces);
    arguments.push(shown(slot));
    let removed: Output = wrapper_git(checkout, arguments.as_slice());
    let said: String = said_of(&removed);
    assert_eq!(
        removed.status.code(),
        Some(1),
        "a removal the checks stop ends in the wrapper's refusal status: {said}"
    );
    assert!(
        !said.contains("this release has no removal for a clone"),
        "no sentence of this release says a removal does not exist: {said}"
    );
    assert!(
        slot.is_dir(),
        "the slot still holds its pointer and nothing was removed: {said}"
    );
    return said;
}

/// What:
///  Every protected snapshot's and bookmark's identity in one pool subtree,
///  as a sorted set.
/// Why:
///  Promotion moves objects between datasets without changing their GUIDs,
///  so a set of GUIDs is what proves no protected object was lost,
///  where a set of names would read a move as a loss.
fn protected_guids(
    sbin: &str,
    datasets: &[&str],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for dataset in datasets {
        for kind in ["snapshot", "bookmark"] {
            let (ok, said, error): (bool, String, String) = zfs(
                sbin,
                "zfs",
                &["list", "-H", "-p", "-o", "guid", "-r", "-t", kind, dataset],
                None,
            );
            assert!(ok, "the {kind}s of `{dataset}` list: {said}{error}");
            for line in said.lines() {
                let trimmed: &str = line.trim();
                if trimmed.is_empty() || trimmed.contains("no datasets available") {
                    continue;
                }
                // A bookmark carries its source snapshot's GUID, so the kind is what keeps the two apart.
                found.push(format!("{kind}:{trimmed}"));
            }
        }
    }
    found.sort();
    found.dedup();
    return found;
}

/// One dataset's creation transaction group.
fn createtxg_of(
    sbin: &str,
    dataset: &str,
) -> u64 {
    let (ok, said, error): (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["get", "-H", "-p", "-o", "value", "createtxg", dataset],
        None,
    );
    assert!(ok, "`createtxg` of `{dataset}` reads: {said}{error}");
    return said
        .trim()
        .parse()
        .expect("the creation transaction group is a number");
}

/// What:
///  The origin-side inventory the add records for one slot:
///  the checkout's snapshots at or below the origin snapshot's group,
///  and every bookmark it holds.
/// Why:
///  The removal's third check compares the clone's live GUIDs with these,
///  so the fixture must be the add's own record rather than a hand-written list,
///  and the transferred snapshot a promotion moves carries one of these GUIDs.
fn write_the_origin_inventory(
    place: &Place,
    sbin: &str,
) -> InventoryRecord {
    let origin_snapshot: String = format!("{}@{ORIGIN_PREFIX}{NONCE}", place.checkout_dataset);
    let origin_createtxg: u64 = createtxg_of(sbin, origin_snapshot.as_str());
    let mut entries: Vec<InventoryEntry> = Vec::new();
    let (ok, listed, error): (bool, String, String) = zfs(
        sbin,
        "zfs",
        &[
            "list",
            "-H",
            "-p",
            "-o",
            "name,guid,createtxg",
            "-t",
            "snapshot",
            "-r",
            place.checkout_dataset.as_str(),
        ],
        None,
    );
    assert!(ok, "the checkout's snapshots list: {listed}{error}");
    for line in listed.lines() {
        let mut fields = line.split('\t');
        let (Some(name), Some(guid), Some(createtxg)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let group: u64 = createtxg
            .trim()
            .parse()
            .expect("the snapshot's group is a number");
        if group > origin_createtxg {
            continue;
        }
        entries.push(InventoryEntry {
            kind: EntryKind::Snapshot,
            guid: DatasetGuid::parse(guid.trim()).expect("the snapshot's GUID is canonical"),
            createtxg: group,
            name: String::from(
                name.split_once('@')
                    .expect("a snapshot names its dataset")
                    .1,
            ),
        });
    }
    let (bookmarks_ok, bookmarks, bookmarks_error): (bool, String, String) = zfs(
        sbin,
        "zfs",
        &[
            "list",
            "-H",
            "-p",
            "-o",
            "name,guid,createtxg",
            "-t",
            "bookmark",
            "-r",
            place.checkout_dataset.as_str(),
        ],
        None,
    );
    assert!(
        bookmarks_ok,
        "the checkout's bookmarks list: {bookmarks}{bookmarks_error}"
    );
    for line in bookmarks.lines() {
        let mut fields = line.split('\t');
        let (Some(name), Some(guid), Some(createtxg)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        entries.push(InventoryEntry {
            kind: EntryKind::Bookmark,
            guid: DatasetGuid::parse(guid.trim()).expect("the bookmark's GUID is canonical"),
            createtxg: createtxg
                .trim()
                .parse()
                .expect("the bookmark's group is a number"),
            name: String::from(
                name.split_once('#')
                    .expect("a bookmark names its dataset")
                    .1,
            ),
        });
    }
    let home: std::fs::File =
        open_or_create_home(place.common.as_path()).expect("the record home opens");
    let record: InventoryRecord = InventoryRecord {
        kind: InventoryKind::Origin,
        pool_guid: pool_guid_of(sbin, place.pool.as_str()),
        dataset: place.checkout_dataset.clone(),
        dataset_guid: guid_of(sbin, place.checkout_dataset.as_str()),
        bounds: origin_snapshot.clone(),
        bounds_guid: guid_of(sbin, origin_snapshot.as_str()),
        bounds_createtxg: origin_createtxg,
        entries,
    };
    publish_inventory(&home, SLOT, InventoryKind::Origin, &record)
        .expect("the origin inventory publishes once");
    return record;
}

/// One dataset's,
/// snapshot's or bookmark's GUID and creation transaction group,
/// which is the tuple a promotion moves and a bookmark carries.
fn identity_of(
    sbin: &str,
    name: &str,
) -> (u64, u64) {
    let (ok, said, error): (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["get", "-H", "-p", "-o", "value", "guid,createtxg", name],
        None,
    );
    assert!(ok, "`guid,createtxg` of `{name}` reads: {said}{error}");
    let mut values = said.lines();
    let guid: u64 = values
        .next()
        .expect("the GUID is printed")
        .trim()
        .parse()
        .expect("the GUID is a number");
    let group: u64 = values
        .next()
        .expect("the group is printed")
        .trim()
        .parse()
        .expect("the group is a number");
    return (guid, group);
}

/// The clone's current intent property,
/// which no refusal of this release may change.
fn the_intent_of(
    sbin: &str,
    clone: &str,
) -> String {
    let (ok, said, error): (bool, String, String) = zfs(
        sbin,
        "zfs",
        &[
            "get",
            "-H",
            "-p",
            "-o",
            "value",
            DESIRED_STATE_PROPERTY,
            clone,
        ],
        None,
    );
    assert!(ok, "the clone's intent property reads: {said}{error}");
    return said.trim().to_string();
}

/// The binding record's bytes,
/// which no refusal of this release may change.
fn the_binding_bytes(common: &Path) -> Vec<u8> {
    let home: PathBuf = home_folder(common);
    let name: String =
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name(SLOT);
    return std::fs::read(home.join(name)).expect("the binding record the add wrote reads");
}

/// What:
///  The plan folder's entries,
///  which a refusal of this release never creates.
fn the_plan_folder_holds(common: &Path) -> usize {
    return std::fs::read_dir(plans_folder(common)).map_or(0, |entries| return entries.count());
}

/// What:
///  The account's `.cache` as a dataset of the guest's pool,
///  and the root-owned pin that records it.
/// Why:
///  The handler opens the checkout owner's `.cache` and refuses with the
///  `user-cache` step when no dataset stands there,
///  and it reads the pin to prove the mount at `.cache` is that dataset's root
///  (`making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/user_cache_pin.rs`,
///  `open_cache` and `read_pin`).
///  The wrapper makes the per-clone staging folder under this dataset before it asks for the unmount,
///  so the folder the wrapper writes and the mount the handler reads are the same one.
fn make_the_cache_and_pin(
    sbin: &str,
    pool: &str,
) -> String {
    let cache_dataset: String = format!("{pool}/cache");
    let _destroyed: (bool, String, String) = zfs(
        sbin,
        "zfs",
        &["destroy", "-r", "-f", cache_dataset.as_str()],
        None,
    );
    std::fs::create_dir_all(ACCOUNT_HOME).expect("the account's home is made");
    zfs_ok(
        sbin,
        &[
            "create",
            "-p",
            "-o",
            format!("mountpoint={ACCOUNT_HOME}/.cache").as_str(),
            cache_dataset.as_str(),
        ],
    );
    let facts: std::fs::Metadata =
        std::fs::metadata(format!("{ACCOUNT_HOME}/.cache")).expect("the cache's metadata reads");
    let pin: String = format!(
        "{{\"version\":\"v1\",\"kind\":\"user-cache-pin\",\"source\":\"{cache_dataset}\",\"root-inode\":\"{}\",\"device\":\"{}\"}}\n",
        std::os::unix::fs::MetadataExt::ino(&facts),
        std::os::unix::fs::MetadataExt::dev(&facts)
    );
    let directory: &Path = Path::new(PIN).parent().expect("the pin has a folder");
    std::fs::create_dir_all(directory).expect("the pin's folder is made");
    std::fs::write(PIN, pin).expect("the pin is written");
    std::fs::set_permissions(PIN, std::fs::Permissions::from_mode(0o644))
        .expect("the pin holds its mode");
    return cache_dataset;
}

/// What:
///  Plan step 14's refusal arms on a real pool,
///  through the wrapper's own `git worktree remove`:
///  the healthy proof and its loss,
///  a promotion's refusal with every protected object surviving,
///  the reverse promotion's proof,
///  the transferred bookmark and snapshot a promotion leaves,
///  a stale bookmark refused by name,
///  and a same-name replacement clone refused on its GUID.
/// Why:
///  Each arm is a pool's own fact the host controls cannot make,
///  and each changes the pool and not the records,
///  so a refusal that wrote nothing is visible in the folder and the property beside it.
#[test]
fn zfs_removal_refusal_guest() {
    if !in_the_guest() {
        return;
    }
    let pool: String = required(POOL_VARIABLE);
    let sbin: String = required(SBIN_VARIABLE);
    let checkout: PathBuf = PathBuf::from(required(CHECKOUT_VARIABLE));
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
    let slot: PathBuf = worktrees.join(SLOT);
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
    let slot_identity: FolderIdentity =
        FolderIdentity::of_folder(slot.as_path()).expect("the underlay's identity reads");
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the underlay pointer reads");
    write_passing_probe_record();
    prepare_the_store(checkout.as_path());
    write_configuration(checkout.as_path(), None, None);
    // The handler reads the account's home from the checkout's owner, so the fixture's cache and its pin are made for
    // that account: the wrapper runs as root here, and root owns the checkout this arm just made.
    let cache: String = make_the_cache_and_pin(sbin.as_str(), pool.as_str());
    let clone: String = clone_the_checkouts_snapshot(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        SLOT,
        NONCE,
        Some(mount_request(NONCE).as_str()),
    );
    // The clone's own snapshot, which is the name a removal prints as lost.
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
    publish(&place, Phase::Filled, sbin.as_str(), SLOT);
    let origin_snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}{NONCE}");
    // The checkout's own bookmark is part of the history a removal refuses to inherit, and it is what the origin-side
    // inventory records beside the snapshots.
    zfs_ok(
        sbin.as_str(),
        &[
            "bookmark",
            origin_snapshot.as_str(),
            format!("{checkout_dataset}#from-checkout").as_str(),
        ],
    );
    write_the_origin_inventory(&place, sbin.as_str());
    let intent: String = the_intent_of(sbin.as_str(), clone.as_str());
    let binding: Vec<u8> = the_binding_bytes(common.as_path());

    // The identities the whole arm holds from here: the origin snapshot's own tuple, which a promotion moves without
    // changing, and every protected snapshot and bookmark.
    let recorded_tuple: (u64, u64) = identity_of(sbin.as_str(), origin_snapshot.as_str());
    let protected: Vec<String> =
        protected_guids(sbin.as_str(), &[checkout_dataset.as_str(), clone.as_str()]);
    assert!(
        protected.len() >= 3,
        "the arm read the checkout's snapshot and the clone's own: {protected:?}"
    );

    // Scene 1: the clone stands on its dataset and nothing is mounted at its slot, so a removal with no force refuses
    // before any proof runs and before it writes anything. This is the refusal the merge of `b5fda7dced` added, and no
    // other scene of this arm reads it: every scene below that means to reach the removal's proof carries the one force
    // this sentence names (`SPEC.md`,
    // "and it refuses the removal of a clone unmounted from its slot").
    assert!(
        super::zfs_sweep_guest::mount_row(slot.as_path()).is_none(),
        "the clone stands unmounted from its slot before this scene asks for the removal"
    );
    let unmounted: String = the_stopped_removal(checkout.as_path(), slot.as_path(), NO_FORCE);
    assert!(
        unmounted.contains(&format!(
            "the clone bound to the slot `{SLOT}` is unmounted from its slot"
        )),
        "an unforced removal of an unmounted clone names the refusal it met: {unmounted}"
    );
    assert!(
        unmounted.contains(&format!(
            "run `git worktree remove --force -- {SLOT}`, which destroys the clone"
        )),
        "the refusal names the one force that passes it: {unmounted}"
    );
    assert!(
        !unmounted.contains("Nothing was destroyed, and no plan was written."),
        "this scene meets the unmounted-clone refusal and no proof's sentence: {unmounted}"
    );
    assert_eq!(
        protected_guids(sbin.as_str(), &[checkout_dataset.as_str(), clone.as_str()]),
        protected,
        "the unmounted-clone refusal destroyed no snapshot and no bookmark"
    );
    assert_eq!(the_plan_folder_holds(common.as_path()), 0);
    assert_eq!(
        the_intent_of(sbin.as_str(), clone.as_str()),
        intent,
        "the unmounted-clone refusal filed no intent of its own"
    );
    assert_eq!(
        the_binding_bytes(common.as_path()),
        binding,
        "the unmounted-clone refusal rewrote no binding record"
    );
    println!("REMOVAL-ARMS unmounted-clone=refused force=none clone=stands plan=nothing");

    // Scene 2: an administrator promotes the clone, and the removal with one force passes the unmounted-clone refusal,
    // reads the removal's proof, and refuses there before any delete: the pool answers the checkout's dataset as the
    // clone's origin where the add recorded the checkout's snapshot
    // (`removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/lineage_proof.rs`, the origin check).
    // The promotion moves the origin snapshot's own tuple under the clone without changing it, and a bookmark made from
    // that snapshot carries the tuple, which is item 13's measurement.
    // The inherited-history check stands after the origin check and refuses the same clone for the same history
    // (`lineage_proof.rs`, `prove_every_object_belongs`), so a second removal of this clone can meet only this refusal
    // again: the scene below reads both facts through one command.
    zfs_ok(sbin.as_str(), &["promote", clone.as_str()]);
    let promoted: String = the_stopped_removal(checkout.as_path(), slot.as_path(), ONE_FORCE);
    assert!(
        promoted.contains(&format!("the clone of the slot `{SLOT}` cannot be proved:")),
        "the proof's refusal names the clone it could not prove: {promoted}"
    );
    assert!(
        promoted.contains(&format!("the clone `{clone}` has origin")),
        "the refusal names which field disagreed: {promoted}"
    );
    assert!(
        promoted.contains(&format!("the add recorded `{origin_snapshot}`")),
        "the refusal names the origin the add recorded: {promoted}"
    );
    assert!(
        promoted.contains("Nothing was destroyed, and no plan was written."),
        "the proof's refusal says what it left: {promoted}"
    );
    assert!(
        promoted.contains(&format!(
            "Two forces pass this refusal: `git worktree remove --force --force -- {SLOT}`"
        )),
        "the proof's refusal names the count that passes it: {promoted}"
    );
    assert!(
        !promoted.contains("the lineage proof a removal makes passed"),
        "a promoted clone's proof does not pass: {promoted}"
    );
    let transferred: String = format!("{clone}@{ORIGIN_PREFIX}{NONCE}");
    let (transferred_guid, transferred_group): (u64, u64) =
        identity_of(sbin.as_str(), transferred.as_str());
    assert_eq!(
        (transferred_guid, transferred_group),
        recorded_tuple,
        "a promotion moves the origin snapshot's tuple under the clone without changing it"
    );
    assert!(
        transferred_group <= createtxg_of(sbin.as_str(), clone.as_str()),
        "the transferred snapshot is older than the clone, which is how the proof tells it from the clone's own"
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "bookmark",
            transferred.as_str(),
            format!("{clone}#from-origin").as_str(),
        ],
    );
    assert_eq!(
        identity_of(sbin.as_str(), format!("{clone}#from-origin").as_str()),
        recorded_tuple,
        "a bookmark made from a transferred snapshot carries that snapshot's tuple"
    );
    // The bookmark carries the transferred snapshot's GUID, so a set of identities cannot be equal by it: what the arm
    // can show is that every identity it read before the promotion is still there, which is what "every protected object
    // survives" means.
    let after: Vec<String> =
        protected_guids(sbin.as_str(), &[checkout_dataset.as_str(), clone.as_str()]);
    for identity in &protected {
        assert!(
            after.contains(identity),
            "`{identity}` survived the refusal, and the pool now lists {after:?}"
        );
    }
    assert_eq!(the_plan_folder_holds(common.as_path()), 0);
    assert_eq!(
        the_intent_of(sbin.as_str(), clone.as_str()),
        intent,
        "the proof's refusal filed no intent of its own"
    );
    assert_eq!(
        the_binding_bytes(common.as_path()),
        binding,
        "the proof's refusal rewrote no binding record"
    );
    println!(
        "REMOVAL-ARMS promoted=refused force=one refusal=the-clone-cannot-be-proved inherited-tuple=measured guid={transferred_guid} group={transferred_group}"
    );

    // Scene 3: the reverse promotion restores the recorded lineage, which is the pool's own change and no removal.
    // The bookmarks follow the snapshot they were made from, so the reverse promotion puts the transferred one back
    // under the checkout.
    zfs_ok(sbin.as_str(), &["promote", checkout_dataset.as_str()]);
    zfs_ok(
        sbin.as_str(),
        &[
            "destroy",
            format!("{checkout_dataset}#from-origin").as_str(),
        ],
    );
    assert_eq!(
        identity_of(sbin.as_str(), origin_snapshot.as_str()),
        recorded_tuple,
        "the reverse promotion puts the origin snapshot's tuple back under the checkout"
    );
    println!("REMOVAL-ARMS reverse-promotion=restored-lineage");

    // Scene 4: a bookmark one of the clone's own live snapshots explains is a loss the healthy removal prints; one whose
    // snapshot the kernel destroyed is refused by name.
    zfs_ok(
        sbin.as_str(),
        &[
            "bookmark",
            format!("{clone}@{OWN_SNAPSHOT}").as_str(),
            format!("{clone}#from-own").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &["snapshot", format!("{clone}@gone").as_str()],
    );
    zfs_ok(
        sbin.as_str(),
        &[
            "bookmark",
            format!("{clone}@gone").as_str(),
            format!("{clone}#from-gone").as_str(),
        ],
    );
    zfs_ok(
        sbin.as_str(),
        &["destroy", format!("{clone}@gone").as_str()],
    );
    let refused: String = the_stopped_removal(checkout.as_path(), slot.as_path(), ONE_FORCE);
    assert!(
        refused.contains(&format!("`{clone}#from-gone`")),
        "the refused bookmark is named: {refused}"
    );
    assert!(
        refused.contains(
            "the removal stops before its first delete with every snapshot and bookmark still there"
        ),
        "{refused}"
    );
    // The bookmark rule is the one refusal one force does not pass: its sentence names the two forces that do, built from
    // the count the rule keeps rather than written by hand (`removal_force_refusal_sentences.rs`).
    assert!(
        refused.contains(
            "`git worktree remove --force --force <slot>` is the spelling that passes this refusal"
        ),
        "the bookmark rule names the count that passes it: {refused}"
    );
    assert!(
        !refused.contains("Nothing was destroyed, and no plan was written."),
        "the bookmark rule's own sentence says what it left rather than a proof's: {refused}"
    );
    println!(
        "REMOVAL-ARMS bookmark-stale=refused force=one refusal=bookmarks-refused name={clone}#from-gone"
    );
    // The refused bookmark is this arm's own debris: it goes, so the arm below starts from a clone the rule passes.
    zfs_ok(
        sbin.as_str(),
        &["destroy", format!("{clone}#from-gone").as_str()],
    );

    // Scene 5: the whole removal through the built wrapper, with the mount handler answering the unmount it asks for.
    // The clone is attached first, so the unmount is a real unmount at a real slot rather than a state the arm assumed,
    // and the removal carries one force because the slot was added with `--no-checkout`: its registration holds no index
    // for Git's cleanliness proof to read, which one force passes.
    let attached: super::zfs_sweep_guest::Run = super::zfs_sweep_guest::sweep();
    assert_eq!(
        attached.status,
        Some(0),
        "the handler's sweep attaches the clone: {}",
        attached.said
    );
    let mounted: Output = {
        let mut command: Command = Command::new("findmnt");
        command.args([
            "--noheadings",
            "--output",
            "SOURCE",
            "--target",
            shown(slot.as_path()),
        ]);
        // The mount table is read within `A_WRAPPER_ANSWER_CEILING`, so a kernel that never answers the read fails this
        //  arm by name instead of holding the guest run.
        output_of_within_bound(&mut command, A_WRAPPER_ANSWER_CEILING)
            .expect("findmnt reads this guest's mount table")
    };
    assert!(
        String::from_utf8_lossy(mounted.stdout.as_slice()).contains(clone.as_str()),
        "the clone stands at the slot before the removal asks for its unmount"
    );
    // A sweeper runs beside the wrapper, because the removal files one `unmount` request and waits for the handler's
    // receipt: no second pass of this arm can answer a request the wrapper has not filed yet.
    // It is the arm's own child (`spawn_owned`), so it leads a process group of its own and the test thread's fixtures
    // end it however this arm ends.
    let sweeper_binary: PathBuf = super::support_installed_name::installed_name("sweep");
    let sweeper_words: Vec<String> =
        super::support_installed_name::handler_words(sweeper_binary.as_path());
    let mut sweeper_command: Command = Command::new("sh");
    sweeper_command
        .args([
            "-c",
            "while :; do \"$@\" >/dev/null 2>&1; sleep 1; done",
            "sweeper",
            sweeper_words[0].as_str(),
        ])
        .args(sweeper_words.iter().skip(1))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut sweeper: Child =
        spawn_owned(&mut sweeper_command).expect("the sweeper starts under the installed name");
    // One force, which is Git's own spelling for a worktree a person means to be rid of: the slot was made with
    //  `--no-checkout`, so its registration holds no index for the cleanliness proof to read, and an unforced removal
    //  refuses there. Two forces stay refused by the removal itself, which is that arm's.
    let removal: Output = wrapper_git(
        checkout.as_path(),
        &["worktree", "remove", "--force", shown(slot.as_path())],
    );
    let said: String = said_of(&removal);
    // The sweeper is this arm's own child, and it ends here whether the assertions pass or not; the reap after the
    //  kill waits within `A_SWEEPERS_END_CEILING`, so a child the kernel will not let go names that window.
    let _killed: std::io::Result<()> = sweeper.kill();
    let _waited: std::io::Result<ExitStatus> = wait_within(sweeper, A_SWEEPERS_END_CEILING);
    assert_eq!(
        removal.status.code(),
        Some(0),
        "the removal of a slot a whole managed clone is bound to finishes: {said}"
    );
    assert!(
        said.contains(&format!(
            "the ZFS worktree clone at `{SLOT}` (dataset `{clone}`) is destroyed"
        )),
        "the loss names the slot, its dataset and the destroy, in the same invocation: {said}"
    );
    assert!(
        said.contains(&format!("destroyed snapshot {clone}@{OWN_SNAPSHOT}")),
        "every snapshot the removal destroyed is named: {said}"
    );
    assert!(
        said.contains("bookmark(s) went with the clone's head and cannot be restored"),
        "the bookmark the head took is named as a loss: {said}"
    );
    assert!(
        said.contains("The removal's plan, binding and inventories are gone."),
        "the records are removed and the slot is free for the next add: {said}"
    );
    let clone_gone: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["list", "-H", "-o", "name", clone.as_str()],
        None,
    );
    assert!(!clone_gone.0, "the clone dataset is gone: {}", clone_gone.1);
    let snapshot_gone: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &[
            "list",
            "-H",
            "-o",
            "name",
            "-t",
            "snapshot",
            format!("{clone}@{OWN_SNAPSHOT}").as_str(),
        ],
        None,
    );
    assert!(
        !snapshot_gone.0,
        "the clone's own snapshot is gone: {}",
        snapshot_gone.1
    );
    assert_eq!(
        the_plan_folder_holds(common.as_path()),
        0,
        "no destruction plan stands after a finished removal"
    );
    assert!(
        !home_folder(common.as_path())
            .join(
                git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name(
                    SLOT
                )
            )
            .exists(),
        "the binding record is removed with the other records"
    );
    assert!(
        !common.join("worktrees").join(SLOT).exists(),
        "the Git registration is removed"
    );
    assert!(
        !slot.exists(),
        "the slot folder is gone with the underlay pointer it held"
    );
    println!(
        "REMOVAL-ARMS whole-removal=done clone=gone snapshots=gone records=gone unmount=the-handler"
    );

    // The fixture's own cleanup, which is this arm's and no record's.
    let _unmounted: (bool, String, String) = zfs(
        sbin.as_str(),
        "zfs",
        &["unmount", checkout_dataset.as_str()],
        None,
    );
    zfs_ok(
        sbin.as_str(),
        &["destroy", "-r", "-f", format!("{pool}/step8").as_str()],
    );
    zfs_ok(sbin.as_str(), &["destroy", "-r", "-f", cache.as_str()]);
    let _cleared: std::io::Result<()> = std::fs::remove_dir_all(checkout.as_path());
    println!("REMOVAL-ARMS done");
}
