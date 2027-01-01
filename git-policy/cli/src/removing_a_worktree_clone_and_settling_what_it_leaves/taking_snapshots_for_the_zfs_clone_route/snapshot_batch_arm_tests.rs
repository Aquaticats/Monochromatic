//! What:
//!  Step 16's guest arms of the snapshot batch,
//! run inside the throwaway `mvm` guest the recipe in `package/zfs/request-to-openzfs-kernel-device/e2e/` makes:
//!  a verified set destroyed in one request,
//! a set whose one held snapshot the kernel names while every name stays,
//! and a set split across requests by the caller's budget.
//! Why:
//!  The request,
//!  its per-name answer and the split are the kernel's own behaviour,
//! so a host run proves only the code around them;
//! these arms destroy real snapshots of a real clone on a file-backed pool inside a guest,
//! and the guest is destroyed by the recipe that made it
//! (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16,
//!  "VM measurements" items 14,
//! 17 and 18 repeated through the binding).
//!  OpenZFS 2.4.4 checks for holds across the whole request.
//!  OpenZFS 2.4.5 may already have destroyed the names before a held snapshot.
//!  The arm checks the reply separately from the remaining live names.
//!  A run outside the guest prints `SKIP` and returns,
//! which the recipe refuses to count as a pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const guest = inTheGuest('removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::...');
//! const names = guest.snapshot(guest.clone('one-request'), ['s1', 's2']);
//! const plan = planRequests(guest.pool, names, budgetFor(names));
//! sendRequest(ZfsDevice.open(), guest.pool, plan.chunks()[0]);
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::RequestBudget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_outcome::BatchOutcome;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_plan::{
    RequestPlan,
    plan_requests,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::{
    RequestResult,
    send_request,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_destroy_request::encoded_request_bytes;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_name_outcome::NameOutcome;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use monochromatic_zfs_request_to_openzfs_kernel_device::requests::ElementError;
use std::path::PathBuf;
use std::process::Output;
use std::time::Duration;

/// The variable that names the guest the recipe made.
const GUEST_VARIABLE: &str = "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST";

/// The variable that names the directory holding the guest's `zfs` and `zpool`.
const SBIN_VARIABLE: &str = "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_SBIN";

/// The pool and folder variables one snapshot arm reads,
/// with its defaults.
struct SnapshotVariables {
    /// The variable naming the arm's pool.
    pool_variable: &'static str,
    /// The variable naming the folder holding the arm's pool image.
    root_variable: &'static str,
    /// The pool the arm builds when its variable is unset.
    default_pool: &'static str,
    /// The folder the arm uses when its variable is unset.
    default_root: &'static str,
}

/// The variables the one-request arm reads.
const ONE_REQUEST_VARIABLES: SnapshotVariables = SnapshotVariables {
    pool_variable: "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_POOL",
    root_variable: "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_ONE_REQUEST_ROOT",
    default_pool: "zfsstep16onerequest",
    default_root: "/var/lib/zfs-step-16-one-request-fixture",
};

/// The variables the hold arm reads.
const A_HOLD_VARIABLES: SnapshotVariables = SnapshotVariables {
    pool_variable: "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_POOL",
    root_variable: "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_HOLD_ROOT",
    default_pool: "zfsstep16ahold",
    default_root: "/var/lib/zfs-step-16-a-hold-fixture",
};

/// The variables the budget arm reads.
const A_BUDGET_VARIABLES: SnapshotVariables = SnapshotVariables {
    pool_variable: "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_POOL",
    root_variable: "MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_A_BUDGET_ROOT",
    default_pool: "zfsstep16abudget",
    default_root: "/var/lib/zfs-step-16-a-budget-fixture",
};

/// The tag one arm holds a snapshot with.
const ARM_HOLD_TAG: &str = "snapshot-batch-arm";

/// The wait one OpenZFS program this fixture runs in the guest is given,
/// which only stops a hang:
///  the guest's own `zfs` and `zpool` answer at once,
///  and no promise of the release's sizes this wait.
const A_HARNESSES_COMMAND_DEADLINE: Duration = Duration::from_secs(30);

/// The guest arms' fixture:
/// the arm's own pool,
/// its folder and the guest's OpenZFS programs.
struct Guest {
    /// The pool the arm builds and owns.
    pool: String,
    /// The folder the arm's pool image lives under.
    root: PathBuf,
    /// The directory the guest's `zfs` and `zpool` live in.
    sbin: PathBuf,
}

/// What:
///  The run's guest,
/// its pool,
/// its folder and its OpenZFS userspace,
/// or `None` on a run that is not inside the guest.
/// Why:
///  These arms destroy snapshots,
/// so a run anywhere else must return rather
///  than touch a machine nobody offered;
/// the `SKIP` line is what the recipe fails on.
fn in_the_guest(
    test: &str,
    variables: &SnapshotVariables,
) -> Option<Guest> {
    let Some(named) = std::env::var_os(GUEST_VARIABLE) else {
        println!("SKIP {test}: {GUEST_VARIABLE} is unset, so this is not the recipe's guest");
        return None;
    };
    let machine: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .expect("/proc/sys/kernel/hostname is read")
        .trim()
        .to_string();
    let expected: String = named.to_string_lossy().into_owned();
    assert_eq!(
        machine, expected,
        "these arms run in the guest {expected} and not on {machine}"
    );
    // SAFETY: `geteuid` reads this process's own credentials and touches no memory.
    let euid: libc::uid_t = unsafe { libc::geteuid() };
    assert_eq!(
        euid, 0,
        "these arms make and destroy snapshots of their own pools, so they run as root and not as {euid}"
    );
    let pool: String = std::env::var(variables.pool_variable)
        .unwrap_or_else(|_| return String::from(variables.default_pool));
    let root: PathBuf = PathBuf::from(
        std::env::var(variables.root_variable)
            .unwrap_or_else(|_| return String::from(variables.default_root)),
    );
    let sbin: PathBuf = PathBuf::from(
        std::env::var_os(SBIN_VARIABLE).expect("the OpenZFS userspace directory is named"),
    );
    return Some(Guest {
        pool,
        root,
        sbin,
    });
}

/// The methods of `Guest`.
impl Guest {
    /// What:
    ///  Build the arm's own pool with the checkout,
    /// its base snapshot and the clone parent.
    /// Why:
    ///  Every arm runs on one machine beside the others,
    /// so each one makes and owns its own pool under its own folder rather than sharing the recipe's.
    fn build(&self) {
        std::fs::create_dir_all(self.root.as_path()).expect("the fixture root");
        let image: PathBuf = self.root.join("pool.img");
        if image.exists() {
            let _destroyed: bool =
                self.program_succeeds("zpool", &["destroy", "-f", self.pool.as_str()]);
            std::fs::remove_file(image.as_path()).expect("the earlier image goes");
        }
        let file: std::fs::File =
            std::fs::File::create(image.as_path()).expect("the pool image is made");
        file.set_len(1 << 30)
            .expect("the pool image is one gibibyte");
        self.program(
            "zpool",
            &[
                "create",
                "-f",
                self.pool.as_str(),
                image.to_str().expect("the image path is text"),
            ],
        );
        let checkout: String = format!("{}/checkout", self.pool);
        let clones: String = format!("{}/clones", self.pool);
        for dataset in [checkout.as_str(), clones.as_str()] {
            self.program(
                "zfs",
                &[
                    "create",
                    "-o",
                    "mountpoint=legacy",
                    "-o",
                    "canmount=off",
                    dataset,
                ],
            );
        }
        self.program(
            "zfs",
            &["snapshot", format!("{checkout}@batch-base").as_str()],
        );
    }

    /// Tear the arm's pool down,
    /// whatever it left.
    fn teardown(&self) {
        let _destroyed: bool =
            self.program_succeeds("zpool", &["destroy", "-f", self.pool.as_str()]);
        let _removed: std::io::Result<()> = std::fs::remove_file(self.root.join("pool.img"));
        let _folder: std::io::Result<()> = std::fs::remove_dir(self.root.as_path());
    }
    /// Run one OpenZFS program and return its standard output.
    ///
    /// # Panics
    ///
    /// When the program fails,
    /// with its standard error in the message,
    /// because a fixture step that did not happen would make the assertions meaningless.
    fn program(
        &self,
        program: &str,
        arguments: &[&str],
    ) -> String {
        // What: the OpenZFS program this step runs, under the fixture's own command wait.
        // Why:  a program that never answered would hold the arm, and a control waits for its child with a bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(sbin.join(program), arguments);
        // ```
        let mut command: std::process::Command =
            std::process::Command::new(self.sbin.join(program));
        command.args(arguments);
        let output: Output = output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE)
            .expect("the guest's OpenZFS userspace runs");
        assert!(
            output.status.success(),
            "{program} {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    }

    /// Run one OpenZFS program and report whether it succeeded.
    fn program_succeeds(
        &self,
        program: &str,
        arguments: &[&str],
    ) -> bool {
        // What: the OpenZFS program asked for its status alone, under the fixture's own command wait.
        // Why:  whether it worked is the answer, and a program that never answered would hold the arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(sbin.join(program), arguments);
        // ```
        let mut command: std::process::Command =
            std::process::Command::new(self.sbin.join(program));
        command.args(arguments);
        return output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE).is_ok_and(
            |output| {
                return output.status.success();
            },
        );
    }

    /// What:
    ///  One arm's own clone of the recipe's base snapshot.
    /// Why:
    ///  Each arm destroys its own snapshot set,
    /// so an arm never reads another's leftovers;
    /// a clone an interrupted run left is cleared first,
    /// which includes releasing a hold the interrupted arm took.
    fn make_clone(
        &self,
        arm: &str,
    ) -> String {
        let parent: String = format!("{}/clones", self.pool);
        let clone: String = format!("{parent}/{arm}");
        self.clear(clone.as_str());
        let origin: String = format!("{}/checkout@batch-base", self.pool);
        self.program(
            "zfs",
            &[
                "clone",
                "-o",
                "mountpoint=legacy",
                origin.as_str(),
                clone.as_str(),
            ],
        );
        return clone;
    }

    /// An interrupted hold can only be found by asking about a snapshot.
    /// Confirm the fixture origin,
    /// release only this arm's tag and let another
    /// hold or a child dataset stop cleanup at the precise failing operation.
    fn clear(
        &self,
        clone: &str,
    ) {
        let parent = format!("{}/clones", self.pool);
        let listed = self.program("zfs", &["list", "-H", "-r", "-o", "name,origin", &parent]);
        let Some(origin) = listed.lines().find_map(|line| {
            let (name, source) = line.split_once('\t')?;
            return (name == clone).then_some(source);
        }) else {
            return;
        };
        assert_eq!(
            origin,
            format!("{}/checkout@batch-base", self.pool),
            "the old clone {clone} must belong to the batch fixture"
        );
        for snapshot in self.live_snapshots(clone) {
            assert!(
                snapshot.starts_with(&format!("{clone}@")),
                "unexpected child snapshot {snapshot}"
            );
            let holds = self.program("zfs", &["holds", "-H", &snapshot]);
            for row in holds.lines() {
                let (name, rest) = row.split_once('\t').expect("a hold has a name and tag");
                let (tag, _) = rest.split_once('\t').expect("the tag precedes the time");
                assert_eq!(name, snapshot);
                assert_eq!(
                    tag, ARM_HOLD_TAG,
                    "the hold on {name} belongs to another test"
                );
                self.program("zfs", &["release", tag, name]);
            }
            self.program("zfs", &["destroy", &snapshot]);
        }
        self.program("zfs", &["destroy", clone]);
    }

    /// Make the named snapshots of `dataset` and return their full names.
    fn snapshots(
        &self,
        dataset: &str,
        suffixes: &[&str],
    ) -> Vec<String> {
        return suffixes
            .iter()
            .map(|suffix| {
                let name: String = format!("{dataset}@{suffix}");
                self.program("zfs", &["snapshot", name.as_str()]);
                return name;
            })
            .collect();
    }

    /// The snapshot names `dataset` holds now.
    fn live_snapshots(
        &self,
        dataset: &str,
    ) -> Vec<String> {
        let printed: String = self.program(
            "zfs",
            &[
                "list", "-H", "-p", "-o", "name", "-t", "snapshot", "-r", dataset,
            ],
        );
        return printed
            .lines()
            .map(|line| {
                return line.trim().to_string();
            })
            .filter(|line| {
                return !line.is_empty();
            })
            .collect();
    }

    /// The budget that exactly fits the named set's own request.
    fn budget_for(
        &self,
        names: &[String],
    ) -> RequestBudget {
        return RequestBudget::of_input_bytes(
            encoded_request_bytes(self.pool.as_str(), names).expect("the names fit"),
        );
    }
}

/// The outcome of one answered request,
/// which every arm needs as a value.
fn answered(
    result: RequestResult,
    arm: &str,
) -> BatchOutcome {
    let RequestResult::Answered(outcome) = result else {
        panic!("{arm}: a non-empty set is sent, never skipped");
    };
    return outcome;
}

/// A verified set is destroyed in one request and the clone itself stands.
#[test]
#[ignore = "live: needs the mvm guest fixture; run it through the package's e2e recipe"]
fn snapshot_batch_arm_one_request_destroys_the_whole_set() {
    let Some(guest) = in_the_guest(
        "removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_one_request_destroys_the_whole_set",
        &ONE_REQUEST_VARIABLES,
    ) else {
        return;
    };
    guest.build();
    let clone: String = guest.make_clone("one-request");
    let names: Vec<String> = guest.snapshots(clone.as_str(), &["s1", "s2", "s3", "s4", "s5"]);
    let budget: RequestBudget = guest.budget_for(names.as_slice());
    let plan: RequestPlan =
        plan_requests(guest.pool.as_str(), names.as_slice(), budget).expect("the set is planable");
    assert_eq!(
        plan.chunks().len(),
        1,
        "the whole set fits the arm's budget, so it is one request"
    );
    let device: ZfsDevice = ZfsDevice::open().expect("the guest has the device");
    let result: RequestResult =
        send_request(&device, guest.pool.as_str(), plan.chunks()[0].as_slice())
            .expect("the request is built and sent");
    let outcome: BatchOutcome = answered(result, "one request");
    assert!(
        outcome.failures().is_empty(),
        "the set names only the clone's own snapshots: {:?}",
        outcome.failures()
    );
    for submitted in outcome.names() {
        assert_eq!(
            submitted.outcome,
            NameOutcome::Destroyed,
            "{} must be destroyed by the one request",
            submitted.name
        );
    }
    assert!(
        guest.live_snapshots(clone.as_str()).is_empty(),
        "no snapshot of the clone is left"
    );
    assert!(
        guest.program_succeeds("zfs", &["list", "-H", "-o", "name", clone.as_str()]),
        "the clone itself stands while its own snapshots are gone"
    );
    guest.teardown();
}

/// A held name is refused and only the live inventory reveals whether earlier names survived.
#[test]
#[ignore = "live: needs the mvm guest fixture; run it through the package's e2e recipe"]
fn snapshot_batch_arm_a_hold_names_one_and_leaves_the_others_unsettled() {
    let Some(guest) = in_the_guest(
        "removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_a_hold_names_one_and_leaves_the_others_unsettled",
        &A_HOLD_VARIABLES,
    ) else {
        return;
    };
    guest.build();
    let clone: String = guest.make_clone("held");
    let names: Vec<String> = guest.snapshots(clone.as_str(), &["s1", "s2", "s3", "s4"]);
    let held: String = names[1].clone();
    guest.program("zfs", &["hold", ARM_HOLD_TAG, held.as_str()]);
    let budget: RequestBudget = guest.budget_for(names.as_slice());
    let plan: RequestPlan =
        plan_requests(guest.pool.as_str(), names.as_slice(), budget).expect("the set is planable");
    let device: ZfsDevice = ZfsDevice::open().expect("the guest has the device");
    let result: RequestResult =
        send_request(&device, guest.pool.as_str(), plan.chunks()[0].as_slice())
            .expect("the request is built and sent");
    let outcome: BatchOutcome = answered(result, "a hold");
    assert_eq!(
        outcome.errno(),
        Some(libc::EBUSY),
        "a held snapshot makes the request report EBUSY"
    );
    assert_eq!(
        outcome.failures(),
        [ElementError {
            name: held.clone(),
            errno: libc::EBUSY,
        }],
        "the per-name list names the held snapshot alone"
    );
    assert_eq!(
        outcome.outcome_of(held.as_str()),
        Some(&NameOutcome::Refused {
            errno: libc::EBUSY
        })
    );
    for name in &names {
        if *name != held {
            assert!(matches!(
                outcome.outcome_of(name.as_str()),
                Some(NameOutcome::Unknown { .. })
            ));
        }
    }
    let mut still_there: Vec<String> = guest.live_snapshots(clone.as_str());
    still_there.sort();
    let mut wanted: Vec<String> = names.clone();
    wanted.sort();
    let held_at: usize = wanted
        .iter()
        .position(|name| {
            return *name == held;
        })
        .expect("the held snapshot belongs to this request");
    assert!(
        still_there == wanted || still_there == wanted[held_at..],
        "expected the whole set or the suffix starting with {held}, got {still_there:?}"
    );
    println!(
        "MEASUREMENT held-snapshot={held} submitted={wanted:?} live={still_there:?} unreported=unknown"
    );
    assert!(
        guest
            .program("zfs", &["holds", "-H", held.as_str()])
            .contains(ARM_HOLD_TAG),
        "the hold the refusal named is still the arm's own"
    );
    guest.program("zfs", &["release", ARM_HOLD_TAG, held.as_str()]);
    guest.teardown();
}

/// A set over the caller's budget is destroyed by several requests.
#[test]
#[ignore = "live: needs the mvm guest fixture; run it through the package's e2e recipe"]
fn snapshot_batch_arm_a_budget_splits_the_set_across_requests() {
    let Some(guest) = in_the_guest(
        "removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_arm_tests::snapshot_batch_arm_a_budget_splits_the_set_across_requests",
        &A_BUDGET_VARIABLES,
    ) else {
        return;
    };
    guest.build();
    let clone: String = guest.make_clone("split");
    let names: Vec<String> = guest.snapshots(clone.as_str(), &["s1", "s2", "s3", "s4", "s5", "s6"]);
    let mut sorted: Vec<String> = names.clone();
    sorted.sort();
    let two: Vec<String> = sorted[..2].to_vec();
    let budget: RequestBudget = guest.budget_for(two.as_slice());
    let plan: RequestPlan =
        plan_requests(guest.pool.as_str(), names.as_slice(), budget).expect("the set is planable");
    assert_eq!(
        plan.chunks().len(),
        3,
        "six names with a two-name budget make three requests"
    );
    assert!(plan.chunks().iter().all(|chunk| {
        return chunk.len() == 2;
    }));
    let device: ZfsDevice = ZfsDevice::open().expect("the guest has the device");
    let mut encoded: usize = 0;
    for (index, chunk) in plan.chunks().iter().enumerate() {
        let result: RequestResult = send_request(&device, guest.pool.as_str(), chunk.as_slice())
            .expect("each chunk is built and sent");
        let outcome: BatchOutcome = answered(result, "a split chunk");
        assert!(
            outcome.failures().is_empty(),
            "chunk {index} names only the clone's own snapshots: {:?}",
            outcome.failures()
        );
        assert!(outcome.names().iter().all(|submitted| {
            return submitted.outcome == NameOutcome::Destroyed;
        }));
        encoded += plan.encoded_sizes()[index];
    }
    assert!(
        guest.live_snapshots(clone.as_str()).is_empty(),
        "the requests together destroyed every name"
    );
    println!(
        "MEASUREMENT snapshot-batch requests={} names={} budget-bytes={} encoded-bytes={encoded}",
        plan.chunks().len(),
        plan.name_count(),
        budget.input_bytes()
    );
    guest.teardown();
}
