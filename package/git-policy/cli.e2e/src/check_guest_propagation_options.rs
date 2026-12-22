//! What:
//!  The step words and shared option defaults of the propagation guest driver.
//! Why:
//!  The TypeScript driver dispatches six step words and throws a plain `Error`
//!  for any other,
//!  while the shared guest option scanner owns the flags and defaults.

/// Import the shared guest option scanner and result record.
/// What:
///     `guest_driver_options` reads the step word and the four shared flags,
///     and `GuestDriverOptions` owns the parsed values.
/// Why:
///     The propagation driver keeps the same flags,
///     first-occurrence rule and defaults as every guest driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_options::{
    GuestDriverOptions,
    guest_driver_options,
};

/// Import the shared guest refusal type.
/// What:
///     `GuestScriptRefusal` carries the refusal class name and sentence.
/// Why:
///     An unknown step is a plain `Error` in the TypeScript driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown step '${step}'; use ...`);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the propagation default name and log folder.
/// What:
///     `DEFAULT_GUEST_NAME` and `default_log_dir` are this driver's own
///     defaults.
/// Why:
///     The shared scanner needs the propagation defaults rather than another
///     driver's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME, default_log_dir } from './check_guest_propagation_fixture.ts';
/// ```
use crate::check_guest_propagation_fixture::{
    DEFAULT_GUEST_NAME,
    default_log_dir,
};

/// What:
///  The six step words this driver knows,
///  in the order its refusal lists them.
/// Why:
///  The TypeScript step table has this exact key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = { create, prepare, build, run, destroy, all };
/// ```
pub const KNOWN_STEPS: [&str; 6] = ["create", "prepare", "build", "run", "destroy", "all"];

/// What:
///  One validated propagation driver step.
/// Why:
///  Matching a typed enum keeps the dispatch exhaustive and separates step
///  validation from command execution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Step = 'create' | 'prepare' | 'build' | 'run' | 'destroy' | 'all';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PropagationStep {
    /// The recipe's create step.
    Create,
    /// The recipe's prepare step.
    Prepare,
    /// The guest crate build step.
    Build,
    /// The guest arm run step.
    Run,
    /// The recipe's destroy step.
    Destroy,
    /// Create,
    /// prepare,
    /// build and run,
    /// then destroy.
    All,
}

/// What:
///  The plain refusal an unknown step word earns.
/// Why:
///  The TypeScript driver throws `new Error` with the known word list in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown step '${step}'; use create, prepare, build, run, destroy or all`);
/// ```
pub fn unknown_step_refusal(step: &str) -> GuestScriptRefusal {
    // Join the leading words and name the last with `or`.
    // Why: The TypeScript message spells `create, prepare, build, run,
    // destroy or all` with one `or` before the last word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leading = KNOWN_STEPS.slice(0, -1).join(', '); const last = KNOWN_STEPS.at(-1);
    // ```
    let leading: String = KNOWN_STEPS[..KNOWN_STEPS.len() - 1].join(", ");
    let last: &str = KNOWN_STEPS[KNOWN_STEPS.len() - 1];
    // Build the plain Error refusal.
    // Why: An unknown step is caught as class `Error`, never `GuestDriverError`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`unknown step '${step}'; use ${leading} or ${last}`);
    // ```
    return GuestScriptRefusal::plain(format!("unknown step '{step}'; use {leading} or {last}"));
}

/// What:
///  Parse one step word or answer the exact unknown-step refusal.
/// Why:
///  The driver validates the step after the backend resolves and before it
///  makes the log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = steps[chosen.step];
/// if (step === undefined) throw new Error(...);
/// ```
pub fn parse_step(step: &str) -> Result<PropagationStep, GuestScriptRefusal> {
    // Match each known word to its typed step.
    // Why: One match keeps the word list and dispatch together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (step === 'create') return propagate.create; ...
    // ```
    return match step {
        "create" => Ok(PropagationStep::Create),
        "prepare" => Ok(PropagationStep::Prepare),
        "build" => Ok(PropagationStep::Build),
        "run" => Ok(PropagationStep::Run),
        "destroy" => Ok(PropagationStep::Destroy),
        "all" => Ok(PropagationStep::All),
        _ => Err(unknown_step_refusal(step)),
    };
}

/// What:
///  Read the propagation driver options with this driver's defaults.
/// Why:
///  A caller that has only argv gets the same step and four flags as the
///  TypeScript entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv, defaultName: 'zfs-r6-propagation', defaultLogDir: resolve(...) });
/// ```
pub fn parse_options(argv: &[String]) -> Result<GuestDriverOptions, GuestScriptRefusal> {
    // Resolve the default log folder first.
    // Why: A failed lexical resolution is a plain refusal before any step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = resolve(import.meta.dirname, '..', 'target', 'propagation-guest-logs');
    // ```
    let default_folder: String = default_log_dir()?;
    // Run the shared option scan with the propagation defaults.
    // Why: The flags and first-occurrence rule stay owned by the shared module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return guestDriverOptions({ argv, defaultName: DEFAULT_GUEST_NAME, defaultLogDir: defaultFolder });
    // ```
    return Ok(guest_driver_options(
        argv,
        DEFAULT_GUEST_NAME,
        default_folder.as_str(),
    ));
}

/// Sidecar tests for the propagation options and step parser.
#[cfg(test)]
#[path = "check_guest_propagation_options_tests.rs"]
mod tests;
