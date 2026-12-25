//! What:
//!  One scan's reads of the objects a push introduces:
//! the commits it has parsed and when they were committed,
//! the tree comparisons it has made,
//! and the blobs a comparison found new.
//! Why:
//!  The walk in `lfs_pointer_scan.rs` asks a scan for a commit,
//! its committer time and one comparison,
//! and the scan reads each object once and remembers the answer,
//! so a merge's shared history is read a constant number of times.
//! The two files pass the package's length limit only apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scan = Scan.of(database, format, budget); const commit = scan.commit(name); scan.compare(tree, parents);
//! ```

// Whether one byte is the line feed that ends a line of a commit.
// `&u8` borrows the byte,
// as `split` hands it over.
// The answer is the shared one: `is_line_feed_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

/// The line that tells a person or the journal the scan went on past its budget.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
/// The kind of an object,
/// and the length of a name in this format.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    ObjectKind,
    name_length,
};
/// The object format the names and the entries are read in.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The objects themselves.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    MODE_GITLINK,
    is_tree_mode,
    parse_tree,
};
/// The parsed commit and tree,
/// and the modes an entry can have.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::{
    CommitFields,
    parse_commit,
};
/// The commits by name,
/// the committer times,
/// the comparisons made,
/// and the blobs found new.
use std::collections::{
    BTreeSet,
    HashMap,
    HashSet,
};
/// When the scan gives up.
use std::time::{
    Duration,
    Instant,
};

/// The tag of the scan's over-budget line.
const TAG: &str = "monochromatic-git-policy-cli lfs-object-scan";
/// What one scan reads and remembers.
pub(crate) struct Scan<'a> {
    /// The objects.
    database: &'a ObjectDatabase,
    /// The object format.
    format: ObjectFormat,
    /// Parsed commits by name.
    commits: HashMap<Vec<u8>, CommitFields>,
    /// Committer times of the parsed commits,
    /// in seconds.
    times: HashMap<Vec<u8>, i64>,
    /// Comparisons already made:
    /// a tree followed by the parent trees it was compared with.
    /// The same tree compared with
    ///  other parents (a root commit holding what a later commit also holds) is a different comparison.
    seen_trees: HashSet<Vec<Vec<u8>>>,
    /// Blobs that are new relative to some parent,
    /// by name.
    candidates: BTreeSet<Vec<u8>>,
    /// How long the scan may run before it says what it still looks through.
    budget: Duration,
    /// Reads the time the scan has spent;
    /// a control supplies a seam of its own.
    elapsed: Box<dyn FnMut() -> Duration + 'a>,
    /// Whether the over-budget line was already said.
    over_budget_said: bool,
    /// Whether the scan ran past its budget.
    ran_past_budget: bool,
}

impl<'a> Scan<'a> {
    /// What:
    ///  A scan of `database` in `format` that gives up `budget` from now.
    /// Why:
    ///   The maps a scan fills are its own,
    /// and the walk that asks for the answers only reads them,
    /// so the one place that makes a scan is in the file that holds its fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Scan.of(database, format, budget); // { commits: new Map(), times: new Map(), ... }
    /// ```
    pub(crate) fn of(
        database: &'a ObjectDatabase,
        format: ObjectFormat,
        budget: Duration,
    ) -> Scan<'a> {
        let began: Instant = Instant::now();
        return Scan::of_measured(database, format, budget, Box::new(move || began.elapsed()));
    }

    /// What:
    ///  A scan whose spent time is read through the given function.
    /// Why:
    ///   A control proves the over-budget notice and the continued walk without sleeping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Scan.ofMeasured(database, format, budget, elapsed); // elapsed: () => elapsedTime
    /// ```
    pub(crate) fn of_measured(
        database: &'a ObjectDatabase,
        format: ObjectFormat,
        budget: Duration,
        elapsed: Box<dyn FnMut() -> Duration + 'a>,
    ) -> Scan<'a> {
        return Scan {
            database,
            format,
            commits: HashMap::new(),
            times: HashMap::new(),
            seen_trees: HashSet::new(),
            candidates: BTreeSet::new(),
            budget,
            elapsed,
            over_budget_said: false,
            ran_past_budget: false,
        };
    }

    /// The object database the scan reads.
    pub(crate) fn object_database(&self) -> &'a ObjectDatabase {
        return self.database;
    }

    /// The parsed commit `name`;
    /// `None` when it is missing,
    /// not a commit,
    /// or in a spelling the reader declines.
    pub(crate) fn commit(
        &mut self,
        name: &[u8],
    ) -> Option<CommitFields> {
        if let Some(known) = self.commits.get(name) {
            return Some(known.clone());
        }
        let object = self.database.read(name)?;
        if object.kind != ObjectKind::Commit {
            return None;
        }
        let parsed: CommitFields = parse_commit(object.bytes.as_slice(), self.format)?;
        self.times
            .insert(name.to_vec(), committer_time(object.bytes.as_slice())?);
        self.commits.insert(name.to_vec(), parsed.clone());
        return Some(parsed);
    }

    /// The committer time of a commit already read.
    pub(crate) fn time(
        &self,
        name: &[u8],
    ) -> i64 {
        return self.times.get(name).copied().unwrap_or_default();
    }

    /// The entries of the tree `name`.
    fn tree(
        &self,
        name: &[u8],
    ) -> Option<Vec<crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::TreeEntry>>{
        let object = self.database.read(name)?;
        if object.kind != ObjectKind::Tree {
            return None;
        }
        return parse_tree(object.bytes.as_slice(), name_length(self.format));
    }

    /// The blobs a comparison found new,
    /// by name.
    pub(crate) fn candidates(&self) -> &BTreeSet<Vec<u8>> {
        return &self.candidates;
    }

    /// What:
    ///  Whether the scan has spent its budget,
    ///  saying once how many commits or candidates it still looks through.
    /// Why:
    ///   Going over the budget no longer declines the scan:
    ///  `git-lfs push --all` would read more than the scan it replaces.
    ///   The line tells a person or the journal that the scan still runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scan.overBudget(remaining); // true once elapsed >= budget; warns once
    /// ```
    pub(crate) fn over_budget(
        &mut self,
        remaining: usize,
    ) -> bool {
        let spent: Duration = (self.elapsed)();
        if spent < self.budget {
            return false;
        }
        self.ran_past_budget = true;
        if !self.over_budget_said {
            self.over_budget_said = true;
            warn(
                TAG,
                format!(
                    "the pointer scan has spent {} ms and still looks through {remaining} commits",
                    spent.as_millis()
                )
                .as_str(),
            );
        }
        return true;
    }

    /// What:
    ///  Whether the scan ran past its budget.
    /// Why:
    ///   The push's line tells that the scan went on after its budget instead of handing the work to `git-lfs --all`.
    ///
    /// In TS you'd write(pseudocode):
    /// ```ts
    /// scan.ranPastBudget(); // boolean
    /// ```
    pub(crate) fn ran_past_budget(&self) -> bool {
        return self.ran_past_budget;
    }

    /// Record the blobs of `tree` that none of the `parents` (trees at the same place) holds under the same name.
    pub(crate) fn compare(
        &mut self,
        tree: &[u8],
        parents: &[Vec<u8>],
    ) -> Option<()> {
        let mut parent_is_tree: bool = false;
        for parent in parents {
            if parent.as_slice() == tree {
                parent_is_tree = true;
                break;
            }
        }
        // The pair is recorded as seen only when no parent is the tree itself, as `||` stopped at the first true side.
        if parent_is_tree
            || !self
                .seen_trees
                .insert([vec![tree.to_vec()], parents.to_vec()].concat())
        {
            return Some(());
        }
        let entries = self.tree(tree)?;
        let mut parent_entries = Vec::with_capacity(parents.len());
        for parent in parents {
            parent_entries.push(self.tree(parent)?);
        }
        for entry in &entries {
            if entry.mode == MODE_GITLINK {
                continue;
            }
            // The entry of the same name in each parent that has one, in parent order.
            let mut counterparts: Vec<&crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::TreeEntry> = Vec::new();
            for list in &parent_entries {
                for candidate in list {
                    if candidate.name == entry.name {
                        counterparts.push(candidate);
                        break;
                    }
                }
            }
            if is_tree_mode(entry.mode) {
                let mut below: Vec<Vec<u8>> = Vec::new();
                for other in &counterparts {
                    if is_tree_mode(other.mode) {
                        below.push(other.id.clone());
                    }
                }
                self.compare(entry.id.as_slice(), below.as_slice())?;
            } else {
                let mut held_by_a_parent: bool = false;
                for other in &counterparts {
                    if other.id == entry.id && !is_tree_mode(other.mode) {
                        held_by_a_parent = true;
                        break;
                    }
                }
                if !held_by_a_parent {
                    self.candidates.insert(entry.id.clone());
                }
            }
        }
        return Some(());
    }
}

/// Whether one byte is the `>` that closes the email address of a committer line.
/// `&u8` borrows the byte,
/// as `rposition` hands it over.
fn is_closing_angle_byte(byte: &u8) -> bool {
    return *byte == b'>';
}

/// The committer time in seconds of a commit object's content.
fn committer_time(bytes: &[u8]) -> Option<i64> {
    let mut header_end_found: Option<usize> = None;
    for (position, pair) in bytes.windows(2).enumerate() {
        if pair == b"\n\n" {
            header_end_found = Some(position);
            break;
        }
    }
    let header_end: usize = header_end_found?;
    let mut committer_line: Option<&[u8]> = None;
    for line in bytes[..header_end].split(is_line_feed_byte) {
        if line.starts_with(b"committer ") {
            committer_line = Some(line);
            break;
        }
    }
    let line: &[u8] = committer_line?;
    let after_email: &[u8] = &line[line.iter().rposition(is_closing_angle_byte)? + 1..];
    let text: &str = std::str::from_utf8(after_email).ok()?;
    return text.split_whitespace().next()?.parse::<i64>().ok();
}
