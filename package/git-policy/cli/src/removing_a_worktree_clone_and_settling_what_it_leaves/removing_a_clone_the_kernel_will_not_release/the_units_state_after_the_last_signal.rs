//! What:
//!  The vocabulary of what a unit's state can be after the act's last signal:
//!  the four answers one read of the unit gives,
//!  the three functions that make one of them,
//!  and the sentence a failed exchange with the bus becomes.
//! Why:
//!  The answers record settles the restart at one read that is reported and not acted on
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The two-forces design's five open states"),
//!  and that read is the act's last word about a stop it made.
//!  The stop and that word were one file,
//!  whose four roles crossed the linter's `rust/max-lines` budget,
//!  so the stop keeps its own file and this one keeps the vocabulary
//!  (`AGENTS.md`'s MXL).
//!  One function here turns a failed exchange with the bus into what a person reads,
//!  and both the state that carries such a sentence and the stop's own refusals use it,
//!  so no second copy of those words exists.
//!  Nothing here stops a unit or waits for one:
//!  the one connection here is the bounded read the act files,
//!  and every other function answers a value from what a manager said.
//!  A caller writes the names it wrote before,
//!  because the file that held them republishes them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const after = theUnitsStateAfterTheLastSignal('/run/user/0/bus', 'watcher.service', stopWait);
//! after.word();  // 'the-unit-is-active-again' | 'the-manager-holds-no-unit' | ...
//! ```

/// What:
///  `use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus::{Bus, CallError};` brings in two names:
///  `Bus` is a connection to the account's own session bus,
///  and `CallError` is the one error every exchange with that bus answers with.
/// Why:
///  Every name this file reads of that module is one of the two,
///  so one statement brings in all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bus, CallError } from '../service/systemdDbus.js';
/// ```
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus::Bus;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::CallError;
/// `use std::path::Path;` brings in a borrowed path,
/// whose siblings are the owned `PathBuf` and the borrowed `&str`:
/// the bus's socket is handed in and never kept.
use std::path::Path;
/// `use std::time::Duration;` brings in a length of time,
/// whose siblings are the clock's own `Instant` and a plain count of milliseconds:
/// the caller's bound is what the read here is given.
use std::time::Duration;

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
    ///  The state's own spelling or the bus's words are the evidence the line rests on,
    ///  and an empty text would leave a person guessing which question was answered.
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
///  A bus that refused and a manager that said nothing are one question nobody answered,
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
///  The answers record settles the restart at one read that is reported and not acted on,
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
pub(super) fn said_of(error: &CallError) -> String {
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
