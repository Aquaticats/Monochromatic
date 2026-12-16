//! A manager for controls that records the stops it is asked for and can refuse one,
//! and holds no unit.

use crate::the_background_commit_helper::talking_to_the_systemd_user_manager::systemd_dbus_the_calls_a_stop_asks::Manager;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::CallError;
use std::cell::RefCell;
use std::rc::Rc;

/// A manager that records every call
/// and answers a stop of one named unit with a failure when a control asks for that.
#[derive(Clone, Default)]
pub struct Recorder {
    calls: Rc<RefCell<Vec<String>>>,
    /// The failure a stop of the named unit is answered with.
    refuse: Rc<RefCell<Option<(String, CallError)>>>,
}

impl Recorder {
    /// Makes a stop of `unit` fail with `failure`.
    pub fn refuse_stop_of(
        &self,
        unit: &str,
        failure: CallError,
    ) {
        *self.refuse.borrow_mut() = Some((unit.to_owned(), failure));
    }

    /// The stops asked for,
    /// in order,
    /// as `stop <unit>`.
    pub fn stops(&self) -> Vec<String> {
        return self
            .calls
            .borrow()
            .iter()
            .filter(|call| {
                return call.starts_with("stop");
            })
            .cloned()
            .collect();
    }

    /// Every call asked for,
    /// in order.
    pub fn calls(&self) -> Vec<String> {
        return self.calls.borrow().clone();
    }

    fn answer(
        &self,
        unit: &str,
    ) -> Result<(), CallError> {
        return match self.refuse.borrow().clone() {
            Some((named, failure)) if named == unit => Err(failure),
            _ => Ok(()),
        };
    }
}

impl Manager for Recorder {
    fn within(
        &mut self,
        wait: std::time::Duration,
    ) {
        self.calls
            .borrow_mut()
            .push(format!("within {}", wait.as_secs()));
    }

    fn stop_alone(
        &mut self,
        unit: &str,
    ) -> Result<(), CallError> {
        self.calls.borrow_mut().push(format!("stop-alone {unit}"));
        return self.answer(unit);
    }
}
