//! What:
//!  Plan step 10's grant split as guest arms:
//!  one arm per decided permission withheld,
//!  refusing before the claim with nothing written for the eight the add's own steps use,
//!  including the two destroys its failed proof settle sends,
//!  and printing the `zfs allow` line and finishing the add for the one only a removal uses,
//!  one arm on the whole set printing no line at all,
//!  one arm under the delegated account showing that the pool's own answers for
//!  the requests are the same with each of the three taken away,
//!  and the whole add run as that account,
//!  whose clone reads `mountpoint=legacy` inherited from the container and
//!  whose container set to another `mountpoint` is refused before any write.
//! Why:
//!  The split's ground is a claim about which requests the add makes
//!  (`doc/planning/cli-git-zfs-step-10-open-choices.md`,
//!  choice 3C,
//!  "An arm in the guest,
//!  with the six granted and one of the three withheld,
//!  should confirm that the add's own requests never fail for want of the withheld one").
//!  The add's own command runs as the fixture's account,
//!  whose nine grants the pool hands the account that runs it,
//!  so withholding one asks the preflight the question a person's machine asks.
//!  The kernel's side is a second arm:
//!  root bypasses every delegation,
//!  so only the delegated account can say whether a withheld permission would have stopped a request,
//!  and that arm runs the add's four writing requests as `ubuntu` through the `zfs` tool.
//!  A run without `CLI_GIT_ZFS_ADD_GUEST` prints the skip line its parent module's arms print and returns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const grant of DECIDED) { const added = await runAdd(grant); expect(added).toEqual(verdictOf(grant)) }
//! for (const grant of A_REMOVALS_GROUP) { expect(await asUbuntu().writes(grant)).toEqual('all succeed') }
//! expect((await asUbuntu().add(slot)).clone.mountpoint).toEqual({ value: 'legacy', source: 'inherited from the container' })
//! ```

/// What:
///  `wait_under_bound` is the crate's bounded wait for a child a caller started itself,
///  and `Answer` and `LineBound` are what it takes and answers.
/// Why:
///  the bound a site of this file gets is a `Duration` beside the wait,
///  and the wait's own reading of a command's line states none,
///  so the bound is passed whole;
///  `main`'s re-export removal names each item at the module that defines it,
///  so the two names come from the file that defines them and the wait from the file that holds it.
use git_policy_cli::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::passwd_home_of;
use crate::support_observation_bound::wait_under_bound;
use crate::support_observation_bound_what_the_wait_answers_with::{
    Answer,
    LineBound,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::Duration;

use super::{
    Fixture,
    guest,
};
#[path = "binary_zfs_add_leave_out_diff_grant_guest_tests.rs"]
mod leave_out_diff_grant;

/// The account the design delegates the route to,
/// which the guest's image creates.
const ACCOUNT_NAME: &str = "ubuntu";

/// What:
///  `COMMAND_CEILING` is how long one program this file starts may take before the arm ends it.
/// Why:
///  every wait of this file has a bound of its own,
///  and the add it runs as the delegated account,
///  or a `zfs` the pool holds answering,
///  would otherwise hold a whole guest run;
///  the value is the crate's own wall clock for one command the harness runs,
///  `supervisor_limits::SHARED.backstop` (`binary_supervisor_limits.rs`,
///  ten minutes),
///  which is the same figure `TIME_BOUND_SECONDS` and `NATIVE_GIT_BOUND_SECONDS` carry
///  and the same clock the supervisor's own `timeout` line gives a wrapped command.
///  What this bound gives up is the supervisor's progress window:
///  these commands are started without the shared `timeout` line,
///  so a program that is alive and making no progress spends the whole clock before the arm fails,
///  which is a failure at a named ceiling and never a hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMAND_CEILING = supervisorLimits.SHARED.backstop; // 600_000 ms
/// ```
const COMMAND_CEILING: Duration = crate::supervisor_limits::SHARED.backstop;

/// What:
///  `fn output_of_the_started_child(child: Child) -> Output` waits for a child this file started itself and answers
///  its status and both streams.
/// Why:
///  the whole add runs as the delegated account while the arm mounts its clone,
///  so the add's wait cannot be the one `output_of_within_bound` makes;
///  this wait drains both pipes on threads of its own,
///  bounds the wait by `COMMAND_CEILING`,
///  and at the bound ends the child and says so rather than waiting for ever.
///  the group is the one `spawn_owned` made the account's add lead,
///  which is that child's own process number,
///  so an add that reaches the ceiling ends with everything it started.
///  `refuse_a_second_ending` is the crate's own reading of the answer,
///  so an add that reached the ceiling fails by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = waitUnderBound(child, child.id, { kept: COMMAND_CEILING, stated: null }, new Uint8Array());
/// answer.refuseASecondEnding(); return answer.output;
/// ```
fn output_of_the_started_child(child: Child) -> Output {
    // What: the group the account's add leads, which `spawn_owned` made its own process number.
    // Why:  an add that reaches the ceiling must end together with what the add started.
    let group: libc::pid_t =
        libc::pid_t::try_from(child.id()).expect("a process ID fits the pid type");
    let answer: Answer = wait_under_bound(
        child,
        Some(group),
        LineBound {
            kept: COMMAND_CEILING,
            stated: None,
        },
        // What: no input, because the add is given its words on its own command line.
        // Why:  an empty slice leaves the child's standard input as the caller set it.
        b"",
    );
    answer.refuse_a_second_ending("the add this arm started as the account", None);
    return Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

/// That account's user id,
/// which every `zfs allow` and every finding names.
const ACCOUNT: u32 = 1000;

/// Where the design grants one decided permission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Place {
    /// The checkout dataset.
    Checkout,
    /// Every descendant of the checkout dataset.
    CheckoutDescendants,
    /// The clone container itself.
    Container,
    /// Every descendant of the clone container,
    /// which is every clone.
    ContainerDescendants,
}

/// What the add does when one decided permission is missing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    /// Called by a step of this add,
    /// so the preflight refuses before the claim.
    Refuses,
    /// Called only by a removal,
    /// so the add prints the `zfs allow` line and goes on.
    Warns,
}

/// One decided permission the design scopes,
/// with the `zfs allow` scope that grants it and what the add does without it.
struct DecidedGrant {
    /// Where the design grants it.
    place: Place,
    /// The `zfs allow` scope:
    /// `-l` for the dataset,
    /// `-d` for its descendants.
    scope: &'static str,
    /// The kernel's permission name.
    permission: &'static str,
    /// What the add does without it.
    verdict: Verdict,
}

/// The nine permissions the design scopes
/// (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
/// "Scoped delegation"),
/// split by choice 3C:
/// the eight the add's own steps use,
/// including the two destroys its failed proof settle sends,
/// and the one only a removal uses.
const DECIDED: &[DecidedGrant] = &[
    DecidedGrant {
        place: Place::Checkout,
        scope: "-l",
        permission: "snapshot",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::CheckoutDescendants,
        scope: "-d",
        permission: "clone",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::CheckoutDescendants,
        scope: "-d",
        permission: "mount",
        verdict: Verdict::Warns,
    },
    DecidedGrant {
        place: Place::CheckoutDescendants,
        scope: "-d",
        permission: "destroy",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::Container,
        scope: "-l",
        permission: "create",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::Container,
        scope: "-l",
        permission: "mount",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::ContainerDescendants,
        scope: "-d",
        permission: "mount",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::ContainerDescendants,
        scope: "-d",
        permission: "userprop",
        verdict: Verdict::Refuses,
    },
    DecidedGrant {
        place: Place::ContainerDescendants,
        scope: "-d",
        permission: "destroy",
        verdict: Verdict::Refuses,
    },
];

/// The dataset one place names.
fn dataset_of(
    fixture: &Fixture,
    place: Place,
) -> String {
    return match place {
        Place::Checkout | Place::CheckoutDescendants => fixture.checkout(),
        Place::Container | Place::ContainerDescendants => fixture.container(),
    };
}

/// The slot one arm runs at,
/// which names the permission and the scope so a failure reads at once.
fn arm_slot(grant: &DecidedGrant) -> String {
    return format!(
        "grants-{}-{}",
        grant.permission,
        grant.scope.trim_start_matches('-')
    );
}

/// The `zfs` arguments that grant one decided permission where the design puts it.
fn allow_arguments(
    grant: &DecidedGrant,
    fixture: &Fixture,
) -> Vec<String> {
    return vec![
        String::from("allow"),
        String::from(grant.scope),
        String::from("-u"),
        ACCOUNT.to_string(),
        String::from(grant.permission),
        dataset_of(fixture, grant.place),
    ];
}

/// The `zfs` arguments that take that grant away.
fn unallow_arguments(
    grant: &DecidedGrant,
    fixture: &Fixture,
) -> Vec<String> {
    return vec![
        String::from("unallow"),
        String::from(grant.scope),
        String::from("-u"),
        ACCOUNT.to_string(),
        String::from(grant.permission),
        dataset_of(fixture, grant.place),
    ];
}

/// One grant of the decided nine handed to uid 0,
/// which is the account this guest's add runs as,
/// and put back when the arm ends.
struct Withheld<'a> {
    /// The fixture whose delegation is short one permission.
    fixture: &'a Fixture,
    /// The permission this arm is about.
    grant: &'a DecidedGrant,
}

impl<'a> Withheld<'a> {
    /// Take the one permission away from the account the add runs as.
    fn from_the_fixture(
        fixture: &'a Fixture,
        grant: &'a DecidedGrant,
    ) -> Withheld<'a> {
        let mut taken: Vec<String> = unallow_arguments(grant, fixture);
        taken[3] = String::from("0");
        let said: Output = fixture.zfs(
            taken
                .iter()
                .map(|argument| return argument.as_str())
                .collect::<Vec<&str>>()
                .as_slice(),
        );
        assert!(
            said.status.success(),
            "`{}` cannot be withheld: {}",
            grant.permission,
            String::from_utf8_lossy(said.stderr.as_slice())
        );
        return Withheld {
            fixture,
            grant,
        };
    }
}

impl Drop for Withheld<'_> {
    fn drop(&mut self) {
        let mut given: Vec<String> = allow_arguments(self.grant, self.fixture);
        given[3] = String::from("0");
        let said: Output = self.fixture.zfs(
            given
                .iter()
                .map(|argument| return argument.as_str())
                .collect::<Vec<&str>>()
                .as_slice(),
        );
        if !said.status.success() {
            let message: String = format!(
                "`{}` cannot be granted back: {}",
                self.grant.permission,
                String::from_utf8_lossy(said.stderr.as_slice())
            );
            if std::thread::panicking() {
                eprintln!("{message}");
            } else {
                panic!("{message}");
            }
        }
    }
}

/// Clear one arm's slot before it runs,
/// and leave the world alone when the arm never made one.
/// Why:
///  The arms run at names of their own,
///  so an untouched slot is the usual case and `git worktree remove` on it
///  writes a `fatal` line into the log for nothing.
fn clear_a_fresh_slot(
    fixture: &Fixture,
    name: &str,
) {
    if fixture.slot(name).exists() || fixture.dataset_stands(fixture.clone(name).as_str()) {
        fixture.clear_the_slot(name);
    }
}

/// Every snapshot the checkout holds,
/// so a refusal arm can prove the add took none.
fn snapshots_of_the_checkout(fixture: &Fixture) -> String {
    let listed: Output = fixture.zfs(&[
        "list",
        "-H",
        "-o",
        "name",
        "-t",
        "snapshot",
        fixture.checkout().as_str(),
    ]);
    return String::from_utf8_lossy(listed.stdout.as_slice()).into_owned();
}

/// What:
///  A missing permission of the add's own refuses before the claim,
///  names the permission and the exact `zfs allow`,
///  and writes nothing;
///  a missing permission only a removal uses prints that command,
///  says the add will finish,
///  and finishes.
/// Why:
///  This is choice 3C at the boundary a person meets:
///  the pool enforces the delegation the fixture gives,
///  the account is the one that runs the add,
///  and the finding names that account.
#[test]
fn every_withheld_permission_refuses_or_warns_as_the_record_says() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    for grant in DECIDED {
        let name: String = arm_slot(grant);
        clear_a_fresh_slot(&fixture, name.as_str());
        let withheld: Withheld<'_> = Withheld::from_the_fixture(&fixture, grant);
        // What:
        //  `snapshots_before_the_add` is an owned `String` (not a borrowed `&str`)
        //  holding every snapshot name the checkout has before this arm's add runs.
        // Why:
        //  the arm's claim is that the refused add took no new snapshot,
        //  not that earlier failed arms left none;
        //  the list is owned because `snapshots_of_the_checkout` returns a fresh `String`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const snapshotsBeforeTheAdd = snapshotsOfTheCheckout(fixture);
        // ```
        let snapshots_before_the_add: String = snapshots_of_the_checkout(&fixture);
        let output: Output = fixture.run_add(name.as_str());
        let said: String = format!(
            "{}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        let dataset: String = dataset_of(&fixture, grant.place);
        let allow: String = format!(
            "zfs allow {} -u 0 {} {}",
            grant.scope, grant.permission, dataset
        );
        match grant.verdict {
            Verdict::Refuses => {
                assert_eq!(
                    output.status.code(),
                    Some(git_policy_cli::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE),
                    "a missing `{}` on `{dataset}` must refuse the add: {said}",
                    grant.permission
                );
                assert!(
                    said.contains(&format!("`{}`", grant.permission)),
                    "the refusal names the permission: {said}"
                );
                assert!(
                    said.contains(allow.as_str()),
                    "the refusal names `{allow}`: {said}"
                );
                assert!(
                    said.contains("the add changed nothing"),
                    "the refusal says it changed nothing: {said}"
                );
                // Nothing written: no clone, no slot, no registration, no origin
                // snapshot and no record of this slot.
                assert!(
                    !fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
                    "the refused add made no clone: {said}"
                );
                assert!(
                    !fixture.slot(name.as_str()).exists(),
                    "the refused add made no slot folder: {said}"
                );
                assert!(
                    !fixture
                        .common()
                        .join("worktrees")
                        .join(name.as_str())
                        .exists(),
                    "the refused add wrote no registration: {said}"
                );
                assert!(
                    !fixture.home().join(format!("{name}.binding")).exists(),
                    "the refused add wrote no binding: {said}"
                );
                assert_eq!(
                    snapshots_of_the_checkout(&fixture),
                    snapshots_before_the_add,
                    "the refused add took no origin snapshot: {said}"
                );
                assert!(
                    !said.contains("made the worktree as a ZFS clone"),
                    "the refused add took no clone route: {said}"
                );
            }
            Verdict::Warns => {
                assert!(
                    output.status.success(),
                    "a missing `{}` on `{dataset}` must not stop the add: {said}",
                    grant.permission
                );
                assert!(
                    said.contains("this add will finish"),
                    "the warning says the add goes on: {said}"
                );
                assert!(
                    said.contains(allow.as_str()),
                    "the warning names `{allow}`: {said}"
                );
                assert!(
                    said.contains("made the worktree as a ZFS clone"),
                    "the add went on and made the clone: {said}"
                );
                assert!(
                    fixture.dataset_stands(fixture.clone(name.as_str()).as_str()),
                    "the warned add made the clone: {said}"
                );
                assert_eq!(
                    std::fs::read_to_string(fixture.slot(name.as_str()).join("plain.txt"))
                        .expect("the filled worktree's file"),
                    "plain\n",
                    "the warned add filled the worktree"
                );
            }
        }
        drop(withheld);
        fixture.clear_the_slot(name.as_str());
    }
}

/// What:
///  The whole decided delegation prints no line and finishes the add.
/// Why:
///  The warning must be about the missing grant and not about the arm:
///  an add under the nine prints neither the warning nor a `zfs allow`.
#[test]
fn the_whole_delegation_prints_no_line() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let name: &str = "grants-all";
    clear_a_fresh_slot(&fixture, name);
    let output: Output = fixture.run_add(name);
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(output.stdout.as_slice()),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(
        output.status.success(),
        "the add under the whole delegation failed: {said}"
    );
    assert!(
        !said.contains("this add will finish"),
        "a whole delegation earns no warning: {said}"
    );
    assert!(
        !said.contains("zfs allow"),
        "a whole delegation earns no command: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add made the clone: {said}"
    );
    fixture.clear_the_slot(name);
}

//region The kernel's side, under the delegated account

/// One `zfs` command run as the delegated account,
/// with the pool's own binary and its own library.
fn zfs_as_the_account(
    fixture: &Fixture,
    arguments: &[&str],
) -> Output {
    let mut command: Command = Command::new("/usr/sbin/runuser");
    command.args(["-u", ACCOUNT_NAME, "--", "/usr/bin/env"]);
    command.arg(format!("PATH={}:/usr/bin:/bin", fixture.sbin));
    command.arg(format!(
        "LD_LIBRARY_PATH={}/lib",
        fixture.sbin.trim_end_matches("/sbin")
    ));
    command.arg(format!("{}/zfs", fixture.sbin));
    command.args(arguments);
    // What: the pool command as the delegated account, given to the bounded wait.
    // Why:  `Command::output` waits with no end, and a `zfs` a busy dataset holds would hold the guest run.
    return output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the account's zfs runs and answers within the arm's ceiling");
}

/// Grant one decided permission to the delegated account.
fn grant_to_the_account(
    fixture: &Fixture,
    grant: &DecidedGrant,
) {
    let arguments: Vec<String> = allow_arguments(grant, fixture);
    let said: Output = fixture.zfs(
        arguments
            .iter()
            .map(|argument| return argument.as_str())
            .collect::<Vec<&str>>()
            .as_slice(),
    );
    assert!(
        said.status.success(),
        "`{}` cannot be granted to {ACCOUNT_NAME}: {}",
        grant.permission,
        String::from_utf8_lossy(said.stderr.as_slice())
    );
}

/// Take one decided permission away from the delegated account.
fn withhold_from_the_account(
    fixture: &Fixture,
    grant: &DecidedGrant,
) {
    let arguments: Vec<String> = unallow_arguments(grant, fixture);
    let said: Output = fixture.zfs(
        arguments
            .iter()
            .map(|argument| return argument.as_str())
            .collect::<Vec<&str>>()
            .as_slice(),
    );
    assert!(
        said.status.success(),
        "`{}` cannot be withheld from {ACCOUNT_NAME}: {}",
        grant.permission,
        String::from_utf8_lossy(said.stderr.as_slice())
    );
}

/// The account's home,
/// read from the passwd database of the guest.
fn account_home() -> String {
    return passwd_home_of(ACCOUNT)
        .expect("the delegated account has a home")
        .to_string_lossy()
        .into_owned();
}

/// Where the account tries to mount a checkout snapshot,
/// which a removal's origin cleanup does and no step of the add does.
fn account_mount_point() -> String {
    return format!("{}/origin-mount", account_home());
}

/// Mount one checkout snapshot as the delegated account,
/// which needs `mount` on the checkout's descendants.
fn mount_a_snapshot_as_the_account(
    _fixture: &Fixture,
    snapshot: &str,
) -> Output {
    let mount_point: String = account_mount_point();
    let folder: PathBuf = PathBuf::from(mount_point.as_str());
    std::fs::create_dir_all(folder.as_path()).expect("the mount point");
    // What: the `chown` of the mount point, built as the command the bounded wait takes.
    // Why:  a `chown` over a tree the guest's disk holds would hold the guest run.
    let mut hand: Command = Command::new("/usr/bin/chown");
    hand.args([
        "--recursive",
        format!("{ACCOUNT_NAME}:{ACCOUNT_NAME}").as_str(),
    ])
    .arg(folder.as_path());
    let handed: Output = output_of_within_bound(&mut hand, COMMAND_CEILING)
        .expect("chown runs and answers within the arm's ceiling");
    assert!(
        handed.status.success(),
        "the mount point cannot be handed to {ACCOUNT_NAME}: {}",
        String::from_utf8_lossy(handed.stderr.as_slice())
    );
    let mut command: Command = Command::new("/usr/sbin/runuser");
    command
        .args(["-u", ACCOUNT_NAME, "--", "/usr/bin/mount"])
        .args(["-t", "zfs", snapshot, mount_point.as_str()]);
    // What: the account's own mount of one snapshot, given to the bounded wait.
    // Why:  a `mount` the kernel holds answering would hold the guest run, and the ceiling ends it.
    return output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the account's mount runs and answers within the arm's ceiling");
}

/// One of the three the add never needs,
/// with the request that permission belongs to.
struct RemovalGrant {
    /// The permission.
    grant: DecidedGrant,
    /// What a removal does with it.
    what: &'static str,
}

/// What:
///  With each permission a removal's acts use withheld,
///  every request an add's own successful steps make succeeds for the delegated account except the clone's own `mountpoint` property,
///  which is refused with the whole delegation too,
///  and the request that permission belongs to is refused.
/// Why:
///  Root bypasses every delegation,
///  so the add's own completion as root says nothing about a withheld permission;
///  this arm runs the add's requests as the account the design delegates to,
///  one permission at a time.
///  The clone's `mountpoint=legacy` is not one of them:
///  `zfs clone -o mountpoint=legacy` needs the `mountpoint` delegation,
///  which the design forbids the account,
///  so the arm runs the propertyless clone the delegation carries as well and
///  states the refusal separately rather than folding it into a grant's verdict.
#[test]
fn the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld() {
    if !guest() {
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    for grant in DECIDED {
        grant_to_the_account(&fixture, grant);
    }
    let removal_grants: [RemovalGrant; 3] = [
        RemovalGrant {
            grant: DecidedGrant {
                place: Place::ContainerDescendants,
                scope: "-d",
                permission: "destroy",
                verdict: Verdict::Warns,
            },
            what: "destroy a clone",
        },
        RemovalGrant {
            grant: DecidedGrant {
                place: Place::CheckoutDescendants,
                scope: "-d",
                permission: "mount",
                verdict: Verdict::Warns,
            },
            what: "mount a checkout snapshot for origin cleanup",
        },
        RemovalGrant {
            grant: DecidedGrant {
                place: Place::CheckoutDescendants,
                scope: "-d",
                permission: "destroy",
                verdict: Verdict::Warns,
            },
            what: "destroy an origin snapshot",
        },
    ];
    let counter: u32 = std::process::id();
    for (index, withheld) in removal_grants.iter().enumerate() {
        withhold_from_the_account(&fixture, &withheld.grant);
        let snapshot: String = format!("{}@grants-probe-{counter}-{index}", fixture.checkout());
        let bare: String = format!(
            "{}/grants-probe-bare-{counter}-{index}",
            fixture.container()
        );
        let snapshot_taken: Output = zfs_as_the_account(&fixture, &["snapshot", snapshot.as_str()]);
        assert!(
            snapshot_taken.status.success(),
            "the add's snapshot needs no `{}`: {}",
            withheld.grant.permission,
            String::from_utf8_lossy(snapshot_taken.stderr.as_slice())
        );
        let clone_made: Output =
            zfs_as_the_account(&fixture, &["clone", snapshot.as_str(), bare.as_str()]);
        assert!(
            clone_made.status.success(),
            "the add's clone needs no `{}`: {}",
            withheld.grant.permission,
            String::from_utf8_lossy(clone_made.stderr.as_slice())
        );
        let property_written: Output = zfs_as_the_account(
            &fixture,
            &[
                "set",
                "org.monochromatic:git-worktree-clone-mount-desired-state=v1:00112233445566778899aabbccddeeff:mount",
                bare.as_str(),
            ],
        );
        assert!(
            property_written.status.success(),
            "the add's mount request needs no `{}`: {}",
            withheld.grant.permission,
            String::from_utf8_lossy(property_written.stderr.as_slice())
        );
        let identity_read: Output =
            zfs_as_the_account(&fixture, &["list", "-H", "-o", "name", bare.as_str()]);
        assert!(
            identity_read.status.success(),
            "the add's identity read needs no `{}`: {}",
            withheld.grant.permission,
            String::from_utf8_lossy(identity_read.stderr.as_slice())
        );
        // The request the withheld permission belongs to is refused.
        let refused: Output = match (withheld.grant.place, withheld.grant.permission) {
            (Place::CheckoutDescendants, "mount") => {
                mount_a_snapshot_as_the_account(&fixture, snapshot.as_str())
            }
            (Place::CheckoutDescendants, "destroy") => {
                zfs_as_the_account(&fixture, &["destroy", snapshot.as_str()])
            }
            _destroy => zfs_as_the_account(&fixture, &["destroy", bare.as_str()]),
        };
        assert!(
            !refused.status.success(),
            "a withheld `{}`, which a removal uses to {}, still let that request through",
            withheld.grant.permission,
            withheld.what
        );
        // Root puts the probe back, whatever the account could not do.
        let _destroyed: Output = fixture.zfs(&["destroy", bare.as_str()]);
        let _snapshot_destroyed: Output = fixture.zfs(&["destroy", snapshot.as_str()]);
        // What: the unmount of the arm's own mount point, built as the command the bounded wait takes.
        // Why:  a `umount` the kernel holds answering would hold the guest run.
        let mut unmount: Command = Command::new("/usr/bin/umount");
        unmount.arg(account_mount_point());
        let _unmounted: Output = output_of_within_bound(&mut unmount, COMMAND_CEILING)
            .expect("umount runs and answers within the arm's ceiling");
        grant_to_the_account(&fixture, &withheld.grant);
    }
    // What:
    //  The add's own clone request, with the `mountpoint` the add writes, is
    //  refused for the account whatever is withheld,
    //  and its propertyless half is not.
    // Why:
    //  `mountpoint` is a delegation the design forbids,
    //  and the add asks for it at clone time,
    //  so this arm separates that refusal from the split's: it answers the same
    //  way with the whole nine granted.
    let snapshot: String = format!("{}@grants-probe-{counter}-property", fixture.checkout());
    let with_the_property: String = format!(
        "{}/grants-probe-with-property-{counter}",
        fixture.container()
    );
    let snapshot_taken: Output = zfs_as_the_account(&fixture, &["snapshot", snapshot.as_str()]);
    assert!(
        snapshot_taken.status.success(),
        "the control's snapshot: {}",
        String::from_utf8_lossy(snapshot_taken.stderr.as_slice())
    );
    let property_refused: Output = zfs_as_the_account(
        &fixture,
        &[
            "clone",
            "-o",
            "mountpoint=legacy",
            snapshot.as_str(),
            with_the_property.as_str(),
        ],
    );
    let _partial: Output = fixture.zfs(&["destroy", "-r", "-f", with_the_property.as_str()]);
    let _snapshot_destroyed: Output = fixture.zfs(&["destroy", snapshot.as_str()]);
    assert!(
        !property_refused.status.success(),
        "the control: `zfs clone -o mountpoint=legacy` must be refused for the account under the nine, because `mountpoint` is a delegation the design forbids, and it was not: {}",
        String::from_utf8_lossy(property_refused.stdout.as_slice())
    );
    // The control that the harness can see a missing grant at all.
    let snapshot_grant: DecidedGrant = DecidedGrant {
        place: Place::Checkout,
        scope: "-l",
        permission: "snapshot",
        verdict: Verdict::Refuses,
    };
    withhold_from_the_account(&fixture, &snapshot_grant);
    let snapshot_refused: Output = zfs_as_the_account(
        &fixture,
        &[
            "snapshot",
            format!("{}@grants-probe-{counter}-control", fixture.checkout()).as_str(),
        ],
    );
    grant_to_the_account(&fixture, &snapshot_grant);
    assert!(
        !snapshot_refused.status.success(),
        "the positive control: with `snapshot` withheld the account's snapshot must be refused, and it was not"
    );
    for grant in DECIDED {
        withhold_from_the_account(&fixture, grant);
    }
}

//endregion The kernel's side, under the delegated account

//region The whole add, as the delegated account

/// The variable that makes the whole-add arm run.
/// Why:
///  The arm hands the fixture's checkout to the delegated account,
///  so it runs alone and never beside the root arms the driver's suite runs;
///  a suite without it prints one `UNRUN` line and the driver's own step refuses to read that as a pass.
const ACCOUNT_ARM_VARIABLE: &str = "CLI_GIT_ZFS_ADD_ACCOUNT_ARM";

/// The folder the account reaches the wrapper through,
/// which is outside `/root` because that folder is unreadable to it.
const ACCOUNT_BIN: &str = "/opt/zfs-add-bin";

/// The container's `mountpoint` in the third arm,
/// which is not `legacy`.
const ANOTHER_MOUNTPOINT: &str = "/srv/not-legacy";

/// The companion's own test-only switch,
/// which this arm uses to take its separate check out of the way,
/// so the mountpoint control is independent of the guest's user namespace policy.
const COMPANION_SWITCH_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ACCOUNT_COMPANION";

/// The value that runs no companion check at all.
const COMPANION_DISABLED: &str = "disabled";

/// Run one `chown --recursive` and refuse when it failed.
fn hand_to_the_account(path: &std::path::Path) {
    // What: the `chown` of one path, built as the command the bounded wait takes.
    // Why:  a `chown` over the fixture's tree would hold the guest run if the disk stalled.
    let mut hand: Command = Command::new("/usr/bin/chown");
    hand.args([
        "--recursive",
        format!("{ACCOUNT_NAME}:{ACCOUNT_NAME}").as_str(),
    ])
    .arg(path);
    let handed: Output = output_of_within_bound(&mut hand, COMMAND_CEILING)
        .expect("chown runs and answers within the arm's ceiling");
    assert!(
        handed.status.success(),
        "{} cannot be handed to {ACCOUNT_NAME}: {}",
        path.display(),
        String::from_utf8_lossy(handed.stderr.as_slice())
    );
}

/// What:
///  Hand the fixture's checkout and the account's own folders to the account,
///  and put the wrapper where the account can start it as `git`.
/// Why:
///  The whole add runs as the account,
///  so every path it writes must be the account's:
///  the checkout it snapshots and fills,
///  the worktrees folder whose owner the preflight compares with itself,
///  the home and runtime folders its Git and its companion use,
///  and a `git` the account may execute.
fn hand_the_fixture_to_the_account(fixture: &Fixture) {
    hand_to_the_account(fixture.root.as_path());
    // The parent identity includes its owner. Adopt it after the handover so
    // preflight sees the delegated checkout that this guest is exercising.
    fixture.adopt_the_changed_worktrees_parent();
    let home: PathBuf = PathBuf::from(format!("{}/zfs-add-home", account_home()));
    let runtime: PathBuf = PathBuf::from(format!("{}/zfs-add-runtime", account_home()));
    std::fs::create_dir_all(home.as_path()).expect("the account's home folder");
    std::fs::create_dir_all(runtime.as_path()).expect("the account's runtime folder");
    std::fs::set_permissions(runtime.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the runtime folder's mode");
    hand_to_the_account(home.as_path());
    hand_to_the_account(runtime.as_path());
    let bin: PathBuf = PathBuf::from(ACCOUNT_BIN);
    std::fs::create_dir_all(bin.as_path()).expect("the account's bin folder");
    std::fs::set_permissions(bin.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the bin folder's mode");
    let link: PathBuf = bin.join("git");
    let _stale: std::io::Result<()> = std::fs::remove_file(link.as_path());
    std::os::unix::fs::symlink(
        crate::support_program_names_and_time_bound::built_wrapper(),
        link.as_path(),
    )
    .expect("the wrapper's link the account starts");
}

/// What:
///  The command one whole add runs as the delegated account.
/// Why:
///  `runuser` and then `env` are two programs,
///  so every value the add reads is set on the `env` the account's process becomes,
///  never on this test's own process.
fn add_command_as_the_account(
    fixture: &Fixture,
    name: &str,
    extra: &[String],
) -> Command {
    let mut command: Command = Command::new("/usr/sbin/runuser");
    command.args(["--user", ACCOUNT_NAME, "--", "/usr/bin/env"]);
    command.arg(format!("HOME={}/zfs-add-home", account_home()));
    command.arg(format!(
        "XDG_RUNTIME_DIR={}/zfs-add-runtime",
        account_home()
    ));
    command.arg(format!("PATH={ACCOUNT_BIN}:{}:/usr/bin:/bin", fixture.sbin));
    command.arg(format!(
        "LD_LIBRARY_PATH={}/lib",
        fixture.sbin.trim_end_matches("/sbin")
    ));
    command.arg("GIT_CONFIG_NOSYSTEM=1");
    command.arg(format!(
        "GIT_CONFIG_GLOBAL={}",
        crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG
    ));
    command.arg("GIT_AUTHOR_NAME=Fixture");
    command.arg("GIT_AUTHOR_EMAIL=fixture@example.invalid");
    command.arg("GIT_COMMITTER_NAME=Fixture");
    command.arg("GIT_COMMITTER_EMAIL=fixture@example.invalid");
    for assignment in extra {
        command.arg(assignment);
    }
    command.arg(format!("{ACCOUNT_BIN}/git"));
    command.args([
        "worktree",
        "add",
        fixture.slot(name).to_str().expect("a text path"),
    ]);
    command
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    return command;
}

/// Run one whole add as the delegated account to its end,
/// mounting the clone when it appears.
fn run_add_as_the_account(
    fixture: &Fixture,
    name: &str,
) -> Output {
    // What: the account's add, started in a group of its own and ended with this test thread however the arm ends.
    // Why:  an add left running after its arm would keep cloning and mounting on the guest's pool for the next arm.
    let mut command: Command = add_command_as_the_account(fixture, name, &[]);
    let child: Child = spawn_owned(&mut command).expect("the account's add starts");
    fixture.mount_when_the_clone_appears(name, &child);
    // What: the add's own status and streams, from the bounded wait for a child this arm started.
    // Why:  `Child::wait_with_output` waits with no end, and the add runs while the arm mounts its clone.
    return output_of_the_started_child(child);
}

/// What:
///  Clear this arm's own slots as the account,
///  so a second run starts from nothing.
/// Why:
///  A run that failed mid-arm leaves the checkout with the account,
///  and Git's own ownership rule then refuses a cleanup run as root,
///  so the arm clears its slots with the account's own `git`.
fn start_the_arm_from_nothing(fixture: &Fixture) {
    for name in [
        "account-companion",
        "account-legacy",
        "account-refused",
        "account-list-a",
        "account-list-b",
        "account-l-only-a",
        "account-l-only-b",
        "account-kept-a",
        "account-kept-b",
    ] {
        let path: PathBuf = fixture.slot(name);
        if !path.exists() {
            continue;
        }
        let slot: &str = path.to_str().expect("a text path");
        let attempts: [Vec<&str>; 2] = [
            vec!["worktree", "unlock", slot],
            vec!["worktree", "remove", "--force", "--force", slot],
        ];
        for words in attempts {
            // What: one cleanup attempt with the account's own Git, built as the command the bounded wait takes.
            // Why:  a Git that waits for a lock the account left would hold the guest run.
            let mut cleanup: Command = Command::new("/usr/sbin/runuser");
            cleanup
                .args(["--user", ACCOUNT_NAME, "--", "/usr/bin/env"])
                .arg(format!("HOME={}/zfs-add-home", account_home()))
                .arg("GIT_CONFIG_NOSYSTEM=1")
                .arg("/usr/bin/git")
                .args(words.as_slice())
                .current_dir(fixture.root.as_path());
            let _answered: Output = output_of_within_bound(&mut cleanup, COMMAND_CEILING)
                .expect("the account's git runs and answers within the arm's ceiling");
        }
        // What: a clone the previous run made at this slot is unmounted and destroyed.
        // Why: the run after it must find the slot empty, and a standing clone dataset would refuse the add.
        let clone: String = fixture.clone(name);
        let _unmounted: Output = fixture.zfs(&["unmount", "-f", clone.as_str()]);
        let _destroyed: Output = fixture.zfs(&["destroy", "-r", "-f", clone.as_str()]);
    }
}

/// Run the doctor as the delegated account,
/// which is the user whose user namespace the companion asks for.
fn doctor_as_the_account(fixture: &Fixture) -> Output {
    // What: the account's own `doctor`, built as the command the bounded wait takes.
    // Why:  the doctor reads the pool and the user namespace, and an answer that never came would hold the guest run.
    let mut command: Command = Command::new("/usr/sbin/runuser");
    command
        .args(["--user", ACCOUNT_NAME, "--", "/usr/bin/env"])
        .arg(format!("HOME={}/zfs-add-home", account_home()))
        .arg(format!(
            "XDG_RUNTIME_DIR={}/zfs-add-runtime",
            account_home()
        ))
        .arg(format!("PATH={ACCOUNT_BIN}:{}:/usr/bin:/bin", fixture.sbin))
        .arg(format!(
            "LD_LIBRARY_PATH={}/lib",
            fixture.sbin.trim_end_matches("/sbin")
        ))
        .arg("GIT_CONFIG_NOSYSTEM=1")
        .arg(format!(
            "GIT_CONFIG_GLOBAL={}",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG
        ))
        .arg(format!("{ACCOUNT_BIN}/git"))
        .args(["monochromatic-git-policy-cli", "doctor", "--every-line"])
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    return output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the account's doctor runs and answers within the arm's ceiling");
}

/// Run one whole add as the delegated account with the companion's own check out of the way,
/// mounting the clone when it appears.
fn run_add_as_the_account_without_the_companion(
    fixture: &Fixture,
    name: &str,
) -> Output {
    let switch: String = format!("{COMPANION_SWITCH_VARIABLE}={COMPANION_DISABLED}");
    let extra: [String; 1] = [switch];
    // What: the account's add, started in a group of its own and ended with this test thread however the arm ends.
    // Why:  an add left running after its arm would keep cloning and mounting on the guest's pool for the next arm.
    let mut command: Command = add_command_as_the_account(fixture, name, &extra);
    let child: Child = spawn_owned(&mut command).expect("the account's add starts");
    fixture.mount_when_the_clone_appears(name, &child);
    // What: the add's own status and streams, from the bounded wait for a child this arm started.
    // Why:  `Child::wait_with_output` waits with no end, and the add runs while the arm mounts its clone.
    return output_of_the_started_child(child);
}

/// The `mountpoint` one dataset reads,
/// as its value and the source that value came from.
fn mountpoint_of(
    fixture: &Fixture,
    dataset: &str,
) -> (String, String) {
    let read: Output = fixture.zfs(&["get", "-H", "-o", "value,source", "mountpoint", dataset]);
    assert!(
        read.status.success(),
        "the mountpoint of {dataset} cannot be read: {}",
        String::from_utf8_lossy(read.stderr.as_slice())
    );
    let printed: String = String::from_utf8_lossy(read.stdout.as_slice())
        .trim()
        .to_string();
    let mut parts = printed.split('\t');
    let value: String = parts.next().unwrap_or("").to_string();
    let source: String = parts.next().unwrap_or("").to_string();
    return (value, source);
}

/// Whether a record home holds any claim file for one slot.
fn a_claim_stands_for(
    fixture: &Fixture,
    name: &str,
) -> bool {
    let prefix: String = format!("{name}.");
    let Ok(listing) = std::fs::read_dir(fixture.home()) else {
        return false;
    };
    return listing.filter_map(|entry| return entry.ok()).any(|entry| {
        return entry
            .file_name()
            .to_string_lossy()
            .starts_with(prefix.as_str());
    });
}

/// What:
///  Whether this guest lets the delegated account write `deny` in a fresh user namespace.
/// Why:
///  Ubuntu's restricted profile refuses the open while the current CachyOS guest permits it.
///  Ask a separate process under the same account before predicting the add and doctor's answers.
///  A broken probe must never stand in for the measured permission refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = runAsAccount('unshare', ['--user', '--setgroups=deny', '--', 'cat', '/proc/self/setgroups']);
/// if (probe.success && probe.stdout === 'deny\\n') return true;
/// if (probe.stderr.includes('cannot open /proc/self/setgroups: Permission denied')) return false;
/// throw new Error(probe.stderr);
/// ```
fn the_account_can_drop_groups() -> bool {
    let mut command: Command = Command::new("/usr/sbin/runuser");
    command
        .args([
            "--user",
            ACCOUNT_NAME,
            "--",
            "/usr/bin/env",
            "LC_ALL=C",
            "/usr/bin/unshare",
            "--user",
            "--setgroups=deny",
            "--",
            "/usr/bin/cat",
            "/proc/self/setgroups",
        ])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let probed: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("the account's setgroups check runs and answers within the arm's ceiling");
    if probed.status.success() {
        assert_eq!(
            probed.stdout, b"deny\n",
            "the account must read back the deny it wrote in its namespace"
        );
        return true;
    }
    let failure = String::from_utf8_lossy(probed.stderr.as_slice());
    assert!(
        failure.contains("cannot open /proc/self/setgroups: Permission denied"),
        "the delegated account's setgroups check failed at an unexpected call: {failure}"
    );
    return false;
}

/// The companion and doctor must agree with the independent open as the account.
/// Why:
/// a successful check is silent,
/// while an open refused with `EACCES` names the call and the remedy.
fn check_the_account_reports(
    allowed: bool,
    companion: &str,
    doctor_said: &str,
) {
    if allowed {
        assert!(
            !companion.contains("account companion"),
            "the companion passes silently where the account can drop groups: {companion}"
        );
        assert!(
            !doctor_said.contains("account companion:"),
            "doctor must not report a failed or skipped group drop after a pass: {doctor_said}"
        );
        println!(
            "the delegated account wrote and read back deny, and the companion and doctor reported no skip"
        );
        return;
    }
    assert!(
        companion.contains(
            "account companion skipped: open /proc/self/setgroups answered EACCES (errno 13)"
        ),
        "the companion names the refused open of `/proc/self/setgroups`: {companion}"
    );
    assert!(
        doctor_said.contains(
            "account companion: this host skips the account companion's group drop: open /proc/self/setgroups answered EACCES (errno 13)"
        ),
        "the doctor reports the skip this host makes, and it said: {doctor_said}"
    );
    assert!(
        doctor_said.contains("sysctl --write kernel.apparmor_restrict_unprivileged_userns=0"),
        "the doctor names the remedy a person has, and it said: {doctor_said}"
    );
    println!("the companion's own line on this guest: {companion}");
    println!("the doctor's own report on this guest: {doctor_said}");
}

/// What:
///  The whole add runs as the account the route is delegated to,
///  and its clone reads `mountpoint=legacy` inherited from the clone container.
///  With the container set to another `mountpoint`,
///  the same add is refused before any write and names the container,
///  the property and the value it needs.
/// Why:
///  The add's clone request is the one request the design's delegation decides:
///  as the account,
///  the kernel refuses a `mountpoint` property and accepts a propertyless clone
///  (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`),
///  so only an add that runs as the account can prove the clone it makes.
///  The refusal's half proves the preflight reads the container the clone inherits from,
///  before a claim,
///  a slot,
///  a registration,
///  a snapshot or a clone is written.
#[test]
fn the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy() {
    if !guest() {
        return;
    }
    if std::env::var(ACCOUNT_ARM_VARIABLE).is_err() {
        println!(
            "UNRUN the delegated account arm: {ACCOUNT_ARM_VARIABLE} is unset, because this arm hands the checkout to {ACCOUNT_NAME} and runs alone"
        );
        return;
    }
    let fixture: Fixture = Fixture::prepare();
    let exclude: PathBuf = fixture.common().join("info").join("exclude");
    let previous_exclude: String = std::fs::read_to_string(exclude.as_path()).unwrap_or_default();
    let mut excluded: String = previous_exclude.clone();
    if !excluded
        .lines()
        .any(|held| return held == "account-list-tree/")
    {
        excluded.push_str("account-list-tree/\n");
    }
    std::fs::create_dir_all(exclude.parent().expect("the info folder")).expect("the info folder");
    std::fs::write(exclude.as_path(), excluded.as_bytes()).expect("the exclude grows");
    // A walk long enough to give the kept-list route a positive asking budget.
    for index in 0..1_000 {
        let folder: PathBuf = fixture
            .root
            .join("account-list-tree")
            .join(format!("g{index}"))
            .join(".gradle");
        std::fs::create_dir_all(folder.as_path()).expect("the ignored folder");
        std::fs::write(folder.join("marker.txt"), b"gradle\n").expect("the ignored file");
    }
    for grant in DECIDED {
        grant_to_the_account(&fixture, grant);
    }
    hand_the_fixture_to_the_account(&fixture);
    start_the_arm_from_nothing(&fixture);
    // A successful companion and a skipped group drop both permit the managed add.
    let allowed: bool = the_account_can_drop_groups();
    let went_ahead: Output = run_add_as_the_account(&fixture, "account-companion");
    let companion: String = format!(
        "{}{}",
        String::from_utf8_lossy(went_ahead.stdout.as_slice()),
        String::from_utf8_lossy(went_ahead.stderr.as_slice())
    );
    assert!(
        went_ahead.status.success(),
        "the add as {ACCOUNT_NAME} failed: {companion}"
    );
    assert!(
        companion.contains("made the worktree as a ZFS clone"),
        "the managed add takes the clone route: {companion}"
    );
    assert!(
        fixture.dataset_stands(fixture.clone("account-companion").as_str()),
        "the managed add made its clone: {companion}"
    );
    assert!(
        fixture.home().join("account-companion.binding").exists(),
        "the managed add wrote its binding: {companion}"
    );
    let reported: Output = doctor_as_the_account(&fixture);
    let doctor_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(reported.stdout.as_slice()),
        String::from_utf8_lossy(reported.stderr.as_slice())
    );
    assert!(
        reported.status.success(),
        "doctor as {ACCOUNT_NAME} failed: {doctor_said}"
    );
    check_the_account_reports(allowed, companion.as_str(), doctor_said.as_str());
    // Arm two: the add as the account, with the companion's own check out of the way,
    // makes the clone and the clone reads the container's `legacy`.
    let made: Output = run_add_as_the_account_without_the_companion(&fixture, "account-legacy");
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(made.stdout.as_slice()),
        String::from_utf8_lossy(made.stderr.as_slice())
    );
    assert!(
        made.status.success(),
        "the whole add as {ACCOUNT_NAME} failed: {said}"
    );
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add took the clone route: {said}"
    );
    let record: git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::BindingRecord = fixture
        .binding("account-legacy")
        .expect("the add's binding");
    assert_eq!(
        record.phase,
        git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::Phase::Filled,
        "the add filled the worktree"
    );
    let clone: String = fixture.clone("account-legacy");
    assert!(fixture.dataset_stands(clone.as_str()), "the clone stands");
    let (value, source) = mountpoint_of(&fixture, clone.as_str());
    assert_eq!(
        value, "legacy",
        "the clone reads the design's `mountpoint`: {said}"
    );
    assert_eq!(
        source,
        format!("inherited from {}", fixture.container()),
        "the clone inherited the value from the container, and not from its origin or itself: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(fixture.slot("account-legacy").join("plain.txt"))
            .expect("the filled worktree's file"),
        "plain\n",
        "the add filled the worktree"
    );
    // Arm three: the container is set to another `mountpoint`, which every clone
    // below it would inherit, so the preflight refuses before any write.
    // The checkout's snapshots are read before it, so the arm's own claim is that
    // the refused add took none rather than that the fixture holds none.
    let snapshots_before: String = snapshots_of_the_checkout(&fixture);
    let wrong: String = format!("mountpoint={ANOTHER_MOUNTPOINT}");
    std::fs::create_dir_all(ANOTHER_MOUNTPOINT).expect("the other mountpoint's folder");
    fixture.zfs_ok(&["set", wrong.as_str(), fixture.container().as_str()]);
    let answered: Output =
        run_add_as_the_account_without_the_companion(&fixture, "account-refused");
    let answer: String = format!(
        "{}{}",
        String::from_utf8_lossy(answered.stdout.as_slice()),
        String::from_utf8_lossy(answered.stderr.as_slice())
    );
    // The container goes back to the design's shape before any assertion, so a
    // failed arm never leaves the fixture refusing every later add.
    fixture.zfs_ok(&["set", "mountpoint=legacy", fixture.container().as_str()]);
    let (restored, _source) = mountpoint_of(&fixture, fixture.container().as_str());
    assert_eq!(
        restored, "legacy",
        "the container is back at the design's `mountpoint`"
    );
    assert!(
        !answered.status.success(),
        "an add under a container that is not `legacy` is refused: {answer}"
    );
    assert!(
        answer.contains(fixture.container().as_str()),
        "the refusal names the container: {answer}"
    );
    assert!(
        answer.contains("mountpoint"),
        "the refusal names the property: {answer}"
    );
    assert!(
        answer.contains("legacy"),
        "the refusal names the value the design needs: {answer}"
    );
    assert!(
        !answer.contains("made the worktree as a ZFS clone"),
        "the refused add took no clone route: {answer}"
    );
    assert!(
        !fixture.dataset_stands(fixture.clone("account-refused").as_str()),
        "the refused add made no clone: {answer}"
    );
    assert!(
        !fixture.slot("account-refused").exists(),
        "the refused add made no slot folder: {answer}"
    );
    assert!(
        !fixture.home().join("account-refused.binding").exists(),
        "the refused add wrote no binding: {answer}"
    );
    assert!(
        !a_claim_stands_for(&fixture, "account-refused"),
        "the refused add took no claim: {answer}"
    );
    assert_eq!(
        snapshots_of_the_checkout(&fixture),
        snapshots_before,
        "the refused add took no origin snapshot: {answer}"
    );
    // Arm four: without the `diff` grant the account cannot ask for the pool's
    // difference, so the second add walks and says once how to grant it.
    let first_listed: Output =
        run_add_as_the_account_without_the_companion(&fixture, "account-list-a");
    let first_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(first_listed.stdout.as_slice()),
        String::from_utf8_lossy(first_listed.stderr.as_slice())
    );
    assert!(
        first_listed.status.success(),
        "the first add as {ACCOUNT_NAME} for the diff-less arm failed: {first_said}"
    );
    let second_listed: Output =
        run_add_as_the_account_without_the_companion(&fixture, "account-list-b");
    let second_said: String = format!(
        "{}{}",
        String::from_utf8_lossy(second_listed.stdout.as_slice()),
        String::from_utf8_lossy(second_listed.stderr.as_slice())
    );
    assert!(
        second_listed.status.success(),
        "the second add as {ACCOUNT_NAME} without diff failed: {second_said}"
    );
    assert!(
        second_said.contains("made the worktree as a ZFS clone"),
        "the diff-less second add still made its clone: {second_said}"
    );
    assert_eq!(
        second_said.matches("zfs allow -d -u").count(),
        1,
        "the diff-less add says once how to grant diff: {second_said}"
    );
    let first_record = fixture
        .binding("account-list-a")
        .expect("the first account list add's binding");
    let second_record = fixture
        .binding("account-list-b")
        .expect("the second account list add's binding");
    let diff_probe: Output = zfs_as_the_account(
        &fixture,
        &[
            "diff",
            first_record.origin_snapshot.as_str(),
            second_record.origin_snapshot.as_str(),
        ],
    );
    assert!(
        !diff_probe.status.success(),
        "the account truly lacks diff: {}{}",
        String::from_utf8_lossy(diff_probe.stdout.as_slice()),
        String::from_utf8_lossy(diff_probe.stderr.as_slice())
    );
    // The printed descendant grant is proved next, and the account's walks
    // and lists are measured the way doctor reports them.
    leave_out_diff_grant::the_printed_diff_grant_is_the_only_one_that_gives_the_list(&fixture);
    // The fixture goes back to the root arms' shape, and the delegation to the
    // nine uid 0 holds, so a run of this arm changes nothing the next one reads.
    // The filled slot is cleared last, because Git's own ownership rule refuses a
    // `worktree remove` run as root while the checkout belongs to the account.
    hand_to_the_account_from_root(fixture.root.as_path());
    // Restore the parent identity as well as the directory's ownership.
    fixture.adopt_the_changed_worktrees_parent();
    fixture.clear_the_slot("account-legacy");
    fixture.clear_the_slot("account-list-a");
    fixture.clear_the_slot("account-list-b");
    fixture.clear_the_slot("account-l-only-a");
    fixture.clear_the_slot("account-l-only-b");
    fixture.clear_the_slot("account-kept-a");
    fixture.clear_the_slot("account-kept-b");
    let _removed: std::io::Result<()> =
        std::fs::remove_dir_all(fixture.root.join("account-list-tree"));
    std::fs::write(exclude.as_path(), previous_exclude.as_bytes())
        .expect("the exclude is restored");
    for grant in DECIDED {
        withhold_from_the_account(&fixture, grant);
    }
}

/// Hand one path back to root,
/// which is the owner the driver's pool step leaves every fixture path under.
fn hand_to_the_account_from_root(path: &std::path::Path) {
    // What: the `chown` that hands one path back to root, built as the command the bounded wait takes.
    // Why:  a `chown` over the fixture's tree would hold the guest run if the disk stalled.
    let mut hand: Command = Command::new("/usr/bin/chown");
    hand.args(["--recursive", "root:root"]).arg(path);
    let handed: Output = output_of_within_bound(&mut hand, COMMAND_CEILING)
        .expect("chown runs and answers within the arm's ceiling");
    assert!(
        handed.status.success(),
        "{} cannot be handed back to root: {}",
        path.display(),
        String::from_utf8_lossy(handed.stderr.as_slice())
    );
}

//endregion The whole add, as the delegated account
