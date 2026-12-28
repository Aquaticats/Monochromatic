//! What:
//!  What a kept-worktree reason means,
//!  leaving out the parts that change between two readings that say the same thing.
//! Why:
//!  A second landing keeps the same worktree for the same reason,
//!  and a line naming it again should be quiet unless the reason changed;
//!  process numbers,
//!  their count and their order name which processes hold the worktree,
//!  times name when a reading was made,
//!  and ignored file names in another order name the same set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const meaning = reasonMeaning('process 4242 is working in it; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person'); // 'a process is working in it'
//! ```

/// The words a working process reason means.
const PROCESS_WORKING_IN_IT: &str = "a process is working in it";
/// The words an open-file process reason means.
const PROCESS_HAS_A_FILE_OPEN: &str = "a process has a file open in it";
/// The words a command-line process reason means.
const PROCESS_NAMES_IT: &str = "a process names a path in it on its command line";

/// What:
///  What a kept reason means,
///  leaving out the parts that change between two readings that say the same thing.
/// Why:
///  Process numbers,
///  their count and their order name which processes hold the worktree,
///  and one process ending while another starts in the same worktree is the same reason;
///  times name when a reading was made;
///  and ignored file names in another order name the same set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const meaning = reasonMeaning(why);
/// ```
pub(crate) fn reason_meaning(why: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for sentence in why.trim_end_matches(['.', ' ']).split(". ") {
        let meaning: String = meaning_of_sentence(sentence);
        if !parts.contains(&meaning) {
            parts.push(meaning);
        }
    }
    return parts.join(". ");
}

/// The meaning of one sentence of a reason.
fn meaning_of_sentence(sentence: &str) -> String {
    if sentence.contains(" working in it") {
        return String::from(PROCESS_WORKING_IN_IT);
    }
    if sentence.contains("a file open in it") {
        return String::from(PROCESS_HAS_A_FILE_OPEN);
    }
    if sentence.contains("a path in it on ") {
        return String::from(PROCESS_NAMES_IT);
    }
    let sorted: String = sort_file_list(sentence);
    return mask_times(sorted.as_str());
}

/// Sort the names of an ignored-file list,
/// keeping its `N more` count at the end.
fn sort_file_list(sentence: &str) -> String {
    let start: usize = if let Some(at) = sentence.find("same bytes (") {
        at + "same bytes (".len()
    } else if let Some(at) = sentence.find("ignored files (") {
        at + "ignored files (".len()
    } else {
        return sentence.to_owned();
    };
    let Some(relative_end) = sentence[start..].find(')') else {
        return sentence.to_owned();
    };
    let end: usize = start + relative_end;
    let mut names: Vec<String> = Vec::new();
    let mut more: Option<String> = None;
    for item in sentence[start..end].split(", ") {
        if is_more_count(item) {
            more = Some(item.to_owned());
        } else {
            names.push(item.to_owned());
        }
    }
    names.sort_unstable();
    let mut list: String = names.join(", ");
    if let Some(tail) = more {
        if !list.is_empty() {
            list.push_str(", ");
        }
        list.push_str(tail.as_str());
    }
    return format!("{}{}{}", &sentence[..start], list, &sentence[end..]);
}

/// Whether one list item is the count of the names left out.
fn is_more_count(item: &str) -> bool {
    let Some(count) = item.strip_suffix(" more") else {
        return false;
    };
    if count.is_empty() {
        return false;
    }
    for byte in count.bytes() {
        if !byte.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// Replace dates and clock times in a sentence with one place holder.
fn mask_times(sentence: &str) -> String {
    let bytes: &[u8] = sentence.as_bytes();
    let mut out: String = String::with_capacity(sentence.len());
    let mut at: usize = 0;
    while at < bytes.len() {
        if let Some(length) = time_length_at(bytes, at) {
            out.push_str("<time>");
            at += length;
            continue;
        }
        let Some(character) = sentence[at..].chars().next() else {
            break;
        };
        out.push(character);
        at += character.len_utf8();
    }
    return out;
}

/// The length of a time at `at`,
/// or nothing.
fn time_length_at(
    bytes: &[u8],
    at: usize,
) -> Option<usize> {
    let mut length: Option<usize> = iso_time_length(bytes, at);
    if length.is_none() {
        length = clock_time_length(bytes, at);
    }
    return length;
}

/// Whether `count` digits stand at `at`.
fn digits_at(
    bytes: &[u8],
    at: usize,
    count: usize,
) -> bool {
    if at + count > bytes.len() {
        return false;
    }
    let mut offset: usize = 0;
    while offset < count {
        if !bytes[at + offset].is_ascii_digit() {
            return false;
        }
        offset += 1;
    }
    return true;
}

/// The ISO date `YYYY-MM-DD` with optional time,
/// fraction and zone,
/// or nothing.
fn iso_time_length(
    bytes: &[u8],
    at: usize,
) -> Option<usize> {
    if !digits_at(bytes, at, 4)
        || bytes.get(at + 4) != Some(&b'-')
        || !digits_at(bytes, at + 5, 2)
        || bytes.get(at + 7) != Some(&b'-')
        || !digits_at(bytes, at + 8, 2)
    {
        return None;
    }
    if at > 0 && bytes[at - 1].is_ascii_digit() {
        return None;
    }
    let mut length: usize = 10;
    if matches!(
        bytes.get(at + 10).copied(),
        Some(b'T') | Some(b't') | Some(b' ')
    ) && digits_at(bytes, at + 11, 2)
        && bytes.get(at + 13) == Some(&b':')
        && digits_at(bytes, at + 14, 2)
        && bytes.get(at + 16) == Some(&b':')
        && digits_at(bytes, at + 17, 2)
    {
        length = 19;
        if bytes.get(at + length) == Some(&b'.') {
            let mut end: usize = at + length + 1;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end > at + length + 1 {
                length = end - at;
            }
        }
        match bytes.get(at + length).copied() {
            Some(b'Z') | Some(b'z') => length += 1,
            Some(b'+') | Some(b'-') => {
                if digits_at(bytes, at + length + 1, 2)
                    && bytes.get(at + length + 3) == Some(&b':')
                    && digits_at(bytes, at + length + 4, 2)
                {
                    length += 6;
                }
            }
            _other => {}
        }
    } else if let Some(next) = bytes.get(at + 10)
        && next.is_ascii_digit()
    {
        return None;
    }
    return Some(length);
}

/// A clock time `HH:MM` or `HH:MM:SS`,
/// or nothing.
fn clock_time_length(
    bytes: &[u8],
    at: usize,
) -> Option<usize> {
    if at > 0
        && (bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b':' || bytes[at - 1] == b'-')
    {
        return None;
    }
    let mut cursor: usize = at;
    let mut hour_digits: usize = 0;
    while cursor < bytes.len() && bytes[cursor].is_ascii_digit() && hour_digits < 3 {
        hour_digits += 1;
        cursor += 1;
    }
    if hour_digits == 0 || hour_digits > 2 || bytes.get(cursor) != Some(&b':') {
        return None;
    }
    cursor += 1;
    if !digits_at(bytes, cursor, 2) {
        return None;
    }
    cursor += 2;
    if bytes.get(cursor) == Some(&b':') && digits_at(bytes, cursor + 1, 2) {
        cursor += 3;
    }
    if let Some(next) = bytes.get(cursor)
        && next.is_ascii_alphanumeric()
    {
        return None;
    }
    return Some(cursor - at);
}
