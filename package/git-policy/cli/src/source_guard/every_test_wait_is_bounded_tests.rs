//! What:
//!  The control that refuses a child start or a child wait in this crate's test sources
//!  that names no bound of its own,
//!  with the ledger of the sites the tree still holds and the entries the harness's five minutes excuses.
//! Why:
//!  The owner's rule for every wait is "nothing should ever wait forever or indefinitely",
//!  and it holds a control as much as the program it proves.
//!  A control file that ran `git --version` with no bound gave no verdict until a review's own deadline ended it,
//!  and a hung control file held a Pi run for six hours
//!  (issue 6436).
//!  A control owns every child it starts (`test_children_owned_tests.rs`),
//!  and owning a child ends it with the test rather than bounding the wait on it,
//!  so this guard reads the wait itself.
//!  The scans beside this one read the release files,
//!  the files no `cfg(test)` gates,
//!  so no guard saw a control's own start until this one.
//!
//! Scope:
//!  every file the module tree classifies as compiled for tests only
//!  (the classification `test_children_owned_tests.rs` uses).
//!  A file would be missed by moving out of that classification:
//!  a wait that a release file holds is read by `blocking_code_off_the_runtime_tests.rs`,
//!  whose `unretried-start` rule refuses `.spawn()` and `.output()` in any function of a release file that builds a
//!  `Command`,
//!  and a wait written in a `#[cfg(test)]`-gated helper of a release file that builds no `Command` there is read by
//!  neither guard;
//!  that is the shape a reader has to check.
//!
//! What it forbids:
//!  a line of a test source that waits on a child and is given no bound.
//!  The four waits it reads are `.output()`,
//!  `.status()`,
//!  `.wait()`,
//!  and `.wait_with_output()`.
//!  A `.spawn()` is not a site here:
//!  the wait it leads to is reported where it is written,
//!  and a child that no helper owns is `test_children_owned_tests.rs`'s subject.
//!  A bound the scan can see is either a helper call or a word:
//!  `Duration`,
//!  `BOUND`,
//!  `CEILING`,
//!  `DEADLINE`,
//!  `PATIENCE`,
//!  and `TIMEOUT`.
//!  A helper's bound is the helper's,
//!  and a word's is read where the wait is given it:
//!  the lines the wait's own argument list is written on,
//!  and the lines of the argument list of the call that takes the wait as an argument.
//!  A ceiling this crate computes and hands to that call by its name is read on the line above,
//!  where the `let` declares it.
//!  A `Duration` beside the wait instead of in that argument list is no bound for it (issue 6809).
//!
//! The repair is said once,
//! so every message sends the reader the same way:
//!  `real_git_within` for a query of real Git,
//!  `output_of_within_bound` for a command,
//!  `wait_within` for a child,
//!  and `passed` for a control of this test binary.
//!
//! Excuses and the ledger:
//!  a site whose bound is the harness's own is one line of `BOUNDED_BY_THE_HARNESS` with the record that decided it,
//!  and a site not moved yet is one line of a file of `test_waits_not_yet_bounded/` with its own reason,
//!  the way `test_children_not_yet_owned.txt` holds its own.
//!  The ledger is one file for each source folder under `src` that still holds a site,
//!  so a round pays one folder's file and touches no file of another round;
//!  this guard reads every file of the folder at run time,
//!  and a file's name is nothing it reads.
//!  Both name a site by the function it stands in and the call it makes,
//!  never by the number of the line it happens to sit on,
//!  because a line number moves with every line an edit writes above it,
//!  and the guard then reported a site no change had touched.
//!  A ledger line is counted for the place it names and not for its file:
//!  a wait written into a function the ledger already counts is a finding,
//!  where a count of the whole file would have covered it with a line naming another function.
//!  An entry whose function holds no such wait is a finding,
//!  an entry that would excuse two waits at once is one too,
//!  so an entry covers one site and the list can only shrink.
//!
//! What it does not cover:
//!  a bound a macro expands to,
//!  a bound a glob import brings in under another name,
//!  and a bound held in a name no `let` above the wait declares,
//!  which is how a value a receipt struct keeps is handed to a call.
//!  The anchor:
//!  the files that define the bounded helpers must stay inside the scope,
//!  or a guard that reached nothing would pass every tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(unboundedWaitsIn(testSources)).toEqual(ledgerSites());   // fewer sites every round
//! ```

use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use super::every_test_wait_is_bounded_scan_tests::{
    Site,
    WAIT_CALLS,
    item_a_line_declares,
    unbounded_starts,
};
use super::test_children_owned_tests::{
    test_root,
    test_source_paths,
    test_sources_in,
};
use crate::source_guard::source_scan_tests::tree::CrateRoot;
use crate::source_guard::source_scan_tests::{
    real_roots,
    source_root,
    write_tree,
};

/// The folder of ledger files beside this guard,
/// `/`-separated and relative to the crate's source root.
/// One file for each source folder under `src` that still holds a site,
/// each named after that folder and holding one line per site with the file it is written in,
/// the function it stands in,
/// the call that waits,
/// and why it is not moved yet.
/// A file's name is how the rounds that pay the ledger stay out of one another's way,
/// and it is nothing this guard reads:
/// every `.txt` file of the folder is read,
/// and only their lines are compared with the tree.
/// The folder's `README.md` says what its files hold,
/// and it is a file of the folder this guard passes over:
/// its lines are prose and no entry.
const LEDGER_FOLDER: &str = "source_guard/test_waits_not_yet_bounded";

/// What:
///  `fn ledger_texts(root) -> Result<Vec<(String, String)>, String>` is every ledger file this guard reads under `root`:
///  the name the ledger gives it,
///  and its own text.
///  `Vec<(String, String)>` is a list of pairs,
///  in the order of their file names (TS:
///  `[string, string][]`).
/// Why:
///  The ledger is data beside the code and one file for each source folder,
///  so it is read at run time rather than folded in by `include_str!`:
///  a round that pays a site's line then changes one file of the tree and no source of this guard,
///  and two rounds that pay two folders touch no file of one another.
///  A line is compared with the tree by its three names and never by the file it was read from,
///  so a file whose name no longer matches the folder its lines name costs nothing.
///  A folder that holds no ledger file is no ledger rather than a failure,
///  because the round that pays the last line of a file deletes the file it emptied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ledgerTexts(root: string): [string, string][]   // throws Error
/// ```
fn ledger_texts(root: &Path) -> Result<Vec<(String, String)>, String> {
    let folder: PathBuf = root.join(LEDGER_FOLDER);
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    // What: `names` is every `.txt` entry of the folder that is a file, by its own name, in name order.
    // Why:  a ledger file is a `.txt` file, so the folder's README is no ledger;
    //       and a fixed order is what makes a message about two files of one folder read the same twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = (await readdir(folder)).filter((name) => name.endsWith('.txt')).sort();
    // ```
    let listing: std::fs::ReadDir = std::fs::read_dir(folder.as_path())
        .map_err(|error| return format!("cannot read the folder {LEDGER_FOLDER}: {error}"))?;
    let mut names: Vec<String> = Vec::new();
    for entry in listing {
        let found = entry
            .map_err(|error| return format!("cannot read an entry of {LEDGER_FOLDER}: {error}"))?;
        if !found.path().is_file() {
            continue;
        }
        let name: String = found.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".txt") {
            continue;
        }
        names.push(name);
    }
    names.sort();
    let mut read: Vec<(String, String)> = Vec::new();
    for name in names {
        let path: PathBuf = folder.join(name.as_str());
        let ledger: String = format!("{LEDGER_FOLDER}/{name}");
        let text: String = std::fs::read_to_string(path.as_path())
            .map_err(|error| return format!("cannot read {ledger}: {error}"))?;
        read.push((ledger, text));
    }
    return Ok(read);
}

/// The repair every message names,
/// so a reader who never saw this guard can act on it.
/// Why the helpers and not a number:
///  a `Duration` a control picks itself is not the bound the crate owes,
/// and each helper carries the bound its own measurement sized.
const REPAIR: &str = "give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command \
                      through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary \
                      through `passed`; a `Duration` this line hands the wait needs nothing";

/// What:
///  `struct Harness { ... }` is one site whose bound is the harness's own five minutes:
///  the file that holds it,
///  the function it stands in,
///  the call that waits,
///  and the record that decided it stays.
///  `&'static str` is a borrowed text that lives as long as the program (sibling:
///  `String`,
///  the owned buffer).
/// Why:
///  `.config/nextest.toml` ends a test at five minutes,
///  so a hang ends the run with the test named instead of holding it,
///  and `doc/planning/cli-git-no-unbounded-waits.md` item 35 accepted four fixture helpers that way.
///  Naming the function and the call rather than the line is what makes a site that moved into another function a
///  finding,
///  and what leaves the entry standing when an edit writes a line above the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Harness = { file: string; item: string; call: string; why: string };
/// ```
struct Harness {
    /// The file that holds the site,
    /// `/`-separated and relative to `src`.
    file: &'static str,
    /// The function the wait stands in,
    /// as its `fn` declaration names it.
    item: &'static str,
    /// The call that waits,
    /// as the scan spells it.
    call: &'static str,
    /// Why the harness's five minutes is the bound this site has.
    why: &'static str,
}

/// The sites `doc/planning/cli-git-no-unbounded-waits.md` item 35 leaves to the harness.
/// Why four entries and three files:
///  item 35 names four helpers and the line each sat on in the survey of 2026-11-03.
///  `umask_child_test_support.rs` hands its child to `child_test_process::finished`,
///  which is a bound the scan accepts,
///  so it holds no site now,
///  and two of the other three hold one more site beside the one the survey counted.
const BOUNDED_BY_THE_HARNESS: &[Harness] = &[
    Harness {
        file: "command/command_test_support.rs",
        item: "git_output",
        call: ".output(",
        why: "the command folder's fixture Git run, which item 35's survey named at line 190 and left to the harness's five \
              minutes because a hang ends the run with the test named",
    },
    Harness {
        file: "command/command_test_support.rs",
        item: "git_with_input",
        call: ".wait_with_output(",
        why: "the same folder's fixture Git fed on standard input, left to the harness by the reason item 35 gives for the \
              helper above",
    },
    Harness {
        file: "index/index_reset_support_git.rs",
        item: "git_with",
        call: ".wait_with_output(",
        why: "the index folder's fixture Git run, which item 35's survey named at line 58 of `index_reset_support.rs` \
              before that file split, and left to the harness's five minutes",
    },
];

/// The files that define the bounded helpers this guard names,
/// which must stay inside the scope for the guard to mean anything.
const HELPERS_IN_SCOPE: &[&str] = &["testing/fixture_git_bounded_query.rs"];

/// What:
///  `fn sites_in(root, roots) -> Result<BTreeMap<String, Vec<Site>>, String>` maps each test source of the crate to the
///  unbounded child waits in it.
///  `BTreeMap<String, Vec<Site>>` is a map from text to a list kept in key order (TS:
///  `Map`,
///  iterated sorted).
/// Why:
///  The ledger is read one place at a time,
///  and a file that holds no such wait is absent rather than present with an empty list,
///  so a ledger line for it is reported as one whose site is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sitesIn(root: string, roots: CrateRoot[]): Map<string, Site[]>  // throws Error
/// ```
fn sites_in(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<BTreeMap<String, Vec<Site>>, String> {
    let mut found: BTreeMap<String, Vec<Site>> = BTreeMap::new();
    for file in test_sources_in(root, roots)? {
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .map_err(|error| return format!("cannot read {}: {error}", file.path))?;
        let sites: Vec<Site> = unbounded_starts(text.as_str())
            .map_err(|error| return format!("{}: {error}", file.path))?;
        if sites.is_empty() {
            continue;
        }
        found.insert(file.path, sites);
    }
    return Ok(found);
}

/// What:
///  `fn without_the_harness_bound(sites, excused) -> BTreeMap<String, Vec<Site>>` is `sites` with every site an excused
///  entry names taken out.
/// Why:
///  A site the harness bounds is excused by the function it stands in and the call it makes,
///  and the ledger is compared with what is left,
///  so the two lists cannot excuse one site twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheHarnessBound(sites: Map<string, Site[]>, excused: Harness[]): Map<string, Site[]>
/// ```
fn without_the_harness_bound(
    sites: &BTreeMap<String, Vec<Site>>,
    excused: &[&Harness],
) -> BTreeMap<String, Vec<Site>> {
    let mut left: BTreeMap<String, Vec<Site>> = BTreeMap::new();
    for (path, found) in sites {
        let kept: Vec<Site> = found
            .iter()
            .filter(|site| {
                return !excused.iter().any(|entry| {
                    return entry.file == path.as_str()
                        && entry.item == site.item
                        && entry.call == site.call;
                });
            })
            .cloned()
            .collect();
        if !kept.is_empty() {
            left.insert(path.clone(), kept);
        }
    }
    return left;
}

/// What:
///  `fn harness_findings(sites, excused) -> Vec<String>` is every excused entry the tree no longer fits:
///  an entry that names no function,
///  an entry whose function holds no unbounded wait with that call,
///  and an entry whose function holds more than one.
/// Why:
///  An excuse covers one site,
///  so the list can only shrink,
///  and an entry that would excuse two waits at once would pass a wait nothing bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function harnessFindings(sites: Map<string, Site[]>, excused: Harness[]): string[]
/// ```
fn harness_findings(
    sites: &BTreeMap<String, Vec<Site>>,
    excused: &[&Harness],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for entry in excused {
        if entry.item.is_empty() {
            found.push(format!(
                "{}: [{}]: this excuse names no function, and an excuse names the function its wait stands in: {}",
                entry.file, entry.call, entry.why
            ));
            continue;
        }
        // What: `map_or` answers zero for a file the map does not name, and `filter` counts the sites of that file the
        //       entry names.
        // Why:  an entry that names no site is stale, and one that names two says less than the guard needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const matching = (sites.get(entry.file) ?? []).filter((site) => site.item === entry.item && site.call === entry.call).length;
        // ```
        let matching: usize = sites.get(entry.file).map_or(0, |found_sites| {
            return found_sites
                .iter()
                .filter(|site| return site.item == entry.item && site.call == entry.call)
                .count();
        });
        if matching == 0 {
            found.push(format!(
                "{}: [{}] in `{}`: no unbounded wait with that call stands in that function any more, so remove this \
                 excuse: {}",
                entry.file, entry.call, entry.item, entry.why
            ));
            continue;
        }
        if matching > 1 {
            found.push(format!(
                "{}: [{}] in `{}`: {matching} unbounded waits with that call stand in that function, and an excuse \
                 covers one site: give all but one a bound of its own: {}",
                entry.file, entry.call, entry.item, entry.why
            ));
        }
    }
    return found;
}

/// What:
///  `fn lines_of(sites, path) -> Vec<usize>` is the line numbers of one file's sites,
///  which is what a control asserts on.
/// Why:
///  A control reads where a site stands rather than the whole record,
///  and a file the map does not name holds no site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesOf(sites: Map<string, Site[]>, path: string): number[]
/// ```
fn lines_of(
    sites: &BTreeMap<String, Vec<Site>>,
    path: &str,
) -> Vec<usize> {
    return sites
        .get(path)
        .map(|found| return found.iter().map(|site| return site.line).collect())
        .unwrap_or_default();
}

/// What:
///  `struct Debt { ... }` is one line of the ledger:
///  the file that holds the site,
///  the function it stands in,
///  the call that waits,
///  and why the site is not moved onto the bounded helper yet.
///  `String` is an owned text buffer (sibling:
///  `&str`,
///  a borrowed view).
/// Why:
///  A line names one site by what an edit above it does not move:
///  the function the wait stands in and the call it makes,
///  the same pair `Harness` names,
///  so a new wait written into a file the ledger already lists is a finding rather than a count that covers it.
///  `String` and not `&str` because the line outlives the ledger's text,
///  and its reason is read back in a failure message.
///  The ledger file's own name stands beside it,
///  so a message about a line sends its reader to the file of the ledger folder that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Debt = { ledger: string; file: string; item: string; call: string; reason: string }
/// ```
#[derive(Debug)]
struct Debt {
    /// The ledger file the line stands in,
    /// `/`-separated and relative to the crate's source root.
    ledger: String,
    /// The file that holds the site,
    /// `/`-separated and relative to `src`.
    file: String,
    /// The function the wait stands in,
    /// as its `fn` declaration names it.
    item: String,
    /// The call that waits,
    /// as `WAIT_CALLS` spells it.
    call: String,
    /// Why the site is not moved onto a bounded helper yet.
    reason: String,
}

/// The character that ends a field of a ledger line and begins the next.
const SEPARATOR: char = '|';

/// How many fields a ledger line holds:
/// the file,
/// the function,
/// the call,
/// and the reason.
const FIELDS: usize = 4;

/// What:
///  `fn debts(ledger_file, ledger) -> Result<Vec<Debt>, String>` reads one ledger file's text into its lines.
///  A line that is blank or begins with `#` is a note and is skipped.
///  `Result<Vec<Debt>, String>` is "the lines or one text saying what is wrong" (sibling:
///  `Option<Vec<Debt>>`,
///  which cannot say why).
/// Why:
///  The ledger is data beside the code,
///  so a person can add a line while moving a folder,
///  and a malformed line fails here rather than silently excusing nothing.
///  A call is read against `WAIT_CALLS` because the scan spells a site's call one way,
///  and a line that spells it another way names no site this guard can find.
///  Every message names the file it read the line from,
///  because the ledger is a folder of files and a line's number means nothing without its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debts(ledgerFile: string, ledger: string): Debt[]   // throws Error
/// ```
fn debts(
    ledger_file: &str,
    ledger: &str,
) -> Result<Vec<Debt>, String> {
    let mut read: Vec<Debt> = Vec::new();
    for (index, line) in ledger.lines().enumerate() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // What: `splitn` cuts the line at its first three separators only, so a reason may carry the character itself.
        // Why:  a reason is prose a person writes, and it is not read by any field after it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = trimmed.split('|', 3 + 1).map((each) => each.trim());
        // ```
        let parts: Vec<&str> = trimmed.splitn(FIELDS, SEPARATOR).collect();
        if parts.len() != FIELDS {
            return Err(format!(
                "{ledger_file}: ledger line {} names {} fields where a line names {FIELDS}, which are the file, the \
                 function, the call and the reason: {trimmed}",
                index + 1,
                parts.len()
            ));
        }
        let item: &str = parts[1].trim();
        if item.is_empty() {
            return Err(format!(
                "{ledger_file}: ledger line {} names no function, and a line names the function its wait stands in so \
                 that a wait that moved into another function is a finding: {trimmed}",
                index + 1
            ));
        }
        let call: &str = parts[2].trim();
        if !WAIT_CALLS.iter().any(|each| return *each == call) {
            return Err(format!(
                "{ledger_file}: ledger line {} names the call `{call}`, which is no call of `WAIT_CALLS` and so no \
                 site this guard reads",
                index + 1
            ));
        }
        // What: `Debt { ... }` builds the one line the loop read.
        // Why:  the caller compares it with the sites of the tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // read.push({ file: parts[0], item: parts[1], call: parts[2], reason: parts[3] });
        // ```
        read.push(Debt {
            ledger: String::from(ledger_file),
            file: String::from(parts[0].trim()),
            item: String::from(item),
            call: String::from(call),
            reason: String::from(parts[3].trim()),
        });
    }
    return Ok(read);
}

/// What:
///  `fn debts_in(ledgers) -> Result<Vec<Debt>, String>` is every line of every ledger file this guard read.
/// Why:
///  The ledger is one file for each source folder,
///  so the guard asks the same question of each of them and compares one list of lines with the one tree.
///  A malformed line of any file fails the whole reading,
///  because a file the guard skipped would excuse nothing while looking read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debtsIn(ledgers: [string, string][]): Debt[]   // throws Error
/// ```
fn debts_in(ledgers: &[(String, String)]) -> Result<Vec<Debt>, String> {
    let mut read: Vec<Debt> = Vec::new();
    for (name, text) in ledgers {
        read.extend(debts(name.as_str(), text.as_str())?);
    }
    return Ok(read);
}

/// What:
///  `struct WhereAWaitStands { ... }` is how one site is named:
///  the file it is written in,
///  the function it stands in,
///  and the call that waits.
/// Why:
///  A line number moves with every line an edit writes above the wait,
///  while these three stay what the edit did not touch,
///  so a debt and a site are compared by these and by nothing else.
///  The type is also the key a count is kept under,
///  which is what stops one file's count from covering a wait written somewhere else in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereAWaitStands = { file: string; item: string; call: string }
/// ```
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct WhereAWaitStands {
    /// The file the wait is written in,
    /// `/`-separated and relative to `src`.
    file: String,
    /// The function the wait stands in,
    /// as its `fn` declaration names it.
    item: String,
    /// The call that waits,
    /// as `WAIT_CALLS` spells it.
    call: String,
}

/// What:
///  `fn waits_by_where_they_stand(sites) -> BTreeMap<WhereAWaitStands, Vec<usize>>` maps each place a wait stands in to
///  the lines of the waits written there.
///  `sites` maps a file to its sites.
/// Why:
///  The ledger names a place and a count of waits there,
///  and the message for a wait nothing names has to open at the line it is written on,
///  so the lines are kept beside the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsByWhereTheyStand(sites: Map<string, Site[]>): Map<WhereAWaitStands, number[]>
/// ```
fn waits_by_where_they_stand(
    sites: &BTreeMap<String, Vec<Site>>
) -> BTreeMap<WhereAWaitStands, Vec<usize>> {
    let mut found: BTreeMap<WhereAWaitStands, Vec<usize>> = BTreeMap::new();
    for (file, found_sites) in sites {
        for site in found_sites {
            // What: the place this one site stands in, as the ledger names it.
            // Why:  a file's waits are counted one place at a time, never as one number for the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const place = { file, item: site.item, call: site.call };
            // ```
            let place: WhereAWaitStands = WhereAWaitStands {
                file: file.clone(),
                item: site.item.clone(),
                call: String::from(site.call),
            };
            found.entry(place).or_default().push(site.line);
        }
    }
    return found;
}

/// What:
///  `fn debts_by_where_they_stand(debts) -> BTreeMap<WhereAWaitStands, Vec<String>>` is the ledger's lines per place,
///  each with the ledger file that holds it.
/// Why:
///  A place may hold more than one wait of one call,
///  so the ledger's answer for a place is how many lines it writes for that place,
///  and a count of one is what a place with one wait needs.
///  The ledger file stands beside each line,
///  because the ledger is a folder of files and the line to remove is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function debtsByWhereTheyStand(debts: Debt[]): Map<WhereAWaitStands, string[]>
/// ```
fn debts_by_where_they_stand(debts: &[Debt]) -> BTreeMap<WhereAWaitStands, Vec<String>> {
    let mut found: BTreeMap<WhereAWaitStands, Vec<String>> = BTreeMap::new();
    for debt in debts {
        // What: the place this one ledger line names.
        // Why:  the line's file, function and call are the same three the scan answers for a site.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const place = { file: debt.file, item: debt.item, call: debt.call };
        // ```
        let place: WhereAWaitStands = WhereAWaitStands {
            file: debt.file.clone(),
            item: debt.item.clone(),
            call: debt.call.clone(),
        };
        found.entry(place).or_default().push(debt.ledger.clone());
    }
    return found;
}

/// What:
///  `fn ledger_files_of(ledgers) -> Vec<&str>` is the ledger files a place's lines stand in,
///  each named once and in the order the reading met them.
/// Why:
///  A message that sends a reader to remove lines names the files those lines are in,
///  and two lines of one file are one file to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ledgerFilesOf(ledgers: string[]): string[]
/// ```
fn ledger_files_of(ledgers: &[String]) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for ledger in ledgers {
        if !found.contains(&ledger.as_str()) {
            found.push(ledger.as_str());
        }
    }
    return found;
}

/// What:
///  `fn unexplained_by_the_ledger(sites, test_sources, debts) -> Vec<String>` lists every way the tree's unbounded waits
///  and the ledger disagree.
///  `sites` maps a file to the waits in it,
///  `test_sources` holds the crate's test-only files,
///  `debts` is the ledger,
///  each line with the ledger file it stands in.
/// Why:
///  A finding here is either a wait no line names,
///  a line whose wait the file no longer holds,
///  a line whose reason is empty,
///  or a line naming a file that is no test source,
///  and each sentence says which of those it is so the way out is the repair written beside it.
///  A sentence about a line names the ledger file that holds it,
///  because the ledger is a folder of files and the line to remove is one of them.
///  Comparing one place at a time is what makes a wait added to a file the ledger already lists a finding:
///  a count of a whole file would cover it with a line that names another function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unexplainedByTheLedger(sites: Map<string, Site[]>, testSources: string[], debts: Debt[]): string[]
/// ```
fn unexplained_by_the_ledger(
    sites: &BTreeMap<String, Vec<Site>>,
    test_sources: &[String],
    debts: &[Debt],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut reported_absent: Vec<String> = Vec::new();
    for debt in debts {
        if debt.reason.is_empty() {
            found.push(format!(
                "{}: the ledger line for `{}` in `{}` of {} gives no reason, and a line without one says nothing to the \
                 round that takes the site",
                debt.ledger, debt.call, debt.item, debt.file
            ));
        }
        let is_a_source: bool = test_sources.iter().any(|path| return *path == debt.file);
        if !is_a_source && !reported_absent.contains(&debt.file) {
            reported_absent.push(debt.file.clone());
            found.push(format!(
                "{}: {} names it as a test source, and no `mod` declaration makes it one, so its lines outlived the \
                 file",
                debt.file, debt.ledger
            ));
        }
    }
    let waits: BTreeMap<WhereAWaitStands, Vec<usize>> = waits_by_where_they_stand(sites);
    let named: BTreeMap<WhereAWaitStands, Vec<String>> = debts_by_where_they_stand(debts);
    for (place, lines) in &waits {
        let counted: usize = named.get(place).map_or(0, |ledgers| return ledgers.len());
        if lines.len() <= counted {
            continue;
        }
        // What: `unnamed` borrows the first line of the place that the ledger's lines do not account for.
        // Why:  the message sends a reader to one line to open, and the ledger's lines are read as the first ones here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unnamed = lines[counted];
        // ```
        let unnamed: usize = lines[counted];
        found.push(format!(
            "{}:{unnamed}: `{}` in `{}` is an unbounded wait the ledger does not name: the ledger names {counted} of \
             the {} waits of that call that function holds; {REPAIR}",
            place.file,
            place.call,
            place.item,
            lines.len()
        ));
    }
    for (place, ledgers) in &named {
        if reported_absent.contains(&place.file) {
            continue;
        }
        let held: usize = waits.get(place).map_or(0, |lines| return lines.len());
        let counted: usize = ledgers.len();
        if held < counted {
            // What: the ledger files the place's lines stand in, each once, as one text a message can name.
            // Why:  a reader opens the file a line is in, and two lines of one file are one file to open.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const files = [...new Set(ledgers)].join('`, `');
            // ```
            let files: String = ledger_files_of(ledgers).join("`, `");
            found.push(format!(
                "{}: the ledger still names {counted} `{}` wait(s) in `{}` and the function holds {held}, so remove {} \
                 ledger line(s): `{files}`",
                place.file,
                place.call,
                place.item,
                counted - held
            ));
        }
    }
    return found;
}

/// What:
///  `fn findings_in(root, roots, ledgers, excused) -> Result<Vec<String>, String>` is every way the tree's unbounded waits,
///  the excused entries and `ledgers` disagree,
///  read from the sources under `root`.
///  `ledgers` is every ledger file this guard read,
///  each with its own text,
///  and `excused` the sites the harness bounds,
///  so a control can hand in a planted pair.
/// Why:
///  The control over the real tree and the control over a planted tree ask the same question,
///  so only the tree and the two lists differ between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(root: string, roots: CrateRoot[], ledgers: [string, string][], excused: Harness[]): string[]  // throws Error
/// ```
fn findings_in(
    root: &Path,
    roots: &[CrateRoot],
    ledgers: &[(String, String)],
    excused: &[&Harness],
) -> Result<Vec<String>, String> {
    let sites: BTreeMap<String, Vec<Site>> = sites_in(root, roots)?;
    let mut found: Vec<String> = harness_findings(&sites, excused);
    let left: BTreeMap<String, Vec<Site>> = without_the_harness_bound(&sites, excused);
    let read: Vec<Debt> = debts_in(ledgers)?;
    found.extend(unexplained_by_the_ledger(
        &left,
        test_source_paths(root, roots)?.as_slice(),
        read.as_slice(),
    ));
    return Ok(found);
}

/// The sites the harness bounds,
/// borrowed so the callers below read one list.
fn excused_by_the_harness() -> Vec<&'static Harness> {
    return BOUNDED_BY_THE_HARNESS.iter().collect();
}

/// The findings in this crate's own test sources,
/// read against every file of the crate's own ledger folder.
fn findings() -> Vec<String> {
    let root: PathBuf = source_root();
    let ledgers: Vec<(String, String)> =
        ledger_texts(root.as_path()).expect("the crate's own ledger folder");
    return findings_in(
        root.as_path(),
        real_roots().as_slice(),
        ledgers.as_slice(),
        excused_by_the_harness().as_slice(),
    )
    .expect("the crate's own sources");
}

/// What:
///  `fn missing_helpers(root, roots) -> Result<Vec<String>, String>` is every file of `HELPERS_IN_SCOPE` the scope no longer
///  reads.
/// Why:
///  A scan that reached nothing would pass every tree,
///  and the files that define the bounded helpers are the proof that this scope still reads the code the ban is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingHelpers(root: string, roots: CrateRoot[]): string[]  // throws Error
/// ```
fn missing_helpers(
    root: &Path,
    roots: &[CrateRoot],
) -> Result<Vec<String>, String> {
    let paths: Vec<String> = test_source_paths(root, roots)?;
    return Ok(HELPERS_IN_SCOPE
        .iter()
        .filter(|file| {
            return !paths.iter().any(|path| return path == *file);
        })
        .map(|file| return String::from(*file))
        .collect());
}

/// What:
///  `fn one_ledger(text) -> Vec<(String, String)>` is one planted ledger file holding `text`.
/// Why:
///  The controls that plant a ledger hand in lines rather than a folder of files,
///  and the file's name is what a message about one of its lines names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLedger = (text: string): [string, string][] => [['planted_wait_ledger.txt', text]];
/// ```
fn one_ledger(text: &str) -> Vec<(String, String)> {
    return vec![(String::from("planted_wait_ledger.txt"), String::from(text))];
}

/// What:
///  `PLANTED_WAITS` is one planted test file,
///  one entry per line so the line numbers this control asserts on are the file's own.
/// Why:
///  A text folded across the source's own lines would put a wait on whichever line the folding chose,
///  and the control would assert on a line the plant never meant.
const PLANTED_WAITS: &[&str] = &[
    "fn unbounded() -> std::process::Output {",
    "    let mut command: Command = Command::new(\"git\");",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
    "",
    "fn through_the_helper() -> QueryAnswer {",
    "    return real_git_within(real_git(), None, &[], &[], None, FIXTURE_GIT_BOUND);",
    "}",
    "",
    "fn with_a_duration_on_its_line() -> std::process::Output {",
    "    return finished_within_at(Duration::from_secs(5), || return command.output().expect(\"runs\"));",
    "}",
    "",
    "// A comment naming command.output() and child.wait() says nothing.",
    "const A_NEEDLE: &str = \"command.output() and child.wait()\";",
    "",
    "fn starts_only() -> std::io::Result<()> {",
    "    let mut command: Command = Command::new(\"git\");",
    "    let _child: Child = command.spawn()?;",
    "    return Ok(());",
    "}",
    "",
    "fn waits_with_no_bound() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// No test source of this crate waits on a child without a bound,
/// beyond the sites the harness's five minutes excuses and the sites the ledger names with their reason.
#[test]
fn every_test_wait_is_bounded() {
    let found: Vec<String> = findings();
    assert!(found.is_empty(), "{REPAIR}:\n{}", found.join("\n"));
}

/// The scope still reaches the files that define the bounded helpers,
/// so a guard that reached nothing fails here instead of passing every tree.
#[test]
fn the_scope_still_reaches_the_bounded_helpers() {
    let missing: Vec<String> = missing_helpers(source_root().as_path(), real_roots().as_slice())
        .expect("the crate's own sources");
    assert!(
        missing.is_empty(),
        "these files are no test source any more, so this guard reads none of the code its repair names:\n{}",
        missing.join("\n")
    );
}

/// Every site the harness excuses is still a wait of this crate's test sources,
/// so an excuse that outlived its line fails here.
#[test]
fn every_excused_site_is_still_a_wait() {
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(source_root().as_path(), real_roots().as_slice())
            .expect("the crate's own sources");
    let stale: Vec<String> = harness_findings(&sites, excused_by_the_harness().as_slice());
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}

/// The scan finds a planted wait and passes over one a helper bounds,
/// one a `Duration` bounds and one only a comment or a text names,
/// so a scan that stopped reading would fail here rather than passing every tree.
#[test]
fn the_scan_finds_a_planted_wait_and_passes_a_bounded_one() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-bounds");
    let planted: String = PLANTED_WAITS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(root.as_path(), roots.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![3, 24],
        "the wait with no bound beside it and the plain `child.wait()` are the sites: {sites:?}"
    );
}

/// A planted start through the bounded helper is not reported,
/// and the same start written without the helper is,
/// so the helper this guard names is the one the scan accepts.
#[test]
fn a_planted_start_through_the_bounded_helper_is_not_reported() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-helper");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::Output {",
        "    return command.output().expect(\"the fixture Git runs\");",
        "}",
        "",
        "fn bounded_by_the_helper() -> Option<std::process::Output> {",
        "    return finished_within(move || return command.output().expect(\"runs\"));",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(root.as_path(), roots.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![2],
        "the helper's line is no site, and the same wait with no helper above it is: {sites:?}"
    );
}

/// A planted wait with a `Duration` inside the argument list it is given is not reported,
/// and the same wait with the `Duration` beside that list is,
/// so the bound is read where the wait is given it.
#[test]
fn a_planted_wait_with_a_duration_the_scan_sees_is_not_reported() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-duration");
    let planted: &[&str] = &[
        "fn bounded_by_a_duration() -> std::process::Output {",
        "    return ended_within(child.wait().expect(\"the child ends\"), Duration::from_secs(5));",
        "}",
        "",
        "fn the_same_wait_with_no_duration() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(root.as_path(), roots.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![6],
        "only the wait with no `Duration` beside it is a site: {sites:?}"
    );
}

/// What:
///  One planted file whose waits name no bound,
///  with a `Duration` written beside them in the three ways a line-based scan reads by accident:
///  two lines below,
///  on the line above with no name the wait writes,
///  and on the line above with the name the wait is given.
/// Why:
///  Issue 6809 was read from `bounded_near`,
///  which answered true on any bound word within one line above and two below,
///  so the first two of those three excused a wait nothing bounded.
///  The third is the shape a ceiling is handed to a call in,
///  and it is the one the scan must keep reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_WAITS_BESIDE_A_BOUND = ['fn times_something_else() ...', '    let _status = child.wait() ...', '    let taken: Duration = began.elapsed();', '    return taken;', '}', '', 'fn below_a_ceiling_it_does_not_name() ...', '    let ceiling: Duration = Duration::from_secs(5);', '    return child.wait() ...', '}', '', 'fn below_a_ceiling_it_is_given() ...', '    let ceiling: Duration = Duration::from_secs(5);', '    return ended_within(child.wait() ..., ceiling);', '}'];
/// ```
const PLANTED_WAITS_BESIDE_A_BOUND: &[&str] = &[
    "fn times_something_else() -> Duration {",
    "    let _status: std::process::ExitStatus = child.wait().expect(\"the child ends\");",
    "    let taken: Duration = began.elapsed();",
    "    return taken;",
    "}",
    "",
    "fn below_a_ceiling_it_does_not_name() -> std::process::ExitStatus {",
    "    let ceiling: Duration = Duration::from_secs(5);",
    "    return child.wait().expect(\"the child ends\");",
    "}",
    "",
    "fn below_a_ceiling_it_is_given() -> std::process::ExitStatus {",
    "    let ceiling: Duration = Duration::from_secs(5);",
    "    return ended_within(child.wait().expect(\"the child ends\"), ceiling);",
    "}",
];

/// A wait with a `Duration` two lines below it is reported,
/// and so is one with an unrelated ceiling on the line above,
/// while the wait that is handed the ceiling is not,
/// so a bound that stands beside a wait excuses nothing.
#[test]
fn a_planted_wait_with_a_duration_beside_it_that_it_is_not_given_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-beside");
    let planted: String = PLANTED_WAITS_BESIDE_A_BOUND.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(root.as_path(), roots.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found,
        vec![2, 9],
        "the wait with the `Duration` below it and the one below a ceiling it never writes are the sites: {sites:?}"
    );
}

/// What:
///  One planted test file's wait,
///  written once and planted in two folders so each folder's ledger file has a site of its own.
/// Why:
///  The ledger is one file for each source folder,
///  so a guard that read one file of it would report the other folder's wait as one nothing names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_IN_EACH_OF_TWO_FOLDERS = ['fn its_wait() ...', '    return child.wait() ...', '}'];
/// ```
const A_WAIT_IN_EACH_OF_TWO_FOLDERS: &[&str] = &[
    "fn its_wait() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// An entry of a second file of the ledger folder names its site,
/// and a line of either file that the source no longer holds is reported with the file it stands in,
/// so the ledger is every file of its folder and never one of them.
#[test]
fn a_ledger_entry_in_a_second_file_of_the_ledger_folder_is_read() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-ledger-two-files");
    let planted: String = A_WAIT_IN_EACH_OF_TWO_FOLDERS.join("\n");
    write_tree(
        root.as_path(),
        &[
            ("first/planted_tests.rs", planted.as_str()),
            ("second/planted_tests.rs", planted.as_str()),
            (
                "source_guard/test_waits_not_yet_bounded/first.txt",
                "first/planted_tests.rs | its_wait | .wait( | the first folder's line, not moved yet\n",
            ),
            (
                "source_guard/test_waits_not_yet_bounded/second.txt",
                "second/planted_tests.rs | its_wait | .wait( | the second folder's line, not moved yet\n",
            ),
        ],
    );
    let roots: [CrateRoot; 2] = [
        test_root("first/planted_tests.rs"),
        test_root("second/planted_tests.rs"),
    ];
    let ledgers: Vec<(String, String)> =
        ledger_texts(root.as_path()).expect("the fixture ledger folder");
    let found: Vec<String> = findings_in(root.as_path(), roots.as_slice(), ledgers.as_slice(), &[])
        .expect("the fixture sources");
    // What: the second reading leaves the second file naming a function its own source no longer holds.
    // Why:  a sentence about a line sends its reader to the ledger file that holds it, which one file of the folder
    //       cannot do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFixtureFile({ root, path: 'source_guard/test_waits_not_yet_bounded/second.txt', text: STALE_LINE });
    // ```
    write_tree(
        root.as_path(),
        &[(
            "source_guard/test_waits_not_yet_bounded/second.txt",
            "second/planted_tests.rs | a_function_the_file_no_longer_holds | .wait( | the line an edit left behind\n",
        )],
    );
    let stale_ledgers: Vec<(String, String)> =
        ledger_texts(root.as_path()).expect("the fixture ledger folder");
    let stale: Vec<String> = findings_in(
        root.as_path(),
        roots.as_slice(),
        stale_ledgers.as_slice(),
        &[],
    )
    .expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        found.is_empty(),
        "an entry of either file of the ledger folder names its site, and a guard that reads one file of the folder \
         reports the other folder's wait as one nothing names: {found:?}"
    );
    assert_eq!(
        stale.len(),
        2,
        "the second folder's wait no line names, and the line the source no longer holds: {stale:?}"
    );
    assert!(
        stale
            .iter()
            .any(|each| return each.contains("second/planted_tests.rs:2")),
        "the wait no line names is reported at its own line: {stale:?}"
    );
    assert!(
        stale.iter().any(|each| {
            return each.contains("second.txt") && each.contains("so remove 1 ledger line(s)");
        }),
        "the line the source no longer holds is reported with the ledger file that holds it: {stale:?}"
    );
}

/// A ledger line whose site is gone fails,
/// and one for a file that is no test source fails too,
/// so the list can only shrink.
#[test]
fn a_ledger_line_whose_site_is_gone_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-ledger-stale");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let stale: &str = "planted_tests.rs | unbounded | .wait( | one site, not moved yet\nplanted_tests.rs | unbounded | \
                       .wait( | a second site the file no longer holds\nmoved_away_tests.rs | gone | .wait( | a site of a \
                       file that is gone\n";
    let found: Vec<String> = findings_in(
        root.as_path(),
        roots.as_slice(),
        one_ledger(stale).as_slice(),
        &[],
    )
    .expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        found
            .iter()
            .any(|each| return each.contains("still names 2 `.wait(` wait(s)")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("moved_away_tests.rs")),
        "{found:?}"
    );
    assert_eq!(
        found.len(),
        2,
        "one stale count and one absent file: {found:?}"
    );
}

/// A new site the ledger does not name fails,
/// and the message names the line,
/// the call and the bounded helper.
#[test]
fn a_new_site_the_ledger_does_not_name_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-ledger-new");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let found: Vec<String> =
        findings_in(root.as_path(), roots.as_slice(), &[], &[]).expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found.len(),
        1,
        "an empty ledger reports the one site: {found:?}"
    );
    assert!(found[0].contains("planted_tests.rs:2"), "{found:?}");
    assert!(REPAIR.contains("real_git_within"), "{REPAIR}");
    assert!(found[0].contains("real_git_within"), "{found:?}");
}

/// What:
///  One planted file with two functions,
///  the first holding three waits and the second holding one,
///  and the ledger text the controls below hand in.
/// Why:
///  A count of a whole file covers the second function's wait with a line naming the first,
///  which is what issue 6809 read the ledger doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_WAITS_IN_TWO_FUNCTIONS = ['fn first() ...', '    let a = child.wait() ...', '    let b = child.wait() ...', '    let c = child.wait() ...', '}', '', 'fn second() ...', '    let d = child.wait() ...', '}'];
/// ```
const PLANTED_WAITS_IN_TWO_FUNCTIONS: &[&str] = &[
    "fn first() -> std::process::ExitStatus {",
    "    let _a: std::process::ExitStatus = child.wait().expect(\"the child ends\");",
    "    let _b: std::process::ExitStatus = child.wait().expect(\"the child ends\");",
    "    return child.wait().expect(\"the child ends\");",
    "}",
    "",
    "fn second() -> std::process::ExitStatus {",
    "    return child.wait().expect(\"the child ends\");",
    "}",
];

/// What:
///  The ledger that names the three waits of `first`,
///  and one wait in a function the planted file no longer holds.
/// Why:
///  Its lines and the file's waits are four each,
///  so a count of the file leaves the file's waits unexplained by nothing,
///  while a count of the place it names finds the second function's wait and the stale line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEDGER_OF_ONE_FUNCTION = 'planted_tests.rs | first | .wait( | a wait of the first function\n'.repeat(3)
///   + 'planted_tests.rs | a_function_the_file_no_longer_holds | .wait( | the line an edit left behind\n';
/// ```
const LEDGER_OF_ONE_FUNCTION: &str = "planted_tests.rs | first | .wait( | a wait of the first function, not moved yet\n\
                                       planted_tests.rs | first | .wait( | a wait of the first function, not moved yet\n\
                                       planted_tests.rs | first | .wait( | a wait of the first function, not moved yet\n\
                                       planted_tests.rs | a_function_the_file_no_longer_holds | .wait( | the line an \
                                       edit left behind\n";

/// A wait written into a function the ledger does not count is reported,
/// although the file's own count of waits is no higher than the ledger's lines,
/// and the stale line is reported beside it,
/// so a line counts the place it names and never the whole file.
#[test]
fn a_wait_in_another_function_of_a_listed_file_is_reported() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-ledger-place");
    let planted: String = PLANTED_WAITS_IN_TWO_FUNCTIONS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let found: Vec<String> = findings_in(
        root.as_path(),
        roots.as_slice(),
        one_ledger(LEDGER_OF_ONE_FUNCTION).as_slice(),
        &[],
    )
    .expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert_eq!(
        found.len(),
        2,
        "the wait of the function the ledger does not count, and the line naming a place the file no longer holds: \
         {found:?}"
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("planted_tests.rs:8") && each.contains("in `second`")),
        "the finding opens at the second function's wait and names the function it stands in: {found:?}"
    );
    assert!(
        found.iter().any(|each| {
            return each.contains("a_function_the_file_no_longer_holds")
                && each.contains("so remove 1 ledger line(s)");
        }),
        "the stale line is reported as one to remove: {found:?}"
    );
}

/// A ledger line that names a call the scan does not read is an error,
/// so a line misspelt by hand fails instead of excusing nothing.
#[test]
fn a_ledger_line_that_names_no_wait_call_is_an_error() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("source-guard-test-wait-ledger-misspelt");
    let planted: String = PLANTED_WAITS_IN_TWO_FUNCTIONS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let outcome: Result<Vec<String>, String> = findings_in(
        root.as_path(),
        roots.as_slice(),
        one_ledger("planted_tests.rs | first | .waited( | a call the scan does not read\n")
            .as_slice(),
        &[],
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    let error: String = outcome.expect_err("a misspelt call is an error");
    assert!(error.contains(".waited("), "{error}");
}

/// A file whose literal never closes is an error,
/// so an unterminated text hides no wait from the guard.
#[test]
fn a_file_with_an_unterminated_literal_is_an_error() {
    let outcome = unbounded_starts("fn a() {\n    let text = \"starts and never ends;\n");
    assert!(outcome.is_err(), "{outcome:?}");
}

/// What:
///  The two helpers the excuse controls below plant,
///  written one line each so the line a wait stands on is the control's own.
/// Why:
///  One helper holds the wait an excuse names and the other holds a wait no excuse names,
///  and the control writes a doc line above them to prove what moves and what does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_EXCUSED_WAITS = ['fn excused_helper() ...', '    return command.output() ...', '}', '', 'fn an_unexcused_helper() ...', '    return command.output() ...', '}'];
/// ```
const PLANTED_EXCUSED_WAITS: &[&str] = &[
    "fn excused_helper() -> std::process::Output {",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
    "",
    "fn an_unexcused_helper() -> std::process::Output {",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
];

/// The two doc lines a control writes above `PLANTED_EXCUSED_WAITS`,
/// which move every wait in that text two lines down.
const AN_EDIT_ABOVE_THE_EXCUSED_HELPER: &[&str] = &[
    "/// A doc line the edit wrote above the helper.",
    "/// A second one, so every wait below it stands two lines lower.",
];

/// What:
///  The helpers a control plants so the wait an excuse names has moved into another function.
/// Why:
///  A line number would still match the moved wait,
///  and the excuse names a function that holds nothing now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_WAIT_THAT_MOVED = ['fn excused_helper() ...', '    return command.stdout_read() ...', '}', '', 'fn the_function_the_wait_moved_into() ...', '    return command.output() ...', '}'];
/// ```
const PLANTED_WAIT_THAT_MOVED: &[&str] = &[
    "fn excused_helper() -> std::process::Output {",
    "    return command.output_where_no_wait_is_made();",
    "}",
    "",
    "fn the_function_the_wait_moved_into() -> std::process::Output {",
    "    return command.output().expect(\"the fixture Git runs\");",
    "}",
];

/// What:
///  The one helper a control plants with two unbounded waits in it.
/// Why:
///  An excuse covers one site,
///  and an entry that would excuse both must fail rather than pass the second wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_TWO_WAITS_IN_ONE_FUNCTION = ['fn a_helper_with_two_waits() ...', '    let first = command.output() ...', '    return command.output() ...', '}'];
/// ```
const PLANTED_TWO_WAITS_IN_ONE_FUNCTION: &[&str] = &[
    "fn a_helper_with_two_waits() -> std::process::Output {",
    "    let first: std::process::Output = command.output().expect(\"runs\");",
    "    return command.output().expect(\"runs again\");",
    "}",
];

/// What:
///  `fn findings_of_a_planted_tree(name, text, excused) -> Vec<String>` writes one planted test file,
///  reads the findings of that tree with no ledger,
///  and removes the tree.
///  `&[Harness]` is a borrowed list of excuses (sibling:
///  `Vec<Harness>`,
///  the list such a borrow is taken from).
/// Why:
///  Every excuse control asks the same question of a different tree and the same empty ledger,
///  so only the text and the excuses differ between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsOfAPlantedTree(name, text, excused): string[]  // throws Error
/// ```
fn findings_of_a_planted_tree(
    name: &str,
    text: &str,
    excused: &[&Harness],
) -> Vec<String> {
    let root: std::path::PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(name);
    write_tree(root.as_path(), &[("planted_tests.rs", text)]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let found: Vec<String> =
        findings_in(root.as_path(), roots.as_slice(), &[], excused).expect("the fixture sources");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    return found;
}

/// The excuse the controls below hand in,
/// which names the planted helper's own function and call.
fn the_planted_excuse() -> Harness {
    return Harness {
        file: "planted_tests.rs",
        item: "excused_helper",
        call: ".output(",
        why: "a planted excuse, whose site this control plants and reads",
    };
}

/// An excuse names the function its wait stands in,
/// so a doc line written above that function leaves the excuse standing,
/// and the wait no excuse names is still reported.
#[test]
fn an_excuse_outlives_a_line_an_edit_wrote_above_its_wait() {
    let mut lines: Vec<&str> = AN_EDIT_ABOVE_THE_EXCUSED_HELPER.to_vec();
    lines.extend(PLANTED_EXCUSED_WAITS);
    let planted: String = lines.join("\n");
    let excuse: Harness = the_planted_excuse();
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-above",
        planted.as_str(),
        &[&excuse],
    );
    assert_eq!(
        found.len(),
        1,
        "the excused wait is taken out and the other one is reported: {found:?}"
    );
    assert!(
        found[0].contains("planted_tests.rs:8"),
        "the wait no excuse names is reported at its own line: {found:?}"
    );
}

/// An excuse whose function holds no such wait is reported,
/// and the wait that moved into another function is reported as one nothing names.
#[test]
fn an_excuse_whose_wait_moved_into_another_function_is_reported() {
    let planted: String = PLANTED_WAIT_THAT_MOVED.join("\n");
    let excuse: Harness = the_planted_excuse();
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-moved",
        planted.as_str(),
        &[&excuse],
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().any(|each| {
            return each.contains("no unbounded wait with that call stands in that function");
        }),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("planted_tests.rs:6")),
        "the wait that moved is reported at the line it moved to: {found:?}"
    );
}

/// An excuse that would cover two waits in one function is reported,
/// so an entry always covers one site.
#[test]
fn an_excuse_that_would_cover_two_waits_is_reported() {
    let planted: String = PLANTED_TWO_WAITS_IN_ONE_FUNCTION.join("\n");
    let excuse: Harness = Harness {
        file: "planted_tests.rs",
        item: "a_helper_with_two_waits",
        call: ".output(",
        why: "a planted excuse that names a function holding two waits",
    };
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-two-waits",
        planted.as_str(),
        &[&excuse],
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("2 unbounded waits with that call stand in that function"),
        "{found:?}"
    );
}

/// An excuse that names no function is reported,
/// so no entry excuses a wait the guard could not place.
#[test]
fn an_excuse_that_names_no_function_is_reported() {
    let planted: String = PLANTED_EXCUSED_WAITS.join("\n");
    let excuse: Harness = Harness {
        file: "planted_tests.rs",
        item: "",
        call: ".output(",
        why: "a planted excuse that names no function at all",
    };
    let found: Vec<String> = findings_of_a_planted_tree(
        "source-guard-wait-excuse-no-function",
        planted.as_str(),
        &[&excuse],
    );
    assert!(
        found
            .iter()
            .any(|each| return each.contains("this excuse names no function")),
        "{found:?}"
    );
}

/// What:
///  A `fn` declaration names the function it declares,
///  whatever visibility or qualifier stands before it,
///  and a line that declares no function names none.
/// Why:
///  The host carries no rustfmt,
///  so the guard cannot ask a formatter,
///  and a reader that took any line holding `fn` for a declaration would name a wait after a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(itemALineDeclares('pub(crate) fn git_with(')).toBe('git_with');
/// expect(itemALineDeclares('let f = |x| x;')).toBeUndefined();
/// ```
#[test]
fn a_declaration_names_its_function_and_another_line_names_none() {
    assert_eq!(
        item_a_line_declares("pub(crate) fn git_with("),
        Some(String::from("git_with"))
    );
    assert_eq!(
        item_a_line_declares("    fn a_method("),
        Some(String::from("a_method"))
    );
    assert_eq!(
        item_a_line_declares("pub(super) fn a_super_visor("),
        Some(String::from("a_super_visor")),
        "a visibility whose bracket closes in its own word is one word"
    );
    assert_eq!(
        item_a_line_declares("async fn run("),
        Some(String::from("run"))
    );
    assert_eq!(
        item_a_line_declares("pub(in crate::a) fn inside("),
        Some(String::from("inside"))
    );
    assert_eq!(
        item_a_line_declares("pub unsafe extern     fn called("),
        Some(String::from("called")),
        "the ABI's literal is spaces in the text this reader is given"
    );
    assert_eq!(
        item_a_line_declares("let f: fn() = nothing;"),
        None,
        "a `fn` written as a type declares no function"
    );
    assert_eq!(
        item_a_line_declares("    let f = |x: u8| return x;"),
        None,
        "a closure declares no named function"
    );
    assert_eq!(item_a_line_declares(""), None);
    assert_eq!(
        item_a_line_declares("fn"),
        None,
        "a `fn` keyword with no name after it declares nothing"
    );
}
