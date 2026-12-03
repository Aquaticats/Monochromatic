//! What:
//!  The stop of a locked holder's own service unit through the account's own
//!  user manager,
//!  the wait that follows it,
//!  and the verdict each read after that wait gives.
//! Why:
//!  The owner's answer of 2026-11-23 is that the removal stops that unit
//!  through the person's own manager and goes on,
//!  naming the unit so the person can start it again
//!  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
//!  "A holder whose copy is locked (V10)").
//!  The design fixes the calls and the three answers that still refuse:
//!  a stop the manager answers with a failure,
//!  a task still in the unit's control group when the wait ends,
//!  and a unit that is active again because it restarts itself
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The locked holder,
//!  and the unit the wrapper may stop").
//!  The wait's value is the release's own now
//!  (`forced_arm_numbers.rs`),
//!  and no caller passes it here,
//!  so the release still stops nothing
//!  and the value a run uses is the harness's own.
//!  The wait's verdict is a plain function of three reads,
//!  which is how each of the three answers is shown without a manager.
//!  What the act then does with those answers is the stop's fallback,
//!  which ends the unit's tasks through the forced act's own signal stage:
//!  `worktree_clone_forced_removal::the_units_tasks_ended_where_the_stop_did_not`,
//!  together with the one read of the unit after the last signal that this
//!  module makes and that answers whether the unit came back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stopped = stopTheUnit('/run/user/0/bus', { unit, cgroup, tasksCgroup, namespace, identity }, stopWait);
//! const after = theUnitsStateAfterTheLastSignal('/run/user/0/bus', unit, stopWait);
//! ```

use crate::foundation::plain_file::read_plain_text_at;
use crate::process::a_locked_holders_own_unit::ALockedHoldersUnit;
use crate::service::systemd_dbus::{
    Bus,
    CallError,
};
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The word a report and a receipt's failed step carry for a stop that did not
///  end its holder.
/// Why:
///  Every one of the four answers ends the same way for the removal,
///  and the word is the forced removal's own vocabulary,
///  which this folder
///  spells here so a report can name it without depending on that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLDER_LOCKED_WORD = 'holder-locked';
/// ```
pub const HOLDER_LOCKED_WORD: &str = "holder-locked";

/// What:
///  How many times the wait looks at the unit before it gives up.
/// Why:
///  The design gives the wait no value and says what it waits for,
///  so the wait is divided into this many looks:
///  one look would read a stop that is still going,
///  and a stop that ends inside the wait is seen on the look that follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLLS_IN_ONE_STOP_WAIT = 20;
/// ```
pub const POLLS_IN_ONE_STOP_WAIT: u32 = 20;

/// What:
///  How many bytes of a task's control-group file the wait reads.
/// Why:
///  One line per attached hierarchy is what the kernel writes and the unified
///  line is the longest of them,
///  so this bound refuses a name another process swapped for a large file
///  rather than reading it into this process's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TASKS_CONTROL_GROUP_LIMIT = 64 * 1024;
/// ```
pub const A_TASKS_CONTROL_GROUP_LIMIT: u64 = 64 * 1024;

/// What:
///  Everything the stop of one locked holder's unit names:
///  the unit,
///  its control-group path,
///  the task's own control-group file and namespace,
///  and the namespace's kernel identity.
/// Why:
///  The manager is asked for the unit,
///  the wait reads the task's control-group file and the namespace's
///  descriptor,
///  and the journal line names the unit,
///  its control group and the namespace that goes with it,
///  so all five travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheUnitsStop = { unit; cgroup; tasksCgroup; namespace; identity };
/// ```
pub struct TheUnitsStop<'a> {
    /// The unit's name as the manager spells it.
    pub unit: &'a str,
    /// The unit's control-group path,
    /// as the task's line printed it.
    pub cgroup: &'a str,
    /// The task's own `/proc/<pid>/cgroup`.
    pub tasks_cgroup: &'a Path,
    /// The task's own `/proc/<pid>/ns/mnt`.
    pub namespace: &'a Path,
    /// The mount namespace's kernel identity,
    /// read before the stop.
    pub identity: &'a str,
}

/// What:
///  One unit this removal stopped,
///  in the three values the journal line carries.
/// Why:
///  The person has to know which unit was stopped and with which namespace the
///  copy went,
///  so the answer is those three and nothing a caller has to join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedUnit = { unit; cgroup; namespace };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoppedUnit {
    /// The unit's name.
    pub unit: String,
    /// The unit's control-group path.
    pub cgroup: String,
    /// The mount namespace that went with it.
    pub namespace: String,
}

/// What:
///  Why a locked holder's unit was not stopped.
/// Why:
///  A person's next act differs by cause:
///  a bus with no manager is repaired by starting the manager,
///  a refused stop by reading the manager's own words,
///  and a unit that stayed or came back by stopping it themselves,
///  so each answer keeps its own fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitNotStopped = { kind: 'the-bus-refused'; said } | { kind: 'the-stop-refused'; unit; said } | { kind: 'the-unit-stayed'; unit; said } | { kind: 'the-unit-came-back'; unit; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitNotStopped {
    /// The account's own bus could not be reached or carries no user manager.
    TheBusRefused {
        /// What the bus answered.
        said: String,
    },
    /// The manager answered the stop with a failure.
    TheStopRefused {
        /// The unit it was asked for.
        unit: String,
        /// What the manager answered.
        said: String,
    },
    /// A task is still in the unit's control group,
    /// or the namespace still exists,
    /// when the wait ends.
    TheUnitStayed {
        /// The unit it was asked for.
        unit: String,
        /// What the wait still found.
        said: String,
    },
    /// The unit is active again,
    /// which a unit with `Restart=` gives.
    TheUnitCameBack {
        /// The unit it was asked for.
        unit: String,
        /// The state the manager reported.
        said: String,
    },
}

impl UnitNotStopped {
    /// What:
    ///  The receipt's failed-step word and the report's word for this answer.
    /// Why:
    ///  Every one of the four ends the same way for the removal:
    ///  nothing was unmounted and the clone stays where it was,
    ///  which is the design's word for a locked holder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = answer.word(); // 'holder-locked'
    /// ```
    pub fn word(&self) -> &'static str {
        return HOLDER_LOCKED_WORD;
    }

    /// What:
    ///  What the manager or the wait answered,
    ///  as the refusal's sentence carries it.
    /// Why:
    ///  The sentence `a_locked_holder` repeats the read's own words after the
    ///  clause,
    ///  so a person reads why their manager did not end the holder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = answer.said(); // 'Unit forced-act-holder.service not found.'
    /// ```
    pub fn said(&self) -> String {
        return match self {
            UnitNotStopped::TheBusRefused {
                said,
            }
            | UnitNotStopped::TheStopRefused {
                said,
                ..
            }
            | UnitNotStopped::TheUnitStayed {
                said,
                ..
            }
            | UnitNotStopped::TheUnitCameBack {
                said,
                ..
            } => said.clone(),
        };
    }
}

/// What:
///  What the reads after the wait found:
///  the manager's own state for the unit,
///  the task's control-group line,
///  and whether the mount namespace still exists.
/// Why:
///  The three are the design's whole answer to "did the stop end the holder",
///  and taking them as values is what lets a control show each verdict without
///  a manager and without a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftBehind = { state?: string; tasksCgroup?: string; namespace: boolean };
/// ```
pub struct LeftBehind<'a> {
    /// The manager's `ActiveState`,
    /// or nothing when it holds no unit of that name.
    pub state: Option<&'a str>,
    /// The task's whole control-group file,
    /// or nothing when the task has gone.
    pub tasks_cgroup: Option<&'a str>,
    /// Whether the mount namespace's path still names something.
    pub namespace: bool,
}

/// What:
///  Whether the reads after the wait say the unit and its copy are gone.
/// Why:
///  The design names three answers that still refuse and one that goes on,
///  and the order here is the order a person reads them in:
///  a unit that is active again is named as that,
///  because a restarted unit's control group is back and the state says why.
///
/// # Errors
/// The unit is active again,
/// a task is still in its control group,
/// or the namespace still exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theStopsVerdict('watcher.service', { state: undefined, tasksCgroup: undefined, namespace: false }); // ok
/// ```
pub fn the_stops_verdict(
    unit: &str,
    left: &LeftBehind<'_>,
) -> Result<(), UnitNotStopped> {
    // What: the states the manager reports for a unit that is running or becoming so.
    // Why:  a unit with `Restart=` is back in one of these, and that is not a stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = ['active', 'activating', 'reloading'];
    // ```
    const RUNNING: &[&str] = &["active", "activating", "reloading"];
    if let Some(state) = left.state
        && RUNNING.contains(&state)
    {
        return Err(UnitNotStopped::TheUnitCameBack {
            unit: String::from(unit),
            said: format!("the manager reports the unit {state} again"),
        });
    }
    // What: a line that still names this unit, which only a task in it prints.
    // Why:  that is exactly what the design waits for the line to stop saying.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (left.tasksCgroup?.split('\n').some((line) => line.endsWith(`/${unit}`))) throw ...
    // ```
    if let Some(text) = left.tasks_cgroup
        && text
            .lines()
            .any(|line| return line.ends_with(&format!("/{unit}")))
    {
        return Err(UnitNotStopped::TheUnitStayed {
            unit: String::from(unit),
            said: String::from("a task is still in the unit's control group when the wait ends"),
        });
    }
    // What: whether the namespace's own path still names something.
    // Why:  the copy goes with the namespace, so a namespace that is still there is a holder this stop did not end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (left.namespace) throw 'the unit stayed';
    // ```
    if left.namespace {
        return Err(UnitNotStopped::TheUnitStayed {
            unit: String::from(unit),
            said: String::from("the holder's mount namespace is still there when the wait ends"),
        });
    }
    return Ok(());
}

/// What:
///  Stop one locked holder's unit through the account's own manager and wait
///  for its tasks,
///  its control group and its namespace to go.
/// Why:
///  The manager's stop call returns when the job is queued,
///  so only the reads that follow it say the holder is gone,
///  and every one of them is bounded by the wait the caller hands in.
///
/// # Errors
/// The bus refused,
/// the manager refused the stop,
/// or the unit stayed or came back inside the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = stopTheUnit(busPath, the, wait);  // throws UnitNotStopped
/// ```
pub fn stop_the_unit(
    bus_socket: &Path,
    the: &TheUnitsStop<'_>,
    wait: Duration,
) -> Result<StoppedUnit, UnitNotStopped> {
    // What: the socket refused when it is the system manager's and not this account's session manager's.
    // Why:  the removal stops a unit of the person's own manager,
    //  and a socket this module was handed could name the machine's system manager,
    //  which a person's command never asks
    //  (the alpha.58 read's finding 15).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTheSystemBus(busSocket)) throw new UnitNotStopped('the-bus-refused', ...);
    // ```
    if crate::service::systemd_dbus_session_address::is_the_system_bus(bus_socket) {
        return Err(UnitNotStopped::TheBusRefused {
            said: format!(
                "the socket {} is the machine's system manager's and not this account's own, so no stop was sent; this stop asks the person's own manager and never the system one",
                bus_socket.display()
            ),
        });
    }
    // What: the connection to the account's own session bus, bounded by the wait.
    // Why:  a bus that accepts and says nothing must not hold the removal past its own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bus = Bus.connect(busSocket, wait);
    // ```
    let mut bus: Bus = Bus::connect(bus_socket, wait).map_err(|error| {
        return UnitNotStopped::TheBusRefused {
            said: said_of(&error),
        };
    })?;
    // What: the manager's own stop of that unit, answered once the job is queued.
    // Why:  this is the one act the owner's answer allows: the manager ends the unit's jobs its own way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bus.stopUnit(the.unit);
    // ```
    bus.stop_unit(the.unit).map_err(|error| {
        return UnitNotStopped::TheStopRefused {
            unit: String::from(the.unit),
            said: said_of(&error),
        };
    })?;
    // What: the time the reads that follow may take.
    // Why:  the connection spent part of the wait, and the wait is about the unit, not about the connect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bus.within(wait);
    // ```
    bus.within(wait);
    // What: when the wait ends.
    // Why:  a stop that has not finished by then is the design's own refusal, not an endless wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + wait;
    // ```
    let deadline: Instant = Instant::now() + wait;
    // What: how long one look is followed by the next.
    // Why:  the wait is divided evenly, so the last look lands inside it whatever the host's own speed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pause = wait / POLLS_IN_ONE_STOP_WAIT;
    // ```
    let pause: Duration = wait / POLLS_IN_ONE_STOP_WAIT;
    // What: the last answer the reads gave, which the refusal names when the wait ends.
    // Why:  the wait's end must not lose the reason it waited.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: UnitNotStopped | undefined;
    // ```
    let mut found: Option<UnitNotStopped> = None;
    let not_yet: UnitNotStopped = loop {
        // What: the wait's own end, checked before a read that cannot finish starts.
        // Why:  a read begun after the deadline can only answer that the bus did not answer,
        //       which hides what the wait found: the guest's phase reported that sentence where the unit had been
        //       running again for eleven seconds, and the verdict it had in hand was thrown away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Date.now() >= deadline) return found;
        // ```
        if Instant::now() >= deadline {
            break found.unwrap_or_else(|| {
                return UnitNotStopped::TheUnitStayed {
                    unit: String::from(the.unit),
                    said: String::from("the wait ended before the manager was read once"),
                };
            });
        }
        // What: the manager's own state for the unit, which answers nothing for one it unloaded.
        // Why:  the design waits for the manager to report the unit inactive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = bus.activeState(the.unit); // string | undefined
        // ```
        let state: Option<String> = match bus.active_state(the.unit) {
            Ok(answer) => answer,
            Err(error) => {
                return Err(UnitNotStopped::TheUnitStayed {
                    unit: String::from(the.unit),
                    said: format!(
                        "the manager did not answer for the unit inside the wait: {}",
                        said_of(&error)
                    ),
                });
            }
        };
        // What: the task's whole control-group file, or nothing when the task has gone.
        // Why:  the design's wait is for the unit's tasks to leave this file, and the read is the bounded one a path
        //       another process controls is read through (`AGENTS.md`'s rule for a file a person or a program
        //       controls: opened so it cannot block, with a size bound).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tasksCgroup = readPlainTextAt(the.tasksCgroup, A_TASKS_CONTROL_GROUP_LIMIT);  // ENOENT → undefined
        // ```
        let tasks_cgroup: Option<String> =
            match read_plain_text_at(the.tasks_cgroup, A_TASKS_CONTROL_GROUP_LIMIT) {
                Ok(text) => Some(text),
                Err(_gone) => None,
            };
        // What: the three reads the verdict is made of.
        // Why:  one value keeps the verdict a plain function of what was found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = { state, tasksCgroup, namespace: pathExists(the.namespace) };
        // ```
        let left: LeftBehind<'_> = LeftBehind {
            state: state.as_deref(),
            tasks_cgroup: tasks_cgroup.as_deref(),
            namespace: the.namespace.exists(),
        };
        match the_stops_verdict(the.unit, &left) {
            Ok(()) => {
                return Ok(StoppedUnit {
                    unit: String::from(the.unit),
                    cgroup: String::from(the.cgroup),
                    namespace: String::from(the.identity),
                });
            }
            Err(came_back) => {
                // What: a unit the manager reports running again, which no further look can change.
                // Why:  the design's third state is the unit being active again,
                //       so waiting out the rest of the window only delays the answer the wait already has:
                //       a unit a timer brings back is up one second after its stop, and a twelve-second window
                //       spent on it ends with the same verdict.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (came_back.kind === 'the-unit-came-back') return came_back;
                // ```
                if matches!(came_back, UnitNotStopped::TheUnitCameBack { .. }) {
                    return Err(came_back);
                }
                found = Some(came_back);
            }
        }
        // What: the pause before the next look, cut to what the wait has left.
        // Why:  a pause that runs past the deadline makes the next read unable to answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sleep(Math.min(pause, deadline - Date.now()));
        // ```
        the_pause_before_the_next_look(
            pause.min(deadline.saturating_duration_since(Instant::now())),
        );
    };
    return Err(not_yet);
}

/// What:
///  The pause a stop of a locked holder's unit makes before the next look at it,
///  and before the look the signal stage takes after each signal it sends.
/// Why:
///  The pause is made on the thread the stop runs on,
///  which is the forced removal's command and no worker of the async runtime
///  (`source_guard`'s runtime guard records that reason beside its `blocking-sleep` line for this file),
///  so one function here says where every wait of a locked holder's stop is spent.
///  A wait the runtime could end is a task,
///  and the removal's order is a synchronous step
///  (`doc/planning/git-policy-cli-full-tokio.md`),
///  so nothing of this module's start is polled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePauseBeforeTheNextLook(pause: Duration): void { threadSleep(pause); }
/// ```
pub(crate) fn the_pause_before_the_next_look(pause: Duration) {
    std::thread::sleep(pause);
}

/// What:
///  Stop every locked holder's unit the preflight recorded,
///  in the order it recorded them.
/// Why:
///  The design puts the locked units first in the structural stage,
///  each stopped and its namespace waited for before another namespace is
///  changed,
///  so one call answers what the act does with the plan's whole list.
///
/// # Errors
/// The first unit that was not stopped,
/// with what the manager or the wait answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = stopEveryLockedUnit(busPath, plan.unitsToStop, wait);
/// ```
pub fn stop_every_locked_unit(
    bus_socket: &Path,
    units: &[ALockedHoldersUnit],
    wait: Duration,
) -> Result<Vec<StoppedUnit>, UnitNotStopped> {
    // What: the units stopped so far, one value per unit the manager ended.
    // Why:  the journal writes one line per entry, and a stop that refuses keeps the ones before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped: StoppedUnit[] = [];
    // ```
    let mut stopped: Vec<StoppedUnit> = Vec::new();
    for one in units {
        // What: the task's own control-group file, which the wait reads.
        // Why:  the design waits for the unit's tasks to leave this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tasksCgroup = `/proc/${one.task}/cgroup`;
        // ```
        let tasks_cgroup: String = format!("/proc/{}/cgroup", one.task);
        // What: the task's own namespace descriptor, which the wait reads.
        // Why:  a namespace that is still there is a copy that did not go with the unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namespace = `/proc/${one.task}/ns/mnt`;
        // ```
        let namespace: String = format!("/proc/{}/ns/mnt", one.task);
        // What: everything that one stop names, in one value.
        // Why:  the stop takes one holder at a time and cannot pair two holders' fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const the = { unit: one.unit, cgroup: one.cgroup, tasksCgroup, namespace, identity: one.namespace };
        // ```
        let the: TheUnitsStop<'_> = TheUnitsStop {
            unit: one.unit.as_str(),
            cgroup: one.cgroup.as_str(),
            tasks_cgroup: Path::new(tasks_cgroup.as_str()),
            namespace: Path::new(namespace.as_str()),
            identity: one.namespace.as_str(),
        };
        stopped.push(stop_the_unit(bus_socket, &the, wait)?);
    }
    // What: every unit stopped, in the plan's order.
    // Why:  the caller writes one journal line per entry and tells the person to start each again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stopped;
    // ```
    return Ok(stopped);
}

/// What:
///  What the manager answered about one unit after the act's last signal:
///  running again,
///  not running,
///  no unit of that name,
///  or nothing at all.
/// Why:
///  A unit with `Restart=` may hold the clone again after its tasks were ended,
///  and the answers record settles that state at one read,
///  reported and not acted on
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "The two-forces design's five open states").
///  Four variants and not three because a manager that holds no unit of the name
///  and a bus that answered nothing are different next steps for a person:
///  one is a unit already gone,
///  and the other is a question nobody answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheUnitsStateAfterTheLastSignal =
///   | { kind: 'the-unit-is-active-again'; state: string }
///   | { kind: 'the-unit-is-not-active-again'; state: string }
///   | { kind: 'the-manager-holds-no-unit' }
///   | { kind: 'the-manager-did-not-answer'; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TheUnitsStateAfterTheLastSignal {
    /// The manager reports one of the states a running unit has,
    /// with the state it named.
    TheUnitIsActiveAgain {
        /// The `ActiveState` the manager reported.
        state: String,
    },
    /// The manager reports a state a stopped unit has,
    /// with the state it named.
    TheUnitIsNotActiveAgain {
        /// The `ActiveState` the manager reported.
        state: String,
    },
    /// The manager holds no unit of that name.
    TheManagerHoldsNoUnit,
    /// The bus could not be reached or the manager did not answer.
    TheManagerDidNotAnswer {
        /// What the exchange said.
        said: String,
    },
}

impl TheUnitsStateAfterTheLastSignal {
    /// What:
    ///  The word the act's journal line and a report name this answer by.
    /// Why:
    ///  A reader of a journal searches one spelling,
    ///  and the four words say which question the read answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = after.word(); // 'the-unit-is-active-again' | ...
    /// ```
    pub fn word(&self) -> &'static str {
        return match self {
            TheUnitsStateAfterTheLastSignal::TheUnitIsActiveAgain {
                ..
            } => "the-unit-is-active-again",
            TheUnitsStateAfterTheLastSignal::TheUnitIsNotActiveAgain {
                ..
            } => "the-unit-is-not-active-again",
            TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit => "the-manager-holds-no-unit",
            TheUnitsStateAfterTheLastSignal::TheManagerDidNotAnswer {
                ..
            } => "the-manager-did-not-answer",
        };
    }

    /// What:
    ///  What the manager said,
    ///  as the act's journal line carries it.
    /// Why:
    ///  The state's own spelling or the bus's words are the evidence the line
    ///  rests on,
    ///  and an empty text would leave a person guessing which question was
    ///  answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = after.said(); // 'active' | 'inactive' | 'Connection refused'
    /// ```
    pub fn said(&self) -> String {
        return match self {
            TheUnitsStateAfterTheLastSignal::TheUnitIsActiveAgain {
                state,
            }
            | TheUnitsStateAfterTheLastSignal::TheUnitIsNotActiveAgain {
                state,
            } => state.clone(),
            TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit => {
                String::from("the manager holds no unit of that name")
            }
            TheUnitsStateAfterTheLastSignal::TheManagerDidNotAnswer {
                said,
            } => said.clone(),
        };
    }
}

/// What:
///  The answer one read of a unit's `ActiveState` becomes,
///  whether the manager named a state or held no unit.
/// Why:
///  The read's own answer is a plain function of what the manager said,
///  which is how each of the four is shown without a manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = theStateAReadAnswered('active'); // 'the-unit-is-active-again'
/// ```
pub fn the_state_a_read_answered(state: Option<&str>) -> TheUnitsStateAfterTheLastSignal {
    // What: the states a unit that runs again is in.
    // Why:  a unit that restarts is `activating` first and `active` after, and `reloading` is a running unit too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = ['active', 'activating', 'reloading'];
    // ```
    const RUNNING: &[&str] = &["active", "activating", "reloading"];
    let Some(named) = state else {
        return TheUnitsStateAfterTheLastSignal::TheManagerHoldsNoUnit;
    };
    if RUNNING.contains(&named) {
        return TheUnitsStateAfterTheLastSignal::TheUnitIsActiveAgain {
            state: String::from(named),
        };
    }
    return TheUnitsStateAfterTheLastSignal::TheUnitIsNotActiveAgain {
        state: String::from(named),
    };
}

/// What:
///  The answer one read that failed becomes.
/// Why:
///  A bus that refused and a manager that said nothing are one question nobody
///  answered,
///  and the words of the failure are what a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = theStateAFailedReadAnswered('the bus did not answer in the time it was given');
/// ```
pub fn the_state_a_failed_read_answered(said: &str) -> TheUnitsStateAfterTheLastSignal {
    return TheUnitsStateAfterTheLastSignal::TheManagerDidNotAnswer {
        said: String::from(said),
    };
}

/// What:
///  One read of the unit's `ActiveState` after the act's last signal,
///  by the same bounded bus connection the stop uses.
/// Why:
///  The answers record settles the restart at one read that is reported and not
///  acted on,
///  so the read is one call and its answer is a value the act files;
///  it ends nothing and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = theUnitsStateAfterTheLastSignal('/run/user/0/bus', 'watcher.service', stopWait);
/// ```
pub fn the_units_state_after_the_last_signal(
    bus_socket: &Path,
    unit: &str,
    wait: Duration,
) -> TheUnitsStateAfterTheLastSignal {
    // What: the account's own session bus, bounded by the wait the caller hands in.
    // Why:  a bus that accepts and says nothing must not hold the act past its own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bus = Bus.connect(busSocket, wait);
    // ```
    let mut bus: Bus = match Bus::connect(bus_socket, wait) {
        Ok(connection) => connection,
        Err(error) => return the_state_a_failed_read_answered(said_of(&error).as_str()),
    };
    // What: the time the one read may take.
    // Why:  the connection spent part of the wait, and the read is about the unit rather than about the connect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bus.within(wait);
    // ```
    bus.within(wait);
    // What: the manager's own answer for the unit, once.
    // Why:  this is the whole of the settled read: one answer, reported and not acted on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theStateAReadAnswered(bus.activeState(unit));
    // ```
    return match bus.active_state(unit) {
        Ok(state) => the_state_a_read_answered(state.as_deref()),
        Err(error) => the_state_a_failed_read_answered(said_of(&error).as_str()),
    };
}

/// What:
///  What a failed exchange with the bus or the manager said,
///  in the words a person reads.
/// Why:
///  A refusal that said only "the stop failed" would leave the person guessing
///  whether the manager,
///  the bus or the unit answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = saidOf(error); // 'org.freedesktop.systemd1.NoSuchUnit: ...'
/// ```
fn said_of(error: &CallError) -> String {
    return match error {
        CallError::Connection(said) => format!("the session bus could not be reached: {said}"),
        CallError::Authentication(said) => {
            format!("the session bus refused this account's login: {said}")
        }
        CallError::TimedOut => String::from("the bus did not answer in the time it was given"),
        CallError::Manager {
            name,
            text,
        } => format!("the manager answered {name}: {text}"),
        CallError::Malformed(said) => format!("the bus answered something else: {said}"),
    };
}

/// What:
///  The socket this account's own session manager listens on,
///  or nothing when this session names no runtime directory or no bus file.
/// Why:
///  A forced removal that stops one of this account's own units asks that
///  manager on that bus,
///  and the two places the socket comes from are this session's own,
///  so they are read in the one foundation file that may read them and joined
///  here,
///  where the folder that already holds the account's own manager may also name
///  the manager's own address rule.
///  Nothing here connects and nothing here asks anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bus = theAccountsOwnSessionBus();   // undefined when this session names no bus
/// ```
pub(crate) fn the_accounts_own_session_bus() -> Option<std::path::PathBuf> {
    // What: the runtime directory this session names, or nothing.
    // Why:  the default socket stands under it, so a session naming none names no bus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = runtimeDirectory() ?? return undefined;
    // ```
    let runtime: std::path::PathBuf =
        crate::session_runtime_directory_and_bus_address::runtime_directory()?;
    // What: the address this session names, which may name the socket itself.
    // Why:  a session whose bus is elsewhere than the runtime directory's own `bus` file is read from its address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = busAddress();
    // ```
    let address: Option<String> = crate::session_runtime_directory_and_bus_address::bus_address();
    // What: the socket the two name, in the rule this crate's bus code already holds.
    // Why:  that rule is the one the shipped service commands use, and it refuses a socket that is the machine's
    //  system manager's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sessionBusPath(address, runtime);
    // ```
    return crate::service::systemd_dbus::session_bus_path(
        address.as_deref(),
        Some(runtime.as_path()),
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "a_service_unit_stopped_through_the_accounts_manager_tests.rs"]
mod tests;
