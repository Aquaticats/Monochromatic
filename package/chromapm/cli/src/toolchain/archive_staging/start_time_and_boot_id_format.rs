//! What:
//! Reads the start moment out of one `/proc/<pid>/stat` record and checks the kernel's boot-id text.
//! Why:
//! Both parses judge an installer record byte for byte,
//! without touching the file system,
//! so they sit apart from the reader that fetches the record.

/// What:
/// The moment one `/proc/<pid>/stat` record reports as the process's start,
/// in clock ticks since boot,
/// or nothing when the bytes are not that record.
/// Why:
/// The second field is the program's name in brackets,
/// which may hold spaces,
/// brackets and bytes that are not text,
/// so the record is read as bytes and every field is counted from after the last closing bracket.
/// A record cut short is no record at all,
/// and answering a moment from one would judge a running installer by a made-up number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function momentIn(record: Buffer): bigint | undefined;
/// ```
pub(in crate::toolchain) fn moment_in(record: &[u8]) -> Option<u64> {
    let closing: usize = record.iter().rposition(|byte| return *byte == b')')?;
    let tail: &[u8] = record.get(closing + 1..)?;
    // The record's third field is the state, so the twenty-second is the nineteenth after the name.
    let field: &[u8] = tail
        .split(|byte| return byte.is_ascii_whitespace())
        .filter(|part| return !part.is_empty())
        .nth(19)?;
    return std::str::from_utf8(field).ok()?.parse().ok();
}

/// What:
/// Whether `text` is a boot identifier in the UUID form the kernel writes.
/// Why:
/// The boot field of a name is compared as text with the kernel's own answer,
/// so a name whose field is not that form is not one this scheme wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBootId(text: string): boolean;
/// ```
pub(crate) fn is_boot_id(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        let separator: bool = matches!(index, 8 | 13 | 18 | 23);
        if separator {
            if *byte != b'-' {
                return false;
            }
            continue;
        }
        if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    return true;
}
