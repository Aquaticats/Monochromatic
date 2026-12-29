//! Reading the btrfs controls a try left out and why,
//! from the summary lines its guest wrote after the tests.

/// The prefix of one line naming a btrfs control that was left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leftOutPrefix = 'BTRFS LEFT OUT: ';
/// ```
const LEFT_OUT_PREFIX: &str = "BTRFS LEFT OUT: ";
/// The prefix of the line naming how many controls were left out and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summaryPrefix = 'BTRFS CONTROLS LEFT OUT: ';
/// ```
const SUMMARY_PREFIX: &str = "BTRFS CONTROLS LEFT OUT: ";

/// What a try's log says about the btrfs controls its guest left out
/// because no folder could be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BtrfsLeftOut = { controls: string[]; count: number; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BtrfsLeftOut {
    /// The selected btrfs control names that were not run,
    /// in the order the guest named them.
    pub controls: Vec<String>,
    /// How many controls the guest's summary counted as left out.
    pub count: u64,
    /// Why the btrfs folder could not be made,
    /// as the guest's last reason line said.
    pub reason: String,
}

/// An empty record whose counts and reason the summary line will fill.
fn empty_btrfs_left_out() -> BtrfsLeftOut {
    return BtrfsLeftOut {
        controls: Vec::new(),
        count: 0,
        reason: String::new(),
    };
}

/// Read one guest log line into the btrfs left-out record
/// when it names a control or the summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBtrfsLeftOutLine(current, line) { ... }
/// ```
pub fn read_btrfs_left_out_line(
    current: &mut Option<BtrfsLeftOut>,
    line: &str,
) {
    let trimmed: &str = line.trim();
    if let Some(name) = trimmed.strip_prefix(LEFT_OUT_PREFIX) {
        let left: &mut BtrfsLeftOut = current.get_or_insert_with(empty_btrfs_left_out);
        let control: &str = name.trim();
        let mut present: bool = false;
        for existing in &left.controls {
            if existing == control {
                present = true;
                break;
            }
        }
        if !control.is_empty() && !present {
            left.controls.push(control.to_owned());
        }
        return;
    }
    let Some(rest) = trimmed.strip_prefix(SUMMARY_PREFIX) else {
        return;
    };
    let (count_text, reason_text): (&str, &str) = match rest.split_once(" (") {
        Some((count, tail)) => (count.trim(), tail.strip_suffix(')').unwrap_or(tail).trim()),
        None => (rest.trim(), ""),
    };
    let Ok(count) = count_text.parse::<u64>() else {
        return;
    };
    let left: &mut BtrfsLeftOut = current.get_or_insert_with(empty_btrfs_left_out);
    left.count = count;
    left.reason = reason_text.to_owned();
}
