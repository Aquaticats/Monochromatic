//! What:
//!  The concrete checkout boot bindings over the shared guest operations:
//!  one guest script,
//!  one detached step,
//!  one snapshot push,
//!  one recipe step and one library test run.
//! Why:
//!  Every arm of the checkout boot driver shares these exact seams and runs
//!  no guest in tests.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::detached_step;
use crate::check_guest_checkout_boot_reporter::CheckoutBootReporter;
use crate::check_guest_checkout_boot_build_scripts::one_guest_test_script;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::run_guest_script;
use git_policy_cli_container_tests::guest_execution_host_command::{
    push_worktree_snapshot,
    recipe,
};
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::{
    GuestScriptRefusal,
    GuestScriptRefusalKind,
};
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::path::Path;

/// One checkout boot guest run:
/// the runner,
/// resolved backend,
/// chosen guest,
/// shared prepared state and snapshot root.
pub struct CheckoutBootGuest<'run, Runner: ProgramRunner> {
    /// The injectable program seam.
    pub runner: &'run mut Runner,
    /// The resolved backend and its script words.
    pub target: &'run AdoptionGuestTarget,
    /// The guest name and log folder.
    pub chosen: &'run GuestChosen,
    /// The shared-folder preparation state.
    pub prepared: &'run mut PreparedGuests,
    /// The package folder the snapshot copies.
    pub package_root: &'run Path,
    /// The output and lifecycle reporter.
    pub reporter: &'run mut dyn CheckoutBootReporter,
}

impl<Runner: ProgramRunner> CheckoutBootGuest<'_, Runner> {
    /// Run one guest script through `mvm exec` and read its log back.
    pub fn guest(
        &mut self,
        script: &str,
        log: &str,
        timeout_milliseconds: i64,
    ) -> Result<String, GuestScriptRefusal> {
        return run_guest_script(
            self.runner,
            &self.target.backend,
            self.chosen,
            script,
            log,
            timeout_milliseconds,
        );
    }

    /// Start one detached guest script and wait for its own status line.
    pub fn detached(
        &mut self,
        script: &str,
        log: &str,
        timeout_milliseconds: i64,
        finish_timeout_milliseconds: i64,
    ) -> Result<String, GuestScriptRefusal> {
        return detached_step(
            self.runner,
            self.prepared,
            self.target,
            self.chosen,
            script,
            log,
            timeout_milliseconds,
            finish_timeout_milliseconds,
        );
    }

    /// Push this checkout into the guest as one archive.
    pub fn push_snapshot(&mut self) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: self.chosen.name.clone(),
            log_dir: self.chosen.log_dir.clone(),
        };
        return push_worktree_snapshot(
            self.runner,
            &self.target.backend,
            &facts,
            self.package_root,
        );
    }

    /// Run one recipe step with the command line's image words.
    pub fn recipe(
        &mut self,
        step: &str,
        extra_argument_words: &[String],
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: self.chosen.name.clone(),
            log_dir: self.chosen.log_dir.clone(),
        };
        return recipe(
            self.runner,
            &facts,
            step,
            extra_argument_words,
            &self.target.backend,
        );
    }

    /// Run one guest library test by its exact name and retry once on refusal.
    pub fn run_one_guest_test(
        &mut self,
        test: &str,
        environment: &[String],
        log: &str,
        timeout_milliseconds: i64,
    ) -> Result<String, GuestScriptRefusal> {
        let hostname: String = self
            .target
            .words
            .hostname_of(self.chosen.name.as_str());
        let script: String =
            one_guest_test_script(hostname.as_str(), test, environment, log);
        return match self.guest(script.as_str(), log, timeout_milliseconds) {
            Ok(pulled) => Ok(pulled),
            Err(error)
                if error.kind() == GuestScriptRefusalKind::GuestDriverError =>
            {
                let again: String = format!("{log}.again");
                self.guest(script.as_str(), again.as_str(), timeout_milliseconds)
            }
            Err(error) => Err(error),
        };
    }
}
