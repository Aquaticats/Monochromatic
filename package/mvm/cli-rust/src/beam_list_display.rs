//! What:
//!     Prints Beam's listing rows and side lines in today's columns and words.
//! Why:
//!     A listing with a prefix names only this round's machines and counts the rest,
//!     and a narrow terminal uses a one-space name column.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts: showRows
//! ```

/// Import the I/O traits and failure kind the runner and terminal width read.
/// What:
///     `ErrorKind` names a failure class such as `NotFound`,
///     `Read` collects pipe bytes,
///     and `IsTerminal` tells whether standard output is a terminal.
///     Their siblings are `io::Error` (a failure value) and `BufRead` (line reads).
/// Why:
///     An absent provider-record folder is no hand-over,
///     both pipes are drained while Beam runs,
///     and a terminal width chooses today's name column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable } from 'node:stream';
/// // Built in: process.stdout.isTTY and process.stdout.columns.
/// ```
use std::io::IsTerminal as _;

/// Import the prefix every machine name mvm owns begins with.
/// What:
///     `VM_PREFIX` is the text `mvm-` today's rows and names carry before the round's own name.
///     Its sibling is the round's own prefix the caller passes with `--prefix`.
/// Why:
///     The displayed name drops this prefix and keeps the round's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VM_PREFIX } from './config.ts';
/// ```
use crate::beam_list_reading::VM_PREFIX;

/// Import one displayed Beam machine.
/// What:
///     `Machine` holds the unprefixed name,
/// lower-cased state and optional sizes.
///     Its sibling is today's `VmInfo`.
/// Why:
///     Every printed row is built from one machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { VmInfo } from './list.ts';
/// ```
use crate::beam_list_reading::Machine;

/// Import the JavaScript string length helper.
/// What:
///     `utf16_length` counts UTF-16 code units,
/// as JavaScript's `string.length` does.
///     Its sibling is `str::len`,
/// which counts UTF-8 bytes.
/// Why:
///     Today's padding and column widths measure JavaScript string lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const length = (text: string) => text.length;
/// ```
use crate::beam_text_masking::utf16_length;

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

/// Read standard output's terminal width,
/// or today's default.
/// What:
///     `fn terminal_columns() -> usize` answers standard output's terminal width
///     when it is a terminal,
///     else today's default of 120.
///     Its sibling is Node's `process.stdout.columns ?? 120`.
/// Why:
///     Today's name column width depends on the terminal's width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const terminalColumns = process.stdout.columns ?? 120;
/// ```
fn terminal_columns() -> usize {
    if !std::io::stdout().is_terminal() {
        return DEFAULT_TERMINAL_COLUMNS;
    }
    // What: a zeroed terminal-size structure filled by the ioctl call.
    // Why:  the kernel writes the terminal's rows and columns into it.
    let mut size: libc::winsize = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `size` is a valid writable winsize for this process's standard output,
    // and TIOCGWINSZ only writes that structure.
    let result: i32 = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut size) };
    if result == 0 && size.ws_col > 0 {
        return usize::from(size.ws_col);
    }
    return DEFAULT_TERMINAL_COLUMNS;
}

/// Pad a name cell to a column width,
/// measuring JavaScript string length.
/// What:
///     `fn pad_name(name: &str, width: usize) -> String` adds spaces until the name's UTF-16 length reaches `width`,
///     or leaves it whole when it is longer.
///     Its sibling is JavaScript's `string.padEnd`.
/// Why:
///     Today's rows align names in the column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const padName = (name, width) => name.padEnd(width);
/// ```
fn pad_name(
    name: &str,
    width: usize,
) -> String {
    // What: how many UTF-16 units the name occupies.
    // Why:  padding adds spaces to reach the chosen column width.
    let length: usize = utf16_length(name);
    if length >= width {
        return name.to_owned();
    }
    // What: the name with the needed trailing spaces appended.
    // Why:  every name cell in the listing has the same width.
    let mut padded: String = String::with_capacity(name.len() + (width - length));
    padded.push_str(name);
    for _ in 0..(width - length) {
        padded.push(' ');
    }
    return padded;
}

/// Print one listing's rows and side lines in today's words.
/// What:
///     `fn show_rows` applies the prefix rule,
///     pads names to today's column,
///     prints one row per machine and the left-out count when a prefix hid machines.
///     Its sibling is TypeScript's `showRows` for the fields Beam fills.
/// Why:
///     A listing with a prefix names only this round's machines and counts the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showRows({ vms, prefix, complete }) { ... }
/// ```
pub(crate) fn show_rows(
    machines: &[Machine],
    prefix: Option<&str>,
    complete: bool,
) -> Result<(String, String), String> {
    // What: the machines this listing shows and how many the prefix left out.
    // Why:  every printed row and the count come from these.
    let (shown, left_out): (Vec<&Machine>, usize) = match prefix {
        Some(word) => {
            if word.is_empty() {
                return Err(String::from(
                    "the prefix is empty, and an empty prefix shows every round's machines: name the two letters and the hyphen your machines begin with, as yd-",
                ));
            }
            // What: the machines whose unprefixed name begins the prefix.
            // Why:  a round reads only its own machines from a shared listing.
            let mut matching: Vec<&Machine> = Vec::new();
            for machine in machines {
                // What: this machine's display name, without the mvm prefix.
                // Why:  round prefixes stand after the tool's own prefix.
                let display_name: &str = machine
                    .full_name
                    .strip_prefix(VM_PREFIX)
                    .unwrap_or(machine.full_name.as_str());
                if display_name.starts_with(word) {
                    matching.push(machine);
                }
            }
            let omitted: usize = machines.len() - matching.len();
            (matching, omitted)
        }
        None => {
            let mut every: Vec<&Machine> = Vec::with_capacity(machines.len());
            for machine in machines {
                every.push(machine);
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
    // What: the widest machine name plus one space.
    // Why:  today's name column is at least this wide when the terminal has room.
    let mut natural_width: usize = 0;
    for machine in shown.iter() {
        // What: this row's name length plus the separating space.
        // Why:  the column fits every printed name.
        let length: usize = utf16_length(
            machine
                .full_name
                .strip_prefix(VM_PREFIX)
                .unwrap_or(machine.full_name.as_str()),
        ) + 1;
        if length > natural_width {
            natural_width = length;
        }
    }
    // What: the width the terminal leaves for this listing.
    // Why:  a narrow terminal uses a one-space name column.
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
    // What: the standard output lines accumulated for every row.
    // Why:  the caller prints them all at once.
    let mut stdout: String = String::new();
    for machine in shown {
        // What: this machine's prefixed display name without the mvm prefix.
        // Why:  its cell and size clauses use the unprefixed name.
        let display_name: &str = machine
            .full_name
            .strip_prefix(VM_PREFIX)
            .unwrap_or(machine.full_name.as_str());
        // What: the name cell, padded in a wide terminal and one space wide in a narrow one.
        // Why:  the name stays the row's first column.
        let name_cell: String = if name_col_width == 1 {
            format!("{display_name} ")
        } else {
            pad_name(display_name, name_col_width)
        };
        // What: the size clauses joined by a comma and space.
        // Why:  today's row prints each positive size and nothing for an absent one.
        let mut size_parts: Vec<String> = Vec::new();
        if let Some(vcpus) = machine.vcpus {
            size_parts.push(format!("{} vCPUs", vcpus));
        }
        if let Some(memory_gib) = machine.memory_gib {
            size_parts.push(format!("{} GiB", memory_gib));
        }
        let size: String = size_parts.join(", ");
        // What: the size clause with parentheses, empty when there is no size.
        // Why:  today's row omits the clause when Beam gave neither number.
        let size_clause: String = if size.is_empty() {
            String::new()
        } else {
            format!("  ({size})")
        };
        stdout.push_str(format!("{name_cell}{}{size_clause}\n", machine.status).as_str());
    }
    // What: the side line counting machines the prefix hid, empty when none were hidden.
    // Why:  a round reads the count without any other round's name.
    let stderr: String = if left_out > 0 {
        format!(
            "other rounds' machines are not shown: their names do not begin this round's prefix ({left_out} left out)\n"
        )
    } else {
        String::new()
    };
    return Ok((stdout, stderr));
}
