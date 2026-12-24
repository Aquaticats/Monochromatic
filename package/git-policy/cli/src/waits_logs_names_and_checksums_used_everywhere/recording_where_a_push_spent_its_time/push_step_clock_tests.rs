//! Controls for the clock of one push,
//! and the reading of a push's journal line that the controls of the service share.

/// What:
///     The names of the step fields of a push's line,
///     in the order the line writes them.
///     `[&str; 7]` is an array of seven borrowed strings whose length is part of its type,
///     not a growable `Vec<String>`.
/// Why:
///     A control reads each of them out of a captured line,
///     so a field the line lost fails by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_FIELDS = ['plan_ms', /* ... */ 'after_push_ms'] as const;
/// ```
const STEP_FIELDS: [&str; 7] = [
    "plan_ms",
    "verified_ms",
    "lfs_query_ms",
    "pointer_scan_ms",
    "lfs_upload_ms",
    "git_push_ms",
    "after_push_ms",
];

/// What:
///     What one line says about the time of a push.
///     `u128` (not `u64`) is what `Duration::as_millis` answers.
/// Why:
///     The controls compare numbers,
///     not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushLine = { pushMs: number; steps: number[]; gitLfs: string };
/// ```
#[derive(Debug)]
pub(crate) struct PushLine {
    /// The whole push.
    pub(crate) push_ms: u128,
    /// One number per name of `STEP_FIELDS`,
    /// in that order.
    pub(crate) steps: [u128; 7],
    /// The word of `git_lfs=`.
    pub(crate) git_lfs: String,
}

impl PushLine {
    /// The time of the step the line calls `field`.
    pub(crate) fn step(
        &self,
        field: &str,
    ) -> u128 {
        // `.position` answers where the name stands, and `.expect` ends the control for a name that is no step.
        let at: usize = STEP_FIELDS
            .iter()
            .position(|named| {
                return *named == field;
            })
            .expect("a step the line has");
        return self.steps[at];
    }
}

/// What:
///     The value written after `name=` in a line,
///     up to the next space or colon.
/// Why:
///     An absent field has to end the control with the line in front of the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = (line, name) => new RegExp(` ${name}=([^ :]+)`).exec(line)![1];
/// ```
fn value_of<'a>(
    line: &'a str,
    name: &str,
) -> &'a str {
    // The leading space keeps `push_ms=` from matching the end of `git_push_ms=`.
    let marker: String = format!(" {name}=");
    let Some((_, after)) = line.split_once(marker.as_str()) else {
        panic!("the line has no {name}: {line}");
    };
    return after.split([' ', ':']).next().unwrap_or_default();
}

/// What:
///     Reads the time fields of a push's line and checks that the steps add up to the whole.
///     Each number is cut to whole milliseconds on its own,
///     so the steps may fall short of the whole by less than one millisecond per step and never exceed it.
/// Why:
///     Every control of a line asks this,
///     whichever way its push went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAddingUp(line: string): PushLine
/// ```
pub(crate) fn read_adding_up(line: &str) -> PushLine {
    // `.parse::<u128>()` turns the digits into a number, and a field that is not one ends the control.
    let number = |name: &str| {
        return value_of(line, name)
            .parse::<u128>()
            .expect("a whole number of milliseconds");
    };
    let mut steps: [u128; 7] = [0; 7];
    for (at, name) in STEP_FIELDS.iter().enumerate() {
        steps[at] = number(name);
    }
    let push_ms: u128 = number("push_ms");
    let sum: u128 = steps.iter().sum();
    assert!(
        sum <= push_ms && push_ms - sum < STEP_FIELDS.len() as u128,
        "the steps add up to the whole but for rounding, {sum} against {push_ms}: {line}"
    );
    return PushLine {
        push_ms,
        steps,
        git_lfs: value_of(line, "git_lfs").to_owned(),
    };
}
