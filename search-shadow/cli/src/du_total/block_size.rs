//! What:
//! Parses the byte-size expression GNU `du` accepts after `-B` and `--block-size`,
//! such as `1`,
//! `2K`,
//! `3KiB` or `4kB`.
//! Why:
//! The shortcut needs one output block's exact byte size to format a total,
//! and an expression it cannot read makes the shortcut decline to the real tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // block-size.ts
//! export function parseBlockSize(text: string): number | undefined { ... }
//! ```

/// What:
/// `fn block_multiplier(suffix: &str) -> Option<u64>` maps a `--block-size` suffix to its multiplier in bytes.
/// Why:
/// GNU `du` accepts both binary (`K`,
/// `KiB`) and decimal (`kB`,
/// `KB`,
/// `MB`) suffixes,
/// and an unknown suffix must make the shortcut decline rather than guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blockMultiplier = (suffix: string): number | undefined => {
///   const table = { '': 1, 'K': 1024, 'KiB': 1024, 'kB': 1000, ... };
///   return table[suffix];
/// };
/// ```
fn block_multiplier(suffix: &str) -> Option<u64> {
    // What:     The pairs are suffix text and its multiplier, both constants read from GNU coreutils' own block-size
    //           suffix table.
    // Why:      A suffix the table does not hold answers `None`, so the caller lets the real `du` run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table: [string, number][] = [['', 1], ['B', 1], ['K', 1024], ['KiB', 1024], ...];
    // ```
    let table: &[(&str, u64)] = &[
        ("", 1),
        ("B", 1),
        ("K", 1024),
        ("KIB", 1024),
        ("KiB", 1024),
        ("kB", 1000),
        ("KB", 1000),
        ("M", 1_048_576),
        ("MiB", 1_048_576),
        ("MB", 1_000_000),
        ("G", 1_073_741_824),
        ("GiB", 1_073_741_824),
        ("GB", 1_000_000_000),
        ("T", 1_099_511_627_776),
        ("TiB", 1_099_511_627_776),
        ("TB", 1_000_000_000_000),
    ];
    for (name, multiplier) in table {
        if *name == suffix {
            return Some(*multiplier);
        }
    }
    return None;
}

/// What:
/// `pub(crate) fn parse_block_size(text: &str) -> Option<u64>` reads the value of `-B` or `--block-size`:
/// digits followed by an optional suffix,
/// answering its size in bytes.
/// Why:
/// The shortcut needs the exact byte size of one output block to format a total,
/// and a malformed value makes it decline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseBlockSize(text: string): number | undefined {
///   const m = /^([0-9]+)(.*)$/.exec(text);
///   if (!m) return undefined;
///   const multiplier = blockMultiplier(m[2]);
///   if (multiplier === undefined) return undefined;
///   return Number(m[1]) * multiplier;
/// }
/// ```
pub(crate) fn parse_block_size(text: &str) -> Option<u64> {
    // What:     Find the first byte that is not an ASCII digit; the part before it is the count and the rest is the
    //           suffix.
    // Why:      A table lookup over the suffix is simpler than a regular expression for the beginner-level shape this
    //           crate uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let split = 0; while (split < text.length && text[split] >= '0' && text[split] <= '9') split++;
    // ```
    let bytes: &[u8] = text.as_bytes();
    let mut split: usize = 0;
    while split < bytes.len() && bytes[split].is_ascii_digit() {
        split += 1;
    }
    if split == 0 {
        return None;
    }
    let digits: &str = &text[..split];
    let suffix: &str = &text[split..];
    let multiplier: u64 = block_multiplier(suffix)?;
    // What:     Parse the digits in the wider `u128` type so multiplying by a large suffix cannot wrap around.
    // Why:      A wrapped block size would print a wrong total instead of declining.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = BigInt(digits);
    // const bytes = count * BigInt(multiplier);
    // return bytes <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(bytes) : undefined;
    // ```
    let count: u128 = digits.parse::<u128>().ok()?;
    let total_bytes: u128 = count * u128::from(multiplier);
    let answer: u64 = u64::try_from(total_bytes).ok()?;
    if answer == 0 {
        return None;
    }
    return Some(answer);
}
