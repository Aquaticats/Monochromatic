//! What:
//!     Finds whether a line names one of the machines a listing holds.
//! Why:
//!     A label counts only unbroken,
//!     so `zz-live-one-guest-build.log` names `zz-live-one` while `zz-live-onex` does not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-live-names.ts
//! ```

/// What:
///     The test for whether a character continues a label.
/// Why:
///     A live label counts only when no letter or digit touches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { extendsALabel } from './branch-scan-characters.ts';
/// ```
use crate::characters::extends_a_label;

/// What:
///     Whether one name stands unbroken somewhere in a line.
/// Why:
///     A label continued by a letter or digit is another machine's label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAnUnbrokenOccurrence({ line: 'zz-live-onex', name: 'zz-live-one' }); // false
/// ```
fn holds_an_unbroken_occurrence(
    line: &str,
    name: &str,
) -> bool {
    if name.is_empty() {
        return false;
    }
    let bytes = line.as_bytes();
    let name_length = name.len();
    let mut from: usize = 0;
    while from + name_length <= bytes.len() {
        let relative = match line[from..].find(name) {
            Some(found) => found,
            None => return false,
        };
        let at = from + relative;
        let before = if at == 0 { None } else { Some(bytes[at - 1]) };
        let after = bytes.get(at + name_length).copied();
        if !before.is_some_and(extends_a_label) && !after.is_some_and(extends_a_label) {
            return true;
        }
        from = at + 1;
        while from < bytes.len() && !line.is_char_boundary(from) {
            from += 1;
        }
    }
    return false;
}

/// What:
///     Whether a line names one of the machines a listing holds.
/// Why:
///     The scan reports the label of any machine that is alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsALiveName({ line: 'zz-live-one-guest-build.log', names: ['zz-live-one'] });
/// ```
pub fn holds_a_live_name(
    line: &str,
    names: &[String],
) -> bool {
    for name in names {
        if holds_an_unbroken_occurrence(line, name.as_str()) {
            return true;
        }
    }
    return false;
}
