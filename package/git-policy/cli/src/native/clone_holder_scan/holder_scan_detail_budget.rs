//! What:
//!  The findings one holder scan may still list,
//!  and whether it ran out.
//! Why:
//!  The count belongs beside the scan that spends it,
//!  in a file of its own.
//!  Nothing here reads `/proc` or decides what a line says:
//!  it only says how many lines are left.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const budget = { left: 1024, exceeded: false };
//! ```

/// What:
///  The findings one scan may still list,
///  and whether it ran out.
/// Why:
///   Every finding costs one line of the result's text,
///  so the writer and its reader share one budget rather than two guesses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const budget = { left: 1024, exceeded: false };
/// ```
pub(super) struct DetailBudget {
    /// How many more findings may be listed.
    pub(super) left: usize,
    /// Whether a finding was refused because none was left.
    pub(super) exceeded: bool,
}

impl DetailBudget {
    /// A budget of `lines` findings.
    pub(super) fn new(lines: usize) -> Self {
        return DetailBudget {
            left: lines,
            exceeded: false,
        };
    }

    /// Take one line for a finding,
    /// or answer that none is left.
    pub(super) fn take(&mut self) -> bool {
        if self.left == 0 {
            self.exceeded = true;
            return false;
        }
        self.left -= 1;
        return true;
    }
}
