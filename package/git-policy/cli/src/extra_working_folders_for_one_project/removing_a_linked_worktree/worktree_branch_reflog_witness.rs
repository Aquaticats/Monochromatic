//! What:
//!  The held-before parse of one witness reflog text.
//! Why:
//!  Keeping it beside the reflog reader holds that file under the code-line budget.

/// What:
///  What a witness's reflog gives for the held-before question.
/// Why:
///  A missing reflog,
///  an unreadable start and a readable value are the three answers the caller needs.
pub(crate) enum WitnessBefore {
    /// No reflog stands for the witness.
    NoReflog,
    /// The oldest line is younger than the branch's move and its start commit cannot be read.
    UnreadableStart,
    /// The witness did not exist before the branch's move.
    NoBefore,
    /// The commit the witness held at the last line before the branch's move.
    Value(String),
}

/// What:
///  The witness reflog answer:
///  its before value and the new values of another line in the same second.
/// Why:
///  A line left in the same second,
///  other than a push or the landing,
///  is a tie for the destination and a fetch for a remote-tracking branch.
pub(crate) struct WitnessReflog {
    /// The commit the witness held before the branch's move.
    pub(crate) before: WitnessBefore,
    /// The new values of lines in the same second that were not skipped.
    pub(crate) same_second_values: Vec<String>,
}

/// Whether one reflog line in the same second is skipped as a push or the landing itself.
fn line_skips_same_second(
    line: &[u8],
    old: &[u8],
    next: &[u8],
    skip_push: bool,
    landing_move: Option<super::worktree_branch_reflog_tip_move::MergeMove<'_>>,
) -> bool {
    if skip_push
        && let Some(at) = line
            .iter()
            .position(super::worktree_branch_reflog_tip_move::is_tab)
        && line.get(at + 1..) == Some(b"update by push".as_slice())
    {
        return true;
    }
    return match landing_move {
        Some(skipped) => old == skipped.from.as_bytes() && next == skipped.to.as_bytes(),
        None => false,
    };
}

/// Parse one witness reflog text for the held-before question.
pub(crate) fn witness_before_in_text(
    text: &[u8],
    second: i64,
    skip_push: bool,
    landing_move: Option<super::worktree_branch_reflog_tip_move::MergeMove<'_>>,
) -> WitnessReflog {
    if text.is_empty() {
        return WitnessReflog {
            before: WitnessBefore::NoReflog,
            same_second_values: Vec::new(),
        };
    }
    let mut last_before: Option<String> = None;
    let mut oldest_old: Option<String> = None;
    let mut oldest_line_read: bool = false;
    let mut oldest_unreadable: bool = false;
    let mut same_second_values: Vec<String> = Vec::new();
    for line in text.split(super::worktree_branch_reflog_tip_move::is_line_end) {
        let Some((old, next)) = super::worktree_branch_reflog_tip_move::moved_between(line) else {
            continue;
        };
        let second_of_line: Option<i64> =
            super::worktree_branch_reflog_tip_move::reflog_line_second(line);
        // Only the oldest line says what the witness held before its reflog began:
        // when that line makes the witness, a later line's start is a state of its own time.
        if !oldest_line_read {
            oldest_line_read = true;
            match std::str::from_utf8(old).ok() {
                Some(value) if !super::worktree_branch_reflog_tip_move::is_no_commit(old) => {
                    oldest_old = Some(value.to_owned());
                }
                Some(_) => {}
                None => oldest_unreadable = true,
            }
        }
        if let Some(line_second) = second_of_line
            && line_second < second
            && let Ok(value) = std::str::from_utf8(next)
        {
            last_before = Some(value.to_owned());
        }
        if second_of_line == Some(second) {
            let skipped: bool = line_skips_same_second(line, old, next, skip_push, landing_move);
            if !skipped && let Ok(value) = std::str::from_utf8(next) {
                same_second_values.push(value.to_owned());
            }
        }
    }
    let before: WitnessBefore = match last_before {
        Some(value) => WitnessBefore::Value(value),
        None => match oldest_old {
            Some(value) => WitnessBefore::Value(value),
            None if oldest_unreadable => WitnessBefore::UnreadableStart,
            None => WitnessBefore::NoBefore,
        },
    };
    return WitnessReflog {
        before,
        same_second_values,
    };
}

/// The controls of this parse stay out of the release executable.
#[cfg(test)]
#[path = "worktree_branch_reflog_witness_tests.rs"]
mod tests;
