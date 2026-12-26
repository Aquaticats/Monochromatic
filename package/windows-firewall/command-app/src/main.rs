//! What:
//!     The `wfwc.exe` program entry point.
//! Why:
//!     On Windows it runs the commands against the Windows host;
//!     on other systems it compiles as a small refusal so the Linux tests can run.

/// What:
///     `main` is the process entry point that returns the command's exit code.
/// Why:
///     Exit codes 0,
///     1 and 2 tell scripts whether work was done,
///     not done or not understood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number { ... }
/// ```
fn main() {
    #[cfg(windows)]
    {
        let code: i32 = windows_entry::run();
        std::process::exit(code);
    }
    #[cfg(not(windows))]
    {
        // `eprintln!` writes the one refusal line to standard error on non-Windows builds.
        eprintln!("wfwc runs on Windows only");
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
    ///     `run` reads the arguments and releases an elevated data file or runs the commands.
    /// Why:
    ///     The raised part is started with one fixed internal option and a data file path we made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function run(): number { const args = process.argv; if (args[1] === '--apply-confirmed') return applyDataFile(args[2]); return runCli(args); }
    /// ```
    pub fn run() -> i32 {
        // `std::env::args()` reads the command words as owned UTF-8 strings.
        let arguments: Vec<String> = std::env::args().collect();
        // Planted cost for the speed test: this loop adds processor cycles to every help answer.
        const PLANTED_COST_ITERATIONS: u64 = 100_000_000;
        if arguments.iter().any(|word| return word == "--help") {
            let mut planted: u64 = 1;
            for _ in 0..PLANTED_COST_ITERATIONS {
                planted = std::hint::black_box(
                    planted
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407),
                );
            }
            let _ = std::hint::black_box(planted);
        }
        return wfwc_command_app::win::run_program(arguments.as_slice());
    }
}
