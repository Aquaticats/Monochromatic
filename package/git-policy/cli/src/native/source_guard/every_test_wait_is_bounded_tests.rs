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
//!  a line of a test source that waits on a child and names no bound in its own line or in the window the scan reads.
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
//!  and a word's is stated on the line.
//!  The scan reads one line with a window of two lines below it and one above,
//!  which reaches the `Duration` a wait's argument list is continued onto and the `let` of a ceiling written before
//!  it.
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
//!  and a site not moved yet is one line of `test_waits_not_yet_bounded.txt` with its own reason,
//!  the way `test_children_not_yet_owned.txt` holds its own.
//!  A site the harness bounds is named by the function it stands in and the call it makes,
//!  never by the number of the line it happens to sit on,
//!  because a line number moves with every line an edit writes above it,
//!  and the guard then reported a site no change had touched.
//!  An entry whose function holds no such wait is a finding,
//!  and an entry that would excuse two waits at once is one too,
//!  so an entry covers one site and the list can only shrink.
//!
//! What it does not cover:
//!  a bound a macro expands to,
//!  a bound a glob import brings in under another name,
//!  and a bound more than two lines below its wait.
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

use super::every_test_wait_is_bounded_scan_tests::{
    Site,
    item_a_line_declares,
    unbounded_starts,
};
use super::test_children_owned_ledger_tests::{
    Entry,
    entries,
};
use super::test_children_owned_tests::{
    test_root,
    test_source_paths,
    test_sources_in,
};
use crate::source_scan_tests::{
    CrateRoot,
    real_roots,
    source_root,
    write_tree,
};

/// The ledger of the child waits that name no bound yet,
/// one line per site with its path and why it is not moved yet.
const LEDGER: &str = include_str!("test_waits_not_yet_bounded.txt");

/// The repair every message names,
/// so a reader who never saw this guard can act on it.
/// Why the helpers and not a number:
///  a `Duration` a control picks itself is not the bound the crate owes,
/// and each helper carries the bound its own measurement sized.
const REPAIR: &str = "give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command \
                      through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary \
                      through `passed`; a wait whose bound is a `Duration` beside it needs nothing";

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
    /// `/`-separated and relative to `src/native`.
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
    Harness {
        file: "testing/fixture_executable.rs",
        item: "executable",
        call: ".wait(",
        why: "the writer of a fixture executable, which item 35's survey named at line 50 and left to the harness's five \
              minutes",
    },
];

/// The files that define the bounded helpers this guard names,
/// which must stay inside the scope for the guard to mean anything.
const HELPERS_IN_SCOPE: &[&str] = &[
    "testing/fixture_git_bounded_query.rs",
    "testing/test_support_wait_bounds.rs",
];

/// What:
///  `fn sites_in(root, roots) -> Result<BTreeMap<String, Vec<Site>>, String>` maps each test source of the crate to the
///  unbounded child waits in it.
///  `BTreeMap<String, Vec<Site>>` is a map from text to a list kept in key order (TS:
///  `Map`,
///  iterated sorted).
/// Why:
///  The ledger is counted per file,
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
///  `fn unexplained_by_the_ledger(sites, test_sources, entries) -> Vec<String>` lists every way the tree's unbounded waits
///  and the ledger disagree.
///  `sites` maps a file to the lines of its waits,
///  `test_sources` holds the crate's test-only files,
///  and `entries` is the ledger.
/// Why:
///  A finding here is either a new site the ledger does not name,
///  a line whose site is gone,
///  a line whose reason is empty,
///  or a line naming a file that is no test source,
///  and each sentence says which of those it is so the way out is the repair written beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unexplainedByTheLedger(sites: Map<string, number[]>, testSources: string[], entries: Entry[]): string[]
/// ```
fn unexplained_by_the_ledger(
    sites: &BTreeMap<String, Vec<Site>>,
    test_sources: &[String],
    entries: &[Entry],
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut expected: BTreeMap<String, usize> = BTreeMap::new();
    let mut reported_absent: Vec<String> = Vec::new();
    for entry in entries {
        if entry.reason.is_empty() {
            found.push(format!(
                "{}: the ledger line gives no reason, and a line without one says nothing to the round that takes the \
                 site",
                entry.path
            ));
        }
        let is_a_source: bool = test_sources.iter().any(|path| return *path == entry.path);
        if !is_a_source && !reported_absent.contains(&entry.path) {
            reported_absent.push(entry.path.clone());
            found.push(format!(
                "{}: the ledger names it as a test source, and no `mod` declaration makes it one, so its lines outlived \
                 the file",
                entry.path
            ));
        }
        // What: `unwrap_or(0)` reads zero for a path the ledger has not counted yet.
        // Why:  a file's first line starts its count at one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = expected.get(entry.path) ?? 0;
        // ```
        let seen: usize = expected.get(entry.path.as_str()).copied().unwrap_or(0);
        expected.insert(entry.path.clone(), seen + 1);
    }
    for (path, found_sites) in sites {
        let named: usize = expected.get(path).copied().unwrap_or(0);
        if found_sites.len() <= named {
            continue;
        }
        // What: `unnamed` borrows the first site the ledger does not name, and its fields are read from the borrow.
        // Why:  a site is no longer a value copied out of the list, so the message reads it in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unnamed = foundSites[named];
        // ```
        let unnamed: &Site = &found_sites[named.min(found_sites.len() - 1)];
        found.push(format!(
            "{path}:{}: `{}` is an unbounded wait the ledger does not name, and the ledger names {named} of {} sites \
             here; {REPAIR}",
            unnamed.line,
            unnamed.call,
            found_sites.len()
        ));
    }
    for (path, named) in &expected {
        if reported_absent.contains(path) {
            continue;
        }
        let held: usize = sites
            .get(path)
            .map_or(0, |found_sites| return found_sites.len());
        if held < *named {
            found.push(format!(
                "{path}: the ledger still names {named} site(s) and the file holds {held}, so remove {} ledger line(s)",
                named - held
            ));
        }
    }
    return found;
}

/// What:
///  `fn findings_in(root, roots, ledger, excused) -> Result<Vec<String>, String>` is every way the tree's unbounded waits,
///  the excused entries and `ledger` disagree,
///  read from the sources under `root`.
///  `ledger` is the ledger's own text and `excused` the sites the harness bounds,
///  so a control can hand in a planted pair.
/// Why:
///  The control over the real tree and the control over a planted tree ask the same question,
///  so only the tree and the two lists differ between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(root: string, roots: CrateRoot[], ledger: string, excused: Harness[]): string[]  // throws Error
/// ```
fn findings_in(
    root: &Path,
    roots: &[CrateRoot],
    ledger: &str,
    excused: &[&Harness],
) -> Result<Vec<String>, String> {
    let sites: BTreeMap<String, Vec<Site>> = sites_in(root, roots)?;
    let mut found: Vec<String> = harness_findings(&sites, excused);
    let left: BTreeMap<String, Vec<Site>> = without_the_harness_bound(&sites, excused);
    let read: Vec<Entry> = entries(ledger)?;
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

/// The findings in this crate's own test sources.
fn findings() -> Vec<String> {
    return findings_in(
        source_root().as_path(),
        real_roots().as_slice(),
        LEDGER,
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
    let root: std::path::PathBuf = crate::test_support::fixture("source-guard-test-wait-bounds");
    let planted: String = PLANTED_WAITS.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", planted.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let sites: BTreeMap<String, Vec<Site>> =
        sites_in(root.as_path(), roots.as_slice()).expect("the fixture sources");
    let found: Vec<usize> = lines_of(&sites, "planted_tests.rs");
    crate::test_support::remove(root.as_path());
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
    let root: std::path::PathBuf = crate::test_support::fixture("source-guard-test-wait-helper");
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
    crate::test_support::remove(root.as_path());
    assert_eq!(
        found,
        vec![2],
        "the helper's line is no site, and the same wait with no helper above it is: {sites:?}"
    );
}

/// A planted wait with a `Duration` on its line is not reported,
/// and the same wait without one is,
/// so the bound this scan can see is read.
#[test]
fn a_planted_wait_with_a_duration_the_scan_sees_is_not_reported() {
    let root: std::path::PathBuf = crate::test_support::fixture("source-guard-test-wait-duration");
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
    crate::test_support::remove(root.as_path());
    assert_eq!(
        found,
        vec![6],
        "only the wait with no `Duration` beside it is a site: {sites:?}"
    );
}

/// A ledger line whose site is gone fails,
/// and one for a file that is no test source fails too,
/// so the list can only shrink.
#[test]
fn a_ledger_line_whose_site_is_gone_is_reported() {
    let root: std::path::PathBuf =
        crate::test_support::fixture("source-guard-test-wait-ledger-stale");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let stale: &str = "planted_tests.rs | one site, not moved yet\nplanted_tests.rs | a second site the file no longer \
                       holds\nmoved_away_tests.rs | a site of a file that is gone\n";
    let found: Vec<String> =
        findings_in(root.as_path(), roots.as_slice(), stale, &[]).expect("the fixture sources");
    crate::test_support::remove(root.as_path());
    assert!(
        found
            .iter()
            .any(|each| return each.contains("still names 2 site(s)")),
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
        crate::test_support::fixture("source-guard-test-wait-ledger-new");
    let planted: &[&str] = &[
        "fn unbounded() -> std::process::ExitStatus {",
        "    return child.wait().expect(\"the child ends\");",
        "}",
    ];
    let text: String = planted.join("\n");
    write_tree(root.as_path(), &[("planted_tests.rs", text.as_str())]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let found: Vec<String> =
        findings_in(root.as_path(), roots.as_slice(), "", &[]).expect("the fixture sources");
    crate::test_support::remove(root.as_path());
    assert_eq!(
        found.len(),
        1,
        "an empty ledger reports the one site: {found:?}"
    );
    assert!(found[0].contains("planted_tests.rs:2"), "{found:?}");
    assert!(REPAIR.contains("real_git_within"), "{REPAIR}");
    assert!(found[0].contains("real_git_within"), "{found:?}");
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
    let root: std::path::PathBuf = crate::test_support::fixture(name);
    write_tree(root.as_path(), &[("planted_tests.rs", text)]);
    let roots: [CrateRoot; 1] = [test_root("planted_tests.rs")];
    let found: Vec<String> =
        findings_in(root.as_path(), roots.as_slice(), "", excused).expect("the fixture sources");
    crate::test_support::remove(root.as_path());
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
