//! What became of the controls whose first run in a try asked for a btrfs folder.
//!
//! A control that needs Btrfs says so itself:
//! on any other file system it fails with `ASKS_FOR_BTRFS` in its message.
//! The guest runs every selected control once,
//! runs exactly those again on its btrfs folder,
//! and writes one line that says so between the two outputs.
//! Reading that line takes their first failure back,
//! and the counts are compared,
//! so a control that asked and did not run on Btrfs is never counted as passed.

/// The words with which every control that needs Btrfs fails on another file system.
///
/// The wrapper's test support writes them in three places,
/// which a control of this crate reads.
pub(crate) const ASKS_FOR_BTRFS: &str = "needs a btrfs fixture root";
/// The start of the line before the output of the second run.
pub(crate) const RUN_AGAIN_PREFIX: &str = "BTRFS CONTROLS RUN AGAIN: ";
/// The start of the line that says no second run was possible.
pub(crate) const LEFT_OUT_PREFIX: &str = "BTRFS CONTROLS LEFT OUT: ";

/// The controls that asked for Btrfs and what became of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskedForBtrfs = { asked: string[]; chosen: number; ranAgain?: number; leftOutBecause?: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AskedForBtrfs {
    /// The controls whose first failure asked for a btrfs folder,
    /// in the order of the log.
    pub asked: Vec<String>,
    /// How many of them the guest counted.
    pub chosen: u64,
    /// How many tests nextest reported for the second run.
    pub ran_again: Option<u64>,
    /// Why there was no second run,
    /// when the machine could not make a btrfs folder.
    pub left_out_because: Option<String>,
}

/// The judgement a try's verdict asks these controls for.
impl AskedForBtrfs {
    /// What keeps a try with these controls from being green.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const problem = leftOut ? 'left out' : asked !== chosen || asked !== ranAgain ? 'counts differ' : undefined;
    /// ```
    pub fn problem(&self) -> Option<String> {
        let asked: usize = self.asked.len();
        if let Some(reason) = self.left_out_because.as_deref() {
            return Some(format!(
                "{asked} controls were left out for want of Btrfs: {reason}"
            ));
        }
        let ran_again: u64 = self.ran_again.unwrap_or(0);
        let every_count_agrees: bool = u64::try_from(asked)
            .is_ok_and(|count| return count == self.chosen && count == ran_again);
        if every_count_agrees {
            return None;
        }
        return Some(format!(
            "{asked} controls asked for Btrfs, the guest chose {} of them and {ran_again} ran on it",
            self.chosen
        ));
    }
}

/// Read the guest's line about the controls that asked for Btrfs,
/// or nothing for any other line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = btrfsLineOf('BTRFS CONTROLS LEFT OUT: 2 (no module)');
/// ```
pub(crate) fn btrfs_line_of(line: &str) -> Option<AskedForBtrfs> {
    let trimmed: &str = line.trim();
    if let Some(count) = trimmed.strip_prefix(RUN_AGAIN_PREFIX) {
        return Some(AskedForBtrfs {
            chosen: count.trim().parse::<u64>().unwrap_or(0),
            ..AskedForBtrfs::default()
        });
    }
    let rest: &str = trimmed.strip_prefix(LEFT_OUT_PREFIX)?;
    let (count, reason): (&str, &str) = match rest.split_once(" (") {
        Some((number, tail)) => (number, tail.strip_suffix(')').unwrap_or(tail)),
        None => (rest, "the guest gave no reason"),
    };
    return Some(AskedForBtrfs {
        chosen: count.trim().parse::<u64>().unwrap_or(0),
        left_out_because: Some(reason.trim().to_owned()),
        ..AskedForBtrfs::default()
    });
}

/// Take the controls whose failure asked for Btrfs out of the red ones and answer their names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = reds.filter((name) => messages.get(name)?.some((line) => line.includes(ASKS_FOR_BTRFS)));
/// ```
pub(crate) fn take_the_reds_that_asked(
    reds: &mut Vec<String>,
    messages: &mut Vec<(String, Vec<String>)>,
) -> Vec<String> {
    let mut asked: Vec<String> = Vec::new();
    for (name, lines) in messages.iter() {
        if lines
            .iter()
            .any(|line| return line.contains(ASKS_FOR_BTRFS))
        {
            asked.push(name.clone());
        }
    }
    reds.retain(|name| return !asked.contains(name));
    messages.retain(|(name, _lines)| return !asked.contains(name));
    return asked;
}
