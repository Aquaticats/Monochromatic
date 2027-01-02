//! What:
//!  The one create,
//!  prepare,
//!  work and destroy order every guest driver's whole run performs.
//! Why:
//!  The TypeScript module `mvm-guest-whole-run.ts` destroys a guest even when an arm refused,
//!  keeps it for inspection when asked,
//!  and reports the first refusal after destruction.
//!  The steps and reporter are injected so every branch is testable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runWholeGuestRun({ label, chosen, keepGuest, steps });
//! ```

/// Import the chosen guest record,
/// refusal type and existing step models.
/// Why:
/// Every whole run names one guest and reports its refusal with the shared class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestFacts } from './mvm-guest-guest-facts.ts';
/// ```
use crate::guest_script_chosen_run::GuestChosen;

/// Import the guest driver refusal.
/// Why:
/// A step refusal is returned unchanged after the guest is destroyed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw caught;
/// ```
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The four steps one whole run performs,
///  in its order.
///  Each method takes the run's chosen guest and answers a typed refusal on failure.
/// Why:
///  A driver names only its own steps while this module owns the lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestRunSteps = { create; prepare; work; destroy };
/// ```
pub trait GuestRunStepSet {
    /// Make the guest,
    /// the only step whose refusal leaves nothing to destroy.
    fn create(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal>;
    /// Prepare the guest the way its arms need it.
    fn prepare(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal>;
    /// Perform the run's own arms inside the prepared guest.
    fn work(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal>;
    /// Take the guest away,
    /// which runs even when the work refused.
    fn destroy(
        &mut self,
        chosen: &GuestChosen,
    ) -> Result<(), GuestScriptRefusal>;
}

/// What:
///  Where the whole run's lines about keeping,
///  not creating and refused destruction go.
/// Why:
///  A production run prints those lines;
///  a test records them exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log / console.error
/// ```
pub trait GuestRunReporter {
    /// Report that a run kept its guest for inspection.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    );
    /// Report that creation refused,
    /// so no guest was destroyed.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    );
    /// Report that destruction refused beside the work's own refusal.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    );
}

/// The production reporter that prints kept guests on stdout and errors on stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
pub struct TerminalGuestRunReporter;

/// Prints the run's keep-guest and step lines to the terminal's standard output and error.
impl GuestRunReporter for TerminalGuestRunReporter {
    /// Print the keep-guest line on standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
    /// ```
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Print the captured line with the run's label and guest name.
        // Why: A person inspecting a failed run reads that its guest stayed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
        // ```
        println!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        );
    }

    /// Print the no-guest-destroyed line on standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
    /// ```
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Print the captured line with the driver label and guest name.
        // Why: A refused creation leaves this run owning no guest to destroy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
        // ```
        eprintln!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        );
    }

    /// Print the destruction-also-failed line on standard error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
    /// ```
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // Print the fixed run prefix, guest name and the error's String form.
        // Why: The work's refusal stays the reported one, and this line keeps the destruction news.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
        // ```
        eprintln!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        );
    }
}

/// What one stretch of the run refused,
/// kept for after the guest is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunFailure = { kind: 'refused'; error: unknown } | { kind: 'none' };
/// ```
enum RunFailure {
    /// The stretch refused and kept what it threw.
    Refused(
        /// The refusal the stretch answered,
        /// kept so the run can report it after the guest is gone.
        GuestScriptRefusal,
    ),
    /// The stretch ended without refusing.
    None,
}

/// Run one stretch and keep its refusal rather than unwinding early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function keepFailure({ step }): Promise<RunFailure> {
///   try { await step(); return { kind: 'none' }; }
///   catch (caught) { return { kind: 'refused', error: caught }; }
/// }
/// ```
fn keep_failure<Step>(mut step: Step) -> RunFailure
where
    Step: FnMut() -> Result<(), GuestScriptRefusal>,
{
    // Run the stretch and fold its result into the failure record.
    // Why: Destruction must still run after a refused preparation or work step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await step(); return { kind: 'none' }; } catch (caught) { return { kind: 'refused', error: caught }; }
    // ```
    return match step() {
        Ok(()) => RunFailure::None,
        Err(caught) => RunFailure::Refused(caught),
    };
}

/// Create,
/// prepare,
/// work and destroy one throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runWholeGuestRun({ label, chosen, keepGuest, steps });
/// ```
pub fn run_whole_guest_run<Steps, Reporter>(
    label: &str,
    chosen: &GuestChosen,
    keep_guest: bool,
    steps: &mut Steps,
    reporter: &mut Reporter,
) -> Result<(), GuestScriptRefusal>
where
    Steps: GuestRunStepSet,
    Reporter: GuestRunReporter,
{
    // Run creation, then preparation and work under one failure record,
    // then keep or destroy as the run asks.
    // Why: Only creation leaving nothing means destruction is skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await steps.create({ chosen }); } catch (caught) { console.error(...); throw caught; }
    // const failure = await keepFailure({ step: async () => { await steps.prepare({ chosen }); await steps.work({ chosen }); } });
    // if (keepGuest) { console.log(...); if (failure.kind === 'refused') throw failure.error; return; }
    // if (failure.kind === 'refused') { await destroyAfterRefusal(...); throw failure.error; }
    // await steps.destroy({ chosen });
    // ```
    if let Err(caught) = steps.create(chosen) {
        reporter.no_guest_destroyed(label, chosen);
        return Err(caught);
    }
    let failure: RunFailure = keep_failure(|| {
        // Run preparation and, only if it passed, work.
        // Why: No step after the one that refused runs before destruction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await steps.prepare({ chosen }); await steps.work({ chosen });
        // ```
        steps.prepare(chosen)?;
        return steps.work(chosen);
    });
    if keep_guest {
        reporter.kept_guest(label, chosen);
        return match failure {
            RunFailure::Refused(caught) => Err(caught),
            RunFailure::None => Ok(()),
        };
    }
    if let RunFailure::Refused(work_refusal) = failure {
        // Destroy after the refusal and report the work's own refusal.
        // Why: A destruction that refused is logged beside it, never thrown instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await steps.destroy({ chosen }); } catch (destruction) { console.error(...); }
        // throw failure.error;
        // ```
        if let Err(destruction) = steps.destroy(chosen) {
            reporter.destroy_also_failed(chosen, &destruction);
        }
        return Err(work_refusal);
    }
    return steps.destroy(chosen);
}
