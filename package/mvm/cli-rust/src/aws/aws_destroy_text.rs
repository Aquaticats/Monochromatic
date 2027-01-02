//! What:
//!     Words the AWS destroy lines,
//!     refusals and failure sentences today's program prints.
//! Why:
//!     Every refusal and info line must keep today's exact words after `mvm: `,
//!     and the AWS machine name rule is narrower than mvm's shared rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/destroy.ts, machine-name.ts and kept-on-this-computer.ts
//! ```

/// Import the environment reader for the logger's warning switch.
/// What:
///     `std::env::var` reads one UTF-8 variable.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     Today's logger drops a warning line when `MONOCHROMATIC_WARN` is `false`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.MONOCHROMATIC_WARN.
/// ```
use std::env;

/// Import the stdout and stderr writers and flush call.
/// What:
///     `std::io::Write` gives `write_all` and `flush` to a stream handle.
///     Its sibling `std::fmt::Write` writes into a `String` instead of a stream.
/// Why:
///     Each info line reaches a reader at once,
///     and warnings go to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stdout.write and process.stderr.write.
/// ```
use std::io::Write;

/// Import the clock types for logger timestamps.
/// What:
///     `SystemTime` is wall-clock time and `UNIX_EPOCH` names its zero.
///     Their sibling `Instant` is monotonic and measures spans.
/// Why:
///     Each logger line starts with the wall-clock moment it was logged at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now().
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the UTC ISO 8601 timestamp formatter today's logger prints.
/// What:
///     `format_iso_millis` writes milliseconds since the epoch as `toISOString` does.
///     Its sibling is the parser that reads such a moment back.
/// Why:
///     Each info and warning line starts with the moment in today's exact shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date(Date.now()).toISOString();
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::format_iso_millis;

/// Import today's shared name check for the first refusal sentence.
/// What:
///     `invalid_name_message` answers the `invalid VM name` sentence or nothing when the shared rule accepts a name.
///     Its sibling is the AWS-only alphabet and length rule below.
/// Why:
///     `validateAwsName` runs today's shared `validateName` before its own narrower check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateName } from '../../config.ts';
/// ```
use crate::checking_and_wording_a_destroy::machine_name_validation::invalid_name_message;

/// Longest an AWS machine's name may be after `mvm-`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_MAX_NAME_LENGTH = 51;
/// ```
const AWS_MAX_NAME_LENGTH: usize = 51;

/// Prefix that mvm puts before every machine name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
const VM_PREFIX: &str = "mvm-";

/// Whether today's logger would drop a warning line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const warnSuppressed = () => process.env.MONOCHROMATIC_WARN === 'false';
/// ```
fn warn_suppressed() -> bool {
    return env::var("MONOCHROMATIC_WARN").as_deref() == Ok("false");
}

/// Write one logger line with its level and moment to one stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logLine({ level, message, toStderr }) { const text = `[${level}] [${new Date().toISOString()}] [mvm] ${message}\n`; (toStderr ? process.stderr : process.stdout).write(text); }
/// ```
fn log_line(
    level: &str,
    message: &str,
    to_stderr: bool,
) {
    // What: milliseconds since the Unix epoch now, or zero on a clock before it.
    // Why:  today's logger formats its timestamp the same way.
    let millis: i64 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(span) => i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        Err(_) => 0,
    };
    // What: the complete line with level,
    // moment and the single `[mvm]` tag the root logger adds.
    // Why:  every other byte matches today's logged line.
    let line: String = format!(
        "[{level}] [{}] [mvm] {message}\n",
        format_iso_millis(millis)
    );
    if to_stderr {
        let mut err = std::io::stderr().lock();
        let _ = err.write_all(line.as_bytes());
        let _ = err.flush();
        return;
    }
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes());
    let _ = out.flush();
    return;
}

/// Write one AWS destroy info line to standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// l.info(message);
/// ```
pub(crate) fn say_info(message: String) {
    // What: the info line.
    // Why:  destroy progress is logged at the info level.
    log_line("info", message.as_str(), false);
}

/// Write one AWS destroy warning line to standard error unless warnings are suppressed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// l.warn(message);
/// ```
pub(crate) fn say_warn(message: String) {
    if warn_suppressed() {
        return;
    }
    // What: the warning line.
    // Why:  a fallback read warns that it asks the `aws` command.
    log_line("warn", message.as_str(), true);
}

/// Today's refusal for a name no AWS machine may have,
/// or nothing when it is valid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateAwsName(name) { validateName(name); if (name.length > 51 || ![...name].every(c => /[a-z0-9-]/.test(c))) throw new Error(`an AWS machine's name holds lowercase letters, digits and hyphens, at most 51 characters, and "${name}" does not: choose another name`); }
/// ```
pub(crate) fn aws_name_error(name: &str) -> Option<String> {
    // What: the shared refusal sentence,
    // or nothing when the shared rule accepts the name.
    // Why:  today's AWS check first runs the shared `validateName`.
    if let Some(message) = invalid_name_message(name) {
        return Some(message);
    }
    let allowed: bool = name.len() <= AWS_MAX_NAME_LENGTH
        && name.chars().all(|character| {
            return character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-';
        });
    if allowed {
        return None;
    }
    return Some(format!(
        "an AWS machine's name holds lowercase letters, digits and hyphens, at most {AWS_MAX_NAME_LENGTH} characters, and \"{name}\" does not: choose another name"
    ));
}

/// Today's refusal of the identifier reading on the AWS backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('the aws backend ends a machine by the name mvm gave it: name it, as mvm --backend aws destroy <name>');
/// ```
pub(crate) fn by_id_refusal() -> String {
    return String::from(
        "the aws backend ends a machine by the name mvm gave it: name it, as mvm --backend aws destroy <name>",
    );
}

/// Today's sentence for a destroy whose regions did not all confirm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failures = ...; throw new Error(`Amazon did not confirm every machine terminated, so one may still stand and bill; run the same destroy again, and if it still does not confirm end it in the AWS console: ${failures.join('; ')}`);
/// ```
pub(crate) fn terminate_failure_sentence(failures: &[String]) -> String {
    return format!(
        "Amazon did not confirm every machine terminated, so one may still stand and bill; run the same destroy again, and if it still does not confirm end it in the AWS console: {}",
        failures.join("; ")
    );
}

/// Join unread regions as today's failure sentence writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadWords = (unread) => unread.map((entry) => `${entry.region} (${entry.reason})`).join('; ');
/// ```
pub(crate) fn unread_words(unread: &[(String, String)]) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(unread.len());
    for (region, reason) in unread {
        parts.push(format!("{region} ({reason})"));
    }
    return parts.join("; ");
}

/// Today's sentence when a region holding a possible machine did not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`a machine named ${word} may still stand and bill in a region that did not answer: ${unreadWords}; run the same destroy again when the region answers`);
/// ```
pub(crate) fn unread_sentence(
    name: &str,
    unread: &[(String, String)],
) -> String {
    return format!(
        "a machine named {name} may still stand and bill in a region that did not answer: {}; run the same destroy again when the region answers",
        unread_words(unread)
    );
}

/// Today's sentence when nothing stood under the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`no mvm-managed AWS machine named ${word} stands in any enabled region: run mvm --backend aws list to see the machines that stand, or mvm --backend aws create ${word} to make one`);
/// ```
pub(crate) fn no_machine_sentence(name: &str) -> String {
    return format!(
        "no mvm-managed AWS machine named {name} stands in any enabled region: run mvm --backend aws list to see the machines that stand, or mvm --backend aws create {name} to make one"
    );
}

/// Today's sentence refusing to remove a folder holding a local machine's records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the aws backend leaves ${folder} alone: it holds a local machine's records, so the machine named ${name} belongs to the libvirt backend, and \`mvm --backend libvirt destroy ${name}\` is what removes it`);
/// ```
pub(crate) fn local_machine_sentence(
    folder: &str,
    name: &str,
) -> String {
    return format!(
        "the aws backend leaves {folder} alone: it holds a local machine's records, so the machine named {name} belongs to the libvirt backend, and `mvm --backend libvirt destroy {name}` is what removes it"
    );
}

/// Today's sentence for a machine record file that holds no machine record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`${recordPath(name)} holds no record of a machine; remove it by hand`);
/// ```
pub(crate) fn wrong_record_sentence(path: &str) -> String {
    return format!("{path} holds no record of a machine; remove it by hand");
}

/// The full machine name today's destroy lines print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${VM_PREFIX}${name}`;
/// ```
pub(crate) fn full_machine_name(name: &str) -> String {
    return format!("{VM_PREFIX}{name}");
}
