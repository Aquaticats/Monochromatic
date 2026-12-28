//! What:
//!  The text form and reading of the exact paths each commit of a held record asked to record.
//! Why:
//!  A path holds any byte but NUL,
//!  so the bytes of each commit's paths joined by NUL and written in hexadecimal keep every commit's place and every byte,
//!  and a record written before this field names none without becoming damaged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = namedPathsText(held.named_paths); const paths = namedPathsOf(recordText);
//! ```

/// The tab character that separates the commits of one line.
/// Why:
///  `namedPathsText` writes one tab-separated item per commit,
///  and `namedPathsOf` splits the line at the same character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ITEM = '\t';
/// ```
const ITEM: &str = "\t";

/// What:
///  The paths each commit asked to record as one line of hexadecimal bytes,
///  one tab-separated item per commit,
///  with `-` for a commit that asked none.
/// Why:
///  A path holds any byte but NUL,
///  so the bytes of each commit's paths joined by NUL
///  and written in hexadecimal keep every commit's place and every byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedPathsText = (commits) => commits.map((paths) => paths.length === 0 ? '-' : hex(paths.join('\0'))).join('\t');
/// ```
pub(crate) fn named_paths_text(commits: &[Vec<Vec<u8>>]) -> String {
    let mut items: Vec<String> = Vec::with_capacity(commits.len());
    for paths in commits {
        if paths.is_empty() {
            items.push(String::from("-"));
            continue;
        }
        let mut joined: Vec<u8> = Vec::new();
        for path in paths {
            joined.extend_from_slice(path.as_slice());
            joined.push(0);
        }
        items.push(
            crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_bytes(
                joined.as_slice(),
            ),
        );
    }
    return items.join(ITEM);
}

/// What:
///  The paths each commit asked to record,
///  read from their line;
///  nothing for a record written before the field existed.
/// Why:
///  A missing field keeps the older release's behaviour,
///  and a damaged one is no record rather than a changed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedPathsOf = (text) => valueOf(text, 'namedPathsHex') === undefined ? [] : value.split('\t').map((item) => item === '-' ? [] : bytesOfHex(item).split(0).filter(Boolean));
/// ```
pub(crate) fn named_paths_of(text: &str) -> Option<Vec<Vec<Vec<u8>>>> {
    let mut found: Option<&str> = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("namedPathsHex=") {
            found = Some(value);
            break;
        }
    }
    let Some(line) = found else {
        return Some(Vec::new());
    };
    if line.is_empty() {
        return Some(Vec::new());
    }
    let mut commits: Vec<Vec<Vec<u8>>> = Vec::new();
    for item in line.split(ITEM) {
        if item == "-" {
            commits.push(Vec::new());
            continue;
        }
        let bytes: Vec<u8> =
            crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::bytes_of_hex(
                item,
            )?;
        let mut paths: Vec<Vec<u8>> = Vec::new();
        let mut path: Vec<u8> = Vec::new();
        for byte in bytes {
            if byte == 0 {
                if path.is_empty() {
                    return None;
                }
                paths.push(std::mem::take(&mut path));
            } else {
                path.push(byte);
            }
        }
        if !path.is_empty() {
            return None;
        }
        commits.push(paths);
    }
    return Some(commits);
}
