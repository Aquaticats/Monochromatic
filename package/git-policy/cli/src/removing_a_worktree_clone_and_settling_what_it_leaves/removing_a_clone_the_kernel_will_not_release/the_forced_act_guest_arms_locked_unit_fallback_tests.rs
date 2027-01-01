//! What:
//!  The guest arm's phase for the stop's fallback:
//!  a unit whose own stop succeeds takes no fallback,
//!  and a unit whose stop was refused,
//!  a unit whose task stayed past the stop,
//!  and a unit the manager brought back each have their tasks ended through the signal stage,
//!  with the pool read afterwards.
//! Why:
//!  The owner's answer ends a unit's processes "only where the stop fails or the service comes back"
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`),
//!  and the design built that mechanism while its fourth question had measured
//!  the three states only as a stop's verdict
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Question 4").
//!  Each state is made real here by a unit this phase starts itself,
//!  from the manager's own documents:
//!  `RefuseManualStop=yes` is answered `org.freedesktop.systemd1.OnlyByDependency`
//!  (`systemd.unit(5)`,
//!  "RefuseManualStop=",
//!  and `src/core/unit.c`,
//!  `unit_queue_job_check_and_mangle_type`),
//!  `KillMode=none` leaves the stopped unit's processes "in their control group
//!  and the control group continues to exist after stop unless empty" (`systemd.kill(5)`,
//!  "KillMode="),
//!  and a `.timer` whose `OnUnitInactiveSec=` names the unit activates it again a second after it was deactivated
//!  (`systemd.timer(5)`,
//!  "OnUnitInactiveSec=" and "Automatic Dependencies").
//!  `Restart=` alone cannot make the third,
//!  because a service whose process died as "a result of systemd operation" is not restarted
//!  (`systemd.service(5)`,
//!  "Restart=").
//!  The clone is mounted in the guest's root namespace,
//!  because a unit the manager starts descends from process 1 and can never see a mount this phase made for itself,
//!  and every command that asks the manager is handed the guest account's own runtime directory and bus address,
//!  because a guest's account is never logged in.
//!  Never part of the release executable.

use super::the_forced_act_guest_arms::{
    AHolder,
    a_job_of_the_callers_session,
    mount_the_checkout,
};
use super::the_forced_act_guest_fixture::{
    Fixture,
    SLOT,
    holds_the_copy_at,
    phase_line,
    the_table_of_the_process,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::{
    UNIFIED_HIERARCHY_PREFIX,
    the_unit_of_the_accounts_manager,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::{
    StoppedUnit,
    TheUnitsStop,
    UnitNotStopped,
    stop_the_unit,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_state_after_the_last_signal::the_units_state_after_the_last_signal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::{
    Blocker,
    SignalStage,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::{
    TimeoutWindow,
    the_stop_wait,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::{
    HolderKind,
    ending_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_units_tasks_ended_where_the_stop_did_not::{
    TheFallbacksWork,
    TheStopsFallback,
    end_the_units_tasks,
    the_tasks_file_of,
    the_tasks_the_unit_holds,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The account's own runtime directory in the guest,
/// which the manager's bus listens in.
const THE_ACCOUNTS_RUNTIME_DIRECTORY: &str = "/run/user/0";

/// The account's own session bus,
/// as its address spells it.
const THE_ACCOUNTS_SESSION_BUS: &str = "unix:path=/run/user/0/bus";

/// The bus socket the route's own stop connects to.
const THE_ACCOUNTS_BUS_SOCKET: &str = "/run/user/0/bus";

/// The folder a person's own transient and file units are read from,
/// which this phase's timer is written into.
/// What it rests on:
///  `systemd.unit(5)`,
///  "Unit File Load Path",
///  gives the per-user manager `/run/systemd/user/` for units a program writes at run time.
const THE_MANAGERS_UNIT_FOLDER: &str = "/run/systemd/user";

/// The wait a run of this phase gives a stop,
/// which is the harness's provisional value and not a shipped one.
const A_HARNESSES_STOP_WAIT: Duration = Duration::from_secs(10);

/// The wait one command this phase runs in the guest is given,
/// which only stops a hang:
///  the guest's own `systemctl` answers at once,
///  and no promise of the release's sizes this wait.
const A_HARNESSES_COMMAND_DEADLINE: Duration = Duration::from_secs(30);

/// The wait between one signal and the look that follows it,
/// which is the harness's provisional value and not a shipped one.
const A_HARNESSES_SIGNAL_WAIT: Duration = Duration::from_secs(2);

/// The pause the stage's own kill waits on a task it does not expect to ignore the ask,
/// which no release hands the stage here.
const A_HARNESSES_HEARTBEAT: Duration = Duration::from_millis(200);

/// How long the phase waits for the manager to name the task of a unit it started,
/// bounded,
/// because a unit that never starts must fail the phase rather than hang it.
const A_MANAGERS_START_WAIT: Duration = Duration::from_secs(30);

/// The name of the unit whose own stop succeeds,
/// which is the red this phase shows first.
const THE_UNIT_THAT_STOPS: &str = "forced-act-fallback-stops";

/// The name of the unit the manager refuses to stop.
const THE_REFUSED_UNIT: &str = "forced-act-fallback-refused";

/// The name of the unit whose task stays past its stop.
const THE_KEPT_UNIT: &str = "forced-act-fallback-kept";

/// The name of the unit the manager brings back.
const THE_RETURNING_UNIT: &str = "forced-act-fallback-returning";

/// The name of the timer that brings that unit back.
const THE_RETURNING_TIMER: &str = "forced-act-fallback-returning.timer";

/// The suffix a unit's file carries,
/// which a unit's name is built with wherever the phase writes one.
const SERVICE_SUFFIX: &str = ".service";

/// What:
///  One command run inside the guest's root mount namespace,
///  which is the namespace the account's own user manager descends from.
/// Why:
///  A mount this phase made for itself is invisible to a unit the manager starts,
///  so the clone is mounted where the manager's tree can copy it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = inTheRootNamespace(fixture, 'mount', ['-t', 'zfs', dataset, path]);
/// ```
fn in_the_root_namespace(
    fixture: &Fixture,
    program: &str,
    arguments: &[&str],
) -> (bool, String) {
    // What: the words `nsenter` takes before the program, which enter process 1's mount namespace.
    // Why:  that namespace is the one the manager and its units stand on, and a unit sees only what is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--target', '1', '--mount', '--', program, ...arguments];
    // ```
    let mut words: Vec<&str> = vec!["--target", "1", "--mount", "--", program];
    words.extend_from_slice(arguments);
    return fixture.ask("nsenter", words.as_slice());
}

/// What:
///  One command that asks the guest account's own user manager something,
///  given the runtime directory and the bus address the manager listens on.
/// Why:
///  The guest's account is never logged in,
///  so nothing in this process's own environment names that manager,
///  and a child is handed the two places instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = aSessionCommand(fixture, 'systemctl', ['--user', 'is-system-running']);
/// ```
fn a_session_command(
    fixture: &Fixture,
    program: &str,
    arguments: &[&str],
) -> (bool, String) {
    // What: the child's own answer, whichever way it went.
    // Why:  a refused call and a call that answered are both a phase's evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = spawnSync(program, arguments, { env: { PATH, XDG_RUNTIME_DIR, DBUS_SESSION_BUS_ADDRESS } });
    // ```
    let mut command: std::process::Command = std::process::Command::new(program);
    command
        .args(arguments)
        .env("PATH", fixture.search_path())
        .env("XDG_RUNTIME_DIR", THE_ACCOUNTS_RUNTIME_DIRECTORY)
        .env("DBUS_SESSION_BUS_ADDRESS", THE_ACCOUNTS_SESSION_BUS);
    // What: the manager's answer, waited for under the harness's own deadline.
    // Why:  a manager that never answers holds the phase with no verdict, and a control waits for its child with a
    //       bound of its own (`every_test_wait_is_bounded_tests.rs`), so the wait is the helper's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = outputOfWithinBound(command, A_HARNESSES_COMMAND_DEADLINE);
    // ```
    let answer: std::io::Result<std::process::Output> =
        output_of_within_bound(&mut command, A_HARNESSES_COMMAND_DEADLINE);
    return match answer {
        Ok(output) => (
            output.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(output.stdout.as_slice()).trim(),
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            ),
        ),
        Err(error) => (false, format!("`{program}` started nothing: {error}")),
    };
}

/// What:
///  Stop one unit of the guest account's own manager and reset what it failed in,
///  so a run after a killed one starts from no unit of its own names.
/// Why:
///  A transient unit a killed run left behind refuses the next run's own start
///  as already loaded,
///  and a timer left behind would start a unit the phase is not about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearTheUnits(fixture, [THE_UNIT_THAT_STOPS, THE_RETURNING_TIMER]);
/// ```
fn clear_the_units(
    fixture: &Fixture,
    units: &[&str],
) {
    for unit in units {
        let _stopped: (bool, String) =
            a_session_command(fixture, "systemctl", &["--user", "stop", unit]);
        let _reset: (bool, String) =
            a_session_command(fixture, "systemctl", &["--user", "reset-failed", unit]);
    }
}

/// What:
///  What one unit of the phase came to,
///  in the fields the phase's one line carries.
/// Why:
///  Each of the three states is one unit,
///  and the line has to say what the stop answered,
///  which state the fallback met,
///  what became of the tasks,
///  and what the manager said about the unit afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AUnitTheFallbackMet = { what: string; stop: string; why: string; ended: string; first: string; after: string; tasks: number };
/// ```
struct AUnitTheFallbackMet {
    /// The field prefix this unit's answers carry.
    what: &'static str,
    /// What the stop answered.
    stop: String,
    /// Which state the fallback met.
    why: String,
    /// Every task the fallback was handed and what became of it.
    ended: String,
    /// How many tasks the fallback was handed.
    tasks: usize,
    /// What the manager said about the unit after the last signal,
    /// or that the stage was never run.
    after: String,
    /// What the manager or the wait said when the stop did not end the unit,
    /// which is the sentence that names what the wait found.
    said: String,
}

/// What:
///  One unit the phase started,
///  with everything the stop's own shape names about it.
/// Why:
///  The stop takes the unit's name,
///  its control-group path,
///  the task's own control-group file and namespace,
///  and the namespace's identity,
///  and all five are the holder's own,
///  so one value holds the strings and hands out the borrow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AUnitOfThePhase = { unit; cgroup; tasksCgroup; namespace; identity; pid };
/// ```
struct AUnitOfThePhase {
    /// The unit's name as the manager spells it.
    unit: String,
    /// The unit's control-group path,
    /// as the task's line printed it.
    cgroup: String,
    /// The task's own control-group file.
    tasks_cgroup: String,
    /// The task's own namespace descriptor.
    namespace: String,
    /// The mount namespace's kernel identity,
    /// read before the stop.
    identity: String,
}

impl AUnitOfThePhase {
    /// What:
    ///  The unit the manager started,
    ///  read from the task it named.
    /// Why:
    ///  The unit's name and its control group both come from the task's own control-group line,
    ///  and the namespace identity comes from the task's own namespace,
    ///  so the value is what the kernel printed and not what the phase typed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const one = aUnitOfThePhase(pid);   // { unit: 'forced-act-fallback-kept.service', … }
    /// ```
    fn read(pid: i32) -> AUnitOfThePhase {
        let text: String = std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
            .expect("the holder's control-group line is read");
        let unit: String = the_unit_of_the_accounts_manager(text.as_str(), 0)
            .expect("the holder runs in a service unit of this account's own manager");
        let cgroup: String = String::from(
            text.lines()
                .find(|line| return line.starts_with(UNIFIED_HIERARCHY_PREFIX))
                .map(|line| return line.trim_start_matches(UNIFIED_HIERARCHY_PREFIX))
                .unwrap_or("/"),
        );
        let identity: String = std::fs::read_link(format!("/proc/{pid}/ns/mnt"))
            .expect("the holder's namespace is read")
            .display()
            .to_string();
        return AUnitOfThePhase {
            unit,
            cgroup,
            tasks_cgroup: format!("/proc/{pid}/cgroup"),
            namespace: format!("/proc/{pid}/ns/mnt"),
            identity,
        };
    }

    /// The stop's own value for this unit,
    /// borrowed from this value's strings.
    fn named(&self) -> TheUnitsStop<'_> {
        return TheUnitsStop {
            unit: self.unit.as_str(),
            cgroup: self.cgroup.as_str(),
            tasks_cgroup: Path::new(self.tasks_cgroup.as_str()),
            namespace: Path::new(self.namespace.as_str()),
            identity: self.identity.as_str(),
        };
    }
}

/// What:
///  Start one unit of the guest account's own manager that holds the slot's copy,
///  and answer the number of the task it runs.
/// Why:
///  The unit is the shape the owner's answer stops:
///  a service unit whose own mount namespace carries a copy of the clone,
///  with the one property that makes its state of the three real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = startAUnit(fixture, THE_REFUSED_UNIT, 'RefuseManualStop=yes');
/// ```
fn start_a_unit(
    fixture: &Fixture,
    name: &str,
    properties: &[&str],
) -> i32 {
    // What: the words `systemd-run` takes, one per property the unit needs.
    // Why:  a unit's state of the three is decided by more than one property, and one word per property is how
    //       `systemd-run` takes them.
    //       The unit is not collected when it ends (`--collect` would set `CollectMode=inactive-or-failed`,
    //       `systemd-run(1)`),
    //       because the timer brings this unit back by its own name,
    //       and a collected transient unit has no fragment left to load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--user', '--unit', name, '--property=PrivateMounts=yes', '--property=PrivateUsers=yes', ...properties.map((p) => `--property=${p}`)];
    // ```
    let mut words: Vec<String> = vec![
        String::from("--user"),
        String::from("--unit"),
        String::from(name),
        // The manager answers a unit of this type once its program runs,
        // so the namespace the phase reads is the program's own by then.
        String::from("--service-type=exec"),
        String::from("--property=PrivateMounts=yes"),
        String::from("--property=PrivateUsers=yes"),
    ];
    for property in properties {
        words.push(format!("--property={property}"));
    }
    words.push(String::from("/usr/bin/sleep"));
    words.push(String::from("infinity"));
    let borrowed: Vec<&str> = words.iter().map(|word| return word.as_str()).collect();
    let (started, said) = a_session_command(fixture, "systemd-run", borrowed.as_slice());
    assert!(started, "the manager starts the unit {name}: {said}");
    let deadline: std::time::Instant = std::time::Instant::now() + A_MANAGERS_START_WAIT;
    while std::time::Instant::now() < deadline {
        let (read, text) = a_session_command(
            fixture,
            "systemctl",
            &["--user", "show", "--property=MainPID", "--value", name],
        );
        if read {
            let pid: i32 = text.trim().parse::<i32>().unwrap_or(0);
            if pid > 0 {
                return pid;
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("the manager started the unit {name} and named no task of it: {said}");
}

/// What:
///  One task's end in the words the stage answers,
///  or `none` beside a task the kernel no longer shows.
/// Why:
///  The stage's own five words are the evidence a reader compares,
///  and a task that went between the list and the pin is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = theTasksEnded(stage);  // '4711:exited-after-the-ask'
/// ```
fn the_tasks_ended(stage: &SignalStage) -> String {
    let mut ended: String = String::new();
    for (blocker, result) in &stage.endings {
        if !ended.is_empty() {
            ended.push(',');
        }
        ended.push_str(blocker.pid.to_string().as_str());
        ended.push(':');
        ended.push_str(result.word());
    }
    if ended.is_empty() {
        return String::from("none");
    }
    return ended;
}

/// What:
///  Run the manager's stop of one unit and,
///  where it did not end the unit,
///  the fallback over the tasks the kernel lists for it,
///  with one read of the unit after the last signal.
/// Why:
///  This is the route's own code in the design's order,
///  and the stop's own answer decides whether the fallback runs,
///  which is what the red shows:
///  a unit whose stop ends it is never signalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const met = stopAndFallBack('stops', one);
/// ```
fn stop_and_fall_back(
    what: &'static str,
    one: &AUnitOfThePhase,
) -> AUnitTheFallbackMet {
    let the: TheUnitsStop<'_> = one.named();
    let stopped: Result<StoppedUnit, UnitNotStopped> = stop_the_unit(
        Path::new(THE_ACCOUNTS_BUS_SOCKET),
        &the,
        A_HARNESSES_STOP_WAIT,
    );
    let Ok(answer) = stopped else {
        let refusal: UnitNotStopped = stopped.expect_err("a refusal is what this arm is about");
        let tasks_file: PathBuf = the_tasks_file_of(one.cgroup.as_str());
        let tasks: Vec<Blocker> =
            the_tasks_the_unit_holds(tasks_file.as_path()).expect("the unit's tasks are read");
        let fallback: TheStopsFallback = end_the_units_tasks(TheFallbacksWork {
            the: &the,
            answer: &refusal,
            ending: ending_of(HolderKind::LockedUnitHolder)
                .expect("the locked unit's row")
                .ending,
            tasks: tasks.as_slice(),
            window: TimeoutWindow::at(A_HARNESSES_SIGNAL_WAIT, A_HARNESSES_HEARTBEAT),
            wait: std::thread::sleep,
            caller_alive: || return true,
            read_the_state: |_stage: &SignalStage| {
                return the_units_state_after_the_last_signal(
                    Path::new(THE_ACCOUNTS_BUS_SOCKET),
                    one.unit.as_str(),
                    A_HARNESSES_STOP_WAIT,
                );
            },
        })
        .expect("the locked row's own ending runs");
        return AUnitTheFallbackMet {
            what,
            stop: format!("refused:{}", refusal.word()),
            why: String::from(fallback.met.word()),
            ended: the_tasks_ended(&fallback.stage),
            tasks: tasks.len(),
            after: format!("{}:{}", fallback.after.word(), fallback.after.said()),
            said: fallback.said,
        };
    };
    // What: the stop the manager answered, which needs no fallback.
    // Why:  this is the red the phase shows first: a unit whose stop ends it is never signalled by the act.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { what, stop: 'accepted:' + answer.unit, why: 'no-fallback', ended: 'none', tasks: 0, after: 'none' };
    // ```
    return AUnitTheFallbackMet {
        what,
        stop: format!("accepted:{}", answer.unit),
        why: String::from("no-fallback"),
        ended: String::from("none"),
        tasks: 0,
        after: String::from("none"),
        said: String::from("none"),
    };
}

/// What:
///  Write the timer that activates one unit a second after it was deactivated,
///  start it through the account's own manager,
///  and answer whether the manager took it.
/// Why:
///  `Restart=` cannot bring back a unit the manager itself stopped
///  (`systemd.service(5)`,
///  "Restart="),
///  and `OnUnitInactiveSec=` is the manager's own way to activate a unit again once it is down
///  (`systemd.timer(5)`).
///  A timer gains only a `Before=` dependency on the unit it activates,
///  so stopping that unit leaves the timer running,
///  which is what makes the state real.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const took = startTheTimer(fixture);   // /run/systemd/user/forced-act-fallback-returning.timer
/// ```
fn start_the_timer(fixture: &Fixture) -> (bool, String) {
    // What: the timer's own text, with the unit it activates, the one-second delay, an hour's arm that is never
    //       reached, and the accuracy that makes the one-second arm land inside the stop's own wait.
    // Why:  a timer whose only value is `OnUnitInactiveSec=` has no elapse at the moment it is started, because the
    //       unit it names has never been deactivated (`src/core/timer.c`, `timer_enter_waiting`: a unit-inactive value
    //       whose base is not set is skipped), and the manager then reports the unit as elapsed instead of waiting;
    //       `OnActiveSec=` gives the timer an elapse of its own, and on each state change of the unit it activates the
    //       timer recomputes its values (`timer_trigger_notify`), so the one-second arm is the one that fires.
    //       `AccuracySec=` defaults to a minute, and the manager places the elapse anywhere in a window that long
    //       (`systemd.timer(5)`,
    //       "AccuracySec="),
    //       so a one-second arm is not a one-second arm until the window is narrowed:
    //       the phase's stop wait is far shorter than a minute, and the unit would stay down instead of coming back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `[Unit]\nDescription=…\n[Timer]\nOnActiveSec=1h\nOnUnitInactiveSec=1s\nAccuracySec=1us\nUnit=${THE_RETURNING_UNIT}.service\n`;
    // ```
    let text: String = format!(
        "[Unit]\nDescription=the forced act's guest arm brings {THE_RETURNING_UNIT} back\n\n[Timer]\nOnActiveSec=1h\nOnUnitInactiveSec=1s\nAccuracySec=1us\nUnit={THE_RETURNING_UNIT}{SERVICE_SUFFIX}\n"
    );
    let path: PathBuf = Path::new(THE_MANAGERS_UNIT_FOLDER).join(THE_RETURNING_TIMER);
    // What: the manager's own unit folder, which the guest's account may not have yet.
    // Why:  a person's user manager reads `/run/systemd/user/` only when it has a unit file there, and a guest whose
    //       account was never logged in has not made the folder, so the phase makes the place its own file goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(THE_MANAGERS_UNIT_FOLDER, { recursive: true });
    // ```
    std::fs::create_dir_all(THE_MANAGERS_UNIT_FOLDER)
        .expect("the manager's own unit folder is made");
    std::fs::write(path.as_path(), text.as_bytes())
        .expect("the manager's own unit folder takes the timer");
    let _reloaded: (bool, String) =
        a_session_command(fixture, "systemctl", &["--user", "daemon-reload"]);
    return a_session_command(
        fixture,
        "systemctl",
        &["--user", "start", THE_RETURNING_TIMER],
    );
}

/// What:
///  Stop the timer and remove its file,
///  so the unit it activates stays down and the next run starts from no timer.
/// Why:
///  A timer left running would activate the unit again after this phase's fallback ended its task,
///  and a file left beside it would make the next run's own timer a second one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearTheTimer(fixture);
/// ```
fn clear_the_timer(fixture: &Fixture) {
    let _stopped: (bool, String) = a_session_command(
        fixture,
        "systemctl",
        &["--user", "stop", THE_RETURNING_TIMER],
    );
    let path: PathBuf = Path::new(THE_MANAGERS_UNIT_FOLDER).join(THE_RETURNING_TIMER);
    let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    let _reloaded: (bool, String) =
        a_session_command(fixture, "systemctl", &["--user", "daemon-reload"]);
}

/// What:
///  Stop the unit the timer brought back and kill whatever its control group still holds,
///  so the phase leaves no task of its own running.
/// Why:
///  The unit's kill mode is `none`,
///  which is what let the stop's wait see it come back,
///  and a task the timer started again after the fallback would outlive the phase.
///  Both calls name a unit this phase started and no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearTheReturningUnit(fixture);
/// ```
fn clear_the_returning_unit(fixture: &Fixture) {
    let unit: String = format!("{THE_RETURNING_UNIT}{SERVICE_SUFFIX}");
    let _stopped: (bool, String) =
        a_session_command(fixture, "systemctl", &["--user", "stop", unit.as_str()]);
    // What: every process of the unit, ended through the manager, which is what unloads the unit afterwards.
    // Why:  `--kill-whom=` takes `main`, `control`, `all` or `mixed` and no control-group word
    //       (`systemctl(1)`,
    //       "kill"),
    //       so the phase's own `cgroup` spelling was refused and left the task running;
    //       ending all of them empties the unit's control group, and the manager collects the unit,
    //       where the loaded name would refuse the next run's start
    //       (`src/core/unit.c`,
    //       `manager_setup_transient_unit`:
    //       "Unit ... was already loaded or has a fragment file.").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // systemctl('--user', 'kill', '--signal=SIGKILL', '--kill-whom=all', unit);
    // ```
    let _killed: (bool, String) = a_session_command(
        fixture,
        "systemctl",
        &[
            "--user",
            "kill",
            "--signal=SIGKILL",
            "--kill-whom=all",
            unit.as_str(),
        ],
    );
    // What: the failure the killed unit carries, reset so nothing of this phase's own names stays loaded.
    // Why:  a unit the kill left failed stays loaded until its failure is reset,
    //       and a reset of a unit the manager already collected answers that it holds no such unit,
    //       which is the answer this call expects and ignores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // systemctl('--user', 'reset-failed', unit);
    // ```
    let _reset: (bool, String) = a_session_command(
        fixture,
        "systemctl",
        &["--user", "reset-failed", unit.as_str()],
    );
}

/// What:
///  The manager's own state for a unit,
///  read through its `ActiveState`.
/// Why:
///  The phase's own line has to say the manager reported the unit running again,
///  which is the state the third of the three is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = theUnitsState(fixture, THE_RETURNING_UNIT); // 'active'
/// ```
fn the_units_state(
    fixture: &Fixture,
    unit: &str,
) -> String {
    let (read, text) = a_session_command(
        fixture,
        "systemctl",
        &["--user", "show", "--property=ActiveState", "--value", unit],
    );
    if !read {
        return String::from("unread");
    }
    return text.trim().to_string();
}

/// What:
///  The stop's fallback phase:
///  a unit whose own stop ends it takes no fallback,
///  and the three states the design names each end their unit's tasks,
///  with the pool read after them.
/// Why:
///  This is the arm the design's fourth question owed,
///  and it runs the route's own code against a real manager and a real pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theStopsFallbackPhase(fixture);
/// ```
pub(crate) fn the_stops_fallback_phase(fixture: &Fixture) -> String {
    // What: the fields one line carries, built as text because each unit's own name is a prefix.
    // Why:  the recipe greps one line per phase, and a field that changed shape would read as a passing arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields: [string, string][] = [];
    // ```
    let mut fields: Vec<(String, String)> = Vec::new();
    let caller_job: AHolder = a_job_of_the_callers_session();
    clear_the_timer(fixture);
    clear_the_units(
        fixture,
        &[
            THE_UNIT_THAT_STOPS,
            THE_REFUSED_UNIT,
            THE_KEPT_UNIT,
            THE_RETURNING_UNIT,
        ],
    );
    fixture.a_fresh_clone();
    let checkout: PathBuf = mount_the_checkout(fixture);
    let slot: PathBuf = checkout.join(SLOT);
    std::fs::create_dir_all(slot.as_path()).expect("the slot's underlay");
    // What: the checkout and the clone in the namespace the manager's own tree descends from, where a unit can copy
    //       them.
    // Why:  a mount a phase made in its private namespace is invisible to a unit the manager starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted = inTheRootNamespace(fixture, 'mount', ['-t', 'zfs', fixture.checkout(), checkout]);
    // ```
    let (checkout_mounted, checkout_said) = in_the_root_namespace(
        fixture,
        "mount",
        &[
            "-t",
            "zfs",
            fixture.checkout().as_str(),
            checkout.to_str().expect("the checkout path is text"),
        ],
    );
    assert!(
        checkout_mounted,
        "the root namespace mounts the checkout: {checkout_said}"
    );
    let (clone_mounted, clone_said) = in_the_root_namespace(
        fixture,
        "mount",
        &[
            "-t",
            "zfs",
            fixture.clone().as_str(),
            slot.to_str().expect("the slot path is text"),
        ],
    );
    assert!(
        clone_mounted,
        "the root namespace mounts the clone at the slot: {clone_said}"
    );
    let (manager_runs, manager_said) =
        a_session_command(fixture, "systemctl", &["--user", "is-system-running"]);
    fields.push((
        String::from("manager"),
        String::from(if manager_runs {
            manager_said.as_str()
        } else {
            "absent"
        }),
    ));
    let refused_wait: String = match the_stop_wait() {
        Ok(_value) => String::from("a-value"),
        Err(refusal) => format!("refused:{}", refusal.constant()),
    };
    fields.push((String::from("stop-wait"), refused_wait));
    // The red first: a unit whose own stop ends it is never signalled by the act.
    let stops_pid: i32 = start_a_unit(fixture, THE_UNIT_THAT_STOPS, &["RemainAfterExit=no"]);
    let stops: AUnitTheFallbackMet = stop_and_fall_back("stops", &AUnitOfThePhase::read(stops_pid));
    fields.push((
        String::from("stops-task"),
        // A task that ended stays below `/proc` until the manager collects it,
        // so its state letter decides and not whether the folder is there.
        match read_process_record(Path::new("/proc"), stops_pid) {
            ReadOutcome::Gone => String::from("gone"),
            ReadOutcome::Found(record) if record.has_exited() => String::from("gone"),
            ReadOutcome::Found(record) => format!("there-in-state-{}", record.state),
            ReadOutcome::Blind {
                errno,
                ..
            } => format!("unreadable-errno-{errno}"),
        },
    ));
    // The three states, one unit each.
    let refused_pid: i32 = start_a_unit(fixture, THE_REFUSED_UNIT, &["RefuseManualStop=yes"]);
    let refused: AUnitTheFallbackMet =
        stop_and_fall_back("refused", &AUnitOfThePhase::read(refused_pid));
    let kept_pid: i32 = start_a_unit(fixture, THE_KEPT_UNIT, &["KillMode=none"]);
    let kept: AUnitTheFallbackMet = stop_and_fall_back("kept", &AUnitOfThePhase::read(kept_pid));
    // What: the timer that activates the returning unit one second after it was deactivated.
    // Why:  the manager does not restart a unit it stopped itself, so this state is a second job of the manager's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [took, said] = startTheTimer(fixture);
    // ```
    // What: the unit the timer brings back, with the kill mode that leaves its own task in place so the stop's wait
    //       does not read the unit as gone before the timer fires.
    // Why:  a stop that ends the unit ends the wait at once, so the state this phase makes real needs a unit the manager
    //       reports running again inside that wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const returningPid = startAUnit(fixture, THE_RETURNING_UNIT, ['KillMode=none']);
    // ```
    let returning_pid: i32 = start_a_unit(fixture, THE_RETURNING_UNIT, &["KillMode=none"]);
    // What: the timer whose value names that unit, started after it so the manager has something to watch.
    // Why:  a timer started before the unit it triggers is loaded has nothing to watch, and its start job fails with
    //       "Unit to trigger vanished".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [timerStarted, timerSaid] = startTheTimer(fixture);
    // ```
    let (timer_started, timer_said) = start_the_timer(fixture);
    assert!(
        timer_started,
        "the manager starts the timer that brings the unit back: {timer_said}"
    );
    // What: how long the phase waited for the timer to bring the unit back, bounded.
    // Why:  the stop's own wait has to see the unit running again, and a timer that never fires must fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = Date.now();
    // ```
    let started_waiting: std::time::Instant = std::time::Instant::now();
    let returning: AUnitTheFallbackMet =
        stop_and_fall_back("returning", &AUnitOfThePhase::read(returning_pid));
    let came_back_in: u128 = started_waiting.elapsed().as_millis();
    clear_the_timer(fixture);
    clear_the_returning_unit(fixture);
    fields.push((String::from("returning-ms"), came_back_in.to_string()));
    fields.push((
        String::from("timer-state"),
        the_units_state(fixture, THE_RETURNING_TIMER),
    ));
    fields.push((
        String::from("returning-state"),
        the_units_state(
            fixture,
            format!("{THE_RETURNING_UNIT}{SERVICE_SUFFIX}").as_str(),
        ),
    ));
    for met in [&stops, &refused, &kept, &returning] {
        fields.push((format!("{}-stop", met.what), met.stop.clone()));
        fields.push((format!("{}-why", met.what), met.why.clone()));
        fields.push((format!("{}-ended", met.what), met.ended.clone()));
        fields.push((format!("{}-tasks", met.what), met.tasks.to_string()));
        fields.push((format!("{}-after", met.what), met.after.clone()));
        fields.push((format!("{}-said", met.what), met.said.clone()));
    }
    fields.push((
        String::from("hosts-copy"),
        String::from(
            if holds_the_copy_at(
                the_table_of_the_process(1).rows.as_slice(),
                slot.as_path(),
                fixture.clone().as_str(),
            ) {
                "stays"
            } else {
                "gone"
            },
        ),
    ));
    let (unmounted, unmount_said) = in_the_root_namespace(
        fixture,
        "umount",
        &[slot.to_str().expect("the slot path is text")],
    );
    fields.push((
        String::from("unmount-after"),
        String::from(if unmounted {
            "accepted"
        } else {
            unmount_said.as_str()
        }),
    ));
    let (destroyed, destroy_said) =
        fixture.ask("zfs", &["destroy", "-r", fixture.clone().as_str()]);
    fields.push((
        String::from("destroy-after"),
        String::from(if destroyed {
            "gone"
        } else {
            destroy_said.as_str()
        }),
    ));
    let (checkout_unmounted, said_of_the_unmount) = in_the_root_namespace(
        fixture,
        "umount",
        &[checkout.to_str().expect("the checkout path is text")],
    );
    fields.push((
        String::from("checkout-after"),
        String::from(if checkout_unmounted {
            "unmounted"
        } else {
            said_of_the_unmount.as_str()
        }),
    ));
    let alive: bool = caller_job.alive();
    fields.push((
        String::from("caller-job"),
        String::from(if alive { "alive" } else { "gone" }),
    ));
    caller_job.end();
    // What: the borrowed field names and values, as the phase line takes them.
    // Why:  one line per phase, and this phase's field names are built per unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return phaseLine('locked-unit-fallback', fields);
    // ```
    let borrowed: Vec<(&str, &str)> = fields
        .iter()
        .map(|(name, value)| return (name.as_str(), value.as_str()))
        .collect();
    return phase_line("locked-unit-fallback", borrowed.as_slice());
}
