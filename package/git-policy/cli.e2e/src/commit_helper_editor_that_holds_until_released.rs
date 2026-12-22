//! What:
//!  The holding editor program the concurrent suite makes a commit open.
//! Why:
//!  Git runs this executable while preparing a commit;
//!  it writes a `<token>.editor` marker,
//!  waits until its release file appears or its maximum wait elapses,
//!  and then writes the scripted message to the message file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // HOLDING_EDITOR_PROGRAM in './hook-program-fixture.ts'
//! ```

use crate::commit_helper_program_environment::HelperEnvironment;
use crate::commit_helper_marker_barrier::{
    barrier_elapsed_milliseconds,
    release_path,
    wait_until_released_or_deadline,
    write_marker,
};
use crate::seeded_random_number_text::trim_javascript_whitespace;
use std::io;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The marker point word the holding editor writes on start.
/// Why:
///  Scenarios wait for `<token>.editor` before they release the editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// token + '.editor'
/// ```
pub const HOLDING_EDITOR_MARKER_POINT: &str = "editor";

/// What:
///  The format of the message the holding editor writes.
/// Why:
///  The editor replaces the message file with this one line naming its token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'e2e editor commit [' + token + ']\n'
/// ```
pub fn holding_editor_message(token: &str) -> String {
    return format!("e2e editor commit [{token}]\n");
}

/// What:
///  Parse the holding editor maximum wait spelling the way `Number(text)` does.
/// Why:
///  The TypeScript uses `Number(process.env.E2E_EDITOR_MAX_MS || '60000')`;
///  a missing,
///  empty,
///  invalid or negative value yields an immediate write,
///  and a positive value waits for that many milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text)
/// ```
fn javascript_number(text: &str) -> f64 {
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    match trimmed {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        "NaN" => return f64::NAN,
        _ => {}
    }
    let radix_prefixed: Option<(&str, u32)> = trimmed
        .strip_prefix("0x")
        .or_else(|| return trimmed.strip_prefix("0X"))
        .map(|digits| return (digits, 16))
        .or_else(|| {
            return trimmed
                .strip_prefix("0b")
                .or_else(|| return trimmed.strip_prefix("0B"))
                .map(|digits| return (digits, 2))
        })
        .or_else(|| {
            return trimmed
                .strip_prefix("0o")
                .or_else(|| return trimmed.strip_prefix("0O"))
                .map(|digits| return (digits, 8))
        });
    if let Some((digits, radix)) = radix_prefixed {
        return match u128::from_str_radix(digits, radix) {
            Ok(value) => value as f64,
            Err(_) => f64::NAN,
        };
    }
    return trimmed.parse::<f64>().unwrap_or(f64::NAN);
}

/// What:
///  Run the holding editor with the system clock and standard sleeps.
/// Why:
///  The executable uses the process clock;
///  tests with an injected clock call the sibling entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the top-level script of HOLDING_EDITOR_PROGRAM
/// ```
pub fn run_holding_editor(
    message_file: Option<&Path>,
    environment: &HelperEnvironment,
) -> io::Result<()> {
    let start: Instant = Instant::now();
    let mut now_milliseconds = || {
        return barrier_elapsed_milliseconds(start);
    };
    let mut sleep = |duration: Duration| {
        return std::thread::sleep(duration);
    };
    return run_holding_editor_with_clock(
        message_file,
        environment,
        &mut now_milliseconds,
        &mut sleep,
    );
}

/// What:
///  Run the holding editor with a supplied elapsed-time source and sleep.
/// Why:
///  The maximum wait must be testable without a real minute-long wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOLDING_EDITOR_PROGRAM body with Date.now and pause injected
/// ```
pub fn run_holding_editor_with_clock(
    message_file: Option<&Path>,
    environment: &HelperEnvironment,
    now_milliseconds: &mut dyn FnMut() -> u64,
    sleep: &mut dyn FnMut(Duration),
) -> io::Result<()> {
    let token: String = environment.token_or_untokened();
    let marker_directory: &Path = environment.marker_directory_or_error()?;
    let markers: PathBuf = environment.resolve_against_current_directory(marker_directory);
    write_marker(&markers, &token, HOLDING_EDITOR_MARKER_POINT)?;
    let release: PathBuf = release_path(&markers, &token, HOLDING_EDITOR_MARKER_POINT);
    let maximum_word: String = environment.editor_max_milliseconds_word();
    let maximum_milliseconds: f64 = javascript_number(&maximum_word);
    wait_until_released_or_deadline(
        &release,
        maximum_milliseconds,
        now_milliseconds,
        sleep,
    );
    let Some(resolved_message_file) = message_file else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "holding editor needs the message file path as its first argument",
        ));
    };
    let message_path: PathBuf =
        environment.resolve_against_current_directory(resolved_message_file);
    std::fs::write(message_path, holding_editor_message(&token))?;
    return Ok(());
}
