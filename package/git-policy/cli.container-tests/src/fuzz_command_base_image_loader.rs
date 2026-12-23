//! What:
//!  Host and fixed glibc loader report providers for base image resolution.
//! Why:
//!  Production starts the host loader while tests inject fixed reports without touching system state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readLoaderOutput(); // or an injected readLoader callback
//! ```

/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import command execution and capture mode.
use crate::fuzz_command_process::{
    CaptureMode,
    run_command,
};
/// Import the loader deadline duration.
use std::time::Duration;

/// Milliseconds one loader run may take:
/// 10,000.
const LOADER_TIMEOUT_MILLISECONDS: u64 = 10_000;
/// The glibc loader paths tried in order.
const LOADER_PATHS: [&str; 2] = [
    "/lib64/ld-linux-x86-64.so.2",
    "/lib/ld-linux-x86-64.so.2",
];

/// What:
///  `BaseImageLoader` supplies the glibc loader report.
/// Why:
///  Production runs the host loader while tests inject fixed reports without starting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadLoader = () => Promise<string>;
/// ```
pub trait BaseImageLoader {
    /// Return the loader's `--help` text or the LoaderUnavailableError sentence.
    fn read_loader_report(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
    ) -> Result<String, String>;
}

/// What:
///  `HostBaseImageLoader` runs the host glibc loaders through the shared supervisor.
/// Why:
///  The CLI resolves the CPU level from the real loader just as the TypeScript script does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLoaderOutput();
/// ```
pub struct HostBaseImageLoader;

/// What:
///  `impl BaseImageLoader for HostBaseImageLoader` runs each glibc loader path's `--help` through the shared supervisor
///  and answers the first report it gets;
///  when none runs it lists each path's failure in one sentence.
/// Why:
///  the CLI resolves the host's CPU level the way the TypeScript script did,
///  by asking the loader for its supported levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of LOADER_PATHS) { try { return run(path, ['--help']).stdout; } catch (e) { failures.push(...); } }
/// throw new Error(`No glibc loader produced an x86-64 level report: ${failures.join('; ')}`);
/// ```
impl BaseImageLoader for HostBaseImageLoader {
    /// Try each loader path in order and collect the failures.
    fn read_loader_report(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
    ) -> Result<String, String> {
        let mut failures: Vec<String> = Vec::<String>::new();
        let arguments: Vec<String> = vec![String::from("--help")];
        for path in LOADER_PATHS {
            let outcome = run_command(
                runtime,
                path,
                arguments.as_slice(),
                CaptureMode::Capture,
                false,
                Duration::from_millis(LOADER_TIMEOUT_MILLISECONDS),
            );
            match outcome {
                Ok(finished) => {
                    return Ok(finished.stdout);
                }
                Err(error) => {
                    failures.push(format!("{path}: {error}"));
                }
            }
        }
        return Err(format!(
            "No glibc loader produced an x86-64 level report: {}",
            failures.join("; ")
        ));
    }
}

/// What:
///  `FixedBaseImageLoader` answers every loader read with one fixed report or failure.
/// Why:
///  Unit and fixture tests select the CPU level without depending on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readLoader = async () => report;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixedBaseImageLoader {
    /// The report text or the loader-unavailable sentence.
    pub report: Result<String, String>,
}

/// What:
///  `impl BaseImageLoader for FixedBaseImageLoader` answers every read with its stored report or failure,
///  ignoring the runtime it is handed.
/// Why:
///  a test selects the CPU level or the unavailable-loader case without starting a loader on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readLoader = async () => report;
/// ```
impl BaseImageLoader for FixedBaseImageLoader {
    /// Return the fixed report clone.
    fn read_loader_report(
        &self,
        _runtime: &mut FuzzCommandRuntime<'_>,
    ) -> Result<String, String> {
        return self.report.clone();
    }
}
