//! The lines of a program's log that report a failure.

/// What:
///     The lines of a program's log that report a failure:
///     an error from the program's own logging,
///     a crash,
///     an error `main` returned,
///     or a GLib error or critical message.
///     `Vec<&str>` is a growable list of borrowed lines,
///     and `<'a>` says the lines live as long as the log they are cut from.
/// Why:
///     A program can exit 0 after a start that went wrong;
///     the test expects no such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesReportingAFailure(log: string): string[]
/// ```
pub fn lines_reporting_a_failure<'a>(log: &'a str) -> Vec<&'a str> {
    // What:     `.lines()` walks the text line by line, `.filter` keeps the lines the closure
    //           (`|line|` names its argument) answers true for, and `.collect()` gathers them into the list.
    //           `.iter().any(...)` asks whether one of the marks fits.
    //           In \`return ... || ...\` the \`||\` is "or", as in TS.
    // Why:      An empty list is a start without complaint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return log.split('\n').filter((line) =>
    //   [' ERROR ', 'panicked at', '-ERROR **', '-CRITICAL **'].some((mark) => line.includes(mark))
    //   || line.startsWith('Error:'));
    // ```
    return log
        .lines()
        .filter(|line| {
            return [" ERROR ", "panicked at", "-ERROR **", "-CRITICAL **"]
                .iter()
                .any(|mark| return line.contains(mark))
                || line.starts_with("Error:");
        })
        .collect();
}
