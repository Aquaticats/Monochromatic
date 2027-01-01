//! Controls for the clock of one push,
//! and the reading of a push's journal line that the controls of the service share.

#[cfg(test)]
use super::push_step_clock::{
    GitLfsWord,
    PushStep,
    PushStepClock,
    enter,
    git_lfs_started,
    scan_said,
};
#[cfg(test)]
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::await_it;
#[cfg(test)]
use std::time::Duration;

/// What:
///     The names of the step fields of a push's line,
///     in the order the line writes them.
///     `&[&str]` is a borrowed list of borrowed strings whose length the compiler counts,
///     not a growable `Vec<String>`.
/// Why:
///     A control reads each of them out of a captured line,
///     so a field the line lost fails by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_FIELDS = ['plan_ms', /* ... */ 'after_push_ms'] as const;
/// ```
const STEP_FIELDS: &[&str] = &[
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
pub struct PushLine {
    /// The whole push.
    pub push_ms: u128,
    /// One number per name of `STEP_FIELDS`,
    /// in that order.
    pub steps: Vec<u128>,
    /// The word of `git_lfs=`.
    pub git_lfs: String,
}

impl PushLine {
    /// The time of the step the line calls `field`.
    pub fn step(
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
pub fn read_adding_up(line: &str) -> PushLine {
    // `.parse::<u128>()` turns the digits into a number, and a field that is not one ends the control.
    let number = |name: &str| {
        return value_of(line, name)
            .parse::<u128>()
            .expect("a whole number of milliseconds");
    };
    let mut steps: Vec<u128> = Vec::new();
    for name in STEP_FIELDS {
        steps.push(number(name));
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

/// The line of a clock that ran `push`.
#[cfg(test)]
fn line_after<F: std::future::Future>(push: F) -> PushLine {
    let clock = PushStepClock::starting();
    let _answer = await_it(clock.timing(push));
    return read_adding_up(format!(" {}", clock.close().fields()).as_str());
}

/// A step's time is the time between it and the next one,
/// a step entered twice adds up,
/// and a step never entered is 0.
#[cfg(test)]
#[test]
fn each_stretch_of_a_push_is_charged_to_the_step_that_ran() {
    const WAIT: Duration = Duration::from_millis(60);
    let line: PushLine = line_after(async {
        tokio::time::sleep(WAIT).await;
        enter(PushStep::GitPush);
        tokio::time::sleep(WAIT).await;
        enter(PushStep::AfterPush);
        enter(PushStep::GitPush);
        tokio::time::sleep(WAIT).await;
    });
    assert!(line.step("plan_ms") >= WAIT.as_millis(), "{line:?}");
    assert!(line.step("git_push_ms") >= 2 * WAIT.as_millis(), "{line:?}");
    for field in [
        "verified_ms",
        "lfs_query_ms",
        "pointer_scan_ms",
        "lfs_upload_ms",
    ] {
        assert_eq!(line.step(field), 0, "{field}: {line:?}");
    }
    assert_eq!(line.git_lfs, "not_started");
}

/// A scan's word counts only when `git-lfs` starts,
/// and a decline stays on the line although a later upload found its objects.
#[cfg(test)]
#[test]
fn the_word_about_git_lfs_is_the_first_decline_of_an_upload_that_ran() {
    let none: PushLine = line_after(async {
        scan_said(GitLfsWord::ScanGaveUp);
    });
    assert_eq!(none.git_lfs, "not_started");
    let found: PushLine = line_after(async {
        scan_said(GitLfsWord::FoundObjects);
        git_lfs_started();
    });
    assert_eq!(found.git_lfs, "found_objects");
    let declined: PushLine = line_after(async {
        scan_said(GitLfsWord::FoundObjects);
        git_lfs_started();
        scan_said(GitLfsWord::ScanGaveUp);
        git_lfs_started();
        scan_said(GitLfsWord::NoLayout);
        git_lfs_started();
        scan_said(GitLfsWord::FoundObjects);
        git_lfs_started();
    });
    assert_eq!(declined.git_lfs, "scan_gave_up");
}

/// A push nobody times runs its steps all the same.
#[cfg(test)]
#[test]
fn the_marks_of_a_push_without_a_clock_do_nothing() {
    enter(PushStep::GitPush);
    scan_said(GitLfsWord::NoLayout);
    git_lfs_started();
}
