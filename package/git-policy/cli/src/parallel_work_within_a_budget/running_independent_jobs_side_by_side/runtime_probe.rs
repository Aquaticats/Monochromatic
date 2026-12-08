//! What:
//!  The test-only entry that builds the process's runtime and runs one blocking job,
//! then prints what happened.
//! Why:
//!  The runtime has no production caller yet (step T3 of `doc/planning/git-policy-cli-full-tokio.md`),
//! so the controls that
//!  start the built executable under `RLIMIT_NPROC` and `RLIMIT_AS` reach the builder through this entry,
//! as
//!  `CLI_GIT_TEST_ONLY_PHASE_SIGNAL` reaches the transaction phases.
//! Nothing in production sets the variable,
//! and no release build reads it,
//!  so only a build made for a control takes this entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (process.env.CLI_GIT_TEST_ONLY_RUNTIME_PROBE) { console.log(await probe()); process.exit(0); }
//! ```

use crate::parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job;
use crate::parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::{
    built_flavor,
    run_on_runtime,
};
use crate::parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_built_runtime_is::{
    BuiltFlavor,
    RuntimeError,
};
use std::ffi::OsString;

/// Whether the caller's read of its own switch asks for the probe.
/// The variable's name and its read are both the program's:
/// the caller reads the switch from the environment the command was started with
/// (`invocation/entry.rs`,
/// `RUNTIME_PROBE_VARIABLE`),
/// hands the value here,
/// and this file names no switch and reads no environment.
/// Why:
///  A release build never reads such a variable,
///  so only a build made for a control hands a value here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = switch !== undefined
/// ```
pub fn is_requested(switch: Option<OsString>) -> bool {
    // What:     `.is_some()` answers whether the `Option` the caller read holds a value at all, dropping the value itself.
    // Why:      The probe is asked for by the variable being present, whatever it says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return switch !== undefined;
    // ```
    return switch.is_some();
}

/// The text of a flavor,
/// as the controls read it.
fn flavor_text(flavor: Option<BuiltFlavor>) -> String {
    return match flavor {
        None => String::from("none"),
        Some(BuiltFlavor::CurrentThread) => String::from("current-thread"),
        Some(BuiltFlavor::MultiThread {
            workers,
        }) => format!("multi-thread workers={workers}"),
        Some(BuiltFlavor::CurrentThreadAfterDeadline) => {
            String::from("current-thread-after-deadline")
        }
        Some(BuiltFlavor::CurrentThreadAfterFailure) => {
            String::from("current-thread-after-failure")
        }
    };
}

/// The blocking job the probe runs:
/// a value that shows the job ran.
fn the_probe_job() -> u8 {
    return 7_u8;
}

/// Builds the runtime,
/// runs one blocking job on it,
/// prints `flavor=...` and `blocking=...` lines,
/// and returns the exit code:
///  zero when a runtime was built,
/// one when none could be.
pub fn run() -> i32 {
    let blocking = run_on_runtime(run_blocking_job(the_probe_job));
    println!("flavor={}", flavor_text(built_flavor()));
    return match blocking {
        Ok(Ok(_value)) => {
            println!("blocking=ok");
            0
        }
        Ok(Err(error)) => {
            println!("blocking=error {error}");
            0
        }
        Err(RuntimeError::Nested) | Err(RuntimeError::CouldNotStart(_)) => {
            println!("blocking=no-runtime");
            1
        }
    };
}
