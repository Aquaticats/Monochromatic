//! What:
//!  The three parts of the doctor's own report that a short report counts instead of printing:
//!  the Git LFS shims,
//!  the fsmonitor line that says it is off as decided,
//!  and the size of the saved discarded copies.
//! Why:
//!  None of them needs a person,
//!  and each is printed whole when every line is asked for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const shimReport = theShimsToExplain(shims, counted);
//! ```

/// The words of the fsmonitor line that needs nobody.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_fsmonitor::OFF_AS_DECIDED;
/// The explanation of the shims the long report prints.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::render_lfs_shims;
/// The words of a line that only states how much is saved.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_report::SAVED_COPIES_STATED;
/// What:
///  `RefCell` is a box whose contents can be changed through a shared reference,
///  checked while the program runs.
/// Why:
///  The counted lines are written while the viewpoint that carries the list is only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: any object a caller holds can be changed.
/// ```
use std::cell::RefCell;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;

/// The explanation of the shims,
/// or nothing with them counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = counted ? (counted.push(...), '') : renderLfsShims(shims);
/// ```
pub(super) fn the_shims_to_explain(
    shims: &[PathBuf],
    counted: Option<&RefCell<Vec<String>>>,
) -> Vec<u8> {
    // What:     `match` on the pair of whether there are shims and whether the report is short.
    //           `borrow_mut` takes the list of counted lines for writing.
    // Why:      shims need nobody, so a short report counts them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (shims.length === 0) return [];
    // ```
    return match (shims.is_empty(), counted) {
        (true, _) => Vec::new(),
        (false, Some(list)) => {
            list.borrow_mut().push(format!(
                "doctor: Git LFS shim hooks, byte for byte: {}",
                shims.len()
            ));
            Vec::new()
        }
        (false, None) => render_lfs_shims(shims),
    };
}

/// The fsmonitor line,
/// or nothing with it counted where it says it is off as decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return counted && line.includes(OFF_AS_DECIDED) ? (counted.push(...), '') : line;
/// ```
pub(super) fn the_fsmonitor_line_to_print(
    line: String,
    counted: Option<&RefCell<Vec<String>>>,
) -> String {
    // What:     the `if` after the pattern narrows the arm to lines that hold these words.
    // Why:      a finding about fsmonitor needs a person and stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (counted && line.includes(OFF_AS_DECIDED)) { ... }
    // ```
    return match counted {
        Some(list) if line.contains(OFF_AS_DECIDED) => {
            list.borrow_mut()
                .push(String::from("doctor: fsmonitor: off as decided"));
            String::new()
        }
        _ => line,
    };
}

/// What:
///  The discarded-copies lines a person has to read:
///  with a short report,
///  a line that only states how much is saved is counted and dropped.
/// Why:
///  A problem with a saved copy needs a person;
///  its size does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = countTheSavedCopies(report, counted);
/// ```
pub(super) fn count_the_saved_copies(
    report: String,
    counted: Option<&RefCell<Vec<String>>>,
) -> String {
    // What:     `let ... else` leaves at once when there is no list, so the report stays whole.
    // Why:      `--every-line` hands over none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!counted) return report;
    // ```
    let Some(list) = counted else {
        return report;
    };
    let mut kept: String = String::new();
    let mut stated: usize = 0;
    // `split_inclusive` walks the lines and leaves each its line feed.
    for line in report.split_inclusive('\n') {
        if line.contains(SAVED_COPIES_STATED) {
            stated += 1;
        } else {
            // `push_str` appends the line to the text kept.
            kept.push_str(line);
        }
    }
    if stated != 0 {
        list.borrow_mut().push(format!(
            "doctor: discarded copies: folders holding saves: {stated}"
        ));
    }
    return kept;
}
