//! The lines of a program's log that report a failure.

/// What:
///     A fixed list of four borrowed texts.
///     `[&str; 4]` is a list of exactly four;
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     A line holding one of them reports a failure:
///     an error from the program's own logging,
///     a crash,
///     or a GLib error or critical message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKS = [' ERROR ', 'panicked at', '-ERROR **', '-CRITICAL **'] as const;
/// ```
const MARKS: [&str; 4] = [" ERROR ", "panicked at", "-ERROR **", "-CRITICAL **"];

/// What:
///     Answers whether one line holds a mark,
///     or is the line Rust prints when `main` returns an error.
///     `&&str` is borrowed borrowed text,
///     the shape `.filter` hands each line in;
///     `->` names the type of the answer.
/// Why:
///     A function with a name takes the place of a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportsAFailure(line: string): boolean
/// ```
fn reports_a_failure(line: &&str) -> bool {
    // What:     `for mark in MARKS` walks the list, and `.contains` asks whether the line holds the text.
    //           `return true` leaves the function at once.
    // Why:      One mark is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const mark of MARKS) if (line.includes(mark)) return true;
    // ```
    for mark in MARKS {
        if line.contains(mark) {
            return true;
        }
    }
    // `.starts_with` asks about the beginning of the line.
    return line.starts_with("Error:");
}

/// What:
///     The lines of a program's log that report a failure.
///     `Vec<&str>` is a growable list of borrowed lines,
///     the sibling of a fixed list,
///     and `<'a>` says the lines live as long as the log they are cut from.
///     `pub` offers the function to the tests.
/// Why:
///     A program can exit 0 after a start that went wrong;
///     the window tests expect no such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesReportingAFailure(log: string): string[]
/// ```
pub fn lines_reporting_a_failure<'a>(log: &'a str) -> Vec<&'a str> {
    // What:     `.lines()` walks the text line by line, `.filter` keeps the lines the function answers true
    //           for, and `.collect()` gathers them into the list.
    // Why:      An empty list is a start without complaint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return log.split('\n').filter(reportsAFailure);
    // ```
    return log.lines().filter(reports_a_failure).collect();
}
