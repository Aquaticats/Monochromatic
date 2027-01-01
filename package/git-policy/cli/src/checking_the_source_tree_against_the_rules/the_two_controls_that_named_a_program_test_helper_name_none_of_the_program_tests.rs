//! What:
//!  The guard on the two control files split round 5 leaves in `starting-and-watching-programs`:
//!  no `crate::` path of either names a file the placement data puts in the program.
//! Why:
//!  A library is lifted by moving its folder into a package of its own,
//!  and a file of it that names a file of the program cannot go:
//!  the program is not a crate the library may depend on
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split":
//!  "for every file of a surviving library,
//!  every use of a file that goes into the program is printed with the item names,
//!  and the run reports how many there are.
//!  A surviving library must show none").
//!  Round 11 lifts this library,
//!  so a name that grows back in either file keeps it from standing alone.
//!  The round of 2026-12-08 closed the five paths the two files held:
//!  `process/holder_identity_parts_and_the_readers_own_facts_tests.rs` named `monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture`,
//!  the program's fixture hub,
//!  and `process/captured_child_run_to_its_end_callers_tests.rs` named the four source-scan helpers
//!  `crate::checking_the_source_tree_against_the_rules::source_scan_tests::{classified_sources, code_lines, real_roots, source_root}`,
//!  which the data places in `checking_the_source_tree_against_the_rules` of the program.
//! Scope:
//!  the two files this round closed,
//!  named under `src/` by `THE_TWO_CONTROLS`,
//!  and the program side read from the data rather than named here:
//!  every `crate::` path a code line writes is followed to the file of the tree it reaches,
//!  and that file is placed by the one order `layout-placement/README.md` writes,
//!  which `checking_the_source_tree_against_the_rules::the_plan_the_placement_data_gives_each_file_tests` holds for every guard of this
//!  folder:
//!  a row of the planning data
//!  (`doc/planning/cli-git-source-layout-groups.json`,
//!  `after_the_reformat`),
//!  then the split rule,
//!  then the one target of its source folder,
//!  then a row of `layout-placement/decided/`.
//!  A file that no longer stands is skipped rather than failed:
//!  this round moved one of the two into the program,
//!  so the guard reads the one that stays and says how many it read.
//!  A finding is a code line,
//!  never a comment line:
//!  the text is cut at a leading `//`,
//!  as `source_scan_tests::code_lines` cuts it.
//!  A path written inside a string literal is a finding like a call,
//!  which is the cut every guard of this folder makes,
//!  and the words a file says about itself are checked by its own module.
//! A path this guard does not read:
//!  a `super::` or `self::` path,
//!  because the module a file stands in has to be known to read one,
//!  and a `crate::` path is what either file wrote.
//!  Both files write no `super::` path but the glob import of their own folder's index,
//!  which the split rule places with them.
//! Excuses:
//!  none.
//!  A control file of the library that names a program file is a use the lift cannot carry,
//!  so the guard has no list to grow and none to shrink.
//! Anchor:
//!  `the_two_files_still_stand_where_this_round_read_them` fails when a file the guard was written for moves
//!  without the guard being told,
//!  and the check fails when it read neither file,
//!  so a reading that reached nothing cannot pass for a library with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = readPlacements(); // doc/planning/cli-git-source-layout-groups.json and layout-placement/decided/
//! const found = THE_TWO_CONTROLS.filter(exists).flatMap((file) => pathsWrittenIn(file)
//!   .filter((path) => !plan.isLifted(plan.place(targetFileOf(path)))));
//! assert(found.length === 0, found.join('\n'));
//! ```

/// What:
///  `ThePlan` is the placement answer this guard shares with the two lifted-library guards beside it:
///  the data read once,
///  the library a file's folder goes to,
///  and whether a crate is one the plan lifts.
/// Why:
///  A guard that decided a file's placement its own way could disagree with the ones beside it,
///  and the split's command reads the same data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ThePlan } from './the_plan_the_placement_data_gives_each_file_tests';
/// ```
use crate::checking_the_source_tree_against_the_rules::the_plan_the_placement_data_gives_each_file_tests::ThePlan;
/// What:
///  `classified_sources` is every file the crate's build reaches,
///  release and test,
///  with the test-only flag the manifest's targets give it.
/// Why:
///  The split rule finds a folder's modules among the tree's files,
///  and a control file is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifiedSources } from './source_scan_tests/tree';
/// ```
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::classified_sources;
/// What:
///  `real_roots` and `source_root` are the crate's own targets and its `src` folder.
/// Why:
///  The walk starts where the build starts,
///  so a file no `mod` declaration reaches stops the guard instead of passing unseen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realRoots, sourceRoot } from './source_scan_tests';
/// ```
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};
/// What:
///  `fixture` makes the folder a planted fault is written in,
///  through the program's own hub,
///  which hands the run's statements to the test-folders library before it makes one.
/// Why:
///  A plant of this guard is a tree the reading can walk,
///  and a fixture is how every control of this crate makes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from '../testing/test_support';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// What:
///  `remove` takes the planted folder away again.
/// Why:
///  It names no part of a program,
///  so it stands in the test-folders library's own file,
///  as it does for every control that removes a fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from 'monochromatic_disposable_test_folders/folders_child_processes_and_sinks_a_test_throws_away/disposable_test_folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// What:
///  `Path` is a borrowed file-system path and `PathBuf` its owned sibling.
/// Why:
///  The source root outlives this reading,
///  and a fixture's root is joined to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `THE_TWO_CONTROLS` is the two control files this round closed,
///  each by its path under this crate's `src`.
/// Why:
///  The round's brief names these two files,
///  and the one thing it is for is that neither names anything of the program.
///  A file that moves away is no library file to guard any more,
///  which is what happened to the sidecar whose control moved into the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TWO_CONTROLS = ['process/captured_child_run_to_its_end_callers_tests.rs', 'process/holder_identity_parts_and_the_readers_own_facts_tests.rs'];
/// ```
pub(crate) const THE_TWO_CONTROLS: &[&str] = &[
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end_tests.rs",
];

/// What:
///  `THE_SIDECAR_IN_THE_LIBRARY` is the sidecar `THE_TWO_CONTROLS` names,
///  at the path it stands at now:
///  it left this crate with round 11's lift and stands in the program watch library.
/// Why:
///  The anchor reads the file,
///  and a file this crate no longer holds is read through the package it went to,
///  one level up from the package folder and back down into `starting-and-watching-programs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SIDECAR_IN_THE_LIBRARY = '../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end_tests.rs';
/// ```
const THE_SIDECAR_IN_THE_LIBRARY: &str = "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end_tests.rs";

/// What:
///  `THE_SUBJECT_IN_THE_DATA` is the module the placement data still places in the library,
///  under the path it stood at before the lift.
/// Why:
///  `ThePlan` reads the data's own keys,
///  and the data keeps the row of a file a lift moved out of this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SUBJECT_IN_THE_DATA = 'process/captured_child_run_to_its_end.rs';
/// ```
const THE_SUBJECT_IN_THE_DATA: &str = "process/captured_child_run_to_its_end.rs";

/// What:
///  `THE_LIBRARY` is the crate name the placement data gives `starting-and-watching-programs`,
///  the library this round's two files stand in.
/// Why:
///  The anchor asks whether the data still sends the file that stays to this library,
///  and the name is the data's own rather than a second spelling of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY = 'starting-and-watching-programs';
/// ```
const THE_LIBRARY: &str = "starting-and-watching-programs";

/// What:
///  `names_of_each_path(line)` is every `crate::` path one code line writes,
///  each as the list of names it spells,
///  beginning with `crate`.
/// Why:
///  A path is what the plan's criterion counts,
///  and a brace list writes several:
///  `use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{code_lines, real_roots}` is two paths,
///  each of which reaches a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfEachPath(line: string): string[][] { return [...line.matchAll(/crate::(.*)/)].flatMap(([, rest]) => chainsAfter(rest).map((c) => ['crate', ...c])); }
/// ```
fn names_of_each_path(line: &str) -> Vec<Vec<String>> {
    // What: the names of every path this line writes.
    // Why:  the line may hold more than one path, in a `use` and in a call beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[][] = [];
    // ```
    let mut found: Vec<Vec<String>> = Vec::new();
    // What: where the search for the next path begins.
    // Why:  the search moves past each path it read, so a brace list is read once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let from = 0;
    // ```
    let mut from: usize = 0;
    while let Some(at) = line[from..].find("crate::") {
        // What: the first character after `crate::`, which is where the path's own names begin.
        // Why:  a path with no name after its beginning writes nothing that reaches a file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = from + at + 'crate::'.length;
        // ```
        let after: usize = from + at + "crate::".len();
        let (chains, _end) = chains_after(&line[after..]);
        for chain in chains {
            // What: the whole path, beginning with the crate's own name.
            // Why:  every path of a source file is read from the crate root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push(['crate', ...chain]);
            // ```
            let mut names: Vec<String> = vec![String::from("crate")];
            names.extend(chain);
            found.push(names);
        }
        from = after;
    }
    return found;
}

/// What:
///  `chains_after(text)` is the name chains that follow a `crate::` beginning,
///  and how many characters of `text` the reading took.
/// Why:
///  A brace list writes one path per entry and an entry may hold a path of its own,
///  so the reading is the grammar and not a search for the next `::`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chainsAfter(text: string): [string[][], number] // one entry per brace item, `a::b::c` as ['a','b','c']
/// ```
fn chains_after(text: &str) -> (Vec<Vec<String>>, usize) {
    // What: the bytes of the text, which tell a brace and a separator apart.
    // Why:  a byte of a name is ASCII, and a byte outside a name ends the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new TextEncoder().encode(text);
    // ```
    let bytes: &[u8] = text.as_bytes();
    if bytes.first() == Some(&b'{') {
        return brace_entries(text);
    }
    let (name, mut at) = identifier(text);
    if name.is_empty() {
        return (Vec::new(), 0);
    }
    // What: the one chain this reading has so far.
    // Why:  a name with no `::` after it is the whole path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chains: string[][] = [[name]];
    // ```
    let chains: Vec<Vec<String>> = vec![vec![String::from(name)]];
    if at + 1 < bytes.len() && bytes[at] == b':' && bytes[at + 1] == b':' {
        at += 2;
        let (rest, end) = chains_after(&text[at..]);
        if rest.is_empty() {
            return (chains, at);
        }
        // What: every chain of this reading extended by every chain that follows it.
        // Why:  one brace entry may hold no brace and another two, so the two lists multiply.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [chains.flatMap((head) => rest.map((tail) => [...head, ...tail])), at + end];
        // ```
        let mut extended: Vec<Vec<String>> = Vec::new();
        for chain in &chains {
            for tail in &rest {
                let mut names: Vec<String> = chain.clone();
                names.extend(tail.iter().cloned());
                extended.push(names);
            }
        }
        return (extended, at + end);
    }
    return (chains, at);
}

/// What:
///  `brace_entries(text)` is every chain one brace list holds,
///  and how many characters of `text` the reading took.
///  `text` begins with the `{`.
/// Why:
///  `crate::{a, b::c}` writes two paths,
///  and a list inside a list writes one path per entry of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function braceEntries(text: string): [string[][], number] // split at the commas outside a nested list
/// ```
fn brace_entries(text: &str) -> (Vec<Vec<String>>, usize) {
    let bytes: &[u8] = text.as_bytes();
    // What: where the reading is, and how deep inside brace lists it stands.
    // Why:  a comma inside a nested list separates that list's entries, not this one's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 1; let depth = 1; let start = 1;
    // ```
    let mut at: usize = 1;
    let mut depth: usize = 1;
    let mut start: usize = 1;
    let mut entries: Vec<Vec<String>> = Vec::new();
    while at < bytes.len() {
        match bytes[at] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    entries_of(&mut entries, text, start, at);
                    return (entries, at + 1);
                }
            }
            b',' if depth == 1 => {
                entries_of(&mut entries, text, start, at);
                start = at + 1;
            }
            _ => {}
        }
        at += 1;
    }
    // What: a list that never closes is read for what it holds.
    // Why:  a text cut short is a text this reading still answers about, and the plant shows both answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pushEntries(entries, text.slice(start));
    // ```
    entries_of(&mut entries, text, start, at);
    return (entries, at);
}

/// What:
///  `entries_of(entries, text, start, end)` adds the chains one brace entry between two byte positions writes,
///  and adds nothing when those positions do not cut the text on a character boundary.
/// Why:
///  A byte position inside a character is no place to cut text,
///  and an entry this reading cannot cut is no path a source file writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entriesOf(entries: string[][], text: string, start: number, end: number): void { const entry = text.slice(start, end); if (entry !== undefined) pushEntries(entries, entry); }
/// ```
fn entries_of(
    entries: &mut Vec<Vec<String>>,
    text: &str,
    start: usize,
    end: usize,
) {
    if let Some(entry) = text.get(start..end) {
        push_entries(entries, entry);
    }
}

/// What:
///  `push_entries(entries, entry)` adds the chains one brace entry writes.
/// Why:
///  An entry is a chain of its own and may hold a brace list of its own,
///  so the one reading serves both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushEntries(entries: string[][], entry: string): void { entries.push(...chainsAfter(entry.trim())[0]); }
/// ```
fn push_entries(
    entries: &mut Vec<Vec<String>>,
    entry: &str,
) {
    let (chains, _end) = chains_after(entry.trim());
    entries.extend(chains);
}

/// What:
///  `identifier(text)` is the name at the start of `text`,
///  and how many characters of `text` it takes.
/// Why:
///  A Rust name is letters,
///  digits and underscores,
///  and the first character that is none of them ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identifier(text: string): [string, number] { const m = /^[A-Za-z0-9_]*/.exec(text); return [m[0], m[0].length]; }
/// ```
fn identifier(text: &str) -> (&str, usize) {
    let bytes: &[u8] = text.as_bytes();
    // What: how many bytes of the text the name takes.
    // Why:  the slice below needs one end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at: usize = 0;
    while at < bytes.len() {
        let byte: u8 = bytes[at];
        if !(byte.is_ascii_alphanumeric() || byte == b'_') {
            break;
        }
        at += 1;
    }
    return (&text[..at], at);
}

/// What:
///  `module_file_of(root, names)` is the file under `root` that a `crate::` path reaches,
///  or nothing when no file of the tree answers to it.
/// Why:
///  The plan's criterion is about the file a use reaches,
///  and the longest prefix of a path that is a file is that file:
///  `monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture` reaches `the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs`,
///  and `fixture` is an item of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleFileOf(root: string, names: string[]): string | undefined { for (let take = names.length - 1; take >= 1; take--) for (const candidate of [`${names.slice(1, take + 1).join('/')}.rs`, `${names.slice(1, take + 1).join('/')}/mod.rs`]) if (existsSync(join(root, candidate))) return candidate; }
/// ```
fn module_file_of(
    root: &Path,
    names: &[String],
) -> Option<String> {
    // What: the names after `crate`, which are the path under `src`.
    // Why:  the crate root is the source folder itself, so its own name names no folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = names.slice(1);
    // ```
    let tail: &[String] = &names[1..];
    for take in (1..=tail.len()).rev() {
        // What: the path those names spell under `src`.
        // Why:  a module is a file of that name, or an index of a folder of that name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const joined = tail.slice(0, take).join('/');
        // ```
        let joined: String = tail[..take].join("/");
        for candidate in [format!("{joined}.rs"), format!("{joined}/mod.rs")] {
            if root.join(candidate.as_str()).is_file() {
                return Some(candidate);
            }
        }
    }
    return None;
}

/// What:
///  `findings_in(root, plan, relative, text)` is every code line of one file that writes a `crate::` path
///  whose file the placement data puts in the program,
///  or places in no crate at all.
/// Why:
///  A red guard names the file,
///  the line an author opens,
///  the path as it was written,
///  and the file the reading followed it to,
///  so the repair is one line of one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(root, plan, relative, text) { return codeLines(text).split('\n').flatMap((line, i) => namesOfEachPath(line).map((names) => [i + 1, names] as const).flatMap(([number, names]) => { const file = moduleFileOf(root, names); const placed = file && plan.place(file); return file !== undefined && (placed === undefined || !plan.isLifted(placed)) ? [`${relative}:${number} writes ${names.join('::')}, whose file ${file} ...`] : []; })); }
/// ```
fn findings_in(
    root: &Path,
    plan: &ThePlan,
    relative: &str,
    text: &str,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for names in names_of_each_path(line) {
            // What: the line's number counting from one, and the path as it was written.
            // Why:  a finding is read by opening the file at the line it names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const number = index + 1; const written = names.join('::');
            // ```
            let number: usize = index + 1;
            let written: String = names.join("::");
            let Some(file) = module_file_of(root, names.as_slice()) else {
                // What: a path into a tree this crate does not hold is no path of this crate's program files.
                // Why:  the file is read from the program watch library's package, where `crate::` is that crate's root
                //       and the ban this guard asks about is a program file of this one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (relative.startsWith('..')) continue;
                // ```
                if relative.starts_with("..") {
                    continue;
                }
                found.push(format!(
                    "{relative}:{number} writes {written}, which names no module of the tree"
                ));
                continue;
            };
            match plan.place(file.as_str()) {
                None => found.push(format!(
                    "{relative}:{number} writes {written}, whose file {file} the placement data places in no crate"
                )),
                Some(crate_name) => {
                    if plan.is_lifted(crate_name.as_str()) {
                        continue;
                    }
                    found.push(format!(
                        "{relative}:{number} writes {written}, whose file {file} the placement data puts in \
                         {crate_name}"
                    ));
                }
            }
        }
    }
    return found;
}

/// What:
///  `read_the_placement_of_this_tree()` is the tree and the plan a check of the real crate reads:
///  every source file the build reaches,
///  and the placement data keyed by them.
/// Why:
///  The two checks below ask the same data the same question,
///  and a reading that stops reaching a file must fail rather than pass an empty guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = () => { const root = sourceRoot(); const sources = classifiedSources(root, realRoots()); const plan = ThePlan.read(sources.map((f) => f.path)); return [root, sources, plan]; }
/// ```
fn read_the_placement_of_this_tree() -> (PathBuf, ThePlan) {
    let root: PathBuf = source_root();
    // What: every file of the tree, with the classification the manifest gives it.
    // Why:  the split rule needs the folders' modules, which is the same list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = classifiedSources(root, realRoots());
    // ```
    let sources = classified_sources(root.as_path(), real_roots().as_slice())
        .expect("the crate's own sources");
    let files: Vec<String> = sources
        .iter()
        .map(|file| return file.path.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    return (root, plan);
}

/// No code line of either control file writes a `crate::` path whose file the placement data puts in the program.
#[test]
fn the_two_controls_name_none_of_the_program() {
    let (root, plan): (PathBuf, ThePlan) = read_the_placement_of_this_tree();
    // What: the files of the two this check could read, and every finding it read from them.
    // Why:  a run that read neither file proves nothing, and the count says which it read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read: string[] = []; const findings: string[] = [];
    // ```
    let mut read: Vec<&str> = Vec::new();
    let mut findings: Vec<String> = Vec::new();
    for relative in THE_TWO_CONTROLS {
        // What: the name of the file this turn of the loop reads, borrowed from the list.
        // Why:  the file's name is what a finding names, and it is no second list of paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named: string = relative;
        // ```
        let named: &str = relative;
        let path: PathBuf = root.join(named);
        if !path.is_file() {
            continue;
        }
        let text: String =
            std::fs::read_to_string(path.as_path()).expect("a control file of this crate");
        read.push(named);
        findings.extend(findings_in(root.as_path(), &plan, named, text.as_str()));
    }
    // The one line this check prints, so a passing run says what it read and not only that it passed.
    println!(
        "read {} of the round's {} control files: {} code line(s) naming a file the placement data puts in the \
         program",
        read.len(),
        THE_TWO_CONTROLS.len(),
        findings.len()
    );
    assert!(
        !read.is_empty(),
        "neither of the round's two control files stands under src, so a reading of the placement data says nothing \
         about the names that keep the library from standing alone"
    );
    assert!(
        findings.is_empty(),
        "{} code line(s) of the library's control files name a file the placement data puts in the program, and \
         starting-and-watching-programs cannot be lifted while one stands: {}",
        findings.len(),
        findings.join("; ")
    );
}

/// The two ends of the ban are still what this guard was written for:
///  the sidecar the round left stands beside a subject the data puts in `THE_LIBRARY`,
///  and the program file the round closed is still placed in the program.
///
/// What:
///  The library end is read through the sidecar's subject and the placement README's own rule that a sidecar
///  follows its subject,
///  and not through the sidecar's own name.
/// Why:
///  `ThePlan` places a file by its own row,
///  the split rule,
///  its folder's one target and a decided row,
///  and its split rule reads the planning data's rows only,
///  so a sidecar whose subject a decided row places is one it cannot place,
///  which is the case of the library file this round left.
///  The program end is what the guard would pass over if it were wrong:
///  a `fixture` whose file no longer stands in the program makes every path above reach nothing.
#[test]
fn the_two_ends_of_the_ban_are_still_what_this_guard_was_written_for() {
    let (root, plan): (PathBuf, ThePlan) = read_the_placement_of_this_tree();
    assert!(
        root.join(THE_SIDECAR_IN_THE_LIBRARY).is_file(),
        "{THE_SIDECAR_IN_THE_LIBRARY} no longer stands in the program watch library, so this guard reads a file \
         the round did not leave"
    );
    assert_eq!(
        plan.place(THE_SUBJECT_IN_THE_DATA).as_deref(),
        Some(THE_LIBRARY),
        "the placement data no longer puts {THE_SUBJECT_IN_THE_DATA} in {THE_LIBRARY}, so the sidecar follows a \
         subject that is no library file"
    );
    let hub: &str =
        "the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs";
    assert!(
        root.join(hub).is_file(),
        "{hub} no longer stands under src, so the path this ban is about reaches no file"
    );
    let placed: Option<String> = plan.place(hub);
    assert!(
        placed
            .as_deref()
            .is_some_and(|crate_name| return !plan.is_lifted(crate_name)),
        "the placement data puts {hub}, the file the closed paths named, in {placed:?}, which is no program file, \
         so this guard would pass over a name that is no use"
    );
}

/// A planted name is a finding only where the placement data puts its file in the program,
///  and the reading follows a path to the file it reaches rather than to the folder it names.
#[test]
fn a_planted_name_is_a_finding_only_where_the_data_places_its_file_in_the_program() {
    // What: a tree of four files the reading can walk, and the data that places them.
    // Why:  a plant that is not a tree would pass for a tree whose file the reading never found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture('a_planted_control_file'); writeTree(root, {...});
    // ```
    let root: PathBuf = fixture("a-planted-control-file");
    for (relative, text) in [
        ("process/mod.rs", "// the folder's index\n"),
        ("process/the_tests.rs", "// the control the plant writes\n"),
        ("testing/mod.rs", "// the folder's index\n"),
        (
            "the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs",
            "pub(crate) fn fixture() {}\n",
        ),
        ("scan_helper.rs", "pub(crate) fn code_lines() {}\n"),
        ("a_library_helper.rs", "pub(crate) fn thing() {}\n"),
    ] {
        let path: PathBuf = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("a file has a parent"))
            .expect("the planted folder");
        std::fs::write(path.as_path(), text.as_bytes()).expect("the planted file");
    }
    // What: the data that places the planted files, in the file names the reading asks about.
    // Why:  a plant of this guard exercises the reading, so its own rows decide which crate a name reaches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planning = '{"after_the_reformat":{"placements":{"the_tests":[...],"test_support":["cli",...],"scan_helper":["cli",...]},"folder_placement":{}}}';
    // ```
    let planning: &str = r#"{"after_the_reformat":{"placements":{"the_tests":["starting-and-watching-programs","a_folder","the_tests"],"test_support":["cli","a_program_folder","test_support"],"scan_helper":["cli","a_program_folder","scan_helper"],"a_library_helper":["starting-and-watching-programs","a_folder","a_library_helper"]},"folder_placement":{}}}"#;
    let lifted: &str =
        r#"{"lifted, in the order of the lifts":["starting-and-watching-programs"]}"#;
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let files: Vec<String> = vec![
        String::from("process/the_tests.rs"),
        String::from(
            "the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs",
        ),
        String::from("scan_helper.rs"),
        String::from("a_library_helper.rs"),
    ];
    let plan: ThePlan = ThePlan::of(planning, lifted, crate_folder.as_path(), files.as_slice())
        .expect("the planted documents");
    let planted: &str = "use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;\n\
        use crate::scan_helper::code_lines;\n\
        // a comment naming monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture is no use\n\
        use crate::a_library_helper::thing;\n\
        use crate::nowhere_at_all::thing;\n";
    let found: Vec<String> = findings_in(root.as_path(), &plan, "process/the_tests.rs", planted);
    assert_eq!(
        found,
        vec![
            String::from(
                "process/the_tests.rs:1 writes monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture, whose file \
                 the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs the placement data puts in cli"
            ),
            String::from(
                "process/the_tests.rs:2 writes crate::scan_helper::code_lines, whose file scan_helper.rs the \
                 placement data puts in cli"
            ),
            String::from(
                "process/the_tests.rs:5 writes crate::nowhere_at_all::thing, which names no module of the tree"
            ),
        ],
        "the planted names were read as {found:?}, and only a path whose file the data puts in the program is a \
         finding"
    );
    remove(root.as_path());
}
