//! What:
//!     The one plain line mvm prints when a process died for memory.
//! Why:
//!     The caller reads how much memory the machine had and which option gives it more.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! memoryKillLineIfAny({ memoryGiB, memoryKills });
//! ```

/// Import JavaScript number formatting.
/// What:
///     `javascript_number_text` writes a number as JavaScript's `String` does.
///     Its sibling `format!` writes Rust's spelling,
/// which differs on large numbers.
/// Why:
///     The line names the machine's memory with JavaScript's `String(memoryGiB)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(memoryGiB);
/// ```
use crate::numbers_as_javascript_writes_them::javascript_number_text;

/// What:
///     Build the line telling the caller the machine ran out of memory,
///     or nothing when no process was killed for memory.
/// Why:
///     A run that lost a process to memory says how much memory it had and what option gives more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// memoryKillLineIfAny({ memoryGiB, memoryKills });
/// ```
pub fn memory_kill_line_if_any(
    memory_gib: Option<f64>,
    memory_kills: f64,
) -> Option<String> {
    if memory_kills < 1.0 {
        return None;
    }
    // How much memory the machine had, in words.
    let had = match memory_gib {
        Some(memory) => format!("{} GiB of memory", javascript_number_text(memory)),
        None => String::from("the memory it was made with"),
    };
    return Some(format!(
        "mvm: the machine ran out of memory while the command ran: it had {had}, so a process was killed for memory; pass --memory with a larger number to give it more"
    ));
}
