//! What:
//!  The whole-run lifecycle and shared reporter for the checkout boot driver.
//! Why:
//!  The `all` step runs create,
//!  prepare,
//!  the layout,
//!  the wrapper's build and every arm,
//!  then destroy,
//!  destroying even after a refused work step.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the words the recipe steps read.
/// Why:
///     `target_of` builds one and every step here passes it to the recipe and guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// The step that builds the pushed wrapper in the guest and installs it.
use crate::check_guest_checkout_boot_build::build_and_install;
/// Import the driver label the whole-run reporter prints.
///
/// What:
///     `DRIVER_LABEL` is the plain-word label the shared reporter names this driver by;
///     its sibling a literal here would drift from the constants the other boot modules read.
/// Why:
///     `run_all` hands it to the shared whole-run lifecycle for its reporter lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DRIVER_LABEL } from './check-guest-checkout-boot-constants.ts';
/// ```
use crate::check_guest_checkout_boot_constants::DRIVER_LABEL;
/// Import the driver configuration record the whole-run starter reads.
///
/// What:
///     `CheckoutBootDriverConfig` holds the package folder the snapshot push reads and the driver's paths;
///     its sibling passing loose strings would let the checkout and package folders drift apart.
/// Why:
///     `run_all` reads the package folder from this config for its steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckoutBootDriverConfig } from './check-guest-checkout-boot-options.ts';
/// ```
use crate::check_guest_checkout_boot_options::CheckoutBootDriverConfig;
/// Import the guest operations record the boot arm steps run against.
///
/// What:
///     `CheckoutBootGuest` packs the runner,
///     target,
///     chosen guest,
///     prepared state,
///     package folder and reporter an arm reads;
///     its sibling passing each of them along would repeat six parameters at each call.
/// Why:
///     the boot `work` step builds one record and hands it to the layout,
///     build and arm steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckoutBootGuest } from './check-guest-checkout-boot-guest-ops.ts';
/// ```
use crate::check_guest_checkout_boot_guest_ops::CheckoutBootGuest;
/// Import the boot guest layout builder.
///
/// What:
///     `guest_layout` creates the guest's pool,
///     datasets and checkouts the boot arms start from;
///     its sibling running the layout script here would repeat the shared setup.
/// Why:
///     the boot `work` step lays out the guest before building and running the arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestLayout } from './check-guest-checkout-boot-layout.ts';
/// ```
use crate::check_guest_checkout_boot_layout::guest_layout;
/// Import the checkout boot driver options and their image word builder.
///
/// What:
///     `CheckoutBootOptions` holds the parsed step,
///     guest name and log folder,
///     and `image_arguments` builds the recipe's image words from it;
///     their sibling a parsed command here would leave the defaults unapplied.
/// Why:
///     `run_all` reads the chosen guest and the driver's extra recipe words from the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckoutBootOptions, imageArguments } from './check-guest-checkout-boot-options.ts';
/// ```
use crate::check_guest_checkout_boot_options::{
    CheckoutBootOptions,
    image_arguments,
};
/// Import the boot driver's reporter interface.
///
/// What:
///     `CheckoutBootReporter` is the trait the boot driver prints its progress lines through;
///     its sibling the shared `GuestRunReporter` alone holds the three lifecycle lines only.
/// Why:
///     the whole-run step set is generic over this reporter and wraps it in a shared handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckoutBootReporter } from './check-guest-checkout-boot-reporter.ts';
/// ```
use crate::check_guest_checkout_boot_reporter::CheckoutBootReporter;
/// Import the boot arm sequence runner.
///
/// What:
///     `every_arm` runs the boot arms in order against one laid-out guest;
///     its sibling calling each arm here would repeat the ordering and fault words.
/// Why:
///     the boot `work` step runs every arm after building the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyArm } from './check-guest-checkout-boot-steps.ts';
/// ```
use crate::check_guest_checkout_boot_steps::every_arm;
/// Import the visible host recipe step runner.
///
/// What:
///     `recipe` runs one guest recipe step visibly through `node` and refuses a nonzero exit status;
///     its sibling the shell wrapper would lose the shared recipe argument words.
/// Why:
///     the boot whole-run steps run create,
///     prepare and destroy through the recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recipe } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::recipe;
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make the whole-run driver untestable without a guest.
/// Why:
///     the whole-run entry point takes a runner and hands it to every step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the whole-run lifecycle pieces a guest `all` run uses.
///
/// What:
///     `GuestRunReporter` is the interface a reporter implements,
///     `GuestRunStepSet` the trait whose create,
///     prepare,
///     work and destroy steps a driver supplies,
///     and `run_whole_guest_run` runs that lifecycle and destroys even after a refused work step;
///     their sibling calling the four steps here would repeat the destroy rule.
/// Why:
///     the boot driver implements those steps and hands them to the shared lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   GuestRunReporter, GuestRunStepSet, runWholeGuestRun,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::{
    GuestRunReporter,
    GuestRunStepSet,
    run_whole_guest_run,
};
/// Import the backend record,
/// its kind and the virtual provider record reader.
///
/// What:
///     `GuestBackend` holds the chosen backend's record and `GuestBackendKind` names its kind,
///     and `recorded_provider_of` reads the provider a virtual backend's record names;
///     their sibling a plain backend name would lose the recorded provider.
/// Why:
///     `target_of` pairs the backend with a virtual provider's record before creating the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   GuestBackend, GuestBackendKind, recordedProviderOf,
/// } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    recorded_provider_of,
};
/// Import the record of a guest's name and log folder.
///
/// What:
///     `GuestFacts` holds the guest's `mvm` name and the host log folder its commands write to;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     `recipe_step` builds the facts of the chosen guest to call the recipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestFacts } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     every step and reporter method here reads the chosen guest from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the refusal type the steps and reporter methods answer with.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     every whole-run entry point and step answers its refusal in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the shared-folder preparation state the boot arms hand on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each arm would re-create the folder.
/// Why:
///     `run_all` makes one state and passes it through the steps and the guest operations record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the interior-mutability cell that lets two reporter handles share one reporter.
///
/// What:
///     `RefCell` is Rust's checked borrowed-value holder whose borrow is resolved at run time instead of compile time;
///     its sibling `&mut Reporter` could not be lent to both the lifecycle and the arms at once.
/// Why:
///     the shared reporter handle lets the lifecycle and the boot arms print through one reporter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let reporter: Reporter = ...; // one mutable binding both handles close over
/// ```
use std::cell::RefCell;
/// Import the borrowed filesystem path type for the package folder.
///
/// What:
///     `Path` is a borrowed filesystem path whose owned sibling is `PathBuf`;
///     its sibling a `String` would keep the platform separator in the path text.
/// Why:
///     the target builder and the options reader only lend their folder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;
/// Import the reference-counted pointer two reporter handles share.
///
/// What:
///     `Rc` is Rust's single-threaded reference-counted pointer whose sibling `Arc` counts across threads;
///     its sibling a plain `&mut` cannot be held by two handles at once.
/// Why:
///     the lifecycle and the arms each hold a clone of the one shared reporter pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an object reference both closures share
/// ```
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

/// Forward the boot reporter's line to the reporter behind the shared handle.
///
/// What:
///     `impl CheckoutBootReporter for SharedReporter` lets the shared handle stand as a boot reporter,
///     and it forwards each line to the inner reporter;
///     its sibling calling the inner reporter at each site would repeat the borrow in every arm.
/// Why:
///     the layout,
///     build and arm steps print through one shared handle while the lifecycle holds it too.
impl<Reporter: CheckoutBootReporter> CheckoutBootReporter for SharedReporter<'_, Reporter> {
    /// Borrow the inner reporter and print one progress line through it.
    /// Why:
    ///     the arms print progress lines through the shared handle.
    fn line(
        &mut self,
        text: &str,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).line(text);
    }
}

/// Forward the shared lifecycle's three reporter methods to the reporter behind the shared handle.
///
/// What:
///     `impl GuestRunReporter for SharedReporter` lets the shared handle report the kept-guest,
///     no-destroyed-guest and destroy-failed lines the lifecycle emits;
///     its sibling implementing them on the inner reporter alone would leave the lifecycle unable to print.
/// Why:
///     `run_whole_guest_run` prints its three lifecycle lines through this handle.
impl<Reporter: CheckoutBootReporter> GuestRunReporter for SharedReporter<'_, Reporter> {
    /// Borrow the inner reporter and print the line naming the guest kept for inspection.
    /// Why:
    ///     a run with `--keep-guest` announces the kept guest through the inner reporter.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).kept_guest(label, chosen);
    }

    /// Borrow the inner reporter and print the line saying no guest was destroyed.
    /// Why:
    ///     a run that kept its guest tells the reader why no destroy line appeared.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).no_guest_destroyed(label, chosen);
    }

    /// Borrow the inner reporter and print the line saying destroy also failed.
    /// Why:
    ///     a refused destroy after refused work is reported before the refusal leaves the run.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        let mut borrowed = self.inner.borrow_mut();
        (*borrowed).destroy_also_failed(chosen, destruction);
    }
}

/// What:
///     `struct AllRunSteps` gathers what every step of one whole boot run reads:
///     the runner,
///     target,
///     prepared state,
///     package folder,
///     extra recipe words,
///     shared reporter and the two fault words;
///     its sibling a free function per step would thread six values through each call.
/// Why:
///     the shared whole-run lifecycle calls the step methods on one record in a fixed order.
struct AllRunSteps<'run, Runner: ProgramRunner, Reporter: CheckoutBootReporter> {
    /// The program runner every step command uses.
    runner: &'run mut Runner,
    /// The resolved target record the recipe and guest steps read.
    target: &'run AdoptionGuestTarget,
    /// The shared-folder preparation state the arms hand on.
    prepared: &'run mut PreparedGuests,
    /// The repository package folder the snapshot push reads.
    package_root: &'run Path,
    /// The recipe's image words the command line gave.
    extra_words: Vec<String>,
    /// The shared reporter handle both the lifecycle and the arms print through.
    shared: Rc<RefCell<&'run mut Reporter>>,
    /// The doctor fault word an arm expects,
    /// when named.
    doctor_fault: Option<String>,
    /// The unmounted fault word an arm expects.
    unmounted_fault: String,
}

/// Give the boot whole-run steps their recipe step helper.
///
/// What:
///     this `impl` block gives `AllRunSteps` one method that runs the recipe's create,
///     prepare or destroy word with the driver's image words;
///     its sibling repeating the recipe call in three methods would let one forget the words.
/// Why:
///     the `create`,
///     `prepare` and `destroy` step methods all run the recipe through it.
impl<Runner: ProgramRunner, Reporter: CheckoutBootReporter> AllRunSteps<'_, Runner, Reporter> {
    /// Build the guest facts from the chosen guest and run one recipe step visibly.
    /// Why:
    ///     the three lifecycle recipe steps differ only in their step word.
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

/// Give the boot whole-run lifecycle its four steps.
///
/// What:
///     this `impl` block makes `AllRunSteps` satisfy `GuestRunStepSet`:
///     `create`,
///     `prepare` and `destroy` run the recipe's own step words,
///     and `work` lays out the guest,
///     builds the wrapper and runs every arm;
///     its sibling calling the four steps directly would skip the shared destroy-on-refusal rule.
/// Why:
///     the shared whole-run lifecycle calls these steps for the driver's `all` step.
impl<Runner: ProgramRunner, Reporter: CheckoutBootReporter> GuestRunStepSet
    for AllRunSteps<'_, Runner, Reporter>
{
    /// Run the recipe's create step.
    /// Why:
    ///     the whole-run lifecycle asks for the created guest first.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("create", chosen);
    }

    /// Run the recipe's prepare step.
    /// Why:
    ///     the whole-run lifecycle prepares the guest after creating it.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal> {
        return self.recipe_step("prepare", chosen);
    }

    /// Lay out the guest,
    /// build the wrapper there and run every boot arm.
    /// Why:
    ///     the arms need the laid-out guest and the installed wrapper before they start.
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

    /// Run the recipe's destroy step.
    /// Why:
    ///     the whole-run lifecycle destroys the guest even after a refused work step.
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
