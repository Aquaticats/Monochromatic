//! What:
//!     Where a command phase leaves the caller's command exit status and how its text is parsed.
//! Why:
//!     A provider whose stream ends before the status arrives reads this file in the still-running machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-command-status.ts
//! ```

/// What:
///     Import the path join Node uses for the status file beside the run's Git configuration.
/// Why:
///     A test using a sandbox folder keeps the status file in that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use crate::scripts_that_run_in_the_machine::shell_words_and_guest_paths::posix_join;

/// What:
///     Import the file name inside the marker folder.
/// Why:
///     The status path is this name joined to the folder holding the run's Git configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_COMMAND_STATUS_FILE_NAME } from './run-commit-command-status.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::RUN_COMMIT_COMMAND_STATUS_FILE_NAME;

/// What:
///     The command status file beside one run's Git configuration file.
/// Why:
///     A test with a sandbox folder keeps the status file there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandStatusPathIn(directory: string): string {
///   return join(directory, RUN_COMMIT_COMMAND_STATUS_FILE_NAME);
/// }
/// ```
pub(crate) fn command_status_path_in(directory: &str) -> String {
    return posix_join(directory, RUN_COMMIT_COMMAND_STATUS_FILE_NAME);
}

/// What:
///     Highest exit status a guest process may report.
/// Why:
///     A number above 255 fits no exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_EXIT_STATUS = 255;
/// ```
const MAX_EXIT_STATUS: u16 = 255;

/// What:
///     Whether one byte of the status text is an ASCII digit.
/// Why:
///     Only a text of digits alone can hold a whole status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAsciiDigit(byte: number): boolean { return byte >= 48 && byte <= 57; }
/// ```
fn is_ascii_digit_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///     Parses one guest status text into an exit status,
///     or answers nothing when it holds no whole status from zero to 255.
/// Why:
///     A second connection reads the status file and must tell a real status from any other text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandStatusFromText(text: string): number | typeof NO_COMMAND_STATUS {
///   if (text === '') return NO_COMMAND_STATUS;
///   const status = Number(text);
///   if (!Number.isInteger(status) || status < 0 || status > 255 || String(status) !== text) return NO_COMMAND_STATUS;
///   return status;
/// }
/// ```
pub fn command_status_from_text(text: &str) -> Option<u8> {
    if text.is_empty() || !text.bytes().all(is_ascii_digit_byte) {
        return None;
    }
    let parsed = text.parse::<u16>();
    let Ok(status) = parsed else {
        return None;
    };
    if status > MAX_EXIT_STATUS || status.to_string() != text {
        return None;
    }
    return u8::try_from(status).ok();
}
