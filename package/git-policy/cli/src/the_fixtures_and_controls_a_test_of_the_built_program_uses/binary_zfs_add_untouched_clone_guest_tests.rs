//! Guest controls of the settle that destroys a clone nobody wrote into without comparing it.
//! The checkout's write log is opened by an `fsync` before each add,
//! so a fresh clone of its snapshot counts written space although nobody touched it
//! (`package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`).
//! The refusal that makes an add start again is a commit on the main checkout between the capture and the snapshot.

use super::*;

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE;

/// The holds' release file of these controls.
const RELEASE: &str = "/root/zfs-untouched-clone-release";

/// The controls of a first copy a program holds at the moment it is thrown away.
#[path = "binary_zfs_add_held_copy_guest_tests.rs"]
mod held_copy;

/// How the settle of an add is to answer whether a clone ZFS wrote into was changed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Asking {
    /// The pool is asked for the objects it rewrote,
    /// which root may ask.
    ThePool,
    /// The pool is not asked,
    /// and every entry's change time is walked,
    /// as for an account without the permission.
    TheWalk,
}

/// The switch that makes a test build's add not ask the pool.
const NO_OBJECT_LIST_SWITCH: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_ASKS_NO_OBJECT_LIST";

/// Access times off for the checkout and the clones made of it,
/// as long as the value lives.
/// The owner's datasets have them off;
/// with them on,
/// the proof's own reads write access times into the clone.
struct AccessTimesOff(Fixture);

impl AccessTimesOff {
    fn of(fixture: &Fixture) -> AccessTimesOff {
        for dataset in [fixture.checkout(), fixture.container()] {
            fixture.zfs_ok(&["set", "atime=off", dataset.as_str()]);
        }
        return AccessTimesOff(<Fixture as Clone>::clone(fixture));
    }
}

impl Drop for AccessTimesOff {
    fn drop(&mut self) {
        for dataset in [self.0.checkout(), self.0.container()] {
            let _restored: Output = self.0.zfs(&["inherit", "atime", dataset.as_str()]);
        }
    }
}

/// Make one synchronous write in the checkout,
/// so the origin snapshot's write log header is not clean.
fn open_the_checkouts_write_log(fixture: &Fixture) {
    use std::io::Write as _;
    let mut probe: std::fs::File = std::fs::File::create(fixture.common().join("write-log-probe"))
        .expect("the probe file opens");
    probe
        .write_all(b"one synchronous write\n")
        .expect("the probe writes");
    probe.sync_all().expect("the probe reaches the write log");
}

/// What:
///  The space a fresh clone counts as written read directly after its clone request
///  equals the space read after a pool sync,
///  for an origin whose log header is not zero and one whose is zero.
/// Why:
///  The add records that value right after the clone request returns,
///  without syncing the pool,
///  because OpenZFS wrote the clone's zeroed log header inside the clone's own transaction group
///  (`package/git-policy/cli/doc/why-a-fresh-copy-counts-as-written-to.md`,
///  "The cause found").
#[test]
fn a_fresh_clone_written_space_matches_after_a_pool_sync_without_extra_write_rounds() {
    if !guest() {
        return;
    }
    /// How many fresh clones of each origin the control samples.
    const SAMPLES: usize = 3;
    let fixture: Fixture = Fixture::prepare();
    let parent: String = format!("{}/written-space-test", fixture.pool);
    fixture.zfs_ok(&["create", "-o", "mountpoint=none", parent.as_str()]);
    for (origin_kind, dirty) in [("clean", false), ("dirty", true)] {
        let origin: String = format!("{parent}/{origin_kind}");
        let mount: PathBuf = PathBuf::from(format!("/root/zfs-written-origin-{origin_kind}"));
        if dirty {
            let mount_option: String = format!("mountpoint={}", mount.display());
            fixture.zfs_ok(&["create", "-o", mount_option.as_str(), origin.as_str()]);
            if fixture.zfs_value("mounted", origin.as_str()) != "yes" {
                fixture.zfs_ok(&["mount", origin.as_str()]);
            }
            write_a_synced_probe(mount.as_path());
        } else {
            fixture.zfs_ok(&["create", origin.as_str()]);
        }
        for sample in 0..SAMPLES {
            let snapshot: String = format!("{origin}@sample{sample}");
            fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
            let clone: String = format!("{parent}/{origin_kind}-clone-{sample}");
            fixture.zfs_ok(&["clone", snapshot.as_str(), clone.as_str()]);
            let direct: u64 = written_of_a_clone(&fixture, clone.as_str(), snapshot.as_str());
            if dirty {
                assert_ne!(
                    direct, 0,
                    "the clone of the dirty origin wrote the zeroed log header"
                );
            } else {
                assert_eq!(direct, 0, "the clone of the clean origin wrote nothing");
            }
            fixture.zpool_ok(&["sync", fixture.pool.as_str()]);
            let synced: u64 = written_of_a_clone(&fixture, clone.as_str(), snapshot.as_str());
            assert_eq!(
                direct, synced,
                "the direct reading of {clone} equals the reading after a pool sync"
            );
            fixture.zfs_ok(&["destroy", clone.as_str()]);
            fixture.zfs_ok(&["destroy", snapshot.as_str()]);
        }
        if dirty {
            fixture.zfs_ok(&["unmount", origin.as_str()]);
        }
        fixture.zfs_ok(&["destroy", origin.as_str()]);
    }
    fixture.zfs_ok(&["destroy", "-r", parent.as_str()]);
}

/// Write one file and flush it into the origin's write log.
fn write_a_synced_probe(mount: &Path) {
    use std::io::Write as _;
    let mut probe: std::fs::File =
        std::fs::File::create(mount.join("written-probe")).expect("the probe file opens");
    probe
        .write_all(b"one synchronous write\n")
        .expect("the probe writes");
    probe.sync_all().expect("the probe reaches the write log");
}

/// The space `clone` references that `snapshot` does not,
/// read from the pool now.
fn written_of_a_clone(
    fixture: &Fixture,
    clone: &str,
    snapshot: &str,
) -> u64 {
    let property: String = format!("written@{snapshot}");
    let read: Output = fixture.zfs(&["get", "-Hp", "-o", "value", property.as_str(), clone]);
    assert!(
        read.status.success(),
        "the written space of {clone} reads: {}",
        String::from_utf8_lossy(read.stderr.as_slice())
    );
    return String::from_utf8_lossy(read.stdout.as_slice())
        .trim()
        .parse()
        .expect("the written space is a number");
}

/// The written space the add recorded for its new clone.
fn recorded_written_space(
    fixture: &Fixture,
    name: &str,
) -> u64 {
    let text: String =
        std::fs::read_to_string(fixture.home().join(format!("{name}.clone-written")))
            .expect("the add recorded what its new clone counts as written");
    return text
        .lines()
        .find_map(|line| return line.strip_prefix("written="))
        .and_then(|number| return number.parse().ok())
        .expect("the record holds a number");
}

/// The pool's history,
/// with the events the kernel logs for itself.
fn pool_history(fixture: &Fixture) -> String {
    let output: Output = fixture.openzfs("zpool", &["history", "-i", fixture.pool.as_str()]);
    assert!(output.status.success(), "zpool history answers");
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// What the pool logged after `before` was read,
/// found by `before`'s last line:
/// the history is a ring that drops its oldest lines,
/// so a length taken earlier points nowhere later.
fn logged_since(
    fixture: &Fixture,
    before: &str,
) -> String {
    let after: String = pool_history(fixture);
    // The answer ends with an empty line, and one line alone can be logged twice within its second.
    let lines: Vec<&str> = before.trim_end().lines().collect();
    let last: String = lines[lines.len().saturating_sub(3)..].join("\n");
    let (_older, since) = after
        .rsplit_once(last.as_str())
        .expect("the history still holds the last lines read before");
    return String::from(since);
}

/// The record of where the last add spent its time.
fn last_add_timing(fixture: &Fixture) -> String {
    let text: String = std::fs::read_to_string(fixture.common().join(ADD_TIMING_FILE))
        .expect("the add timing file reads");
    return String::from(text.lines().last().expect("the add wrote a timing record"));
}

/// One add held at the given steps,
/// each hold consumed so the next attempt waits again.
fn start_a_held_add(
    fixture: &Fixture,
    name: &str,
    holds: &str,
) -> (Child, PathBuf, RootHalfWithoutTheRequest) {
    return start_a_held_add_asking(fixture, name, holds, Asking::ThePool);
}

fn start_a_held_add_asking(
    fixture: &Fixture,
    name: &str,
    holds: &str,
    asking: Asking,
) -> (Child, PathBuf, RootHalfWithoutTheRequest) {
    return start_a_held_add_with(fixture, name, holds, asking, &[]);
}

/// The program that ends processes by their command line.
const PROCESS_ENDER: &str = "/usr/bin/pkill";

/// How the command line of every commit service reads.
const SERVICE_COMMAND_LINE: &str = "monochromatic-git-policy-cli service run";

/// What:
///  End every commit service an earlier arm left running,
///  and wait one poll of the handler for them to be gone.
/// Why:
///  Every arm's repository stands at the same path,
///  so a service of an earlier arm watches this arm's queue,
///  and would take its work without its holds and switches.
fn end_the_services_of_earlier_arms() {
    let mut ender: Command = Command::new(PROCESS_ENDER);
    ender.args(["--signal", "KILL", "--full", SERVICE_COMMAND_LINE]);
    // It answers 1 where no service runs, which is as good.
    let _ended: Output = output_of_within_bound(&mut ender, COMMAND_CEILING)
        .expect("the program that ends processes answers");
    std::thread::sleep(POLL);
}

/// The same with further variables for the add and for the commit service it starts.
fn start_a_held_add_with(
    fixture: &Fixture,
    name: &str,
    holds: &str,
    asking: Asking,
    variables: &[(&str, &str)],
) -> (Child, PathBuf, RootHalfWithoutTheRequest) {
    // What: the installed root half is one that does not know the request, so the add falls back at once.
    // Why:  these controls commit during the capture hold, which refuses the proof only in the older order.
    let old_root_half: RootHalfWithoutTheRequest = fixture.root_half_without_the_request();
    let release: PathBuf = PathBuf::from(RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    fixture.prepare_repeated_capture(name);
    open_the_checkouts_write_log(fixture);
    end_the_services_of_earlier_arms();
    let mut command: Command = fixture.add_command(name, None);
    // A commit service keeps the environment it started with, so each arm's add starts one of its own, which
    // keeps the arm's holds and switches.
    let runtime: PathBuf = arm_runtime(name);
    command
        .env("XDG_RUNTIME_DIR", runtime.as_path())
        .env(
            "CLI_GIT_TEST_ONLY_SESSION_RUNTIME_DIRECTORY",
            runtime.as_path(),
        )
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP", holds)
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str())
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_CONSUME", "1");
    if asking == Asking::TheWalk {
        command.env(NO_OBJECT_LIST_SWITCH, "1");
    }
    for (variable, value) in variables {
        command.env(variable, value);
    }
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    return (child, release, old_root_half);
}

/// The switch that makes every look at every entry of a test build take at least this many milliseconds.
const LOOK_TAKES_SWITCH: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_LOOK_AT_EVERY_ENTRY_TAKES_MS";

/// How long the timed control makes such a look take:
/// longer than the fixture's add takes from the refused proof to its end.
/// On a rented guest whose pool took 9 seconds for two snapshots and 12 for two clones,
/// an add that looked ran 107 seconds after the refused proof with looks of 30 seconds,
/// so the bound leaves a slow guest's snapshot and clone several times over.
const LOOK_TAKES: Duration = Duration::from_secs(90);

/// The runtime folder of the commit service one arm's add starts.
fn arm_runtime(name: &str) -> PathBuf {
    let runtime: PathBuf = PathBuf::from("/run/cli-git-arm").join(format!("set-aside-{name}"));
    std::fs::create_dir_all(runtime.as_path()).expect("the arm's runtime folder");
    std::fs::set_permissions(runtime.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the runtime folder is private");
    return runtime;
}

/// Release every further hold of a held add until it ends,
/// and answer what it said.
fn release_until_the_add_ends(
    fixture: &Fixture,
    child: Child,
    release: &Path,
    held: String,
) -> Output {
    std::fs::write(release, b"release\n").expect("the control releases the add");
    let mut seen: String = held;
    while let Some(next) =
        fixture.serve_the_real_handler_until_the_next_hold_or_end(&child, release, seen.as_str())
    {
        seen = next;
        std::fs::write(release, b"release\n").expect("the control releases the add");
    }
    return output_of_the_started_child(child);
}

/// The bindings of the clones adds set aside and the commit service has not removed,
/// each with the name its records are filed under.
fn set_aside_clones(fixture: &Fixture) -> Vec<(String, BindingRecord)> {
    let Ok(listing) = std::fs::read_dir(fixture.home().join("given-up-clones")) else {
        return Vec::new();
    };
    let mut found: Vec<(String, BindingRecord)> = Vec::new();
    for entry in listing.flatten() {
        let Ok(key) = entry.file_name().into_string() else {
            continue;
        };
        let Ok(bytes) = std::fs::read(entry.path().join(format!("{key}.binding"))) else {
            continue;
        };
        found.push((
            key,
            parse_binding(&bytes).expect("the set-aside clone's binding reads"),
        ));
    }
    return found;
}

/// What the commit service noted about looking through one set-aside clone.
fn the_look_at(
    fixture: &Fixture,
    key: &str,
) -> String {
    return std::fs::read_to_string(
        fixture
            .home()
            .join("given-up-clones")
            .join(key)
            .join(format!("{key}.attempt")),
    )
    .unwrap_or_default();
}

/// The claim file the look through the set-aside clones holds while it runs.
/// It is the name `settling_given_up_clones.rs` passes to `take_claim`.
const SET_ASIDE_LOOK_CLAIM: &str = "pass.claim";

/// Whether a commit service's look through the set-aside clones runs now.
fn the_set_aside_look_runs(fixture: &Fixture) -> bool {
    return git_policy_cli::converting_the_main_checkout::single_owner_claim::live_owner_of(
        fixture.home().join("given-up-clones").as_path(),
        std::ffi::OsStr::new(SET_ASIDE_LOOK_CLAIM),
    )
    .ok()
    .flatten()
    .is_some();
}

/// How long a control waits for the commit service,
/// whose look may be made to take [`LOOK_TAKES`].
const THE_SERVICES_LOOK: Duration = Duration::from_secs(300);

/// Serve the root handler for one set-aside clone and its comparison clone until `met` answers true.
fn serve_the_services_look(
    fixture: &Fixture,
    key: &str,
    clone: &str,
    what: &str,
    met: &dyn Fn() -> bool,
) {
    let second: String = comparison_clone_of(fixture, key);
    let started: Instant = Instant::now();
    while !met() {
        assert!(
            started.elapsed() < THE_SERVICES_LOOK,
            "{what} did not happen; the set-aside clones are {:?}",
            set_aside_clones(fixture)
        );
        // ZFS names the clone whose property changed; these are the two the service asks the handler for.
        for dataset in [clone, second.as_str()] {
            if fixture.dataset_stands(dataset) {
                fixture.run_the_real_handler_naming(Some(String::from(dataset)));
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Serve the root handler until the commit service keeps the set-aside clone somebody wrote into,
/// and fail at once when it removed the clone instead.
fn wait_until_the_service_keeps(
    fixture: &Fixture,
    key: &str,
    clone: &str,
) {
    serve_the_services_look(fixture, key, clone, "the service's finding", &|| {
        return the_look_at(fixture, key).contains("state=stays")
            || set_aside_clones(fixture).is_empty();
    });
    assert!(
        the_look_at(fixture, key).contains("state=stays"),
        "the service removed {clone}, which somebody wrote into"
    );
}

/// Require that the add set its first clone aside,
/// and answer the name its records are filed under.
fn the_key_of_the_set_aside_clone(
    fixture: &Fixture,
    name: &str,
    said: &str,
) -> String {
    let clones: Vec<(String, BindingRecord)> = set_aside_clones(fixture);
    assert_eq!(clones.len(), 1, "{clones:?}: {said}");
    assert_eq!(clones[0].1.clone_dataset, fixture.clone(name), "{said}");
    assert!(said.contains("is set aside"), "{said}");
    assert!(
        said.contains("asked the commit service to look through"),
        "{said}"
    );
    return clones[0].0.clone();
}

/// Require that the commit service keeps the clone set aside for `name` with each of `files` holding `wrote`,
/// tells a person of it,
/// and then throw it away as that person would.
pub(super) fn require_that_the_service_keeps_the_written_clone(
    fixture: &Fixture,
    name: &str,
    files: &[&str],
    wrote: &[u8],
) {
    let clone: String = fixture.clone(name);
    let clones: Vec<(String, BindingRecord)> = set_aside_clones(fixture);
    assert_eq!(clones.len(), 1, "{clones:?}");
    assert_eq!(clones[0].1.clone_dataset, clone);
    let key: String = clones[0].0.clone();
    // A service the add woke may be looking already; this pass then finds its claim and the wait is for that one.
    let lines: Vec<String> = run_one_service_pass(fixture);
    wait_until_the_service_keeps(fixture, key.as_str(), clone.as_str());
    assert!(fixture.dataset_stands(clone.as_str()), "{lines:?}");
    assert!(fixture.snapshot_stands(clones[0].1.origin_snapshot.as_str()));
    let notice: String = what_a_person_is_told(fixture, clone.as_str());
    assert!(
        notice.contains("written-by-a-person.txt"),
        "a written path is named: {notice}"
    );
    {
        let read: ReadingAClone = ReadingAClone::of(clone.as_str());
        for file in files {
            assert_eq!(
                std::fs::read(read.0.join(file)).expect("the written file stands"),
                wrote,
                "{notice}"
            );
        }
    }
    throw_away_the_kept_clone(fixture, clone.as_str());
}

/// Clear the worktree a second attempt made,
/// whose clone has a name of its own,
/// with the commands of ZFS rather than the wrapper's removal:
/// the removal is not what these controls test,
/// and a pass of the harness's handler beside it cancels it on a slow guest,
/// which leaves state every later arm meets.
pub(super) fn remove_the_new_worktree(
    fixture: &Fixture,
    name: &str,
) {
    let record: BindingRecord = fixture.binding(name).expect("the new worktree's binding");
    let slot: PathBuf = fixture.slot(name);
    if fixture.mounted_at(slot.as_path()) {
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(slot.as_path());
        let unmounted: Output =
            output_of_within_bound(&mut unmount, COMMAND_CEILING).expect("the unmount answers");
        assert!(unmounted.status.success(), "the new clone unmounts");
    }
    fixture.zfs_ok(&["destroy", "-r", record.clone_dataset.as_str()]);
    fixture.clear_the_slot(name);
}

/// Throw away a clone the service kept,
/// as a person does who has read it,
/// and have the service take its snapshot and records.
fn throw_away_the_kept_clone(
    fixture: &Fixture,
    clone: &str,
) {
    fixture.zfs_ok(&["destroy", "-r", clone]);
    let lines: Vec<String> = run_one_service_pass(fixture);
    assert!(set_aside_clones(fixture).is_empty(), "{lines:?}");
}

/// What a person is told about the copy the service keeps:
/// a command that is no `git worktree` command says nothing of it,
/// `git worktree list` names it in one short line,
/// and `doctor`,
/// whose report this answers,
/// says why.
fn what_a_person_is_told(
    fixture: &Fixture,
    clone: &str,
) -> String {
    let plain: Output = fixture.run_wrapper_at_with_handler(fixture.root.as_path(), &["status"]);
    let quiet: String = String::from_utf8_lossy(plain.stderr.as_slice()).into_owned();
    assert!(!quiet.contains("set aside is kept"), "{quiet}");
    let listed: Output =
        fixture.run_wrapper_at_with_handler(fixture.root.as_path(), &["worktree", "list"]);
    let line: String = String::from_utf8_lossy(listed.stderr.as_slice()).into_owned();
    assert!(line.contains("set aside is kept"), "{line}");
    assert!(line.contains(clone), "{line}");
    return fixture.doctor_report();
}

/// The files of an unmounted clone,
/// mounted read-only for as long as the value lives,
/// as a person reads a kept clone.
struct ReadingAClone(PathBuf);

impl ReadingAClone {
    fn of(clone: &str) -> ReadingAClone {
        let folder: PathBuf = PathBuf::from("/run/cli-git-arm/reading-a-clone");
        std::fs::create_dir_all(folder.as_path()).expect("the folder to read in");
        let mounted: Output = output_of_within_bound(
            Command::new("/usr/bin/mount")
                .args(["--types", "zfs", "--options", "ro", "--", clone])
                .arg(folder.as_path()),
            COMMAND_CEILING,
        )
        .expect("the mount answers");
        assert!(
            mounted.status.success(),
            "the kept clone {clone} mounts for reading: {}",
            String::from_utf8_lossy(mounted.stderr.as_slice())
        );
        return ReadingAClone(folder);
    }
}

impl Drop for ReadingAClone {
    fn drop(&mut self) {
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(self.0.as_path());
        let _unmounted: std::io::Result<Output> =
            output_of_within_bound(&mut unmount, COMMAND_CEILING);
    }
}

/// Commit on the main checkout at the capture hold and release the add up to its next hold.
fn commit_at_the_capture_hold(
    fixture: &Fixture,
    child: &Child,
    release: &Path,
) -> String {
    let held: String = wait_for_waiting_change(fixture, child, release, "");
    fixture.save_and_commit_the_proof_retry_file(
        b"committed while the add copied the checkout\n",
        "commit during the add",
    );
    std::fs::write(release, b"release\n").expect("the control releases the capture");
    return fixture.serve_the_real_handler_until_the_next_hold(child, release, held.as_str());
}

/// An add that has to start again destroys its untouched first clone without watching its folders or making a
/// second clone,
/// although ZFS counts written space in the clone since it made it.
#[test]
fn a_retry_destroys_a_clone_nobody_wrote_into_without_comparing_it() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some("untouched-retry"));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let (child, release, _old_root_half) =
        start_a_held_add(&fixture, "untouched-retry", "capture,proof");
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let written: u64 = recorded_written_space(&fixture, "untouched-retry");
    println!("MEASUREMENT zfs-add untouched clone written={written}");
    assert_ne!(
        written, 0,
        "the control needs a clone that counts written space before anybody touched it"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let mut seen: String = at_proof;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add that started again failed: {said}"
    );
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "{said}"
    );
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    assert!(!said.contains("It is compared with"), "{said}");
    let timing: String = last_add_timing(&fixture);
    println!("MEASUREMENT zfs-add untouched settle timing {timing}");
    assert!(timing.contains("zfsProofUntouched"), "{timing}");
    assert!(
        !timing.contains("zfsProofWatch"),
        "no watch was set: {timing}"
    );
    assert!(
        !timing.contains("zfsProofCompare"),
        "nothing was compared: {timing}"
    );
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the settle: {since}"
    );
    assert!(
        !since.contains("cli-git-recovery-"),
        "no second clone was made: {since}"
    );
    assert_eq!(
        fixture.porcelain("untouched-retry"),
        "",
        "the worktree is clean"
    );
    fixture.clear_the_slot("untouched-retry");
    fixture.restore_the_proof_retry_file();
}

/// Write into the first clone while the add is held at `at`,
/// and require that the add goes on beside it and that the commit service keeps the clone,
/// its snapshot and the written bytes and names the written path to the person.
/// At `proof` the write is made before the settle reads anything;
/// at `untouched-before-unmount` it is made after the read of the mounted clone,
/// so only the read after the unmount can find it.
fn a_write_into_the_first_clone_keeps_it(
    name: &str,
    at: &str,
    file: &str,
    write: fn(&Path) -> Vec<u8>,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let holds: &str = match at {
        "proof" => "capture,proof",
        _later => "capture,proof,untouched-before-unmount",
    };
    let (child, release, _old_root_half) = start_a_held_add(&fixture, name, holds);
    let mut held: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let written: u64 = recorded_written_space(&fixture, name);
    assert_ne!(
        written, 0,
        "the clone counts written space since it was made"
    );
    if at != "proof" {
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
        held = fixture.serve_the_real_handler_until_the_next_hold(
            &child,
            release.as_path(),
            held.as_str(),
        );
    }
    let slot: PathBuf = fixture.slot(name);
    let wrote: Vec<u8> = write(slot.join(file).as_path());
    let output: Output = release_until_the_add_ends(&fixture, child, release.as_path(), held);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    println!(
        "MEASUREMENT zfs-add set aside timing {}",
        last_add_timing(&fixture)
    );
    assert!(
        output.status.success(),
        "the add did not go on beside the written clone: {said}"
    );
    let key: String = the_key_of_the_set_aside_clone(&fixture, name, said.as_str());
    let clone: String = fixture.clone(name);
    wait_until_the_service_keeps(&fixture, key.as_str(), clone.as_str());
    assert!(fixture.dataset_stands(clone.as_str()));
    let record: BindingRecord = set_aside_clones(&fixture)[0].1.clone();
    assert!(fixture.snapshot_stands(record.origin_snapshot.as_str()));
    let notice: String = what_a_person_is_told(&fixture, clone.as_str());
    let named: &str = Path::new(file)
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .expect("a file name");
    assert!(
        notice.contains(named),
        "the written path is named: {notice}"
    );
    assert!(notice.contains(clone.as_str()), "{notice}");
    {
        let read: ReadingAClone = ReadingAClone::of(clone.as_str());
        assert_eq!(
            std::fs::read(read.0.join(file)).expect("the written file stands"),
            wrote,
            "{notice}"
        );
    }
    throw_away_the_kept_clone(&fixture, clone.as_str());
    remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
}

/// A new file.
fn write_a_new_file(path: &Path) -> Vec<u8> {
    std::fs::write(path, b"a person's note\n").expect("the person's file");
    return b"a person's note\n".to_vec();
}

/// The same number of bytes,
/// every one changed.
fn overwrite_with_the_same_size(path: &Path) -> Vec<u8> {
    let replacement: Vec<u8> = std::fs::read(path)
        .expect("the file reads")
        .iter()
        .map(|byte| return !*byte)
        .collect();
    assert!(!replacement.is_empty(), "the file holds bytes to change");
    std::fs::write(path, replacement.as_slice()).expect("the overwrite");
    return replacement;
}

/// The same number of bytes,
/// changed through a shared mapping that is taken down without an `msync`.
fn overwrite_through_a_mapping(path: &Path) -> Vec<u8> {
    use std::os::fd::AsRawFd as _;
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .expect("the file opens");
    let replacement: Vec<u8> = std::fs::read(path)
        .expect("the file reads")
        .iter()
        .map(|byte| return !*byte)
        .collect();
    let length: usize = replacement.len();
    assert_ne!(length, 0, "the file holds bytes to change");
    // SAFETY: the mapping covers the file's own length of a descriptor open for reading and writing.
    let mapped: *mut libc::c_void = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            length,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            file.as_raw_fd(),
            0,
        )
    };
    assert_ne!(mapped, libc::MAP_FAILED, "the file maps");
    // SAFETY: the mapping is `length` bytes long, and so is the replacement.
    unsafe {
        std::ptr::copy_nonoverlapping(replacement.as_ptr(), mapped.cast::<u8>(), length);
        assert_eq!(libc::munmap(mapped, length), 0, "the mapping is taken down");
    }
    return replacement;
}

#[test]
fn a_file_written_into_the_first_clone_keeps_it() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-new-file",
        "proof",
        "person-note.txt",
        write_a_new_file,
    );
}

#[test]
fn a_same_sized_overwrite_in_the_first_clone_keeps_it() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-same-size",
        "proof",
        PROOF_RETRY_FILE,
        overwrite_with_the_same_size,
    );
}

#[test]
fn a_write_through_a_mapping_without_msync_keeps_the_first_clone() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-mapping",
        "proof",
        PROOF_RETRY_FILE,
        overwrite_through_a_mapping,
    );
}

#[test]
fn a_file_written_between_the_read_and_the_unmount_keeps_the_first_clone() {
    a_write_into_the_first_clone_keeps_it(
        "untouched-late-file",
        "untouched-before-unmount",
        "person-note.txt",
        write_a_new_file,
    );
}

/// A snapshot somebody's timer took of the first clone does not end the add:
/// the settle destroys it with the clone and the add goes on.
#[test]
fn a_snapshot_of_the_first_clone_does_not_end_the_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-snapshot";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let (child, release, _old_root_half) = start_a_held_add(&fixture, name, "capture,proof");
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_00:15:01_hourly",
        fixture.clone(name)
    );
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let mut seen: String = at_proof;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the snapshot ended the add: {said}"
    );
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// Stop one add at `step`,
/// run the next wrapper command and answer what it said,
/// having required it to roll the add back.
fn the_next_command_rolls_back_an_add_stopped_at(
    name: &str,
    step: &str,
) -> Option<(String, String)> {
    if !guest() {
        return None;
    }
    let mut fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    fixture.clear_the_slot(name);
    open_the_checkouts_write_log(&fixture);
    let mut command: Command = fixture.add_command(name, Some(step));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    assert_eq!(
        fixture
            .home()
            .join(format!("{name}.clone-written"))
            .exists(),
        step != "clone-made",
        "the record stands from the step after the clone was made"
    );
    fixture.select_recovery_program();
    let history_before: String = pool_history(&fixture);
    let next: Output = fixture.run_the_next_command();
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(next.status.success(), "{said}");
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    assert!(
        !fixture
            .home()
            .join(format!("{name}.clone-written"))
            .exists()
    );
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the rollback: {since}"
    );
    fixture.clear_the_slot(name);
    return Some((said, since));
}

/// An add killed between making its clone and recording what it counts as written leaves no record,
/// and the next command compares before it destroys.
#[test]
fn an_add_killed_before_it_recorded_the_new_clone_is_rolled_back_by_comparing() {
    let Some((said, history)) =
        the_next_command_rolls_back_an_add_stopped_at("untouched-killed-early", "clone-made")
    else {
        return;
    };
    // Whoever settles the add, the command or a service,
    // the pool's history records whether the comparison asked to mount the clone before its destroy.
    let mounted: usize = history.find(":mount\n").unwrap_or_else(|| {
        panic!("the comparison asks to mount the clone before anything is thrown away: {history}\n{said}")
    });
    let destroyed: usize = history
        .find("destroy")
        .unwrap_or_else(|| panic!("the rollback destroys the clone: {history}\n{said}"));
    assert!(
        mounted < destroyed,
        "the comparison mounts the clone before the destroy: {history}\n{said}"
    );
}

/// An add killed after the record is rolled back without mounting the clone at all.
#[test]
fn an_add_killed_after_it_recorded_the_new_clone_is_rolled_back_without_comparing() {
    let Some((said, history)) =
        the_next_command_rolls_back_an_add_stopped_at("untouched-killed-late", "clone")
    else {
        return;
    };
    assert!(!said.contains("It is compared with"), "{said}");
    assert!(!said.contains("no record says"), "{said}");
    assert!(!history.contains("cli-git-recovery-"), "{history}");
    assert!(
        !history.contains(":mount\n"),
        "no mount was asked for: {history}"
    );
}

/// An add killed after it asked for the mount leaves a request the root handler answers on its own.
/// The rollback waits for that mount before it asks about the clone,
/// so nothing mounts the clone behind its destroy,
/// and it destroys without comparing.
#[test]
fn a_rollback_waits_for_the_mount_a_killed_add_asked_for() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    let name: &str = "untouched-asked-mount";
    fixture.clear_the_slot(name);
    open_the_checkouts_write_log(&fixture);
    let trace: PathBuf = fixture
        .home_folder()
        .join("untouched-asked-mount-stop-gap.trace");
    let mut command: Command =
        fixture.add_command_with_the_stop_delayed(name, "mount-intent", trace.as_path());
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end_at_stop(&child, name, "mount-intent");
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    assert!(
        !fixture.mounted_at(fixture.slot(name).as_path()),
        "nobody mounted the clone yet"
    );
    let release: PathBuf = PathBuf::from(RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let asked: Output =
        fixture.a_command_that_wakes_the_service("untouched-before-unmount", release.as_path());
    assert!(
        asked.status.success(),
        "{}",
        String::from_utf8_lossy(asked.stderr.as_slice())
    );
    fixture.serve_the_real_handler_until("the held try", &|| {
        return release.with_extension("waiting").exists();
    });
    assert!(
        fixture.mounted_at(fixture.slot(name).as_path()),
        "the rollback waited for the mount the add asked for"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the rollback");
    fixture.serve_the_real_handler_until("the end of the try", &|| {
        return fixture.the_try_of(name).contains("state=done");
    });
    let output: Output =
        fixture.run_wrapper_at_with_handler(fixture.root.as_path(), &["worktree", "list"]);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "{said}");
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    assert!(!said.contains("It is compared with"), "{said}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    fixture.clear_the_slot(name);
}

/// A settle killed between its unmount and its destroy leaves the clone unmounted,
/// and the next add at the slot finishes the settle without comparing and makes the worktree.
#[test]
fn a_settle_killed_after_its_unmount_is_finished_by_the_next_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-killed-settle";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let (mut child, release, _old_root_half) =
        start_a_held_add(&fixture, name, "capture,untouched-unmounted");
    let _at_unmounted: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    child.kill().expect("the held add is killed");
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(killed.status.signal(), Some(libc::SIGKILL));
    let slot: PathBuf = fixture.slot(name);
    assert!(
        !fixture.mounted_at(slot.as_path()),
        "the settle had unmounted the clone"
    );
    assert!(
        fixture.dataset_stands(fixture.clone(name).as_str()),
        "the clone still stands"
    );
    assert_eq!(
        fixture.binding(name).expect("the binding stands").phase,
        Phase::Settling
    );
    let next: Output = fixture.run_add_with_the_real_handler(name);
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(
        next.status.success(),
        "the next add finishes the settle: {said}"
    );
    assert!(!said.contains("It is compared with"), "{said}");
    let timing: String = last_add_timing(&fixture);
    assert!(timing.contains("zfsProofUntouched"), "{timing}");
    assert!(!timing.contains("zfsProofCompare"), "{timing}");
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(!since.contains("cli-git-recovery-"), "{since}");
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

/// The service settles a clone whose worktree is gone and that nobody wrote into without mounting it,
/// and keeps one that somebody wrote into before the worktree went.
#[test]
fn the_service_destroys_an_untouched_gone_clone_without_mounting_it() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    let first: &str = "untouched-gone";
    fixture.clear_the_slot(first);
    open_the_checkouts_write_log(&fixture);
    let gone: ProofRefusedGoneClone =
        a_proof_refused_gone_clone_of_an_add_stopped_at(&fixture, first, false, "proof");
    assert_ne!(recorded_written_space(&fixture, first), 0);
    let history_before: String = pool_history(&fixture);
    let lines: Vec<String> = run_one_service_pass(&fixture);
    println!("service pass lines: {lines:?}");
    assert!(!fixture.dataset_stands(gone.clone.as_str()), "{lines:?}");
    assert!(fixture.binding(first).is_none(), "{lines:?}");
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the settle: {since}"
    );
    assert!(
        !since.contains("cli-git-settle-"),
        "the clone was never put at a private slot: {since}"
    );
    let second: &str = "untouched-gone-written";
    fixture.clear_the_slot(second);
    open_the_checkouts_write_log(&fixture);
    let kept: ProofRefusedGoneClone =
        a_proof_refused_gone_clone_of_an_add_stopped_at(&fixture, second, true, "proof");
    let kept_lines: Vec<String> = run_one_service_pass(&fixture);
    assert!(
        fixture.dataset_stands(kept.clone.as_str()),
        "{kept_lines:?}"
    );
    assert!(fixture.binding(second).is_some(), "{kept_lines:?}");
    for snapshot in &kept.snapshots {
        fixture.zfs_ok(&["destroy", snapshot.as_str()]);
    }
    fixture.clear_the_slot(second);
}

/// Serve the real handler until `child` ends,
/// with one pass for each clone that stands.
/// ZFS names the clone whose property changed in the event it raises.
/// Where a second clone stands,
/// the newest is not the one with a request waiting,
/// and a pass that names another clone is held once the handler's budget for the minute is spent.
fn serve_naming_every_clone(
    fixture: &Fixture,
    child: &Child,
) {
    let started: Instant = Instant::now();
    while !the_child_has_ended_without_reaping(child) {
        assert!(
            started.elapsed() < WAIT,
            "the command did not end before the bound"
        );
        let listed: Output = fixture.zfs(&[
            "list",
            "-H",
            "-o",
            "name",
            "-d",
            "1",
            "-t",
            "filesystem",
            fixture.container().as_str(),
        ]);
        for clone in String::from_utf8_lossy(listed.stdout.as_slice())
            .lines()
            .filter(|name| return *name != fixture.container())
        {
            fixture.run_the_real_handler_naming(Some(String::from(clone)));
        }
        std::thread::sleep(POLL);
    }
}

/// Run one wrapper command to its end while the handler answers for every clone.
fn run_naming_every_clone(
    fixture: &Fixture,
    arguments: &[&str],
) -> Output {
    let mut command: Command = fixture.add_command_runner();
    command.args(arguments);
    let child: Child = spawn_owned(&mut command).expect("the command starts");
    serve_naming_every_clone(fixture, &child);
    return output_of_the_started_child(child);
}

/// What one killed comparison leaves at a slot.
struct LeftComparison {
    /// The add's binding.
    record: BindingRecord,
    /// The comparison clone's dataset.
    second_clone: String,
}

/// The comparison clone's dataset name for one slot.
fn comparison_clone_of(
    fixture: &Fixture,
    name: &str,
) -> String {
    let digest = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(name.as_bytes());
    let hex: String = digest[..8]
        .iter()
        .map(|byte| return format!("{byte:02x}"))
        .collect();
    return format!("{}/cli-git-recovery-{hex}", fixture.container());
}

/// Kill an add once its clone is mounted,
/// run it again up to the second clone of its comparison and kill that too.
/// The add's clone is untouched,
/// and a second clone of its origin snapshot stands with its record.
fn leave_a_comparison_clone(
    fixture: &Fixture,
    name: &str,
) -> LeftComparison {
    fixture.clear_the_slot(name);
    open_the_checkouts_write_log(fixture);
    let mut command: Command = fixture.add_command(name, Some("mount"));
    let child: Child = spawn_owned(&mut command).expect("the add starts");
    fixture.serve_the_real_handler_until_end(&child);
    let killed: Output = output_of_the_started_child(child);
    assert_eq!(
        killed.status.signal(),
        Some(libc::SIGKILL),
        "{}",
        String::from_utf8_lossy(killed.stderr.as_slice())
    );
    let release: PathBuf = PathBuf::from(RELEASE);
    let _stale: std::io::Result<()> = std::fs::remove_file(release.as_path());
    let _stale_waiting: std::io::Result<()> =
        std::fs::remove_file(release.with_extension("waiting"));
    let mut resume: Command = fixture.add_command(name, None);
    resume
        .env(
            "CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP",
            "recovery-compare-mounted",
        )
        .env("CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_UNTIL", release.as_os_str());
    let mut held: Child = spawn_owned(&mut resume).expect("the add resumes");
    let _waiting: String =
        fixture.serve_the_real_handler_until_the_next_hold(&held, release.as_path(), "");
    held.kill().expect("the comparing add is killed");
    let ended: Output = output_of_the_started_child(held);
    assert_eq!(ended.status.signal(), Some(libc::SIGKILL));
    let second_clone: String = comparison_clone_of(fixture, name);
    assert!(
        fixture.dataset_stands(second_clone.as_str()),
        "the killed comparison left its clone"
    );
    assert!(
        fixture
            .home()
            .join(format!("{name}.compare-clone"))
            .exists()
    );
    return LeftComparison {
        record: fixture
            .binding(name)
            .expect("the killed add left its binding"),
        second_clone,
    };
}

/// Unmount the add's clone and destroy it,
/// as a command leaves things that threw it away and could not destroy the snapshot.
fn destroy_the_adds_clone(
    fixture: &Fixture,
    name: &str,
) {
    let slot: PathBuf = fixture.slot(name);
    let mut unmount: Command = Command::new("/usr/bin/umount");
    unmount.arg(slot.as_path());
    let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
        .expect("the clone unmounts within the ceiling");
    assert!(unmounted.status.success(), "the add's clone unmounts");
    fixture.zfs_ok(&["destroy", fixture.clone(name).as_str()]);
}

/// Require that nothing of one thrown-away add is left.
fn nothing_is_left(
    fixture: &Fixture,
    name: &str,
    left: &LeftComparison,
    said: &str,
) {
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    assert!(
        !fixture.dataset_stands(left.second_clone.as_str()),
        "{said}"
    );
    assert!(
        !fixture.snapshot_stands(left.record.origin_snapshot.as_str()),
        "{said}"
    );
    assert!(
        !fixture
            .home()
            .join(format!("{name}.compare-clone"))
            .exists(),
        "{said}"
    );
    assert!(fixture.binding(name).is_none(), "{said}");
    assert_no_recovery_slot_or_handler_record(fixture);
}

/// Run `git status` after a killed comparison and require it to roll the whole add back.
fn the_next_command_clears_a_left_comparison(
    name: &str,
    clone_already_gone: bool,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    let left: LeftComparison = leave_a_comparison_clone(&fixture, name);
    if clone_already_gone {
        destroy_the_adds_clone(&fixture, name);
    }
    let next: Output = fixture.run_the_next_command_as(&|arm| {
        return run_naming_every_clone(arm, &["worktree", "list"]);
    });
    let said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert!(next.status.success(), "{said}");
    assert!(
        said.contains(&format!("rolled back the unfinished ZFS add at `{name}`")),
        "{said}"
    );
    nothing_is_left(&fixture, name, &left, said.as_str());
    fixture.clear_the_slot(name);
}

#[test]
fn the_rollback_of_an_untouched_clone_clears_a_left_comparison_clone() {
    the_next_command_clears_a_left_comparison("left-compare-rollback", false);
}

#[test]
fn the_next_command_ends_an_add_whose_clone_went_before_its_comparison_clone() {
    the_next_command_clears_a_left_comparison("left-compare-clone-gone", true);
}

/// Leave the record at the proof settle a refused add stands in,
/// run the add again and require the settle to clear the left comparison clone.
/// With a marker that names a retry the retry settle runs,
/// and with none the fallback.
fn a_proof_settle_clears_a_left_comparison(
    name: &str,
    marker: Option<&str>,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let left: LeftComparison = leave_a_comparison_clone(&fixture, name);
    let mut record: BindingRecord = left.record.clone();
    record.phase = Phase::Settling;
    record.settle_reason = Some(SettleReason::Proof);
    std::fs::write(
        fixture.home().join(format!("{name}.binding")),
        record.encode(),
    )
    .expect("the changed binding writes");
    if let Some(next) = marker {
        let path: PathBuf = fixture.home().join(format!("{name}.settle"));
        std::fs::write(
            path.as_path(),
            format!(
                "nonce={}\nnext={next}\nattempt=1\nreason=a killed settle\n",
                record.nonce.as_str()
            ),
        )
        .expect("the settle marker writes");
        std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(0o600))
            .expect("the marker mode");
    }
    let slot: PathBuf = fixture.slot(name);
    let output: Output = run_naming_every_clone(
        &fixture,
        &["worktree", "add", slot.to_str().expect("a text path")],
    );
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "{said}");
    assert!(
        !fixture.dataset_stands(left.second_clone.as_str()),
        "{said}"
    );
    if marker.is_none() {
        assert!(
            !fixture.snapshot_stands(left.record.origin_snapshot.as_str()),
            "{said}"
        );
    } else {
        // The retry takes its new snapshot under the same name, so a new identity shows the old one went.
        let made_again: BindingRecord = fixture.binding(name).expect("the retried add's binding");
        assert_ne!(
            made_again.origin_snapshot_guid, left.record.origin_snapshot_guid,
            "{said}"
        );
    }
    assert!(
        !fixture
            .home()
            .join(format!("{name}.compare-clone"))
            .exists(),
        "{said}"
    );
    assert_no_recovery_slot_or_handler_record(&fixture);
    fixture.clear_the_slot(name);
}

#[test]
fn the_retry_settle_clears_a_left_comparison_clone() {
    a_proof_settle_clears_a_left_comparison("left-compare-retry", Some("retry"));
}

#[test]
fn the_fallback_clears_a_left_comparison_clone() {
    a_proof_settle_clears_a_left_comparison("left-compare-fallback", None);
}

/// The service settles a clone whose worktree is gone while a comparison clone of its origin snapshot stands,
/// both while the add's clone stands and after it went.
#[test]
fn the_gone_clone_settle_clears_a_left_comparison_clone() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    fixture.prepare_the_real_handler();
    for (name, clone_already_gone) in [
        ("left-compare-gone", false),
        ("left-compare-gone-late", true),
    ] {
        let left: LeftComparison = leave_a_comparison_clone(&fixture, name);
        let slot: PathBuf = fixture.slot(name);
        if clone_already_gone {
            destroy_the_adds_clone(&fixture, name);
        } else {
            let mut unmount: Command = Command::new("/usr/bin/umount");
            unmount.arg(slot.as_path());
            let unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
                .expect("the clone unmounts within the ceiling");
            assert!(unmounted.status.success(), "the add's clone unmounts");
        }
        std::fs::remove_dir_all(slot.as_path()).expect("the worktree folder is gone");
        std::fs::remove_dir_all(fixture.common().join("worktrees").join(name))
            .expect("the Git registration folder is gone");
        let mut record: BindingRecord = left.record.clone();
        record.phase = Phase::Settling;
        record.settle_reason = Some(SettleReason::Proof);
        std::fs::write(
            fixture.home().join(format!("{name}.binding")),
            record.encode(),
        )
        .expect("the changed binding writes");
        let lines: Vec<String> = run_one_service_pass(&fixture);
        let said: String = lines.join("\n");
        nothing_is_left(&fixture, name, &left, said.as_str());
    }
}

//region Clones ZFS itself wrote into

/// Files removed from the checkout while this control still holds them open,
/// so the origin snapshot carries them as files waiting to be freed.
/// Mounting a clone of that snapshot frees them,
/// which raises what the clone counts as written with no entry of it changed.
fn hold_removed_files_in_the_checkout(fixture: &Fixture) -> Vec<std::fs::File> {
    use std::io::Write as _;
    let mut held: Vec<std::fs::File> = Vec::new();
    for number in 0..REMOVED_FILES {
        let path: PathBuf = fixture
            .common()
            .join(format!("removed-while-held-{number}"));
        let mut file: std::fs::File =
            std::fs::File::create(path.as_path()).expect("the file opens");
        file.write_all(&[b'x'; REMOVED_FILE_BYTES])
            .expect("the file is written");
        file.sync_all().expect("the file reaches the pool");
        std::fs::remove_file(path.as_path()).expect("the held file is removed");
        held.push(file);
    }
    return held;
}

/// How many files the control removes while holding them.
const REMOVED_FILES: usize = 100;

/// The bytes of each:
/// more than two records of the checkout's 32 KiB.
const REMOVED_FILE_BYTES: usize = 70_000;

/// What the clone counts as written now,
/// after the pool's sync.
fn written_now(
    fixture: &Fixture,
    name: &str,
) -> u64 {
    let synced: Output = fixture.openzfs("zpool", &["sync", fixture.pool.as_str()]);
    assert!(synced.status.success(), "zpool sync answers");
    let read: Output = fixture.zfs(&[
        "get",
        "-Hp",
        "-o",
        "value",
        "written",
        fixture.clone(name).as_str(),
    ]);
    return String::from_utf8_lossy(read.stdout.as_slice())
        .trim()
        .parse()
        .expect("the written space is a number");
}

/// An add that has to start again destroys a clone ZFS itself wrote into after it was made,
/// without making a second clone.
fn a_clone_zfs_itself_wrote_into_is_destroyed_without_comparing() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-freed-pool";
    let _many: ManyEntries = ManyEntries::in_the_checkout(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let history_before: String = pool_history(&fixture);
    let _held: Vec<std::fs::File> = hold_removed_files_in_the_checkout(&fixture);
    let (child, release, _old_root_half) = start_a_held_add(&fixture, name, "capture,proof");
    let at_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    let made_with: u64 = recorded_written_space(&fixture, name);
    let mounted: u64 = written_now(&fixture, name);
    println!("MEASUREMENT zfs-add freed files written when made={made_with} mounted={mounted}");
    assert!(
        mounted > made_with,
        "the control needs ZFS to have written into the mounted clone"
    );
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
    let mut seen: String = at_proof;
    while let Some(next) = fixture.serve_the_real_handler_until_the_next_hold_or_end(
        &child,
        release.as_path(),
        seen.as_str(),
    ) {
        seen = next;
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the add");
    }
    let output: Output = output_of_the_started_child(child);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the add that started again failed: {said}"
    );
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "{said}"
    );
    assert!(!said.contains("It is compared with"), "{said}");
    let timing: String = last_add_timing(&fixture);
    println!("MEASUREMENT zfs-add freed files settle timing {timing}");
    assert!(
        !timing.contains("zfsProofChangeTimes"),
        "no entry was walked: {timing}"
    );
    // The work counted: the pool was asked about the objects of the blocks it rewrote, and the clone holds more
    // entries than that.
    for key in [
        "zfsProofObjectsAskedMounted",
        "zfsProofObjectsAskedUnmounted",
    ] {
        let asked: usize = noted_number(timing.as_str(), key);
        println!(
            "MEASUREMENT zfs-add {key}={asked} entries_beside={}",
            many_entries()
        );
        assert!(asked > 0 && asked < MANY_ENTRIES / 2, "{timing}");
    }
    assert!(!timing.contains("zfsCompareReason"), "{timing}");
    assert!(
        !timing.contains("zfsProofWatch"),
        "no comparison watch was set: {timing}"
    );
    assert!(
        !timing.contains("zfsProofCompare"),
        "nothing was compared: {timing}"
    );
    let since: String = logged_since(&fixture, history_before.as_str());
    assert!(
        since.contains("destroy"),
        "the probe sees the settle: {since}"
    );
    assert!(
        !since.contains("cli-git-recovery-"),
        "no second clone was made: {since}"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    fixture.clear_the_slot(name);
    fixture.restore_the_proof_retry_file();
}

#[test]
fn a_retry_destroys_a_clone_zfs_itself_wrote_into_without_comparing_it() {
    a_clone_zfs_itself_wrote_into_is_destroyed_without_comparing();
}

/// Change the first clone while the add is held at `at`,
/// in a clone ZFS itself wrote into,
/// and require that the add goes on beside it and that the commit service keeps it with the change,
/// once by each way of answering.
/// A change made after the pool was asked has no second way:
/// where the pool cannot answer,
/// the add sets the clone aside without ever showing it untouched.
fn a_change_in_a_clone_zfs_wrote_into_keeps_it(
    name: &str,
    at: &str,
    change: fn(&Path),
    stands: fn(&Path) -> bool,
) {
    for asking in [Asking::ThePool, Asking::TheWalk] {
        if asking == Asking::TheWalk && at != "proof" {
            continue;
        }
        let named: String = match asking {
            Asking::ThePool => format!("{name}-pool"),
            Asking::TheWalk => format!("{name}-walk"),
        };
        one_change_keeps_the_clone(named.as_str(), at, change, stands, asking);
    }
}

fn one_change_keeps_the_clone(
    name: &str,
    at: &str,
    change: fn(&Path),
    stands: fn(&Path) -> bool,
    asking: Asking,
) {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let _linked: LinkedPair = LinkedPair::in_the_checkout(&fixture);
    let _held: Vec<std::fs::File> = hold_removed_files_in_the_checkout(&fixture);
    let holds: &str = match at {
        "proof" => "capture,proof",
        _later => "capture,proof,untouched-before-unmount",
    };
    let (child, release, _old_root_half) = start_a_held_add_asking(&fixture, name, holds, asking);
    let mut held: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    assert!(
        written_now(&fixture, name) > recorded_written_space(&fixture, name),
        "the control needs ZFS to have written into the mounted clone"
    );
    if at != "proof" {
        std::fs::write(release.as_path(), b"release\n").expect("the control releases the proof");
        held = fixture.serve_the_real_handler_until_the_next_hold(
            &child,
            release.as_path(),
            held.as_str(),
        );
    }
    let slot: PathBuf = fixture.slot(name);
    change(slot.as_path());
    let output: Output = release_until_the_add_ends(&fixture, child, release.as_path(), held);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let timing: String = last_add_timing(&fixture);
    println!("MEASUREMENT zfs-add changed clone timing {timing}");
    assert!(
        output.status.success(),
        "the add did not go on beside the changed clone: {said}"
    );
    assert!(timing.contains("zfsCompareReason"), "{timing}");
    assert!(
        !timing.contains("zfsProofChangeTimes") && !timing.contains("zfsProofCompare"),
        "the add read every entry: {timing}"
    );
    let key: String = the_key_of_the_set_aside_clone(&fixture, name, said.as_str());
    let clone: String = fixture.clone(name);
    wait_until_the_service_keeps(&fixture, key.as_str(), clone.as_str());
    let record: BindingRecord = set_aside_clones(&fixture)[0].1.clone();
    assert!(fixture.dataset_stands(clone.as_str()));
    assert!(fixture.snapshot_stands(record.origin_snapshot.as_str()));
    let notice: String = what_a_person_is_told(&fixture, clone.as_str());
    assert!(notice.contains(clone.as_str()), "{notice}");
    {
        let read: ReadingAClone = ReadingAClone::of(clone.as_str());
        assert!(
            stands(read.0.as_path()),
            "the person's change stands: {notice}"
        );
    }
    throw_away_the_kept_clone(&fixture, clone.as_str());
    remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
}

/// The bytes of a person's new file.
const PERSONS_NOTE: &[u8] = b"a person's note\n";

/// Add a file.
fn add_a_file(slot: &Path) {
    std::fs::write(slot.join("person-note.txt"), PERSONS_NOTE).expect("the person's file");
}

fn the_added_file_stands(slot: &Path) -> bool {
    return std::fs::read(slot.join("person-note.txt")).ok().as_deref() == Some(PERSONS_NOTE);
}

/// Change every byte of the tracked file and keep its length.
fn change_a_file(slot: &Path) {
    let _written: Vec<u8> = overwrite_with_the_same_size(slot.join(PROOF_RETRY_FILE).as_path());
}

fn the_changed_file_stands(slot: &Path) -> bool {
    // The fixture's tracked file is text, so every complemented byte has its high bit set.
    return std::fs::read(slot.join(PROOF_RETRY_FILE))
        .is_ok_and(|bytes| return bytes.first().is_some_and(|byte| return *byte >= 0x80));
}

/// Rename the tracked file.
fn rename_a_file(slot: &Path) {
    std::fs::rename(
        slot.join(PROOF_RETRY_FILE),
        slot.join("renamed-by-a-person"),
    )
    .expect("the rename");
}

fn the_rename_stands(slot: &Path) -> bool {
    return slot.join("renamed-by-a-person").exists() && !slot.join(PROOF_RETRY_FILE).exists();
}

/// Make the tracked file executable.
fn make_a_file_executable(slot: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(
        slot.join(PROOF_RETRY_FILE),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("the mode is changed");
}

fn the_executable_bit_stands(slot: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    return std::fs::metadata(slot.join(PROOF_RETRY_FILE))
        .is_ok_and(|facts| return facts.permissions().mode() & 0o111 != 0);
}

/// The extended attribute a person gives the tracked file.
const PERSONS_ATTRIBUTE: &std::ffi::CStr = c"user.a-persons-note";

/// Give the tracked file an extended attribute.
fn give_a_file_an_attribute(slot: &Path) {
    let path: std::ffi::CString = path_for_the_kernel(slot.join(PROOF_RETRY_FILE).as_path());
    // SAFETY: both strings are NUL-terminated and the value's length is its own.
    let answer: libc::c_int = unsafe {
        libc::setxattr(
            path.as_ptr(),
            PERSONS_ATTRIBUTE.as_ptr(),
            PERSONS_NOTE.as_ptr().cast(),
            PERSONS_NOTE.len(),
            0,
        )
    };
    assert_eq!(
        answer,
        0,
        "the attribute is set: {}",
        std::io::Error::last_os_error()
    );
}

fn the_attribute_stands(slot: &Path) -> bool {
    let path: std::ffi::CString = path_for_the_kernel(slot.join(PROOF_RETRY_FILE).as_path());
    let mut value: [u8; 64] = [0; 64];
    // SAFETY: both strings are NUL-terminated and the buffer is valid for its length.
    let length: isize = unsafe {
        libc::getxattr(
            path.as_ptr(),
            PERSONS_ATTRIBUTE.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
        )
    };
    return usize::try_from(length).is_ok_and(|read| return &value[..read] == PERSONS_NOTE);
}

fn path_for_the_kernel(path: &Path) -> std::ffi::CString {
    use std::os::unix::ffi::OsStrExt as _;
    return std::ffi::CString::new(path.as_os_str().as_bytes()).expect("a path without NUL");
}

#[test]
fn a_file_added_to_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-added",
        "proof",
        add_a_file,
        the_added_file_stands,
    );
}

#[test]
fn a_file_changed_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-changed",
        "proof",
        change_a_file,
        the_changed_file_stands,
    );
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-old-time",
        "proof",
        change_a_file_and_give_it_its_old_time_back,
        the_changed_file_stands,
    );
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-linked",
        "proof",
        change_a_file_through_its_second_link,
        the_change_stands_under_the_first_name,
    );
    // The pages of this write are not on disk when the settle starts.
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-mapping",
        "proof",
        change_a_file_through_a_mapping,
        the_changed_file_stands,
    );
}

#[test]
fn a_file_renamed_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-renamed",
        "proof",
        rename_a_file,
        the_rename_stands,
    );
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-removed",
        "proof",
        remove_a_file,
        the_removal_stands,
    );
}

#[test]
fn a_file_made_executable_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-executable",
        "proof",
        make_a_file_executable,
        the_executable_bit_stands,
    );
}

#[test]
fn a_file_given_an_attribute_in_a_clone_zfs_wrote_into_keeps_it() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-attribute",
        "proof",
        give_a_file_an_attribute,
        the_attribute_stands,
    );
}

/// Remove the tracked file.
fn remove_a_file(slot: &Path) {
    std::fs::remove_file(slot.join(PROOF_RETRY_FILE)).expect("the removal");
}

fn the_removal_stands(slot: &Path) -> bool {
    return !slot.join(PROOF_RETRY_FILE).exists();
}

/// Change the tracked file and give it back the modification time it had.
fn change_a_file_and_give_it_its_old_time_back(slot: &Path) {
    let path: PathBuf = slot.join(PROOF_RETRY_FILE);
    let before: std::time::SystemTime = std::fs::metadata(path.as_path())
        .and_then(|facts| return facts.modified())
        .expect("the file's time");
    let _written: Vec<u8> = overwrite_with_the_same_size(path.as_path());
    std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .and_then(|file| return file.set_modified(before))
        .expect("the old time is set");
}

/// Two names of one file in the checkout's Git folder,
/// which every clone of the checkout carries.
/// The names are removed when the control ends.
struct LinkedPair(PathBuf);

impl LinkedPair {
    fn in_the_checkout(fixture: &Fixture) -> LinkedPair {
        let first: PathBuf = fixture.common().join("linked-first");
        std::fs::write(first.as_path(), PERSONS_NOTE).expect("the first name");
        std::fs::hard_link(first.as_path(), fixture.common().join("linked-second"))
            .expect("the second name");
        return LinkedPair(fixture.common().to_path_buf());
    }
}

impl Drop for LinkedPair {
    fn drop(&mut self) {
        for name in ["linked-first", "linked-second"] {
            let _removed: std::io::Result<()> = std::fs::remove_file(self.0.join(name));
        }
    }
}

/// Write through the second name of the pair.
fn change_a_file_through_its_second_link(slot: &Path) {
    let _written: Vec<u8> =
        overwrite_with_the_same_size(slot.join(".git").join("linked-second").as_path());
}

fn the_change_stands_under_the_first_name(slot: &Path) -> bool {
    return std::fs::read(slot.join(".git").join("linked-first"))
        .is_ok_and(|bytes| return bytes.first().is_some_and(|byte| return *byte >= 0x80));
}

/// How many files stand beside what the pool is asked about,
/// in the control that counts the work.
const MANY_ENTRIES: usize = 5_000;

/// The variable a measurement sets to stand more files there,
/// and read the two ways' times on a larger clone.
const MANY_ENTRIES_VARIABLE: &str = "CLI_GIT_TEST_ZFS_MANY_ENTRIES";

/// How many files this run stands beside what the pool is asked about.
fn many_entries() -> usize {
    return std::env::var(MANY_ENTRIES_VARIABLE)
        .ok()
        .and_then(|number| return number.parse().ok())
        .unwrap_or(MANY_ENTRIES);
}

/// Files in the checkout's Git folder that nothing changes,
/// removed when the control ends.
struct ManyEntries(PathBuf);

impl ManyEntries {
    fn in_the_checkout(fixture: &Fixture) -> ManyEntries {
        let folder: PathBuf = fixture.common().join("many-entries");
        std::fs::create_dir_all(folder.as_path()).expect("the folder");
        for number in 0..many_entries() {
            std::fs::write(folder.join(number.to_string()), b"entry\n").expect("one entry");
        }
        return ManyEntries(folder);
    }
}

impl Drop for ManyEntries {
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(self.0.as_path());
    }
}

/// The number the timing record notes under one key.
fn noted_number(
    timing: &str,
    key: &str,
) -> usize {
    let start: String = format!("\"{key}\":\"");
    let (_before, after) = timing
        .split_once(start.as_str())
        .unwrap_or_else(|| panic!("the record notes {key}: {timing}"));
    let (number, _rest) = after.split_once('"').expect("the note ends");
    return number.parse().expect("the note is a number");
}

/// The walk of the change times has passed every entry when this write is made,
/// so only the watch it left and the read after the unmount can find it.
#[test]
fn a_file_added_after_the_change_times_were_read_keeps_the_clone() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-late-added",
        "untouched-before-unmount",
        add_a_file,
        the_added_file_stands,
    );
}

/// A write through a mapping raises no watch event,
/// so only the read of the written space after the unmount can find it.
fn change_a_file_through_a_mapping(slot: &Path) {
    let _written: Vec<u8> = overwrite_through_a_mapping(slot.join(PROOF_RETRY_FILE).as_path());
}

#[test]
fn a_write_through_a_mapping_after_the_change_times_were_read_keeps_the_clone() {
    a_change_in_a_clone_zfs_wrote_into_keeps_it(
        "freed-late-mapping",
        "untouched-before-unmount",
        change_a_file_through_a_mapping,
        the_changed_file_stands,
    );
}

/// Run one add whose first clone is set aside with its record of written space removed,
/// so the commit service the add asks compares it,
/// and call `at_proof` at the add's proof and `while_comparing` while the service's second clone is mounted.
/// Answer the add's output and the name the set-aside clone's records are filed under.
fn add_that_compares(
    fixture: &Fixture,
    name: &str,
    at_proof: fn(&Fixture, &str),
    while_comparing: fn(&Fixture, &str),
) -> (Output, String) {
    let (child, release, _old_root_half) =
        start_a_held_add(fixture, name, "capture,proof,recovery-compare-mounted");
    let at_the_proof: String = commit_at_the_capture_hold(fixture, &child, release.as_path());
    std::fs::remove_file(fixture.home().join(format!("{name}.clone-written")))
        .expect("the record of the written space is removed");
    at_proof(fixture, name);
    let output: Output =
        release_until_the_add_ends(fixture, child, release.as_path(), at_the_proof);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add ended: {said}");
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    let key: String = the_key_of_the_set_aside_clone(fixture, name, said.as_str());
    let before: String = waiting_text(release.as_path());
    serve_the_services_look(
        fixture,
        key.as_str(),
        fixture.clone(name).as_str(),
        "the service's comparison",
        &|| return waiting_text(release.as_path()) != before,
    );
    while_comparing(fixture, key.as_str());
    std::fs::write(release.as_path(), b"release\n").expect("the control releases the comparison");
    // The look holds the set-aside clones' claim until it ends.
    // `a_try_is_owed` names only the tries to settle unfinished adds,
    // so it answers false while the look still runs.
    serve_the_services_look(
        fixture,
        key.as_str(),
        fixture.clone(name).as_str(),
        "the end of the service's pass",
        &|| return !the_set_aside_look_runs(fixture),
    );
    return (output, key);
}

/// Nothing is done.
fn nothing(
    _fixture: &Fixture,
    _name: &str,
) {
}

/// The name of the dataset of the second clone the service's comparison made,
/// from the record kept under `key`.
fn the_second_clone(
    fixture: &Fixture,
    key: &str,
) -> String {
    let record: String = std::fs::read_to_string(
        fixture
            .home()
            .join("given-up-clones")
            .join(key)
            .join(format!("{key}.compare-clone")),
    )
    .expect("the record of the second clone stands while it is compared");
    return record
        .lines()
        .find_map(|line| return line.strip_prefix("clone="))
        .map(String::from)
        .expect("the record names the clone");
}

/// A timer's snapshot of the first clone.
fn snapshot_the_first_clone(
    fixture: &Fixture,
    name: &str,
) {
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_17:15:00_hourly",
        fixture.clone(name)
    );
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
}

/// A timer's snapshot of the second clone.
fn snapshot_the_second_clone(
    fixture: &Fixture,
    key: &str,
) {
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_17:15:00_hourly",
        the_second_clone(fixture, key)
    );
    fixture.zfs_ok(&["snapshot", snapshot.as_str()]);
}

/// The tag of the hold that keeps a snapshot of the second clone standing.
const HELD_TAG: &str = "cli-git-control";

/// A snapshot of the second clone nothing can destroy until the hold is released.
fn hold_a_snapshot_of_the_second_clone(
    fixture: &Fixture,
    key: &str,
) {
    snapshot_the_second_clone(fixture, key);
    let snapshot: String = format!(
        "{}@autosnap_2026-12-24_17:15:00_hourly",
        the_second_clone(fixture, key)
    );
    fixture.zfs_ok(&["hold", HELD_TAG, snapshot.as_str()]);
}

/// A snapshot a timer takes of the second clone while it is compared keeps nothing standing:
/// it goes with the clone.
#[test]
fn a_snapshot_of_the_second_clone_taken_while_it_is_compared_does_not_end_the_add() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-second-snapshot";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let (output, key) = add_that_compares(&fixture, name, nothing, snapshot_the_second_clone);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(set_aside_clones(&fixture).is_empty(), "{said}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    assert!(
        !fixture.dataset_stands(comparison_clone_of(&fixture, key.as_str()).as_str()),
        "{said}"
    );
    remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
}

/// A snapshot a timer takes of the first clone before the proof does not keep the service from removing it.
#[test]
fn a_snapshot_of_the_first_clone_taken_before_the_proof_does_not_end_an_add_that_compares() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-first-snapshot";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let (output, _key) = add_that_compares(&fixture, name, snapshot_the_first_clone, nothing);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(set_aside_clones(&fixture).is_empty(), "{said}");
    assert!(
        !fixture.dataset_stands(fixture.clone(name).as_str()),
        "{said}"
    );
    remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
}

/// A second clone that cannot be removed after a comparison keeps the set-aside clone for a later pass of the service,
/// which removes both once it can.
#[test]
fn a_second_clone_that_will_not_go_is_handed_to_the_service() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "untouched-held-second";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let (output, key) =
        add_that_compares(&fixture, name, nothing, hold_a_snapshot_of_the_second_clone);
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let look: String = the_look_at(&fixture, key.as_str());
    assert!(
        !look.contains("state=running"),
        "the look ended, so its note is not running: {look}"
    );
    assert!(
        look.contains("state=done"),
        "the look ended with the snapshot still owed: {look}"
    );
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    let second: String = the_second_clone(&fixture, key.as_str());
    assert!(fixture.dataset_stands(second.as_str()), "{said}");
    assert_eq!(set_aside_clones(&fixture).len(), 1, "{said}");
    let held: String = format!("{second}@autosnap_2026-12-24_17:15:00_hourly");
    fixture.zfs_ok(&["release", HELD_TAG, held.as_str()]);
    let lines: Vec<String> = run_one_service_pass(&fixture);
    assert!(!fixture.dataset_stands(second.as_str()), "{lines:?}");
    assert!(set_aside_clones(&fixture).is_empty(), "{lines:?}");
    remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
}

/// A clone the pool cannot show untouched at once is set aside and the add goes on without reading its files:
/// every look at every entry is made to take longer than the add,
/// the add ends in less,
/// and the commit service's look,
/// which takes that long,
/// removes the clone afterwards.
#[test]
fn a_clone_the_add_cannot_tell_untouched_at_once_is_set_aside_and_not_read() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let _times_off: AccessTimesOff = AccessTimesOff::of(&fixture);
    let name: &str = "set-aside-not-read";
    let _restore = fixture.shared_restore(Some(name));
    fixture.prepare_the_real_handler();
    let _held: Vec<std::fs::File> = hold_removed_files_in_the_checkout(&fixture);
    let look: String = LOOK_TAKES.as_millis().to_string();
    let (child, release, _old_root_half) = start_a_held_add_with(
        &fixture,
        name,
        "capture,proof",
        Asking::TheWalk,
        &[(LOOK_TAKES_SWITCH, look.as_str())],
    );
    let at_the_proof: String = commit_at_the_capture_hold(&fixture, &child, release.as_path());
    assert!(
        written_now(&fixture, name) > recorded_written_space(&fixture, name),
        "the control needs ZFS to have written into the mounted clone"
    );
    let released: Instant = Instant::now();
    let output: Output =
        release_until_the_add_ends(&fixture, child, release.as_path(), at_the_proof);
    let waited: Duration = released.elapsed();
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let timing: String = last_add_timing(&fixture);
    println!(
        "MEASUREMENT zfs-add set aside: the add ended {} ms after the refused proof; timing {timing}",
        waited.as_millis()
    );
    assert!(output.status.success(), "{said}");
    assert!(
        said.contains("the frozen proof refused attempt 1 of 2"),
        "{said}"
    );
    assert!(said.contains("made the worktree as a ZFS clone"), "{said}");
    assert!(
        waited < LOOK_TAKES,
        "the add ran {waited:?} after the refused proof, so it looked through the refused clone: {said}"
    );
    for step in ["zfsProofChangeTimes", "zfsProofWatch", "zfsProofCompare"] {
        assert!(!timing.contains(step), "the add read every entry: {timing}");
    }
    let key: String = the_key_of_the_set_aside_clone(&fixture, name, said.as_str());
    let clone: String = fixture.clone(name);
    let second: BindingRecord = fixture.binding(name).expect("the new worktree's binding");
    assert!(
        second
            .clone_dataset
            .starts_with(format!("{clone}-").as_str()),
        "the next clone takes a name of its own: {}",
        second.clone_dataset
    );
    let record: BindingRecord = set_aside_clones(&fixture)[0].1.clone();
    assert!(fixture.dataset_stands(clone.as_str()), "{said}");
    serve_the_services_look(
        &fixture,
        key.as_str(),
        clone.as_str(),
        "the service's removal",
        &|| return set_aside_clones(&fixture).is_empty(),
    );
    // The same switch made the service's look take that long, so an add that had looked would have waited it too.
    assert!(
        released.elapsed() >= LOOK_TAKES,
        "the switch that times a look had no effect"
    );
    assert!(!fixture.dataset_stands(clone.as_str()));
    assert!(!fixture.snapshot_stands(record.origin_snapshot.as_str()));
    assert_eq!(fixture.porcelain(name), "", "the worktree is clean");
    remove_the_new_worktree(&fixture, name);
    fixture.restore_the_proof_retry_file();
}

//endregion
