//! What:
//! Reads one complete `git status --porcelain=v2 --branch --show-stash` output
//! into the values the `git-status` segment needs.
//! Why:
//! Git's porcelain v2 format is the stable machine format,
//! and counting its lines keeps symbols,
//! colours and layout out of this step.
//! The caller must parse only after the child exited with status zero,
//! because a cut-off output can end at a line boundary and look complete.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_status/parsing_porcelain_v2.ts
//! function parseGitStatusPorcelainV2(text: string): GitStatus; // throws on an unexpected line
//! ```

/// Import the formatting trait that `Display` requires.
/// What:
/// `std::fmt` is Rust's formatting module;
/// `Display` is the trait whose `fmt` method turns a value into user-facing text.
/// Why:
/// The parser returns a custom mistake type that callers can print or wrap in an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error` has a message string.
/// ```
use std::fmt;

/// Import the values this parser fills.
/// What:
/// `GitStatus`,
/// `GitBranchStatus`,
/// `GitBranchHead`,
/// `GitUpstream` and `GitAheadAndBehind` hold the branch headers,
/// stash count and entry counts.
/// Why:
/// The parser returns the same record every other part of the prompt reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitStatus, GitBranchStatus, GitBranchHead, GitUpstream, GitAheadAndBehind } from './git_status_of_a_folder.ts';
/// ```
use crate::reading_git_status::git_status_of_a_folder::{
    GitAheadAndBehind,
    GitBranchHead,
    GitBranchStatus,
    GitStatus,
    GitUpstream,
};

/// Import the marker that starts every header line in porcelain v2.
const HEADER_PREFIX: &str = "# ";

/// Import the header that names the current branch or its detached marker.
const BRANCH_HEAD_HEADER: &str = "# branch.head ";

/// The header that carries the id of the commit `HEAD` stands on.
const BRANCH_COMMIT_HEADER: &str = "# branch.oid ";

/// The word Git prints in place of a commit id in a repository with no commit yet.
const NO_COMMIT_YET_WORD: &str = "(initial)";

/// Import the header that names the upstream branch.
const BRANCH_UPSTREAM_HEADER: &str = "# branch.upstream ";

/// Import the header that carries ahead and behind counts.
const BRANCH_AHEAD_BEHIND_HEADER: &str = "# branch.ab ";

/// Import the header that carries the stash count.
const STASH_HEADER: &str = "# stash ";

/// Import the word Git prints in place of a branch name when `HEAD` is detached.
const DETACHED_HEAD_WORD: &str = "(detached)";

/// Import the word Git prints in place of a branch name when Git cannot name the branch.
const UNKNOWN_HEAD_WORD: &str = "(unknown)";

/// Import the two status characters that mean a rename or a copy in the index or worktree column.
const RENAME_STATUS: char = 'R';

/// Import the status character that means a copied entry.
const COPY_STATUS: char = 'C';

/// Import the status character that means an unmodified entry.
const UNMODIFIED_STATUS: char = '.';

/// Import the status character that means an added entry in the XY validation.
const ADDED_STATUS: char = 'A';

/// Import the status character that means a modified entry in the XY validation.
const MODIFIED_STATUS: char = 'M';

/// Import the status character that means a deleted entry.
const DELETED_STATUS: char = 'D';

/// Import the status character that means a type-changed entry in the XY validation.
const TYPE_CHANGED_STATUS: char = 'T';

/// Import the character that starts an ordinary changed entry line.
const ORDINARY_CHANGED_LINE_START: char = '1';

/// Import the character that starts a renamed or copied entry line.
const RENAMED_OR_COPIED_LINE_START: char = '2';

/// Import the character that starts an unmerged entry line.
const UNMERGED_LINE_START: char = 'u';

/// Import the character that starts an untracked entry line.
const UNTRACKED_LINE_START: char = '?';

/// Import the character that starts an ignored entry line.
const IGNORED_LINE_START: char = '!';

/// Import the field separator porcelain v2 uses when `-z` is not passed.
const FIELD_SEPARATOR: char = ' ';

/// Import the text Git prints for an ahead or behind count it did not compute.
const UNKNOWN_COUNT_WORD: &str = "?";

/// Import the prefix of an ahead count field.
const AHEAD_COUNT_PREFIX: char = '+';

/// Import the prefix of a behind count field.
const BEHIND_COUNT_PREFIX: char = '-';

/// What:
/// The parser met a line that is not a complete porcelain v2 record.
/// Why:
/// A caller must get no status when the output is not the complete answer it expected,
/// and the line number says which record was wrong without printing prompt text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GitStatusPorcelainMistake extends Error {}
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitStatusPorcelainMistake {
    /// What:
    /// Which one-based line number was not a record the parser understands.
    /// `usize` is the whole number type line indexes use on this platform;
    /// its siblings `u32`,
    /// `u64` and `i32` would need conversions.
    /// Why:
    /// The mistake names the place in Git's output a reader must inspect.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lineNumber: number = 1;
    /// ```
    pub line_number: usize,

    /// What:
    /// A short description of what the parser expected on that line.
    /// `String` owns the text because the mistake outlives the parse call;
    /// its sibling `&str` would borrow from a temporary message.
    /// Why:
    /// The message tells a caller whether a header or an entry line was malformed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const reason: string = 'line has an unexpected shape';
    /// ```
    pub reason: String,
}

/// What:
/// Prints the parser mistake as text with its line number.
/// Why:
/// Rust's error reporting expects a displayable message for a custom failure type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message = `git status porcelain v2 line ${lineNumber}: ${reason}`;
/// ```
impl fmt::Display for GitStatusPorcelainMistake {
    /// What:
    /// Writes the line number and reason into the formatter.
    /// Why:
    /// Any caller that reports the error shows both facts in one sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // toString(): string { return `git status porcelain v2 line ${lineNumber}: ${reason}`; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // `write!` sends formatted text into the formatter and returns its result.
        return write!(
            formatter,
            "git status porcelain v2 line {}: {}",
            self.line_number, self.reason
        );
    }
}

/// What:
/// Makes the parser mistake work with Rust's standard error trait.
/// Why:
/// Callers can use `?` and error reporting that expects `std::error::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript's `Error` is already the base class.
/// ```
impl std::error::Error for GitStatusPorcelainMistake {}

/// What:
/// Builds one parser mistake for a line number and reason.
/// Why:
/// Every malformed-line branch needs the same error value without repeating its construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mistake(lineNumber: number, reason: string): GitStatusPorcelainMistake {
///   return Object.assign(new GitStatusPorcelainMistake(), { lineNumber, reason });
/// }
/// ```
fn mistake(
    line_number: usize,
    reason: &str,
) -> GitStatusPorcelainMistake {
    // What:
    // `String::from(reason)` copies the borrowed reason into owned text;
    // its sibling borrowing would leave a dangling reference after this function returns.
    // Why:
    // The mistake is returned to the caller and must own its message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownedReason: string = reason;
    // ```
    let owned_reason: String = String::from(reason);
    // What:
    // A struct literal constructs the mistake value and returns it as the tail expression.
    // Why:
    // The caller gets both the line number and the owned reason together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { lineNumber, reason: ownedReason };
    // ```
    return GitStatusPorcelainMistake {
        line_number,
        reason: owned_reason,
    };
}

/// What:
/// Says whether one status character is one porcelain v2 prints in the XY field.
/// Why:
/// A malformed XY field means the line is not the record the parser expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStatusCharacter(character: string): boolean {
///   return '.MTADRC'.includes(character);
/// }
/// ```
fn is_status_character(character: char) -> bool {
    // A `match` over the allowed status letters keeps the list in one readable place.
    return match character {
        UNMODIFIED_STATUS | ADDED_STATUS | MODIFIED_STATUS | DELETED_STATUS | RENAME_STATUS
        | COPY_STATUS | TYPE_CHANGED_STATUS => true,
        // Any other character is not a porcelain v2 XY value.
        _ => false,
    };
}

/// What:
/// Reads the two status characters of an ordinary or renamed entry line.
/// Why:
/// The X column is the index side and the Y column is the working-tree side;
/// both the counts and the malformed-line check need them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusColumns(line: string): [string, string] {
///   if (line.length < 4) throw new Error('short status line');
///   const columns = line.slice(2, 4);
///   if (!isStatusCharacter(columns[0]) || !isStatusCharacter(columns[1])) throw new Error('bad status columns');
///   return [columns[0], columns[1]];
/// }
/// ```
fn status_columns(
    line: &str,
    line_number: usize,
) -> Result<(char, char), GitStatusPorcelainMistake> {
    // `chars()` yields the line's characters; `.nth(2)` reaches the first status column.
    let mut characters = line.chars();
    // Skip the line-type character.
    characters.next();
    // Skip the space between the line type and the XY field.
    characters.next();
    // What:
    // `let Some(...) = ... else { return ... }` extracts the first status character or returns early.
    // Why:
    // A cut-off line with no XY field cannot be counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x = [...line][2];
    // if (x === undefined) throw new Error('missing status columns');
    // ```
    let Some(index_status) = characters.next() else {
        return Err(mistake(
            line_number,
            "ordinary or renamed entry has no status columns",
        ));
    };
    // The second status character sits directly after the first.
    let Some(worktree_status) = characters.next() else {
        return Err(mistake(
            line_number,
            "ordinary or renamed entry has only one status column",
        ));
    };
    // Both columns must be status letters Git prints in porcelain v2.
    if !is_status_character(index_status) || !is_status_character(worktree_status) {
        return Err(mistake(
            line_number,
            "ordinary or renamed entry has a status column that is not a porcelain v2 status",
        ));
    }
    // What:
    // A tuple groups the two characters and returns them as the function's value.
    // Why:
    // Callers check the index side and working-tree side separately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [indexStatus, worktreeStatus];
    // ```
    return Ok((index_status, worktree_status));
}

/// What:
/// Reads the number from a header such as `# stash <N>`.
/// Why:
/// A malformed count must not become a silent zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseCount(text: string): number {
///   if (!/^[0-9]+$/.test(text)) throw new Error('not a count');
///   return Number(text);
/// }
/// ```
fn parse_count(
    text: &str,
    line_number: usize,
    reason: &str,
) -> Result<usize, GitStatusPorcelainMistake> {
    // What:
    // `text.parse::<usize>()` reads all decimal digits into an unsigned count.
    // `usize` matches the count fields; its siblings `u32`, `u64` and `i32` would need casts.
    // Why:
    // The header's number is stored in a count field of the parsed status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed: number = Number(text);
    // ```
    let parsed: Result<usize, std::num::ParseIntError> = text.parse::<usize>();
    // A successful parse is the count; a failed parse reports the malformed header.
    return match parsed {
        // What: `Ok(count)` holds the parsed unsigned number.
        // Why: This is the value the caller stores.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return count;
        // ```
        Ok(count) => Ok(count),
        // What: `Err(_)` means the text held no plain decimal number.
        // Why: The caller gets a mistake naming the line instead of a zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(reason);
        // ```
        Err(_) => Err(mistake(line_number, reason)),
    };
}

/// What:
/// Reads `# branch.ab +<ahead> -<behind>` into the two counts or an unknown marker.
/// Why:
/// Git prints `+? -?` when it requested quick ahead/behind counts
/// (`wt-status.c:2384` at tag `v2.56.1`),
/// and those two counts must not be read as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAheadBehind(rest: string): GitAheadAndBehind | undefined {
///   const [aheadField, behindField] = rest.split(' ');
///   if (aheadField === '+?' && behindField === '-?') return undefined;
///   if (!aheadField.startsWith('+') || !behindField.startsWith('-')) throw new Error('bad ab header');
///   return { ahead: Number(aheadField.slice(1)), behind: Number(behindField.slice(1)) };
/// }
/// ```
fn parse_ahead_and_behind(
    rest: &str,
    line_number: usize,
) -> Result<Option<GitAheadAndBehind>, GitStatusPorcelainMistake> {
    // `split` yields the two space-separated count fields without allocating a list.
    let mut fields = rest.split(FIELD_SEPARATOR);
    // The ahead field is the first word.
    let Some(ahead_field) = fields.next() else {
        return Err(mistake(line_number, "branch.ab header has no ahead field"));
    };
    // The behind field is the second word.
    let Some(behind_field) = fields.next() else {
        return Err(mistake(line_number, "branch.ab header has no behind field"));
    };
    // A third word means the header is not the shape Git prints.
    if fields.next().is_some() {
        return Err(mistake(
            line_number,
            "branch.ab header has more than two fields",
        ));
    }
    // Git's quick mode prints both counts as question marks.
    if ahead_field == "+?" && behind_field == "-?" {
        // What: `None` says the upstream has no computed counts.
        // Why: The caller must show no counts rather than zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }
    // Strip the required plus sign from the ahead field.
    let Some(ahead_digits) = ahead_field.strip_prefix(AHEAD_COUNT_PREFIX) else {
        return Err(mistake(
            line_number,
            "branch.ab ahead field does not start with plus",
        ));
    };
    // Strip the required minus sign from the behind field.
    let Some(behind_digits) = behind_field.strip_prefix(BEHIND_COUNT_PREFIX) else {
        return Err(mistake(
            line_number,
            "branch.ab behind field does not start with minus",
        ));
    };
    // A question mark in only one field is not a shape Git prints.
    if ahead_digits == UNKNOWN_COUNT_WORD || behind_digits == UNKNOWN_COUNT_WORD {
        return Err(mistake(
            line_number,
            "branch.ab header has only one unknown count",
        ));
    }
    // What:
    // The `?` after `parse_count(...)` returns the `Err` mistake early when the count is malformed,
    // and otherwise gives the count inside `Ok`;
    // `Result` is Rust's success-or-failure wrapper, whose failure variant is `Err`.
    // Why:
    // A malformed count must stop parsing instead of becoming a silent zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ahead = parseCount(aheadDigits, lineNumber, '...'); // throws on a malformed count
    // ```
    let ahead: usize = parse_count(
        ahead_digits,
        line_number,
        "branch.ab ahead count is not a number",
    )?;
    // The behind count is a decimal number; `?` propagates a malformed count as this function's mistake.
    let behind: usize = parse_count(
        behind_digits,
        line_number,
        "branch.ab behind count is not a number",
    )?;
    // What:
    // `Some(GitAheadAndBehind { ... })` constructs the present-counts variant and returns it.
    // Why:
    // The caller gets both counts when Git computed them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ahead, behind };
    // ```
    return Ok(Some(GitAheadAndBehind {
        ahead,
        behind,
    }));
}

/// What:
/// Counts one ordinary or renamed entry line into the tally the way Starship 1.28.0 does.
/// Why:
/// Both line types share the same XY columns;
/// only the renamed line adds to the rename counter,
/// and each side's status maps to Starship's staged,
/// modified,
/// deleted or type-changed count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countChanged(line: string, tally: Tally, renamedLine: boolean): void {
///   const [x, y] = statusColumns(line);
///   if (x === 'A' || x === 'M' || x === 'T') tally.staged += 1;
///   if (y === 'A' || y === 'M') tally.modified += 1;
///   if (renamedLine) tally.renamed += 1;
///   if (x === 'D') tally.deleted += 1;
///   if (y === 'D') tally.deleted += 1;
///   if (y === 'T') tally.typeChanged += 1;
/// }
/// ```
fn count_changed_entry(
    line: &str,
    line_number: usize,
    is_renamed_or_copied: bool,
    status: &mut GitStatus,
) -> Result<(), GitStatusPorcelainMistake> {
    // `?` propagates a malformed entry line as this function's mistake.
    let (index_status, worktree_status) = status_columns(line, line_number)?;
    // What:
    // `index_status == ADDED_STATUS || index_status == MODIFIED_STATUS || index_status == TYPE_CHANGED_STATUS`
    // tests whether the index side holds one of the three statuses Starship counts as staged.
    // Why:
    // Starship's `staged` excludes index deletions, renames and copies,
    // which draw their own deleted or renamed symbol instead of `+`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (x === 'A' || x === 'M' || x === 'T') status.staged += 1;
    // ```
    if index_status == ADDED_STATUS
        || index_status == MODIFIED_STATUS
        || index_status == TYPE_CHANGED_STATUS
    {
        // `+=` updates the count on the status record built for this output.
        status.staged += 1;
    }
    // What:
    // `worktree_status == ADDED_STATUS || worktree_status == MODIFIED_STATUS` tests whether the working tree holds a change Starship counts as modified.
    // Why:
    // Starship's `modified` excludes working-tree deletions and type changes,
    // which take their own deleted or type-changed counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (y === 'A' || y === 'M') status.modified += 1;
    // ```
    if worktree_status == ADDED_STATUS || worktree_status == MODIFIED_STATUS {
        status.modified += 1;
    }
    // A line type 2 record is a rename or a copy.
    if is_renamed_or_copied {
        status.renamed += 1;
    }
    // What:
    // `index_status == DELETED_STATUS` tests whether the index side of this entry is deleted.
    // Why:
    // Starship counts an index-side deletion toward its deleted count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (x === 'D') status.deleted += 1;
    // ```
    if index_status == DELETED_STATUS {
        status.deleted += 1;
    }
    // What:
    // `worktree_status == DELETED_STATUS` tests whether the working-tree side of this entry is deleted.
    // Why:
    // Starship counts a working-tree deletion toward its deleted count as a separate entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (y === 'D') status.deleted += 1;
    // ```
    if worktree_status == DELETED_STATUS {
        status.deleted += 1;
    }
    // What:
    // `worktree_status == TYPE_CHANGED_STATUS` tests whether the working tree changed this entry's type.
    // Why:
    // Starship's `typechanged` count takes working-tree type changes only,
    // and its default typechanged symbol is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (y === 'T') status.typeChanged += 1;
    // ```
    if worktree_status == TYPE_CHANGED_STATUS {
        status.type_changed += 1;
    }
    // What:
    // `Ok(())` is the success value of a function that changes the status through a parameter.
    // Why:
    // This line was well formed, so the caller moves on to the next line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
/// Builds the upstream record from its name and its optional counts together.
/// Why:
/// The parser attaches an upstream only when `# branch.upstream` printed a name,
/// and this named function avoids an inline closure at the `.map` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function upstreamFromParts([name, aheadBehind]: [string, GitAheadAndBehind | undefined]): GitUpstream
/// ```
fn upstream_from_parts(parts: (String, Option<GitAheadAndBehind>)) -> GitUpstream {
    // Destructure the zipped name and counts pair into its two fields.
    let (name, ahead_behind) = parts;
    // The constructed upstream record is returned as this function's value.
    return GitUpstream {
        name,
        ahead_behind,
    };
}

/// Turns one complete porcelain v2 output into the status record.
/// Why:
/// The worker calls this only after Git exited with status zero,
/// so every line belongs to a complete answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGitStatusPorcelainV2(text: string): GitStatus {
///   for (const [index, line] of text.split('\n').entries()) { ... }
///   if (!head) throw new Error('missing branch.head');
///   return { branch, stashCount, staged, modified, renamed, deleted, conflicted, untracked, typeChanged };
/// }
/// ```
pub fn parse_git_status_porcelain_v2(
    porcelain_v2: &str
) -> Result<GitStatus, GitStatusPorcelainMistake> {
    // What:
    // `None` is the absent variant of `Option<String>`,
    // where `Some(name)` will hold an owned upstream name once a header prints one.
    // Why:
    // `# branch.upstream` is optional and arrives after `# branch.head`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let upstreamName: string | undefined = undefined;
    // ```
    let mut upstream_name: Option<String> = None;
    // The ahead and behind counts are optional with an upstream.
    let mut ahead_behind: Option<GitAheadAndBehind> = None;
    // The branch head is required for an output printed with `--branch`.
    let mut branch_head: Option<GitBranchHead> = None;
    // The commit id stays absent in a repository with no commit yet.
    let mut commit_id: Option<String> = None;
    // A count that starts at zero is the default for a clean tree.
    let mut stash_count: usize = 0;
    // Counts start at zero for each entry kind.
    let mut status: GitStatus = GitStatus {
        // What:
        // The placeholder branch is replaced once `# branch.head` is read.
        // Why:
        // The struct needs every field before the parser can fill them in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // branch: { head: { kind: 'unknown' } },
        // ```
        branch: GitBranchStatus {
            head: GitBranchHead::Unknown,
            commit_id: None,
            upstream: None,
        },
        stash_count: 0,
        staged: 0,
        modified: 0,
        renamed: 0,
        deleted: 0,
        conflicted: 0,
        untracked: 0,
        type_changed: 0,
    };
    // `lines()` walks each line without the trailing newline and numbers from one.
    for (zero_based_line, line) in porcelain_v2.lines().enumerate() {
        // Line numbers in mistakes count from one for a person reading the output.
        let line_number: usize = zero_based_line + 1;
        // What:
        // `starts_with` checks whether the line begins with the two-character header prefix.
        // Why:
        // Porcelain v2 prints headers first and entry lines after them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.startsWith('# ')) { ... } else { ... }
        // ```
        if line.starts_with(HEADER_PREFIX) {
            // `strip_prefix` borrows the rest of the line after a named header prefix.
            if let Some(value) = line.strip_prefix(BRANCH_HEAD_HEADER) {
                // What:
                // `match` turns the two literal head words into their enum variants;
                // `DETACHED_HEAD_WORD` and `UNKNOWN_HEAD_WORD` are the exact words Git prints.
                // Why:
                // A real branch may be quoted or hold shell punctuation, so every other value is a name.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (value === '(detached)') head = { kind: 'detached' };
                // else if (value === '(unknown)') head = { kind: 'unknown' };
                // else head = { kind: 'on-branch', name: value };
                // ```
                let head: GitBranchHead = match value {
                    DETACHED_HEAD_WORD => GitBranchHead::Detached,
                    UNKNOWN_HEAD_WORD => GitBranchHead::Unknown,
                    branch_name => GitBranchHead::OnBranch(String::from(branch_name)),
                };
                // `branch_head` remembers the parsed head until the loop ends.
                branch_head = Some(head);
            } else if let Some(value) = line.strip_prefix(BRANCH_UPSTREAM_HEADER) {
                // An empty upstream name is not a branch Git prints.
                if value.is_empty() {
                    return Err(mistake(line_number, "branch.upstream header has no name"));
                }
                // What:
                // `String::from(value)` copies the borrowed upstream name into owned text;
                // its sibling borrowing would keep a reference into the output buffer.
                // Why:
                // The parsed status outlives the output text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // upstreamName = value;
                // ```
                upstream_name = Some(String::from(value));
            } else if let Some(value) = line.strip_prefix(BRANCH_AHEAD_BEHIND_HEADER) {
                // Counts without an upstream name cannot be attached to a branch.
                if upstream_name.is_none() {
                    return Err(mistake(
                        line_number,
                        "branch.ab header appears before branch.upstream",
                    ));
                }
                // The helper reads the two counts or Git's unknown marker; `?` propagates its mistake.
                ahead_behind = parse_ahead_and_behind(value, line_number)?;
            } else if let Some(value) = line.strip_prefix(STASH_HEADER) {
                // The stash header carries one decimal count; `?` propagates a malformed count.
                stash_count =
                    parse_count(value, line_number, "stash header count is not a number")?;
            } else if let Some(value) = line.strip_prefix(BRANCH_COMMIT_HEADER) {
                // A repository with no commit yet has no id to keep.
                if value != NO_COMMIT_YET_WORD {
                    commit_id = Some(String::from(value));
                }
            } else {
                // Porcelain v2 documents that parsers ignore headers they do not recognize.
                // An unknown header therefore changes none of the status values.
            }
            // `continue` skips the entry-line parser for this header line.
            continue;
        }
        // The first character of a non-header line names its record type.
        let Some(line_type) = line.chars().next() else {
            return Err(mistake(line_number, "empty line"));
        };
        // A character after the line type must be the field separator.
        if line.chars().nth(1) != Some(FIELD_SEPARATOR) {
            return Err(mistake(
                line_number,
                "entry line has no space after its type character",
            ));
        }
        // Each line type updates its own count or checks its own shape.
        match line_type {
            ORDINARY_CHANGED_LINE_START => {
                // An ordinary line counts the index and working-tree sides of one entry.
                match count_changed_entry(line, line_number, false, &mut status) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            RENAMED_OR_COPIED_LINE_START => {
                // A type 2 line also counts as a rename or copy.
                match count_changed_entry(line, line_number, true, &mut status) {
                    Ok(()) => {}
                    Err(error) => return Err(error),
                }
            }
            UNMERGED_LINE_START => {
                // Every `u` line is one conflicted entry.
                status.conflicted += 1;
            }
            UNTRACKED_LINE_START => {
                // Every `?` line is one untracked entry.
                status.untracked += 1;
            }
            IGNORED_LINE_START => {
                // Ignored entries are not one of the values this segment needs.
            }
            // What:
            // `_` catches a line type the parser was not told to expect.
            // Why:
            // Returning a mistake keeps a malformed or future line from becoming a false clean status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: throw new Error('unknown entry line type');
            // ```
            _ => {
                return Err(mistake(
                    line_number,
                    "entry line has an unknown type character",
                ));
            }
        }
    }
    // What:
    // `let Some(head) = branch_head else { ... }` extracts the branch head or reports its absence.
    // Why:
    // The command is run with `--branch`, so a complete output always carries this header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (branch_head === undefined) throw new Error('missing branch.head header');
    // ```
    let Some(head) = branch_head else {
        return Err(mistake(0, "output has no branch.head header"));
    };
    // Combine an upstream name with its optional counts.
    // What:
    // `.zip(Some(ahead_behind))` pairs the optional name with the counts into an optional tuple;
    // `.map(upstream_from_parts)` then builds the `Some` upstream record with a named function.
    // Why:
    // Git prints no upstream headers on a branch with no present upstream,
    // and pairing first needs no inline closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const upstream = upstreamName === undefined ? undefined : { name: upstreamName, aheadBehind };
    // ```
    let upstream_parts: Option<(String, Option<GitAheadAndBehind>)> =
        upstream_name.zip(Some(ahead_behind));
    let upstream: Option<GitUpstream> = upstream_parts.map(upstream_from_parts);
    // Attach the branch headers and stash count to the entry counts collected above.
    status.branch = GitBranchStatus {
        head,
        commit_id,
        upstream,
    };
    status.stash_count = stash_count;
    // What:
    // The bare `status` at the end is the function's success value wrapped in `Ok`.
    // Why:
    // The caller gets every parsed value together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return status;
    // ```
    return Ok(status);
}
