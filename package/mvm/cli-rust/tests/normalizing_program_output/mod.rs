#![allow(dead_code)]
//! What:
//!     Removes from a program's output what two runs at different moments cannot share.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Replace the timestamp of every info line with `TIME`.
/// What:
///     `fn normalized_info_times` keeps every byte of a stream except the clock reading inside `[info] [<ISO>]`,
/// which two runs at different moments cannot share.
///     Its sibling is comparing the other fields exactly.
/// Why:
///     Today's logger prints the moment it logged at,
///     so both programs' lines are compared byte for byte outside that one token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalize = (text) => text.replace(/^\[info\] \[[^\]]+\] /gm, '[info] [TIME] ');
/// ```
pub(crate) fn normalized_info_times(text: &str) -> String {
    // What: the text rebuilt line by line.
    // Why:  only lines that start with the logger's info prefix change.
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if let Some(rest) = line.strip_prefix("[info] [")
            && let Some(end) = rest.find("] ")
        {
            // Keep the logger level, put `TIME` where the clock stood and append the message.
            out.push_str("[info] [TIME] ");
            out.push_str(&rest[end + 2..]);
            continue;
        }
        out.push_str(line);
    }
    return out;
}

/// Remove logger notices a loaded host can add to a program's standard error.
/// What:
///     `fn without_logger_notices` drops every line starting `logger notice:`.
///     Its sibling is `normalized_info_times`,
/// which removes the clock reading from stdout.
/// Why:
///     Today's logger prints that notice when its own file probe misses its five-second bound on a busy disk,
///     which is not a word of the destroy's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutLoggerNotices = (text) => text.split('\n').filter((line) => !line.startsWith('logger notice:')).join('\n');
/// ```
pub(crate) fn without_logger_notices(text: &str) -> String {
    let mut out = String::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("logger notice:") {
            continue;
        }
        out.push_str(line);
    }
    return out;
}
