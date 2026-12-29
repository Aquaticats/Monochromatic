//! What:
//!  What a kept-worktree reason means,
//!  leaving out the parts that change between two readings that say the same thing.
//! Why:
//!  A second landing keeps the same worktree for the same reason,
//!  and a line naming it again should be quiet unless the reason changed;
//!  process numbers,
//!  their count and their order name which processes hold the worktree,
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
    return sort_file_list(sentence);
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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_remove_hand_over_kept_notice_meaning_tests.rs"]
mod tests;
