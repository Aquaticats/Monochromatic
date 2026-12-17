//! What:
//!  The checkout's shared-propagation step,
//!  as the two modes that decide about attaches run it:
//!  once,
//!  at the head of a run,
//!  for the checkout and dataset the configuration resolved,
//!  and the answer or the refusal the mode reports.
//! Why:
//!  A clone's removal unmounts at its slot,
//!  and that unmount reaches the copies other namespaces hold only when the checkout's mount is shared,
//!  as the real-pool trial showed;
//!  an older boot left the checkout private,
//!  so the gate's first act makes a private checkout shared
//!  and proves the setting on the same mount instance
//!  (`doc/planning/cli-git-zfs-removal-under-a-shared-parent-real-pool-trial.md`).
//!  `SPEC.md` narrows that call to `boot-reconcile` and the default sweep,
//!  so one place holds the call both modes make and the seam a control hands its own step in through.
//!  The step itself,
//!  its states,
//!  its refusals and its record are `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/`,
//!  which this file never changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const step = theReleaseStep(); // { places, calls }
//! const said = step.runFor(configuration); // the step's line, or the refusal's sentence
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_calls::{
    PropagationCalls,
    TheKernelsCalls,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step::run_the_step;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_names::{
    CheckoutResolution,
    PropagationPlaces,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;

/// The kernel's own answers,
/// as the one value the release step names.
const THE_KERNELS_CALLS: TheKernelsCalls = TheKernelsCalls;

/// What:
///  One run of the checkout's propagation step:
///  where it files its record and which boot that record names,
///  and the acts it makes,
///  as one value a mode is handed.
/// Why:
///  The release hands in the installed record place and the kernel's calls,
///  while a control hands in a fixture place and answers every act itself,
///  so a mode's order is the same for both and no control changes a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePropagationStep = { places: PropagationPlaces; calls: PropagationCalls };
/// ```
pub(crate) struct ThePropagationStep<'a> {
    /// Where the step files its record,
    /// and the boot identifier the record names.
    pub(crate) places: PropagationPlaces,
    /// The acts the step makes,
    /// which the release answers from the kernel.
    pub(crate) calls: &'a dyn PropagationCalls,
}

impl ThePropagationStep<'static> {
    /// What:
    ///  The step one release run makes:
    ///  the installed record place under `/run`,
    ///  this boot's identifier,
    ///  and the kernel's own calls.
    /// Why:
    ///  A boot unit and a ZED event run the installed handler as root,
    ///  so the record a person and `doctor` read is the one under `/run`,
    ///  and the identifier is the boot that record is compared with.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const release = () => ({ places: livePropagationPlaces(), calls: theKernelsCalls });
    /// ```
    ///
    /// # Errors
    /// This boot's identifier could not be read,
    /// so a record would name no boot.
    pub(crate) fn release() -> Result<Self, String> {
        // What: `PropagationPlaces::live()` builds the installed record place and reads this boot's identifier, and `?` hands its refusal to the caller.
        // Why: a record that names no boot cannot be compared with the boot it was written for, so the step does not run at all.
        return Ok(ThePropagationStep {
            places: PropagationPlaces::live()?,
            calls: &THE_KERNELS_CALLS,
        });
    }
}

impl ThePropagationStep<'_> {
    /// What:
    ///  Run the step for the checkout and dataset one configuration resolved,
    ///  and answer the line the mode says or the sentence its refusal says.
    /// Why:
    ///  The step never reads the configuration itself,
    ///  so the two refusals a resolution can answer reach it unchanged,
    ///  and the mode reports exactly the sentence the step filed in its record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = step.runFor(configuration); // Ok: the line | Err: the refusal's sentence
    /// ```
    ///
    /// # Errors
    /// The step refused:
    /// its sentence names the act or the check that refused.
    pub(crate) fn run_for(
        &self,
        configuration: &SweepConfiguration,
    ) -> Result<String, String> {
        // What: the resolution a caller's own configuration gives the step, which is the checkout's path and the dataset its mount must serve.
        // Why: the step proves the instance it read serves this very dataset, so the two names travel together.
        let resolution: CheckoutResolution = CheckoutResolution::At {
            checkout: configuration.checkout.clone(),
            dataset: configuration.checkout_dataset.clone(),
        };
        // What: `run_the_step` runs the step in its own order and answers `Ok` with what it did or `Err` with why it refused.
        // Why: a refusal is not an answer to report and go on from, so the caller stops the run on it.
        return match run_the_step(&self.places, &resolution, self.calls) {
            // What: `done` is the step's answer, and its `line` carries the outcome, both mount numbers and the mounts found beneath.
            Ok(done) => Ok(done.line),
            // What: `refusal` is the step's refusal as it filed it, and its `message` is the sentence a mode prints.
            Err(refusal) => Err(refusal.message),
        };
    }
}
