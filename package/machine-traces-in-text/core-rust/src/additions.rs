//! What:
//!     Cuts what one branch adds into the places a scan reads:
//!     a diff's added lines,
//!     new file names and commit message lines.
//! Why:
//!     A scan reports a place,
//!     never the text it read there,
//!     and reads only text it is handed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-additions.ts
//! ```

/// What:
///     Where one piece of a branch's text stands.
/// Why:
///     A finding prints this place,
///     which is all a person needs to mend it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanLocation = AddedLineLocation | NewFileNameLocation | TreeLineLocation | CommitMessageLineLocation;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScanLocation {
    /// A line the branch adds to a file.
    AddedLine {
        /// The file the line lands in.
        path: String,
        /// The line number the file gives it.
        line: usize,
    },
    /// The name of a file the branch makes.
    NewFileName {
        /// The new file's path.
        path: String,
    },
    /// A line of a file the branch carries.
    TreeLine {
        /// The file the line stands in.
        path: String,
        /// The line number within that file.
        line: usize,
    },
    /// A line of a commit's message.
    CommitMessageLine {
        /// The short commit hash.
        commit: String,
        /// The line number within the message.
        line: usize,
    },
}

/// What:
///     One piece of a branch's text and where it stands.
/// Why:
///     The scan reads each piece with its place beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedText = { readonly location: ScanLocation; readonly text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScannedText {
    /// Where the piece stands.
    pub location: ScanLocation,
    /// The piece's text.
    pub text: String,
}

/// What:
///     The place one piece of text stands at,
///     as the first column prints it.
/// Why:
///     Added and tree lines print path and line,
///     commit messages print commit
///     and line,
///     and a new file prints its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// locationText({ location: { kind: 'new-file-name', path: 'README.md' } }); // 'README.md'
/// ```
pub(crate) fn location_text(location: &ScanLocation) -> String {
    if let ScanLocation::AddedLine {
        path,
        line,
    } = location
    {
        return format!("{path}:{line}");
    }
    if let ScanLocation::TreeLine {
        path,
        line,
    } = location
    {
        return format!("{path}:{line}");
    }
    if let ScanLocation::CommitMessageLine {
        commit,
        line,
    } = location
    {
        return format!("commit {commit}:{line}");
    }
    if let ScanLocation::NewFileName {
        path,
    } = location
    {
        return path.clone();
    }
    return String::new();
}

/// What:
///     The file a place belongs to,
///     empty for a commit message.
/// Why:
///     A test file's own definition is exempt,
///     and a commit message has no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathOf({ location: { kind: 'new-file-name', path: 'README.md' } }); // 'README.md'
/// ```
pub(crate) fn path_of(location: &ScanLocation) -> &str {
    return match location {
        ScanLocation::AddedLine {
            path,
            line: _line,
        } => path.as_str(),
        ScanLocation::NewFileName {
            path,
        } => path.as_str(),
        ScanLocation::TreeLine {
            path,
            line: _line,
        } => path.as_str(),
        ScanLocation::CommitMessageLine {
            commit: _commit,
            line: _line,
        } => "",
    };
}

/// What:
///     The number of the first new line one hunk names.
/// Why:
///     Each added line is numbered from the hunk's new side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// firstLineOfNewSide({ hunkHeader: '@@ -7,2 +8,2 @@ ...' }); // 8
/// ```
fn first_line_of_new_side(hunk_header: &str) -> usize {
    let at = match hunk_header.find(" +") {
        Some(found) => found,
        None => return 0,
    };
    let bytes = hunk_header.as_bytes();
    let mut index = at + 2;
    let start = index;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
    }
    return hunk_header[start..index].parse::<usize>().unwrap_or(0);
}

/// What:
///     Whether a diff line opens the side the diff lost.
/// Why:
///     A file's `+++` header follows its `---` header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isARemovedHeader({ line: '--- a/README.md' }); // true
/// ```
fn is_a_removed_header(line: &str) -> bool {
    if !line.starts_with('-') {
        return false;
    }
    if line.starts_with("+++ b/") {
        return false;
    }
    return !line.starts_with("@@");
}

/// What:
///     Every line a diff adds,
///     with the file and line it lands on.
/// Why:
///     A scan reads only what the branch publishes,
///     so removed lines are skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addedLinesIn({ diff });
/// ```
pub fn added_lines_in(diff: &str) -> Vec<ScannedText> {
    let mut added: Vec<ScannedText> = Vec::new();
    let mut path = String::new();
    let mut next_line: usize = 0;
    let mut after_a_removed_header = false;
    for line in diff.split('\n') {
        let is_a_header_of_a_file = after_a_removed_header
            && (line.starts_with("+++ b/") || line.starts_with("+++ /dev/null"));
        if is_a_header_of_a_file {
            path = if line.starts_with("+++ /dev/null") {
                String::new()
            } else {
                String::from(&line["+++ b/".len()..])
            };
            after_a_removed_header = false;
            continue;
        }
        if line.starts_with("@@") {
            next_line = first_line_of_new_side(line);
            continue;
        }
        after_a_removed_header = is_a_removed_header(line);
        if path.is_empty() || !line.starts_with('+') {
            continue;
        }
        added.push(ScannedText {
            location: ScanLocation::AddedLine {
                path: path.clone(),
                line: next_line,
            },
            text: String::from(&line[1..]),
        });
        next_line += 1;
    }
    return added;
}

/// What:
///     Every file a diff makes,
///     as its path.
/// Why:
///     A file's name is published as soon as the branch is pushed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// newFileNamesIn({ names: 'doc/evidence/README.md\n' });
/// ```
pub fn new_file_names_in(names: &str) -> Vec<ScannedText> {
    let mut files: Vec<ScannedText> = Vec::new();
    for line in names.split('\n') {
        let path = line.trim();
        if path.is_empty() {
            continue;
        }
        files.push(ScannedText {
            location: ScanLocation::NewFileName {
                path: String::from(path),
            },
            text: String::from(path),
        });
    }
    return files;
}

/// What:
///     Every line of every commit message the branch adds.
/// Why:
///     A message reaches the remote with the commit and stays in history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitMessageLinesIn({ log: '@1a2b3c4d5e\nthe message\n' });
/// ```
pub fn commit_message_lines_in(log: &str) -> Vec<ScannedText> {
    let mut messages: Vec<ScannedText> = Vec::new();
    let mut commit = String::new();
    let mut line_number: usize = 0;
    for text in log.split('\n') {
        if text.starts_with('@') {
            commit = String::from(&text[1..]);
            line_number = 1;
            continue;
        }
        if commit.is_empty() {
            continue;
        }
        messages.push(ScannedText {
            location: ScanLocation::CommitMessageLine {
                commit: commit.clone(),
                line: line_number,
            },
            text: String::from(text),
        });
        line_number += 1;
    }
    return messages;
}
