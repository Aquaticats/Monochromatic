//! What:
//!  Choosing the wrapper tests that changed source files need,
//!  beside the words a `tests` try call gave.
//! Why:
//!  A branch that changes a source file can break the tests of that file
//!  while the call's own words name only others,
//!  so the try adds those tests and prints which file brought each word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { testsOfChangedSources } from './remote-try-tests-of-changed-sources.ts';
//! ```

/// Import the reading of the changed source files.
use crate::remote_try_changed_source_files::changed_source_files_of;
/// Import the bounded Git questions the try already asks.
use crate::rented_commit_git_query::GitQueries;
/// Import the wrapper crate's declared test modules.
/// What:
///     `parse_cargo_targets` reads the crate's roots,
///     `scan_target_modules` follows each root's `mod` lines to source files,
///     and `StringSet` holds the reference roots the scan follows.
/// Why:
///     a test name comes from the crate's own declarations,
///     never from a guessed file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { parseCargoTargets, scanTargetModules } from 'monochromatic-mutation-test-cli-cargo-mutants';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::{
    rust_module_cargo_targets::parse_cargo_targets,
    rust_module_string_set::StringSet,
    rust_module_target_scan::scan_target_modules,
};
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows one place in the tree and `PathBuf` owns one;
///     its sibling `&str` would leave the joining to hand-written separators.
/// Why:
///     the crate's source files stand below the worktree the call was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The folder whose tests every changed source file brings.
const GUARD_MODULE_FOLDER: &str = "checking_the_source_tree_against_the_rules";
/// The suffixes a Rust test sidecar file has.
const TEST_FILE_SUFFIXES: [&str; 2] = ["_tests.rs", "_test.rs"];
/// The reason printed beside the tests under the rules' folder.
const GUARD_REASON: &str = "a changed source file";

/// One word added to a `tests` step because of a changed file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedTest = { word: string; because: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddedTest {
    /// The test word handed to nextest.
    pub word: String,
    /// The changed file or rule that brought this word.
    pub because: String,
}

/// The words one `tests` step runs and what its changed files added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectedTests = { words: string[]; added: AddedTest[]; problem?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectedTests {
    /// Every word handed to nextest,
    /// once.
    pub words: Vec<String>,
    /// The words added beside the caller's own.
    pub added: Vec<AddedTest>,
    /// Why changed files could not be read,
    /// when they could not.
    pub problem: Option<String>,
}

/// One file the wrapper crate's module declarations reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScannedModule = { path: string[]; file: string };
/// ```
struct ScannedModule {
    /// The module path from its crate root,
    /// segment by segment.
    path: Vec<String>,
    /// The absolute path of the file that holds the module.
    file: String,
}

/// The crate's declared module tree,
/// read from its manifest and source files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scannedModulesOf(worktreeRoot: string): Promise<ScannedModule[]>;
/// ```
fn scanned_modules_of(worktree_root: &str) -> Result<Vec<ScannedModule>, String> {
    // What: the wrapper crate's folder below the worktree.
    // Why:  its manifest and source files are what the module scan reads.
    let crate_directory: PathBuf = Path::new(worktree_root)
        .join("package")
        .join("git-policy")
        .join("cli");
    // What: the crate manifest's path.
    // Why:  the target roots and test targets are read from it.
    let manifest_path: PathBuf = crate_directory.join("Cargo.toml");
    // What: the manifest text.
    // Why:  target parsing reads the manifest without starting Cargo.
    let manifest: String = std::fs::read_to_string(manifest_path.as_path()).map_err(|error| {
        return format!(
            "could not read {}: {error}",
            manifest_path.to_string_lossy()
        );
    })?;
    // What: the crate's target roots, read from the manifest.
    // Why:  the module scan follows declarations from each root.
    let targets = parse_cargo_targets(
        manifest.as_str(),
        crate_directory.to_string_lossy().as_ref(),
    )
    .map_err(|error| return format!("could not read the wrapper crate's targets: {error}"))?;
    // What: the roots scanned below, the library's root followed by each test target's root.
    // Why:  a test module may stand under either root.
    let mut roots: Vec<String> = vec![targets.library_root];
    for target in targets.test_targets {
        roots.push(target.root);
    }
    // What: the names the scanner follows as references.
    // Why:  `crate` and `super` are the paths a module declaration can use.
    let mut reference_roots: StringSet = StringSet::new();
    reference_roots.insert(String::from("crate"));
    reference_roots.insert(String::from("super"));
    // What: every module every root declares.
    // Why:  the caller maps changed files and test modules through them.
    let mut modules: Vec<ScannedModule> = Vec::new();
    for root in roots {
        // What: one root's module tree.
        // Why:  each declaration names the file it reaches.
        let scanned = scan_target_modules(root.as_str(), &reference_roots).map_err(|error| {
            return format!("could not read the wrapper crate's modules: {error}");
        })?;
        for entry in scanned.modules {
            modules.push(ScannedModule {
                path: entry.path,
                file: entry.file,
            });
        }
    }
    return Ok(modules);
}

/// Whether one path is a Rust test sidecar file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTestFile = (path: string) => suffixes.some((suffix) => path.endsWith(suffix));
/// ```
fn test_file_of_path(path: &str) -> bool {
    return TEST_FILE_SUFFIXES
        .iter()
        .any(|suffix| return path.ends_with(suffix));
}

/// The test word of one module path,
/// or nothing for a crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordOf = (path: string[]) => path.length === 0 ? undefined : path.join('::');
/// ```
fn module_word_of(path: &[String]) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    return Some(path.join("::"));
}

/// Whether one source file writes a test attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasTest = (text: string) => text.split('\n').some((line) => /#\[(?:[\w:]+::)?test\]/.test(line.trim()));
/// ```
fn file_holds_test_attribute(path: &str) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("#[test]") || trimmed.contains("::test]") {
            return true;
        }
    }
    return false;
}

/// Whether one module or one of its children holds a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moduleHasTests = (modules, path) => modules.some((entry) => startsWith(entry.path, path) && fileHasTest(entry.file));
/// ```
fn module_has_tests(
    modules: &[ScannedModule],
    module_path: &[String],
) -> bool {
    return modules.iter().any(|entry| {
        return entry.path.starts_with(module_path)
            && file_holds_test_attribute(entry.file.as_str());
    });
}

/// The sibling test sidecar paths one source file's name gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const siblingTestsOf = (source: string) => suffixes.map((suffix) => source.replace(/\.rs$/, suffix));
/// ```
fn sibling_test_paths_of(source_file: &str) -> Vec<String> {
    let Some(stem) = source_file.strip_suffix(".rs") else {
        return Vec::new();
    };
    return TEST_FILE_SUFFIXES
        .iter()
        .map(|suffix| return format!("{stem}{suffix}"))
        .collect();
}

/// The test words of one changed source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testWordsOfChangedFile(changed: string, root: string, modules: ScannedModule[]): string[]
/// ```
fn test_words_of_changed_file(
    changed_file: &str,
    worktree_root: &str,
    modules: &[ScannedModule],
) -> Vec<String> {
    // What: the absolute path of the changed file in this worktree.
    // Why:  module entries name files by absolute paths.
    let absolute_file: PathBuf = Path::new(worktree_root).join(changed_file);
    // What: the module entries that declare this file.
    // Why:  one file's test name comes from its declarations.
    let entries: Vec<&ScannedModule> = modules
        .iter()
        .filter(|entry| return Path::new(entry.file.as_str()) == absolute_file.as_path())
        .collect();
    // What: the test words this file brings, in declaration order.
    // Why:  the caller adds each once.
    let mut words: Vec<String> = Vec::new();
    if test_file_of_path(changed_file) {
        for entry in entries {
            if module_has_tests(modules, entry.path.as_slice())
                && let Some(word) = module_word_of(entry.path.as_slice())
            {
                words.push(word);
            }
        }
        return words;
    }
    for entry in entries {
        let Some(base_word) = module_word_of(entry.path.as_slice()) else {
            continue;
        };
        if file_holds_test_attribute(entry.file.as_str()) {
            words.push(base_word);
            continue;
        }
        for child in modules {
            if child.path.len() != entry.path.len() + 1
                || !child.path.starts_with(entry.path.as_slice())
                || !test_file_of_path(child.file.as_str())
            {
                continue;
            }
            if module_has_tests(modules, child.path.as_slice())
                && let Some(word) = module_word_of(child.path.as_slice())
            {
                words.push(word);
            }
        }
    }
    for sibling in sibling_test_paths_of(changed_file) {
        let sibling_absolute: PathBuf = Path::new(worktree_root).join(sibling.as_str());
        for entry in modules {
            if Path::new(entry.file.as_str()) != sibling_absolute.as_path() {
                continue;
            }
            if module_has_tests(modules, entry.path.as_slice())
                && let Some(word) = module_word_of(entry.path.as_slice())
            {
                words.push(word);
            }
        }
    }
    return words;
}

/// The word that selects every test under the rules' folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guardTestsWord(modules: ScannedModule[], crateDirectory: Path): string
/// ```
fn guard_tests_word_of(
    modules: &[ScannedModule],
    crate_directory: &Path,
) -> Result<String, String> {
    // What: the module file of the rules' folder.
    // Why:  its declared module path names its tests.
    let guard_file: PathBuf = crate_directory
        .join("src")
        .join(GUARD_MODULE_FOLDER)
        .join("mod.rs");
    for entry in modules {
        if Path::new(entry.file.as_str()) != guard_file.as_path() {
            continue;
        }
        if let Some(word) = module_word_of(entry.path.as_slice()) {
            return Ok(format!("{word}::"));
        }
    }
    return Err(format!(
        "the wrapper crate declares no module for {GUARD_MODULE_FOLDER}/mod.rs"
    ));
}

/// Add one test word unless the caller's words already cover it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addWord(words: string[], added: AddedTest[], word: string, because: string) {
///   if (words.some((existing) => word.includes(existing))) return;
///   words.push(word);
///   added.push({ word, because });
/// }
/// ```
fn add_word(
    words: &mut Vec<String>,
    added: &mut Vec<AddedTest>,
    word: String,
    because: String,
) {
    // What: whether an existing word is a substring of this new word.
    // Why:  nextest matches a test when its name holds a word,
    //       so such a word already selects every test this new word selects.
    let covered: bool = words
        .iter()
        .any(|existing| return word.contains(existing.as_str()));
    if covered {
        return;
    }
    words.push(word.clone());
    added.push(AddedTest {
        word,
        because,
    });
}

/// Select the test words of one tests step from its changed source files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function selectTestsForChangedFiles(root: string, changed: string[], words: string[]): Promise<SelectedTests>
/// ```
fn select_tests_for_changed_files(
    worktree_root: &str,
    changed_files: &[String],
    words: &[String],
) -> Result<SelectedTests, String> {
    if changed_files.is_empty() {
        return Ok(SelectedTests {
            words: words.to_vec(),
            added: Vec::new(),
            problem: None,
        });
    }
    let modules: Vec<ScannedModule> = scanned_modules_of(worktree_root)?;
    let crate_directory: PathBuf = Path::new(worktree_root)
        .join("package")
        .join("git-policy")
        .join("cli");
    let guard_word: String = guard_tests_word_of(modules.as_slice(), crate_directory.as_path())?;
    let mut selected_words: Vec<String> = words.to_vec();
    let mut added: Vec<AddedTest> = Vec::new();
    add_word(
        &mut selected_words,
        &mut added,
        guard_word,
        String::from(GUARD_REASON),
    );
    for changed_file in changed_files {
        for word in
            test_words_of_changed_file(changed_file.as_str(), worktree_root, modules.as_slice())
        {
            add_word(&mut selected_words, &mut added, word, changed_file.clone());
        }
    }
    return Ok(SelectedTests {
        words: selected_words,
        added,
        problem: None,
    });
}

/// Select a commit's tests beside the caller's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function selectedTestsForCommit(git: GitQueries, root: string, commit: string, words: string[]): Promise<SelectedTests>
/// ```
pub fn selected_tests_for_commit<G: GitQueries + ?Sized>(
    git: &G,
    worktree_root: &str,
    commit: &str,
    words: &[String],
) -> SelectedTests {
    let changed_files: Vec<String> = match changed_source_files_of(git, worktree_root, commit) {
        Ok(files) => files,
        Err(message) => {
            return SelectedTests {
                words: words.to_vec(),
                added: Vec::new(),
                problem: Some(message),
            };
        }
    };
    return match select_tests_for_changed_files(worktree_root, changed_files.as_slice(), words) {
        Ok(selection) => selection,
        Err(message) => SelectedTests {
            words: words.to_vec(),
            added: Vec::new(),
            problem: Some(message),
        },
    };
}

/// The short lines telling which tests were added and which file brought each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const addedLinesOf = (selection: SelectedTests) => selection.added.map((entry) => `added: ${entry.word} for ${entry.because}`);
/// ```
pub fn added_lines_of(selection: &SelectedTests) -> Vec<String> {
    return selection
        .added
        .iter()
        .map(|entry| return format!("added: {} for {}", entry.word, entry.because))
        .collect();
}

/// Hold the unit checks of the changed-source selection.
#[cfg(test)]
#[path = "remote_try_tests_of_changed_sources_tests.rs"]
mod tests;
