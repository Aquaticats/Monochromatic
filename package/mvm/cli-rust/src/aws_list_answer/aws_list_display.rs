//! What:
//!     Prints Amazon's listing rows and side lines in today's columns and words.
//! Why:
//!     A prefix listing names only its round's machines,
//!     a duplicate name prints the machine's Amazon id,
//!     and a narrow terminal uses a one-space name column.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts: showRows
//! ```

/// Import the terminal-width reader clap's `wrap_help` already brings.
/// What:
///     `terminal_size_of` asks one file descriptor for its terminal size and answers
///     nothing when it is not a terminal,
///     and `Width` is the column count it answers.
///     Its sibling `terminal_size` falls back to stderr and stdin,
/// which Node's `process.stdout.columns` does not.
/// Why:
///     Today's listing reads only standard output's columns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stdout.columns.
/// ```
use terminal_size::{
    Width,
    terminal_size_of,
};

/// Import the JavaScript string length helper.
/// What:
///     `utf16_length` counts UTF-16 code units as JavaScript's `string.length` does.
///     Its sibling `str::len` counts UTF-8 bytes.
/// Why:
///     Today's padding and column widths measure JavaScript string lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const length = (text: string) => text.length;
/// ```
use crate::beam_text_masking::utf16_length;

/// Import the map from machine name to worktree words.
/// What:
///     `HashMap` looks up worktree words by machine name in constant expected time.
///     Its sibling `BTreeMap` keeps keys sorted instead of hashed.
/// Why:
///     Each printed row asks whether a record names its machine's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktrees = new Map<string, string>();
/// ```
use std::collections::HashMap;

/// Smallest column width today's listing gives machine names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_COL_WIDTH = 24;
/// ```
const NAME_COL_WIDTH: usize = 24;

/// Columns today's listing keeps free beside the name column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OTHER_COLUMNS_WIDTH = 50;
/// ```
const OTHER_COLUMNS_WIDTH: usize = 50;

/// Terminal width assumed when standard output is not a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_TERMINAL_COLUMNS = 120;
/// ```
const DEFAULT_TERMINAL_COLUMNS: usize = 120;

/// One Amazon machine as the listing prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsRow = { identifier: string; name: string; region: string; state: string; terminatesAt?: string; vcpus?: number; memoryGiB?: number };
/// ```
pub(crate) struct AwsRow {
    /// Amazon's id of the machine,
    /// printed when another row shares its name.
    pub(crate) identifier: String,
    /// Name without the `mvm-` prefix.
    pub(crate) name: String,
    /// Zone the machine stands in,
    /// or its region when the zone is empty.
    pub(crate) region: String,
    /// State Amazon reported.
    pub(crate) state: String,
    /// End time from the machine's tag,
    /// when it carries one.
    pub(crate) terminates_at: Option<String>,
    /// Virtual CPUs the machine has,
    /// when Amazon reported cores and threads.
    pub(crate) vcpus: Option<f64>,
    /// Memory in GiB from the local record,
    /// when it names this machine.
    pub(crate) memory_gib: Option<f64>,
}

/// Read standard output's terminal width,
/// or today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terminalColumns = process.stdout.columns ?? 120;
/// ```
fn terminal_columns() -> usize {
    if let Some((Width(columns), _)) = terminal_size_of(std::io::stdout()) {
        return usize::from(columns);
    }
    return DEFAULT_TERMINAL_COLUMNS;
}

/// Pad a name cell to a column width,
/// measuring JavaScript string length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const padName = (name, width) => name.padEnd(width);
/// ```
fn pad_name(
    name: &str,
    width: usize,
) -> String {
    let length: usize = utf16_length(name);
    if length >= width {
        return name.to_owned();
    }
    let mut padded: String = String::with_capacity(name.len() + (width - length));
    padded.push_str(name);
    for _ in 0..(width - length) {
        padded.push(' ');
    }
    return padded;
}

/// Print one listing's rows and side lines in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showRows({ vms, prefix, complete, worktrees }): [string, string] { ... }
/// ```
pub(crate) fn show_aws_rows(
    rows: &[AwsRow],
    prefix: Option<&str>,
    complete: bool,
    worktrees: &HashMap<String, String>,
) -> Result<(String, String), String> {
    let (shown, left_out): (Vec<&AwsRow>, usize) = match prefix {
        Some(word) => {
            if word.is_empty() {
                return Err(String::from(
                    "the prefix is empty, and an empty prefix shows every round's machines: name the two letters and the hyphen your machines begin with, as yd-",
                ));
            }
            let mut matching: Vec<&AwsRow> = Vec::new();
            for row in rows {
                if row.name.starts_with(word) {
                    matching.push(row);
                }
            }
            let omitted: usize = rows.len() - matching.len();
            (matching, omitted)
        }
        None => {
            let mut every: Vec<&AwsRow> = Vec::with_capacity(rows.len());
            for row in rows {
                every.push(row);
            }
            (every, 0)
        }
    };
    if shown.is_empty() {
        if !complete {
            return Ok((String::new(), String::new()));
        }
        let line: &str = if prefix.is_none() {
            "no VMs found\n"
        } else {
            "no VM begins this round's prefix\n"
        };
        return Ok((String::new(), String::from(line)));
    }
    let mut natural_width: usize = 0;
    for row in shown.iter() {
        let length: usize = utf16_length(row.name.as_str()) + 1;
        if length > natural_width {
            natural_width = length;
        }
    }
    let terminal_width: usize = terminal_columns();
    let name_col_width: usize = if terminal_width >= (natural_width + OTHER_COLUMNS_WIDTH) {
        if natural_width > NAME_COL_WIDTH {
            natural_width
        } else {
            NAME_COL_WIDTH
        }
    } else {
        1
    };
    let mut rows_per_name: HashMap<String, usize> = HashMap::new();
    for row in shown.iter() {
        let count: usize = rows_per_name.get(row.name.as_str()).copied().unwrap_or(0);
        rows_per_name.insert(row.name.clone(), count + 1);
    }
    let mut stdout: String = String::new();
    for row in shown {
        let name_cell: String = if name_col_width == 1 {
            format!("{} ", row.name)
        } else {
            pad_name(row.name.as_str(), name_col_width)
        };
        let mut size_parts: Vec<String> = Vec::new();
        if let Some(vcpus) = row.vcpus {
            size_parts.push(format!("{vcpus} vCPUs"));
        }
        if let Some(memory_gib) = row.memory_gib {
            size_parts.push(format!("{memory_gib} GiB"));
        }
        let size: String = size_parts.join(", ");
        let size_clause: String = if size.is_empty() {
            String::new()
        } else {
            format!("  ({size})")
        };
        let region_clause: String = format!("  in {}", row.region);
        let gone_clause: String = match row.terminates_at.as_ref() {
            Some(terminates_at) => format!("  gone at {terminates_at}"),
            None => String::new(),
        };
        let from_worktree: String = match worktrees.get(row.name.as_str()) {
            Some(worktree) => format!("  made in {worktree}"),
            None => String::new(),
        };
        let shared_name: bool = rows_per_name.get(row.name.as_str()).copied().unwrap_or(0) >= 2;
        let identifier_clause: String = if shared_name {
            format!("  {}", row.identifier)
        } else {
            String::new()
        };
        stdout.push_str(
            format!(
                "{name_cell}{}{size_clause}{region_clause}{gone_clause}{from_worktree}{identifier_clause}\n",
                row.state
            )
            .as_str(),
        );
    }
    let stderr: String = if left_out > 0 {
        format!(
            "other rounds' machines are not shown: their names do not begin this round's prefix ({left_out} left out)\n"
        )
    } else {
        String::new()
    };
    return Ok((stdout, stderr));
}
