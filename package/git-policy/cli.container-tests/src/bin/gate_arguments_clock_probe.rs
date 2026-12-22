//! A disposable local-stamp probe for the gate argument fixture tests.
//! Prints the local stamp of one epoch-millisecond argument under the process time zone.

use std::process::ExitCode;
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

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
