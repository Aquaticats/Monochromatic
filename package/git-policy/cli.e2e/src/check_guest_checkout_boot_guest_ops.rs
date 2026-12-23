//! What:
//!  The concrete checkout boot bindings over the shared guest operations:
//!  one guest script,
//!  one detached step,
//!  one snapshot push,
//!  one recipe step and one library test run.
//! Why:
//!  Every arm of the checkout boot driver shares these exact seams and runs no guest in tests.

/// Import the resolved backend target record.
/// What:
///     `AdoptionGuestTarget` pairs the resolved `GuestBackend` with the guest-name words,
///     so a caller builds every command's argument words and hostname check from one place.
/// Why:
///     The guest handle keeps the run's target and passes it to each shared operation,
///     so the shared operation names the guest and backend the driver resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './adoption-guest-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the shared detached-step operation.
/// What:
///     `detached_step` starts a long guest script detached,
///     writes its log through the shared folder and waits for the script's own status line up to the finish bound.
/// Why:
///     The guest handle's `detached` method is a thin call to it,
///     so the build and harness steps run through the one shared detached implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep } from './detached-step.ts';
/// ```
use crate::check_guest_adoption_detached::detached_step;
/// Import the interface the guest handle reports its lines through.
/// What:
///     `CheckoutBootReporter` is the trait whose `line` method prints or records one line of driver output.
/// Why:
///     The handle carries the reporter the driver was given,
///     so an arm prints its marker lines through the same reporter in tests and in a real run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface CheckoutBootReporter { line(text: string): void }
/// ```
use crate::check_guest_checkout_boot_reporter::CheckoutBootReporter;
/// Import the script builder for one guest library test.
/// What:
///     `one_guest_test_script(hostname, test, environment, log)` joins the arm's export lines,
///     the guest test command with `--exact <test> --nocapture`,
///     a tail of the log and a check that the test line says `ok`.
/// Why:
///     `run_one_guest_test` writes that script into the guest and inspects its answer,
///     so the script text stays in the module that captured it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestTestScript } from './guest-test-run.ts';
/// ```
use crate::check_guest_checkout_boot_build_scripts::one_guest_test_script;
/// Import the shared operation that runs one guest script through `mvm exec`.
/// What:
///     `run_guest_script` runs one script in the guest,
///     waits under the given bound and pulls the named log back.
/// Why:
///     The guest handle's `guest` method is a call to it,
///     so every arm's script runs through the same command shape and log pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guest } from '../../bin/mvm-guest-script.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::run_guest_script;
/// Import the two shared host command operations the handle wraps.
/// What:
///     `push_worktree_snapshot` packs the package folder into one archive and pushes it into the guest's shared folder;
///     `recipe` runs one named step of the ZFS guest's recipe with extra argument words.
/// Why:
///     The handle's `push_snapshot` and `recipe` methods are thin calls to them,
///     so the snapshot and recipe commands stay in the shared implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushWorktreeSnapshot, recipe } from '../../bin/mvm-guest-host-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::{
    push_worktree_snapshot,
    recipe,
};
/// Import the injectable program boundary every guest command runs through.
/// What:
///     `ProgramRunner` is the trait a guest runner implements to run one step with both streams in its log,
///     run a quiet step and run a host query;
///     a production runner starts real `mvm`,
///     and a stand-in records the commands instead.
/// Why:
///     `CheckoutBootGuest` is generic in `Runner: ProgramRunner` and holds a borrowed runner,
///     so the same handle type works over the real runner and over a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '../../bin/mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the guest facts record the shared operations take.
/// What:
///     `GuestFacts` holds just the guest's name and its log folder,
///     which is all the snapshot push and recipe operations need to name the guest.
/// Why:
///     The handle knows the guest as one `GuestChosen`;
///     `push_snapshot` and `recipe` build this record from it to call the shared operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and log folder,
///     the values every command line and log path is built from.
/// Why:
///     The handle holds a borrowed `GuestChosen` so each operation knows which guest to run in and where its logs go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '../../bin/mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the typed refusal and its kind tag.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads;
///     `GuestScriptRefusalKind` is that class tag,
///     which `kind()` compares.
/// Why:
///     Every method on the handle answers `Result<_, GuestScriptRefusal>`,
///     and `run_one_guest_test` reads the kind to retry only a `GuestDriverError` once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestDriverError, type GuestScriptRefusal } from '../../bin/mvm-guest-error.ts';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::{
    GuestScriptRefusal,
    GuestScriptRefusalKind,
};
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made,
///     so a later detached step skips preparing it again.
/// Why:
///     The handle hands a borrowed reference to `detached_step`,
///     keeping one preparation state for the run across its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '../../bin/mvm-guest-shared-folder.ts';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the borrowed path type of the package folder.
/// What:
///     `&Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     the field holds it borrowed rather than owning it.
/// Why:
///     The handle only reads the package folder to push the snapshot,
///     so it borrows the path the driver config owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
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

/// What:
///     `impl<Runner: ProgramRunner> CheckoutBootGuest<'_, Runner>` gives the guest handle its five operations:
///     `guest` runs one script and pulls its log,
///     `detached` starts a long script and waits for its status line,
///     `push_snapshot` pushes the checkout,
///     `recipe` runs one recipe step,
///     and `run_one_guest_test` runs one named library test.
/// Why:
///     Every arm calls these through one handle,
///     so all arms run their commands through the driver's single runner and log folder,
///     and a test passes a stand-in runner instead of a guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckoutBootGuest { guest(...) {} detached(...) {} pushSnapshot() {} recipe(...) {} runOneGuestTest(...) {} }
/// ```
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
