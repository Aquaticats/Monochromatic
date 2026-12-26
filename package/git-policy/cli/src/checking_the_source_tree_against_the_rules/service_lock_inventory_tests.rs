//! What:
//!  Guard for the lock inventory of the service and its support modules:
//! a lock primitive (a mutex,
//! a read-write lock,
//! a condition variable,
//! a `flock`) may stand in these sources only on the inventory below,
//! and only with its reason written in the comment block directly above its declaration (the first line that uses it).
//! Why:
//!  The owner's rule is lock-free first:
//! atomic rename,
//! exclusive creation,
//! one owner per item,
//! and an unavoidable lock that covers the smallest unit with its reason beside it (`AGENTS.md`,
//! "Concurrency is lock-free first").
//! A lock added to one of these modules later must therefore be a decision recorded here and explained in the code,
//! never a reflex.
//! Every file is named by its module name and never by the folder it stands in,
//! because a move carries a file into another folder and leaves its module name alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const file of sources) for (const line of lockLines(file)) expect(inventory.has(file) && reasonAbove(file, line)).toBe(true);
//! ```

// What:
//  `discover` is the shared walk of this crate's source tree and `source_text` reads one of the files it lists,
//  both from the module the source-scan checks keep their base in.
// Why:
//  This guard walked the sources with a listing of its own,
//  so how it treats a `uses` link was a second decision beside the shared one (issue 6598).
//
// In TS you'd write (pseudocode):
// ```ts
// import { discover, source_text, source_root } from './source_scan_tests'
// ```
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::walk::discover;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    source_root,
    source_text,
};

// What:
//  `module_name_of` is a source file's module name, the last part of its `/`-separated identity without `.rs`,
//  and `modules_the_scope_no_longer_reads` is every module name no file of a list answers to,
//  both from the module this folder's bans keep their readings in.
// Why:
//  This guard named its files by the folder each stood in,
//  so the move that scatters the folders would leave every one of its lookups reading nothing,
//  and a lookup that reads nothing passes every ban.
//
// In TS you'd write (pseudocode):
// ```ts
// import { moduleNameOf, modulesTheScopeNoLongerReads } from '../source_scan_banned_lines_tests'
// ```
use crate::checking_the_source_tree_against_the_rules::{
    module_name_of,
    modules_the_scope_no_longer_reads,
};

/// The sources this guard covers,
/// by the start of their module name:
/// the service,
/// the work queue,
/// the discarded store,
/// the index lock handling,
/// the support modules they use,
/// and the per-slot root claim of the clone-mount handler,
/// whose claim must stay lock-free (`per_slot_`).
const COVERED_PREFIXES: &[&str] = &[
    "service_",
    "claim_time",
    "discarded_",
    "index_lock_",
    "journald_native",
    "git_version",
    "config_",
    "private_storage",
    "file_steps_that_report_why_they_failed",
    "work_item",
    "candidate_",
    // The store the candidates live in, whose module the move renamed from `candidate_store`.
    "owner_of_candidate",
    "policy_",
    "markdown_",
    "standards_review_",
    // The standards review's own log line, whose module the move renamed from `standards_review_entry`.
    "review_log_entries",
    "commit_",
    "diagnostic_",
    // The one queue mechanism both of the line queues above are made of
    // (`the_queue_and_its_thread`), which holds the lock its callers and its thread share.
    "the_queue_and_its_thread",
    "slot_identity_",
    "per_slot_",
    // The one place a push's programs are kept (`push_record_waiting_for_its_programs`), which holds the lock
    //  its landing and the round that runs its push share, and which arrived here from the service program when those
    //  values left it for the message and the push record that waits for them.
    "push_record_",
    // The claim a live process keeps on a tree's own directory, and the sweep that asks it before removing a tree,
    //  which lives beside the scratch places and the shadow pool (`tree_held_by_a_live_process`).
    "tree_held_by_a_live_process",
];

/// The source files that ship nothing,
///  by their module names:
///  a mock server,
///  a fixture,
/// and the hooks a control sets at a fault point of the service,
///  each declared under `#[cfg(test)]` in its folder's module tree.
/// Why:
///   Their locks are a test's own,
///  and an inventory entry would say one of them ships;
///  keeping the file out of the scan instead would hide the production locks beside it.
/// `service_fault_hooks_test_support` holds the hold a control sets on whichever thread reaches a fault point,
/// and `service_fault` declares it under `#[cfg(test)]`.
///  It arrived with `7663284896`,
///  which ran a filtered unit selection that did not include this scan.
/// A module name is what a move leaves alone,
///  so both files are named here without the folders they stand in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_ONLY_SOURCES = ['standards_review_mock', 'service_fault_hooks_test_support'];
/// ```
const TEST_ONLY_SOURCES: &[&str] = &[
    "standards_review_mock",
    // The hold registry of `hold_on_any_thread`,
    //  declared `#[cfg(test)]` by `service_fault`;
    // a control waits there on a connection's read of a Git directory's instance,
    //  so the client's beat is watched while that read waits.
    "service_fault_hooks_test_support",
];

/// Words that name a lock primitive in code.
const LOCK_WORDS: &[&str] = &["Mutex", "RwLock", "Condvar", "flock(", "LOCK_EX", "LOCK_SH"];

/// The words a comment block above a kept lock must contain,
/// which is where its reason is written.
const REASON_MARKER: &str = "Lock kept:";

/// The words a line starts with when it opens an import,
/// whichever visibility the import has.
const USE_PREFIXES: &[&str] = &["use ", "pub use ", "pub(crate) use ", "pub(super) use "];

/// The locks that stay,
/// by module name:
/// what each protects is in the comment block above it,
/// and in `SPEC.md`.
/// A module name is what the move that scatters this crate's folders leaves alone,
/// so no entry here names a folder.
const INVENTORY: &[&str] = &[
    "journald_native_the_sink",
    // The directories this service is collecting:
    //  a set that a landing, a connection and a collection read and change together,
    //  so it cannot be one atomic.
    "service_repository_scratch_sweep",
    // The trees the requests the service holds named, in memory only, and the collection that spares them:
    //  a connection notes one and a landing releases one while the collection asks of every entry of a scratch place
    //  whether a request still lands on it, so under the lock one entry is added, counted or removed and nothing of it
    //  touches a disk.
    "service_scratch_trees_of_queued_requests",
    // The drawn shadows this service holds ready, in memory only:
    //  the draw's own thread records one and every connection's answer takes one,
    //  so two threads reach the list, and under it the list is changed and nothing else.
    "service_shadow_draw",
    // The claim a live process keeps on one tree's own directory, shared by its holders and asked exclusively by a
    //  sweep, taken without waiting and held through the removal, so no wall-clock step can make a live tree read as
    //  abandoned and no holder can begin in a tree a removal is emptying. It covers one tree and nothing else, and the
    //  kernel releases it when its holder ends.
    "tree_held_by_a_live_process",
    // The programs and transport settings each queued push record still has, in memory only:
    //  a landing records them for the record its commit became and the round that runs that record takes them, so two
    //  threads reach the list, and under it one entry is looked up, replaced or removed while nothing of it touches a disk.
    "push_record_waiting_for_its_programs",
    // The lines of one queue waiting for the stream they are written to, how many found no room, and which line the
    //  stream has reached: the diagnostic lines' queue and the service log's queue are this one mechanism
    //  (`the_queue_and_its_thread`), so one entry covers both. A caller hands a line and goes on while one
    //  thread takes lines and waits on the stream, and under the lock one line is pushed or popped and one number is moved,
    //  while the write itself, which may wait for the reader as long as the reader takes, runs outside it.
    "the_queue_and_its_thread",
    "commit_build_part_durations",
    "commit_index_builds",
    "commit_prepare_part_durations",
    "service_index_prestage_the_markers_made_ahead",
    // The right to replace one worktree's address's socket file: one process holds it at a time for the three system
    // calls a takeover makes (a probe, an unlink and a bind), it is taken without waiting, and the kernel gives it up
    // when its holder ends at any instruction. Nothing else reads it.
    "service_address_takeover_claim",
    // The object names whose bytes a final-newline pass has already judged canonical, in memory only:
    //  the content pass before a commit lands adds to the set and the gate over the landed commit reads it, so two
    //  passes of one command reach it, and under the lock one name is inserted or looked up while nothing of it
    //  touches a disk. The names are bounded and a set past its bound is emptied, so the memory it takes cannot grow
    //  with the commits a service process serves.
    "policy_final_newline_canonical_objects",
    // The last housekeeping-deferral line said for each work directory, in memory only:
    //  one service process can serve more than one work directory and tests run several rounds at once, so the map is read
    //  and written under one short lock that covers only the lookup and insert, while the line is logged outside it.
    "service_work_drain_housekeeping_and_upkeep",
    // The last failure each place wrote, in memory only:
    //  a cleaning pass runs on a blocking thread of the service and under the lock one text is looked up and replaced while
    //  nothing of it touches a disk.
    "service_state_cleaning_place",
    // The looks that run for each repository now, in memory only:
    //  a service thread starts a look and the look's thread removes it when it ends, so two threads reach the list,
    //  and under the lock one pair of look kind and repository is looked up, added or removed while nothing of it touches
    //  a disk.
    "service_work_looks_beside_the_drain",
    // The instant each named step of one test request was reached, in memory only:
    //  a client's own thread, a service's connection task and its landing thread all record one under their fixture's
    //  scope, and under the lock one entry is pushed or the oldest are dropped, while nothing of it touches a disk. The
    //  list exists in a test build alone, and a release build calls a function that records nothing.
    "service_step_instants_kept_while_the_process_runs",
];

/// What:
///  `name_starts_with(path, prefix)` answers whether the module name of the file at `path` begins with `prefix`.
/// Why:
///  The guard's scope is a list of name prefixes and a move changes a file's folder and never its module name,
///  so a prefix read against the module name covers the file wherever it lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameStartsWith = (path: string, prefix: string): boolean => moduleNameOf(path).startsWith(prefix);
/// ```
fn name_starts_with(
    path: &str,
    prefix: &str,
) -> bool {
    // What: `module_name_of(path)` is the file's own module name, the last `/`-separated part without `.rs`.
    // Why:  the name is what a split and a move leave alone, so it is what a prefix is matched against.
    let name: &str = module_name_of(path);
    // What: `starts_with(prefix)` borrows the prefix and answers whether the name begins with those bytes.
    // Why:  `service_` reaches the service's every module and the receivers a split cuts from one.
    return name.starts_with(prefix);
}

/// Whether the module name of `path` starts with one of the covered prefixes.
fn is_covered(path: &str) -> bool {
    return COVERED_PREFIXES
        .iter()
        .any(|prefix| return name_starts_with(path, prefix));
}

/// What:
///  The covered sources of this package,
///  each as its `/`-separated identity under `src` and its text.
/// Why:
///  The walk lists every source file once and reads nothing through a `uses` link,
///  and each file's text is read on its own from that listing;
///  a control of this guard asserts on the names and the text beside each other,
///  and the covered files are the few whose module names start with one of `COVERED_PREFIXES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const coveredSources = () => discover(sourceRoot()).filter((path) => isCovered(path) && !path.endsWith('_tests.rs')).map((path) => [path, sourceText(path)])
/// ```
fn covered_sources() -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for relative in discover(&source_root()).expect("the crate's sources") {
        if is_covered(relative.as_str()) && !relative.ends_with("_tests.rs") {
            found.push((relative.clone(), source_text(relative.as_str())));
        }
    }
    found.sort();
    return found;
}

/// The lines of `source` that use a lock primitive in code:
/// not comments,
/// not imports.
fn lock_lines(source: &str) -> Vec<usize> {
    let mut numbers: Vec<usize> = Vec::new();
    // The root rustfmt.toml writes imports vertically, one name to a line inside the `use` block,
    //  so a line inside an open `use` block is an import as much as the `use` line is,
    //  and the block stays open until the line that holds its closing semicolon.
    let mut inside_use_block: bool = false;
    for (number, line) in source.lines().enumerate() {
        let code: &str = line.trim_start();
        let opens_use: bool = USE_PREFIXES.iter().any(|prefix| {
            return code.starts_with(prefix);
        });
        if inside_use_block || opens_use {
            inside_use_block = !code.contains(';');
            continue;
        }
        let names_a_lock: bool = LOCK_WORDS.iter().any(|word| {
            return code.contains(word);
        });
        if !code.starts_with("//") && names_a_lock {
            numbers.push(number);
        }
    }
    return numbers;
}

/// The lines of `source` that declare a shipped lock:
///  every lock line that is not under `#[cfg(test)]`.
/// Why:
///   A test's own lock protects nothing a person runs,
///  and the reason an inventory entry demands is about what ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shipped = lockLines(source).filter((line) => !isTestOnlyLock(source, line));
/// ```
fn shipped_lock_lines(source: &str) -> Vec<usize> {
    return lock_lines(source)
        .into_iter()
        .filter(|number| return !is_test_only_lock(source, *number))
        .collect();
}

/// Whether the comment block directly above line `number` of `source` carries the reason marker.
fn reason_above(
    source: &str,
    number: usize,
) -> bool {
    let lines: Vec<&str> = source.lines().collect();
    let mut cursor: usize = number;
    while cursor > 0 {
        cursor -= 1;
        let above: &str = lines[cursor].trim_start();
        if above.starts_with("//") && above.contains(REASON_MARKER) {
            return true;
        }
        if !above.starts_with("//") && !above.starts_with("#[") {
            return false;
        }
    }
    return false;
}

/// The modules of the commit-check route the guard covers,
///  one or more for each stage:
///  candidate listing,
///  the policy pass with the canonical-object set one of its policies keeps,
///  Markdown check,
///  standards review and commit preparation.
/// Why:
///   These are the modules a lock is most tempting in (the checks run before every commit),
///  and a lock added there must be a decision recorded here like any other.
///  Each is named by its module name and never by a folder,
///  because the move that scatters this crate's source folders carries every one of these files
///  elsewhere and leaves its module name alone.
/// Gotcha:
///  the names are read as the module names files answer to,
///  so a round that renames one of these modules adds the new name here.
const CHECK_ROUTE_MODULES: &[&str] = &[
    // The listing of candidates a commit is made from.
    "owner_of_candidate_versions",
    // The built-in pass over a final newline, and the canonical-object set that pass keeps.
    "policy_final_newline",
    "policy_final_newline_canonical_objects",
    // The Markdown check.
    "markdown_linter",
    // The standards review's own record of one entry.
    "review_log_entries",
    // The commit's own preparation.
    "commit_command",
];

/// What:
///  Every module of the commit-check route answers to a source this guard covers.
/// Why:
///   The guard enforced the owner's "use as few locks as possible" for the service and
///       missed the whole route that runs before a commit,
///  so a lock added to a candidate or policy file shipped without a reason and nothing reported it.
///  A source counted here can be flagged by the inventory control,
///  and a module no source answers for is a scope that quietly shrank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(modulesTheScopeNoLongerReads(coveredSources(), CHECK_ROUTE_MODULES)).toEqual([]);
/// ```
#[test]
fn the_check_route_is_covered() {
    let sources: Vec<(String, String)> = covered_sources();
    // What: the route's module names that no covered source answers, which is empty when the route is covered.
    // Why:  a name that matches no file reaches nothing, and a scope that reached nothing would pass every ban.
    let unread: Vec<String> =
        modules_the_scope_no_longer_reads(sources.as_slice(), CHECK_ROUTE_MODULES);
    // What: `join(", ")` writes the missing names as one line a reader can act on.
    // Why:  a red names every module the scope lost, so one run mends the whole list.
    let missing: String = unread.join(", ");
    assert!(
        unread.is_empty(),
        "these modules of the commit-check route answer to no covered source: {missing}"
    );
}

/// What:
///  A lock declared under `#[cfg(test)]` ships nothing and needs no inventory entry.
/// Why:
///  The service and the check route hold test-only locks (a handoff gate,
/// a mock server);
///  an inventory entry for one would say it ships,
///  which is wrong,
///  and leaving the file out of the scan would hide the production locks beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(isTestOnly('#[cfg(test)]\n    gate: Mutex<()>,', 1)).toBe(true);
/// ```
#[test]
fn the_scan_tells_a_test_only_lock_from_a_shipped_one() {
    assert!(is_test_only_lock("#[cfg(test)]\n    gate: Mutex<()>,\n", 1));
    assert!(!is_test_only_lock(
        "static HELD: Mutex<u8> = Mutex::new(0);\n",
        0
    ));
}

/// Whether the lock at `number` of `source` is declared under `#[cfg(test)]`,
///  so it ships nothing.
fn is_test_only_lock(
    source: &str,
    number: usize,
) -> bool {
    let lines: Vec<&str> = source.lines().collect();
    let mut cursor: usize = number;
    while cursor > 0 {
        cursor -= 1;
        let above: &str = lines[cursor].trim_start();
        if above.starts_with("#[cfg(test)]") {
            return true;
        }
        // Only the attribute lines directly above the declaration decide; a doc comment or code ends the block.
        if !above.starts_with("#[") {
            return false;
        }
    }
    return false;
}

/// A lock stands only in a file on the inventory.
#[test]
fn a_lock_stands_only_in_a_file_on_the_inventory() {
    let strays: Vec<String> = covered_sources()
        .into_iter()
        .filter(|(path, source)| {
            // What: the file's module name, which the two lists are matched against.
            // Why:  both lists name modules, so a file that moved into another folder is still found or still excused.
            let module: &str = module_name_of(path.as_str());
            return !TEST_ONLY_SOURCES.contains(&module)
                && !shipped_lock_lines(source.as_str()).is_empty()
                && !INVENTORY.contains(&module);
        })
        .map(|(name, _)| {
            return name;
        })
        .collect();
    assert!(
        strays.is_empty(),
        "locks outside the inventory (remove them, or keep them with the reason and list the file): {strays:?}"
    );
}

/// Every lock on the inventory has its reason in the comment block above its declaration,
/// and no file stays on the inventory once it has no lock.
#[test]
fn every_kept_lock_has_its_reason_beside_it_and_the_inventory_has_no_stale_entry() {
    let sources: Vec<(String, String)> = covered_sources();
    for kept in INVENTORY {
        // What: how many covered sources answer this entry's module name.
        // Why:  a search would take the first of two files that share a name and excuse the other file's lock,
        //  so an entry that names no one file fails here.
        let answering: usize = sources
            .iter()
            .filter(|(path, _)| return module_name_of(path.as_str()) == *kept)
            .count();
        assert_eq!(
            answering, 1,
            "{kept} is on the inventory and {answering} covered sources answer its module name, so the entry names no one file"
        );
        let (_, source) = sources
            .iter()
            .find(|(path, _)| {
                return module_name_of(path.as_str()) == *kept;
            })
            .unwrap_or_else(|| {
                panic!("{kept} is on the inventory but is not a covered source");
            });
        let lines: Vec<usize> = shipped_lock_lines(source.as_str());
        let first: usize = *lines.first().unwrap_or_else(|| {
            panic!("{kept} is on the inventory and holds no shipped lock any more");
        });
        assert!(
            reason_above(source.as_str(), first),
            "{kept}:{} declares a lock with no `{REASON_MARKER}` comment block above it",
            first + 1
        );
    }
}

/// Every covered prefix reaches at least one source,
///  so a move of files into folders cannot leave the scan with fewer files than it was written for.
#[test]
fn every_covered_prefix_reaches_a_source_in_some_folder() {
    let sources: Vec<(String, String)> = covered_sources();
    for prefix in COVERED_PREFIXES {
        let reached: bool = sources
            .iter()
            .any(|(path, _)| return name_starts_with(path.as_str(), prefix));
        assert!(reached, "no covered source starts with {prefix}");
    }
}

/// The guard sees locks:
/// the positive control that a scan which finds nothing would fail.
#[test]
fn the_scan_finds_a_lock_in_text_that_has_one() {
    let sample: &str =
        "// Mutex in a comment\nuse std::sync::Mutex;\nstruct A {\n    held: Mutex<u8>,\n}\n";
    assert_eq!(lock_lines(sample), vec![3]);
    assert!(!reason_above(sample, 3));
    assert!(reason_above(
        "/// Lock kept: because.\n#[derive(Debug)]\nheld: Mutex<u8>,\n",
        2
    ));
}

/// A name imported inside a vertical `use` block is an import,
///  not a lock,
///  and the scan finds the lock again on the first line after the block closes.
#[test]
fn a_lock_word_inside_a_vertical_use_block_is_an_import() {
    let sample: &str = "use std::sync::{\n    Arc,\n    Mutex,\n    mpsc::{\n        Sender,\n    },\n};\nstruct A {\n    held: Mutex<u8>,\n}\n";
    let held: usize = sample
        .lines()
        .position(|line| {
            return line.contains("held: Mutex");
        })
        .expect("the sample's lock line");
    assert_eq!(lock_lines(sample), vec![held]);
    let one_line: &str =
        "pub(crate) use std::sync::Mutex;\nstatic HELD: Mutex<u8> = Mutex::new(0);\n";
    let declared: usize = one_line
        .lines()
        .position(|line| {
            return line.starts_with("static HELD");
        })
        .expect("the one-line sample's lock line");
    assert_eq!(lock_lines(one_line), vec![declared]);
}
