//! What:
//! How long the line of a tool takes to go into a long start file and out of it again.
//! Why:
//! Start files grow over years,
//! and every command of `init` reads all four of them.
//! A walk that looks at the whole file again for each line would be felt there first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('how fast a line goes into a long start file', () => {});
//! ```

/// What:
/// Spans of time and a clock that only goes forward.
/// Why:
/// Two sizes of a file are timed in turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { performance } from 'node:perf_hooks';
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// The tool,
/// the shells and the functions that change the text of a start file.
/// Why:
/// They are what is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addTheLine, removeTheLine, Shell, Tool } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    changing_a_start_file::{
        add_the_line,
        remove_the_line,
    },
    the_shells::Shell,
};

/// The lines of the shorter file,
/// which is already longer than any start file a person writes.
const LINES: usize = 5_000;

/// How many times longer the other file is.
const TIMES_LONGER: usize = 8;

/// How often each size is timed.
/// The quickest turn counts,
/// because everything else on the computer can only add to it.
const TURNS: usize = 7;

/// What:
/// The most that the longer file may take,
/// as a multiple of the shorter one.
/// Why:
/// One look at each line takes about `TIMES_LONGER`,
/// and a look at all lines for each line takes the square of it.
/// The bound stands between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES = TIMES_LONGER * 3;
/// ```
const MOST_TIMES: f64 = TIMES_LONGER as f64 * 3.0;

/// A start file with this many lines of a person.
fn start_file(lines: usize) -> String {
    return "alias something='a program with some words' # as people write it\n".repeat(lines);
}

/// The time of adding the line and taking it out again,
/// which has to give the same text back.
fn time_of_one_turn(
    tool: &Tool,
    text: &str,
) -> Duration {
    let started: Instant = Instant::now();
    let with_it: String = add_the_line(tool, Shell::Bash, text);
    let without_it: String = remove_the_line(tool, Shell::Bash, &with_it);
    let taken: Duration = started.elapsed();
    assert_ne!(with_it, text);
    assert_eq!(without_it, text);
    return taken;
}

/// A file eight times as long takes about eight times as long,
/// and not sixty-four times.
#[test]
fn a_longer_start_file_takes_longer_only_by_its_length() {
    let tool: Tool = Tool::new(
        "sample-tool",
        "# Loads the hook of sample-tool. To change that, type: sample-tool init",
        "sample-tool init",
        &Shell::ALL,
    );
    let short: String = start_file(LINES);
    let long: String = start_file(LINES * TIMES_LONGER);
    let mut best_short: Duration = Duration::MAX;
    let mut best_long: Duration = Duration::MAX;
    for _ in 0..TURNS {
        best_short = best_short.min(time_of_one_turn(&tool, &short));
        best_long = best_long.min(time_of_one_turn(&tool, &long));
    }
    let times: f64 = best_long.as_secs_f64() / best_short.as_secs_f64();
    println!(
        "{LINES} lines: {best_short:?}, {} lines: {best_long:?}, {times:.1} times",
        LINES * TIMES_LONGER
    );
    assert!(
        times < MOST_TIMES,
        "{times:.1} times as long for {TIMES_LONGER} times the lines"
    );
}
