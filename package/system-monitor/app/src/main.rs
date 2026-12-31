//! What:
//!     The program Monochromatic System Monitor.
//! Why:
//!     Everything it does is in the library beside this file,
//!     where it can be tested.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { parseArguments, run } from './lib.ts';
//! await run();
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     Answers the command line before the window opens:
///     `--version`,
///     `--licenses` and `--help` print and end with status 0,
///     an unknown argument prints a refusal on standard error and ends with status 2,
///     and no argument starts the window.
///     An error of the window is printed with everything that led to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = parseArguments(process.argv.slice(2));
/// if (request === 'printVersion') { console.log(VERSION_LINE); return; }
/// if (request === 'printLicenses') { writeNotices(process.stdout); return; }
/// if (request === 'printHelp') { process.stdout.write(HELP_TEXT); return; }
/// await run();
/// ```
fn main() -> anyhow::Result<()> {
    // What: `args_os` reads the arguments as the operating system passed them; `skip(1)` leaves out the program name.
    // Why: A name that is not UTF-8 still has to reach the refusal message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments: string[] = process.argv.slice(2);
    // ```
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // What: `match parse_arguments(&arguments)` answers a refusal before any window, log or home folder is touched.
    // Why: A mistyped option needs a failing status and a plain message, not a failed window start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = parseArguments(arguments); // throws a message on a refusal
    // ```
    let request = match system_monitor_app::parse_arguments(&arguments) {
        Ok(request) => request,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    // What: `match request` prints the answer for an information option, or opens the window.
    // Why: None of the printing paths touches Slint, a display, a graphics card or the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (request) {
    //   case 'printVersion': console.log(VERSION_LINE); return;
    //   case 'printLicenses': writeNotices(process.stdout); return;
    //   case 'printHelp': process.stdout.write(HELP_TEXT); return;
    //   default: await run();
    // }
    // ```
    return match request {
        system_monitor_app::Request::OpenWindow => system_monitor_app::run(),
        system_monitor_app::Request::PrintVersion => {
            println!("{}", system_monitor_app::VERSION_LINE);
            Ok(())
        }
        system_monitor_app::Request::PrintLicenses => {
            system_monitor_app::write_notices(&mut std::io::stdout().lock())?;
            Ok(())
        }
        system_monitor_app::Request::PrintHelp => {
            print!("{}", system_monitor_app::HELP_TEXT);
            Ok(())
        }
    };
}
