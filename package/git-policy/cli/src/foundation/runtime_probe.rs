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

use crate::foundation::blocking_job::run_blocking_job;
use crate::foundation::lazy_runtime::{
    built_flavor,
    run_on_runtime,
};
use crate::foundation::what_a_built_runtime_is::{
    BuiltFlavor,
    RuntimeError,
};
use std::ffi::OsString;

/// Whether `environment` asks for the probe.
/// The variable's own name is the program's,
/// so the caller passes it in
/// (`invocation/entry.rs`,
/// `RUNTIME_PROBE_VARIABLE`),
/// and this file names no switch.
/// Why:
///  The variable is read from the environment the command was started with,
///  which a release build never reads,
///  so only a build made for a control answers yes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = switchValueIn(environment, variable) !== undefined
/// ```
pub fn is_requested(
    environment: &[(OsString, OsString)],
    variable: &str,
) -> bool {
    // What:     `.is_some()` answers whether the `Option` holds a value at all, dropping the value itself.
    // Why:      The probe is asked for by the variable being present, whatever it says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return switchValueIn(environment, variable) !== undefined;
    // ```
    return crate::foundation::test_only_switches::value_in(environment, variable).is_some();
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
