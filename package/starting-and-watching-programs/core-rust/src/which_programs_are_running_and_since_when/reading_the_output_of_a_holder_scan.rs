//! What:
//!  Parsers of the holder-scan output that is not `/proc`:
//!  `lsof -F pcDi` records and the
//!       Restart Manager script lines,
//!  both matched to a lock by device and inode.
//! Why:
//!  The parsers are pure text functions,
//!  so their controls run on every host,
//!  whichever scan
//!      produced the text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! parseLsofFields(output); parseRestartManagerOutput(output);
//! ```

/// The holder record type the parsers produce.
use crate::which_programs_are_running_and_since_when::holder_scan_evidence::Holder;
/// The largest whole number a double holds exactly,
/// which every PID these records name must stay under.
use crate::which_programs_are_running_and_since_when::when_a_process_started::SAFE_INTEGER_LIMIT;

/// What:
///  `fn positive_safe_integer(text: &str) -> Option<i64>` is the positive whole number an all-digit text spells,
///  or nothing.
///  `Option<i64>` is "a number,
///  or nothing";
///  `i64` is the signed 64-bit integer whose sibling `u64` could not hold
///  the negative answers this reader refuses anyway,
///  and whose other sibling `i32` is narrower than a PID on this platform can be.
/// Why:
///  A scan prints its process numbers as decimal text,
///  and a text that is not one,
///  a zero,
///  or a number past the largest a double holds exactly is no PID any record of ours can name.
/// Gotcha:
///  This is not `str::parse` alone:
///  leading zeros are read as a number as they were,
///  and only ASCII digits count,
///  where `parse` would refuse a leading `+` as well but accept nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const positiveSafeInteger = (text: string): number | undefined => {
///   if (!/^[0-9]+$/.test(text)) return undefined;
///   const value = Number(text);
///   return Number.isSafeInteger(value) && value > 0 ? value : undefined;
/// };
/// ```
fn positive_safe_integer(text: &str) -> Option<i64> {
    // What: `bytes().all(..)` answers whether every byte is an ASCII digit, and `!` flips that answer.
    // Why:  `parse::<i64>` would also accept a leading `+` or `-` and trailing whitespace, which no PID text holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!/^[0-9]+$/.test(text)) return undefined;
    // ```
    if text.is_empty() || !text.bytes().all(|byte| return byte.is_ascii_digit()) {
        return None;
    }
    // What: `parse::<i64>()` gives the number or the overflow `Err`, and `ok()?` turns that into nothing.
    // Why:  a text longer than a number of this type could hold is no number either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = Number(text);
    // ```
    let value: i64 = text.parse::<i64>().ok()?;
    // What: `(1..=SAFE_INTEGER_LIMIT)` is the inclusive range of the numbers this reader accepts.
    // Why:  a zero names no process, and a number past the limit was refused by the incumbent's own check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(value >= 1 && value <= Number.MAX_SAFE_INTEGER)) return undefined;
    // ```
    if !(1..=SAFE_INTEGER_LIMIT).contains(&value) {
        return None;
    }
    // What: `Some(value)` wraps the accepted number in the present variant of `Option`.
    // Why:  the caller reads a PID only when the text spelled one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Some(value);
}

/// What:
///  One `lsof -F pcDi` process record:
///  its PID,
///  command and the device and inode of every
///       listed file (each field present when parsable).
/// Why:
///   `LsofProcess`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LsofProcess = { pid: number; command?: string; files: { device?: bigint; inode?: bigint }[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LsofProcess {
    /// Process ID as `Number` reads it;
    ///  `None` when it is not a number.
    pub(crate) pid: Option<i64>,
    /// Command name.
    pub(crate) command: Option<String>,
    /// Device and inode of each listed file.
    pub(crate) files: Vec<(Option<u128>, Option<u128>)>,
}

/// What:
///  An `lsof` number as `BigInt` reads it:
///  decimal,
///  or `0x`,
///  `0o` or `0b` prefixed.
/// Why:
///   Device numbers come `0x`-prefixed,
///  inodes decimal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// BigInt(text)
/// ```
pub fn parse_lsof_number(text: &str) -> Option<u128> {
    // What: `.trim()` cuts the spaces `lsof` pads its fields with; the record is a number either way.
    // Why:  Rust's own whitespace set covers the space and the newline `lsof` writes,
    //       and no digit text of a scan carries U+FEFF or U+0085.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return Some(0);
    }
    let (digits, radix) = match trimmed.get(..2) {
        Some("0x" | "0X") => (&trimmed[2..], 16),
        Some("0o" | "0O") => (&trimmed[2..], 8),
        Some("0b" | "0B") => (&trimmed[2..], 2),
        _ => (trimmed, 10),
    };
    if digits.is_empty() || digits.starts_with(['+', '-']) {
        return None;
    }
    return u128::from_str_radix(digits, radix).ok();
}

/// What:
///  The first field with this identifier among lines,
///  parsed as a number.
/// Why:
///   `numberField`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// numberField({ lines, identifier })
/// ```
fn number_field(
    lines: &[&str],
    identifier: char,
) -> Option<u128> {
    for line in lines {
        if let Some(rest) = line.strip_prefix(identifier) {
            return parse_lsof_number(rest);
        }
    }
    return None;
}

/// What:
///  Lines grouped under each line starting with `identifier`;
///  earlier lines are dropped.
/// Why:
///   `groupsStartingAt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// groupsStartingAt({ lines, identifier })
/// ```
fn groups<'a>(
    lines: &[&'a str],
    identifier: char,
) -> Vec<Vec<&'a str>> {
    let mut grouped: Vec<Vec<&'a str>> = Vec::new();
    for line in lines {
        if line.starts_with(identifier) {
            grouped.push(vec![*line]);
        } else if let Some(last) = grouped.last_mut() {
            last.push(*line);
        }
    }
    return grouped;
}

/// What:
///  Parse `lsof -F pcDi` output into process records.
/// Why:
///   `parseLsofFields`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseLsofFields('p42\ncgit\nf3\nD0x1000011\ni77\n')
/// ```
pub fn parse_lsof_fields(output: &str) -> Vec<LsofProcess> {
    let lines: Vec<&str> = output.split('\n').collect();
    let mut processes: Vec<LsofProcess> = Vec::new();
    for group in groups(lines.as_slice(), 'p') {
        let mut command: Option<String> = None;
        for line in &group {
            if let Some(rest) = line.strip_prefix('c') {
                command = Some(String::from(rest));
                break;
            }
        }
        let mut files: Vec<(Option<u128>, Option<u128>)> = Vec::new();
        for file in groups(group.as_slice(), 'f') {
            files.push((
                number_field(file.as_slice(), 'D'),
                number_field(file.as_slice(), 'i'),
            ));
        }
        processes.push(LsofProcess {
            pid: positive_safe_integer(&group[0][1..]),
            command,
            files,
        });
    }
    return processes;
}

/// What:
///  Processes whose listed file matches the lock's device and inode.
/// Why:
///   `matchingHolders`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// matchingHolders({ processes, device, inode })
/// ```
pub fn matching_holders(
    processes: &[LsofProcess],
    device: u64,
    inode: u64,
) -> Vec<Holder> {
    let mut holders: Vec<Holder> = Vec::new();
    for process in processes {
        let Some(pid) = process.pid else {
            continue;
        };
        let wanted: (Option<u128>, Option<u128>) =
            (Some(u128::from(device)), Some(u128::from(inode)));
        if process.files.contains(&wanted) {
            holders.push(Holder {
                pid,
                command: process.command.clone(),
            });
        }
    }
    return holders;
}

/// What:
///  Parse the Restart Manager script's `<pid>\t<application name>` lines.
/// Why:
///   `parseRestartManagerOutput`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseRestartManagerOutput('4242\tgit.exe\n')
/// ```
pub fn parse_restart_manager_output(output: &str) -> Vec<Holder> {
    let mut holders: Vec<Holder> = Vec::new();
    for raw in output.split('\n') {
        // What: `.trim()` cuts the carriage return and the spaces a Restart Manager line carries.
        // Why:  the script separates a number from a name with a tab and pads a missing name with spaces,
        //       and Rust's own whitespace set covers a `\r\n` end of line.
        // Limit: until 2026-12-08 this line cut JavaScript's whitespace set, which holds U+FEFF and lacks U+0085;
        //       Rust's set lacks the first and holds the second, so an application name that ends in either reads
        //       differently now. The only caller is `cfg(windows)` and this crate does not build there, so no run
        //       has met it; the Windows port decides which set a name keeps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = raw.trim();
        // ```
        let line: &str = raw.trim();
        if line.is_empty() {
            continue;
        }
        let (pid_text, command) = match line.split_once('\t') {
            Some((pid, name)) => (pid, name),
            None => (line, ""),
        };
        // What: `positive_safe_integer(pid_text.trim())` reads the number before the tab, and `let ... else` skips
        //       a line whose number is not one.
        // Why:  a Restart Manager line without a number names no holder this record can carry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = positiveSafeInteger(pidText.trim()); if (pid === undefined) continue;
        // ```
        let Some(pid) = positive_safe_integer(pid_text.trim()) else {
            continue;
        };
        holders.push(Holder {
            pid,
            command: if command.is_empty() {
                None
            } else {
                Some(String::from(command))
            },
        });
    }
    return holders;
}
