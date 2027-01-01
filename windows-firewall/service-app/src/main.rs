//! What:
//!     The `wfwc-svc.exe` program entry point.
//! Why:
//!     On Windows it installs,
//!     starts,
//!     stops,
//!     removes or runs the firewall service;
//!     on other systems it compiles as a small refusal so the crate's Linux tests can run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // if (process.platform === "win32") runWindowsEntryPoint(); else console.error("Windows only");
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `main` is the process entry point.
///     It returns `Result<(), Box<dyn std::error::Error>>` so a startup failure exits non-zero.
/// Why:
///     The Windows service control manager and the command line both start this binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): void { ... }
/// ```
fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    {
        return windows_entry::run();
    }
    #[cfg(not(windows))]
    {
        // `eprintln!` writes the one refusal line to standard error on non-Windows builds.
        eprintln!("wfwc-svc runs on Windows only");
        // `exit(1)` ends the program with a failure, so nobody takes the refusal for a success.
        std::process::exit(1);
    }
}

/// What:
///     `windows_entry` holds the Windows-only entry point module.
/// Why:
///     Keeping every Windows import inside this module lets the Linux test build skip them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (process.platform === "win32") { ... }
/// ```
#[cfg(windows)]
mod windows_entry {
    /// What:
    ///     `run` parses the command line and runs the matching service action.
    /// Why:
    ///     One binary both manages the service and serves as its process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function run(): void { ... }
    /// ```
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        // `std::env::args()` reads the command words as owned UTF-8 strings.
        let arguments: Vec<String> = std::env::args().collect();
        return wfwc_service_app::win::run_command_line(arguments.as_slice());
    }
}
