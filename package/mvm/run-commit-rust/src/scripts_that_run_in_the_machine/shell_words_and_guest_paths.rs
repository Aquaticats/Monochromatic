//! What:
//!     Quotes shell words and joins and splits guest paths as today's program does.
//! Why:
//!     Every script line reaches a POSIX shell through these rules,
//!     so one spelling of quoting and path joining keeps all scripts byte-identical.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // quoting-a-word-for-a-posix-shell.ts
//! ```

/// What:
///     One shell word quoted so a POSIX shell reads it back as that word alone.
/// Why:
///     A single quote cannot stand inside a single-quoted word,
///     so each quote closes the quote,
///     escapes itself and reopens it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function posixQuotedWord(word: string): string {
///   return `'${word.replaceAll("'", `'\\''`)}'`;
/// }
/// ```
pub(crate) fn posix_quoted_word(word: &str) -> String {
    return format!("'{}'", word.replace('\'', "'\\''"));
}

/// What:
///     One word quoted as a single shell word.
/// Why:
///     Several words join into one line only when each word keeps its own quoting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedWordOf(word: string): string { return posixQuotedWord(word); }
/// ```
fn quoted_word_of(word: &String) -> String {
    return posix_quoted_word(word.as_str());
}

/// What:
///     The line the guest's shell reads,
///     built from the words the caller gave after `--`.
/// Why:
///     One word is the whole line so a shell line keeps its pipes and here-documents,
///     while several words are each quoted so the shell reads them back as those words.
///     The Windows and ReactOS joins are left out because no run-commit script asks for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellLineFromWords({ osFamily, words }: { osFamily: string; words: string[] }): string {
///   if (words.length === 0) throw new Error('mvm exec needs a command: ...');
///   if (words.length === 1) return words[0];
///   return words.map(posixQuotedWord).join(' ');
/// }
/// ```
pub fn shell_line_from_words(words: &[String]) -> Result<String, String> {
    let only = words.first();
    let Some(first) = only else {
        return Err(String::from(
            "mvm exec needs a command: give one word, the whole shell line, as in `mvm exec <name> -- 'uname -a'`",
        ));
    };
    if words.len() == 1 {
        return Ok(first.clone());
    }
    let quoted = words
        .iter()
        .map(quoted_word_of)
        .collect::<Vec<String>>()
        .join(" ");
    return Ok(quoted);
}

/// What:
///     The parent folder of one guest path,
///     as Node's `path.posix.dirname` answers it.
/// Why:
///     The setup phase writes the lock beside the checkout and the status beside the run's Git configuration,
///     and today's bytes come from Node's own path rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// const lockDirectory = dirname(repositoryDir);
/// ```
pub(crate) fn posix_dirname(path: &str) -> String {
    let characters: Vec<char> = path.chars().collect();
    if characters.is_empty() {
        return String::from(".");
    }
    let is_root = characters[0] == '/';
    let start = if is_root { 1 } else { 0 };
    let mut slash_before_last: Option<usize> = None;
    let mut matched_slash = true;
    let mut index = characters.len();
    while index > start + 1 {
        index -= 1;
        if characters[index] == '/' {
            if !matched_slash {
                slash_before_last = Some(index);
                break;
            }
        } else {
            matched_slash = false;
        }
    }
    match slash_before_last {
        None => {
            if is_root {
                return String::from("/");
            }
            return String::from(".");
        }
        Some(1) if is_root => {
            return String::from("//");
        }
        Some(end) => {
            return characters[..end].iter().collect();
        }
    }
}

/// What:
///     One guest path joined to another,
///     as Node's `path.posix.join` answers it.
/// Why:
///     The command status path is joined beside the run's Git configuration,
///     and the script must write the same path today's program writes for every input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// const statusPath = join(directory, 'command-status');
/// ```
pub(crate) fn posix_join(
    first: &str,
    second: &str,
) -> String {
    let joined = if first.is_empty() {
        second.to_string()
    } else if second.is_empty() {
        first.to_string()
    } else {
        format!("{first}/{second}")
    };
    return posix_normalize(joined.as_str());
}

/// What:
///     One guest path reduced as Node's `path.posix.normalize` reduces it.
/// Why:
///     Joining drops empty and `.` segments and resolves `..` the way today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// const normalized = posix.normalize(path);
/// ```
fn posix_normalize(path: &str) -> String {
    if path.is_empty() {
        return String::from(".");
    }
    let is_absolute = path.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            let previous = segments.last().copied();
            match previous {
                Some(last) if last != ".." => {
                    segments.pop();
                }
                _ => {
                    if !is_absolute {
                        segments.push("..");
                    }
                }
            }
            continue;
        }
        segments.push(segment);
    }
    let mut output = String::new();
    if is_absolute {
        output.push('/');
    }
    output.push_str(segments.join("/").as_str());
    if output.is_empty() {
        return String::from(".");
    }
    return output;
}
