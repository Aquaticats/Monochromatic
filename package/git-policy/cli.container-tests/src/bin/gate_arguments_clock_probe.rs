//! A disposable local-stamp probe for the gate argument fixture tests.
//! Prints the local stamp of one epoch-millisecond argument under the process time zone.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` returns status 2 for a bad argument and the stamp's own refusal as failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;
/// Import the time types that place an instant on the clock.
///
/// What:
///     `Duration` is a length of time,
///     `SystemTime` is a moment on the wall clock,
///     and `UNIX_EPOCH` is the zero moment of that clock (1970-01-01 UTC);
///     their sibling `Instant` is a monotonic moment that cannot be printed as a date.
/// Why:
///     the probe turns its epoch-millisecond argument into a `SystemTime` to hand to `local_stamp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date(milliseconds).toLocaleString();
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the local stamp formatter the probe exists to exercise.
///
/// What:
///     `local_stamp` formats one moment as the local date and time text under the process time zone,
///     or refuses with the error the probe prints.
/// Why:
///     the gate argument tests run the probe in a chosen `TZ` to see the stamp the program forms for that time zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { localStamp } from './gate-arguments-unit-name.ts';
/// ```
use git_policy_cli_container_tests::gate_arguments_unit_name::local_stamp;

/// Main program of the disposable clock probe.
fn main() -> ExitCode {
    let argument: String = match std::env::args().nth(1) {
        Some(found) => found,
        None => {
            eprintln!("usage: gate_arguments_clock_probe <epoch-milliseconds>");
            return ExitCode::from(2);
        }
    };
    let milliseconds: i64 = match argument.parse::<i64>() {
        Ok(found) => found,
        Err(_error) => {
            eprintln!("the epoch-millisecond argument is not a whole number");
            return ExitCode::from(2);
        }
    };
    let moment: SystemTime = if milliseconds >= 0 {
        UNIX_EPOCH + Duration::from_millis(milliseconds.unsigned_abs())
    } else {
        UNIX_EPOCH - Duration::from_millis(milliseconds.unsigned_abs())
    };
    match local_stamp(moment) {
        Ok(stamp) => {
            println!("{stamp}");
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("{}", error.message());
            return ExitCode::FAILURE;
        }
    }
}
