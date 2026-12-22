//! What:
//!  The whole-run lifecycle and shared reporter for the checkout boot driver.
//! Why:
//!  The `all` step runs create,
//!  prepare,
//!  the layout,
//!  the wrapper's build and every arm,
//!  then destroy,
//!  destroying even after a refused work step.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// The step that builds the pushed wrapper in the guest and installs it.
use crate::check_guest_checkout_boot_build::build_and_install;
use crate::check_guest_checkout_boot_constants::DRIVER_LABEL;
use crate::check_guest_checkout_boot_options::CheckoutBootDriverConfig;
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
use crate::check_guest_checkout_boot_layout::guest_layout;
use crate::check_guest_checkout_boot_options::{
    CheckoutBootOptions,
    image_arguments,
};
use crate::check_guest_checkout_boot_reporter::CheckoutBootReporter;
use crate::check_guest_checkout_boot_steps::every_arm;
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    recorded_provider_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Build one target from the resolved backend and its provider record.
pub fn target_of(
    backend: GuestBackend,
    guest_name: &str,
    records_directory: &Path,
) -> AdoptionGuestTarget {
    let provider: String = if backend.kind == GuestBackendKind::LocalBeamGcloud {
        recorded_provider_of(guest_name, records_directory)
    } else {
        String::new()
    };
    return AdoptionGuestTarget::from_backend(backend, provider.as_str());
}

/// One shared reporter handle for the whole-run lifecycle and the arms.
pub struct SharedReporter<'a, Reporter: CheckoutBootReporter> {
    /// The shared reporter behind interior mutability.
    pub inner: Rc<RefCell<&'a mut Reporter>>,
}

impl<Reporter: CheckoutBootReporter> CheckoutBootReporter for SharedReporter<'_, Reporter> {
    fn line(
        &mut self,
        text: &str,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).line(text);
    }
}

impl<Reporter: CheckoutBootReporter> GuestRunReporter for SharedReporter<'_, Reporter> {
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).kept_guest(label, chosen);
    }

    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).no_guest_destroyed(label, chosen);
    }

    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).destroy_also_failed(chosen, destruction);
    }
}

struct AllRunSteps<'run, Runner: ProgramRunner, Reporter: CheckoutBootReporter> {
    runner: &'run mut Runner,
    target: &'run AdoptionGuestTarget,
    prepared: &'run mut PreparedGuests,
    package_root: &'run Path,
    extra_words: Vec<String>,
    shared: Rc<RefCell<&'run mut Reporter>>,
    doctor_fault: Option<String>,
    unmounted_fault: String,
}

impl<Runner: ProgramRunner, Reporter: CheckoutBootReporter> AllRunSteps<'_, Runner, Reporter> {
    fn recipe_step(
        &mut self,
        step: &str,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let facts: GuestFacts = GuestFacts {
            name: chosen.name.clone(),
            log_dir: chosen.log_dir.clone(),
        };
        return recipe(
            self.runner,
            &facts,
            step,
            self.extra_words.as_slice(),
            &self.target.backend,
        );
    }
}

impl<Runner: ProgramRunner, Reporter: CheckoutBootReporter> GuestRunStepSet
    for AllRunSteps<'_, Runner, Reporter>
{
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("create", chosen);
    }

    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("prepare", chosen);
    }

    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        let mut line_reporter = SharedReporter {
            inner: Rc::clone(&self.shared),
        };
        let mut guest = CheckoutBootGuest {
            runner: &mut *self.runner,
            target: self.target,
            chosen,
            prepared: &mut *self.prepared,
            package_root: self.package_root,
            reporter: &mut line_reporter,
        };
        let _laid: String = guest_layout(&mut guest)?;
        // What:  Build the wrapper in the guest and install it there.
        // Why:   Every arm after this one starts in the pushed source or runs the installed program,
        //  and a fresh guest has neither.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await buildAndInstall({ chosen });
        // ```
        build_and_install(&mut guest)?;
        return every_arm(
            &mut guest,
            self.doctor_fault.as_deref(),
            self.unmounted_fault.as_str(),
        );
    }

    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("destroy", chosen);
    }
}

/// Create,
/// prepare,
/// run every arm and destroy,
/// destroying even after a refusal.
pub fn run_all<Runner: ProgramRunner, Reporter: CheckoutBootReporter>(
    runner: &mut Runner,
    backend: GuestBackend,
    config: &CheckoutBootDriverConfig,
    options: &CheckoutBootOptions,
    records_directory: &Path,
    doctor_fault: Option<String>,
    unmounted_fault: String,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal> {
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let target: AdoptionGuestTarget =
        target_of(backend, options.name.as_str(), records_directory);
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let shared: Rc<RefCell<&mut Reporter>> = Rc::new(RefCell::new(reporter));
    let mut steps: AllRunSteps<'_, Runner, Reporter> = AllRunSteps {
        runner,
        target: &target,
        prepared: &mut prepared,
        package_root: config.package_root.as_path(),
        extra_words: image_arguments(options),
        shared: Rc::clone(&shared),
        doctor_fault,
        unmounted_fault,
    };
    let mut lifecycle = SharedReporter {
        inner: Rc::clone(&shared),
    };
    return run_whole_guest_run(
        DRIVER_LABEL,
        &chosen,
        options.keep_guest,
        &mut steps,
        &mut lifecycle,
    );
}
