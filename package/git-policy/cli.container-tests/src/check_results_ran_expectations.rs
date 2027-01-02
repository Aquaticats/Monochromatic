//! What:
//!  The expectations a check's task name gives,
//!  the unit test files a package holds,
//!  the count of suite pass lines in a check's output and the nextest summary lines a Rust package prints.
//! Why:
//!  A passing check prints what it ran,
//!  and its task name decides which package's unit test files or nextest summary lines its output is held against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await expectationOfTask({ task, worktree });
//! await unitTestFilesOf({ packageDirectory });
//! suitePassCountOf({ output });
//! nextestSummariesOf({ output });
//! ```

/// Import the marker search's path probe and kinds.
///
/// What:
///     `PathKind`,
///     `path_kind_of` and `CHECKOUT_MARKER_NAME` answer what each folder holds.
///     Its sibling a direct metadata call would duplicate the missing-path rules.
/// Why:
///     the package search stops at a checkout's own folder and asks the same path questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutMarkerName, pathKindOf } from './native-gate-paths.ts';
/// ```
use crate::check_results_paths::{
    CHECKOUT_MARKER_NAME,
    PathKind,
    path_kind_of,
};
/// Import the list of the checks a gate runs.
///
/// What:
///     `RECORDED_CHECK_TASKS` is the borrowed list of their Pants targets.
/// Why:
///     a sidecar's `test` target is held to its test summaries only when the gate records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordedCheckTasks } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_constants::RECORDED_CHECK_TASKS;
/// Import the shared refusal type.
///
/// What:
///     `NativeGateError` is the sentence a caller receives when a path cannot be looked at.
/// Why:
///     the expectation reader rejects a path that is there and cannot be examined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the lexical path resolver.
///
/// What:
///     `resolve_path` makes a path absolute lexically,
///     keeping `..` only where it cannot fold it;
///     its sibling `std::fs::canonicalize` follows links and fails on a missing path.
/// Why:
///     the discovery result resolves each found path the way TypeScript's `resolve` does
///     without touching the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.resolve(found);
/// ```
use crate::release_smoke_paths::resolve_path;
/// Import the POSIX path join and lexical path resolution helpers.
///
/// What:
///     `join_posix` joins path parts with Node's POSIX rules,
///     and `resolve_path` makes a path absolute lexically.
///     Their siblings `Path::join` keeps `..` and `canonicalize` follows links.
/// Why:
///     the TypeScript search uses `resolve` and `join` and must match them without touching links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// Import the code-unit string order the discovery result uses.
///
/// What:
///     `compare_code_units` compares strings by JavaScript's UTF-16 code unit order.
///     Its sibling Rust's byte order differs on non-ASCII text and the fixture fixes code unit order.
/// Why:
///     the TypeScript `toSorted()` sorts discovered paths with this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// files.toSorted();
/// ```
use monochromatic_javascript_text::javascript_order as compare_code_units;
/// Import filesystem reading for the unit test file discovery.
///
/// What:
///     `std::fs::read_dir` yields one folder's entries.
///     Its sibling a recursive walk API would hide the explicit iterative stack.
/// Why:
///     the discovery walk is flat and skips hidden and excluded entries as it lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for await (const file of glob('**/*.unit.test.ts', { cwd: packageDirectory })) {}
/// ```
use std::fs;
/// Import path types for joining package folders and checking markers.
///
/// What:
///     `Path` borrows one path and `PathBuf` owns one.
///     Their sibling a bare string would not use the filesystem call types.
/// Why:
///     `metadata` and `read_dir` accept borrowed paths and the stack owns traversed directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path strings
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The files a package's unit test run must report on.
///
/// What:
///     `UNIT_TEST_FILE_PATTERN` is the borrowed glob pattern `**/*.unit.test.ts`.
///     Its sibling `String` would allocate each time it is read.
/// Why:
///     the harness discovers package unit test files with this pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const unitTestFilePattern = '**/*.unit.test.ts';
/// ```
pub const UNIT_TEST_FILE_PATTERN: &str = "**/*.unit.test.ts";
/// Part of a path whose files the harness never runs.
///
/// What:
///     `NODE_MODULES_PART` is the borrowed text `node_modules`.
/// Why:
///     both the direct pattern exclusion and the captured nested exclusion test for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeModulesPart = 'node_modules';
/// ```
const NODE_MODULES_PART: &str = "node_modules";
/// Part of a file name that marks a test the harness runs only with `--all`.
///
/// What:
///     `EXPENSIVE_TEST_NAME_PART` is the borrowed text `.expensive.`.
/// Why:
///     a package unit test run never passes `--all`,
///     so such files are excluded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expensiveTestNamePart = '.expensive.';
/// ```
const EXPENSIVE_TEST_NAME_PART: &str = ".expensive.";
/// The words every unit test file in the repository ends with.
///
/// What:
///     `UNIT_TEST_FILE_SUFFIX` is the borrowed suffix `.unit.test.ts`.
/// Why:
///     the pattern and each discovered file name carry this suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '**/*.unit.test.ts'.endsWith('.unit.test.ts');
/// ```
const UNIT_TEST_FILE_SUFFIX: &str = ".unit.test.ts";
/// The name of the task that runs a package's unit tests.
///
/// What:
///     `UNIT_TEST_TASK_NAME` is the borrowed text `test.unit`.
/// Why:
///     a task's name decides whether its output is checked for suites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitTestTaskName = 'test.unit';
/// ```
const UNIT_TEST_TASK_NAME: &str = "test.unit";
/// The name of the task that runs one Rust sidecar's tests.
///
/// What:
///     `RECORDED_TEST_TASK_NAME` is the borrowed text `test`.
/// Why:
///     the gate's checks name the sidecars' test targets by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedTestTaskName = 'test';
/// ```
const RECORDED_TEST_TASK_NAME: &str = "test";
/// The name of the task that type-checks a package.
///
/// What:
///     `TYPE_CHECK_TASK_NAME` is the borrowed text `lint.types`.
/// Why:
///     a type check prints the same statement about the count it cannot report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const typeCheckTaskName = 'lint.types';
/// ```
const TYPE_CHECK_TASK_NAME: &str = "lint.types";
/// The words a suite line opens with.
///
/// What:
///     `SUITE_LINE_OPENS` is the borrowed prefix `[info] [`.
/// Why:
///     the harness writes suite pass lines at info level and the console sink puts the stamp next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const suiteLineOpens = '[info] [';
/// ```
pub(crate) const SUITE_LINE_OPENS: &str = "[info] [";
/// The stamp's closing bracket and the space that opens the record's message.
///
/// What:
///     `STAMP_CLOSES` is the borrowed text `] `.
/// Why:
///     the suite line count searches after the stamp closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stampCloses = '] ';
/// ```
pub(crate) const STAMP_CLOSES: &str = "] ";
/// The tag the harness wraps a suite pass in.
///
/// What:
///     `PASS_TAG` is the borrowed text ` [PASS] ` with its leading and trailing spaces.
/// Why:
///     the count matches the tag as the producer writes it and never a word in a test's own text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passTag = ' [PASS] ';
/// ```
const PASS_TAG: &str = " [PASS] ";
/// The marker a nextest summary line opens with.
///
/// What:
///     `NEXTEST_SUMMARY_MARK` is the borrowed text `Summary [`.
/// Why:
///     each nextest run prints this marker before its duration and test counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextestSummaryMark = 'Summary [';
/// ```
const NEXTEST_SUMMARY_MARK: &str = "Summary [";
/// The prefix that marks a task path inside the checkout.
///
/// What:
///     `CHECKOUT_PREFIX` is the borrowed text `//`.
/// Why:
///     a task written with this prefix names a path inside the checkout before its colon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkoutPrefix = '//';
/// ```
const CHECKOUT_PREFIX: &str = "//";

/// One task name split into its checkout path and task name.
///
/// What:
///     `TaskParts` owns the path inside the checkout and the task name.
///     Its sibling a tuple would hide which string is the path.
/// Why:
///     the expectation uses the path to find a package and the name to choose its check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TaskParts = { path: string; name: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskParts {
    /// The path inside the checkout,
    /// empty for the repository's own tasks.
    pub path: String,
    /// The task name after the colon,
    /// or the whole task when it has no checkout prefix.
    pub name: String,
}

/// Split one task name where mise writes the colon.
///
/// What:
///     returns the path after `//` and before the first colon,
///     or the task itself as the name when it has no checkout prefix.
/// Why:
///     the TypeScript expectation reads both parts from the task as the command line named it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function taskPartsOf({ task }): { path: string; name: string } {
///   const checkoutPrefix = '//';
///   if (!task.startsWith(checkoutPrefix)) return { path: '', name: task };
///   const separator = task.indexOf(':', checkoutPrefix.length);
///   if (separator === -1) return { path: task.slice(checkoutPrefix.length), name: '' };
///   return { path: task.slice(checkoutPrefix.length, separator), name: task.slice(separator + 1) };
/// }
/// ```
pub fn task_parts_of(task: &str) -> TaskParts {
    if !task.starts_with(CHECKOUT_PREFIX) {
        // What: `to_owned()` copies the whole task name into the owned name field.
        // Why:  the result outlives the borrowed task input.
        return TaskParts {
            path: String::new(),
            name: task.to_owned(),
        };
    }
    // What: `find(':')` on the slice after `//` locates the separator byte offset.
    // Why:  the colon separates the checkout path from the task name.
    let separator = task[CHECKOUT_PREFIX.len()..].find(':');
    let Some(relative) = separator else {
        // What: `task[CHECKOUT_PREFIX.len()..].to_owned()` copies the path when no colon follows it.
        // Why:  the TypeScript task name with no colon has an empty name and the rest as path.
        return TaskParts {
            path: task[CHECKOUT_PREFIX.len()..].to_owned(),
            name: String::new(),
        };
    };
    // What: `CHECKOUT_PREFIX.len() + relative` is the byte index of the colon in the whole task.
    // Why:  both slices of the task are taken around this separator.
    let at: usize = CHECKOUT_PREFIX.len() + relative;
    // What: `to_owned()` copies each borrowed slice into the owned fields.
    // Why:  the task string may be dropped after this call.
    return TaskParts {
        path: task[CHECKOUT_PREFIX.len()..at].to_owned(),
        name: task[at + 1..].to_owned(),
    };
}

/// What one check's output has to say,
/// read from its task's name.
///
/// What:
///     `RanExpectation` has variants for a package's unit tests with its folder,
///     repository unit tests,
///     a missing package,
///     a type check and a task with no extra expectation.
///     Its sibling an unbounded string tag would allow mismatched fields.
/// Why:
///     each variant selects the exact sentences a check's output earns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RanExpectation =
///   | { kind: 'packageUnitTests'; packageDirectory: string }
///   | { kind: 'unitTestsOfNoPackage' }
///   | { kind: 'packageNotFound'; path: string }
///   | { kind: 'typeCheck' }
///   | { kind: 'unstated' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RanExpectation {
    /// The unit tests of one package at this directory.
    PackageUnitTests {
        /// The package's directory the harness pattern is read below.
        package_directory: String,
    },
    /// A `test.unit` task that names no package.
    UnitTestsOfNoPackage,
    /// A `test.unit` task whose path no folder up to the checkout held.
    PackageNotFound {
        /// The path the task named inside the checkout.
        path: String,
    },
    /// A type check.
    TypeCheck,
    /// A check whose status alone is all its output can say.
    Unstated,
}

/// Find the folder an inside-checkout path names,
/// looking upward from one folder.
///
/// What:
///     resolves the starting folder lexically,
///     checks the joined path and the `.git` marker in every folder up to `/`,
///     answers the nearest folder holding the path as a folder,
///     stops as missing when a marker appears first,
///     and reports any path lookup refusal.
/// Why:
///     mise gives a package task the package folder as its working directory,
///     while a package outside the run's checkout must never be counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderHoldingPath({ path, from }) {
///   const folders = [];
///   for (let folder = resolve(from); ;) { folders.push(folder); const above = resolve(folder, '..'); if (above === folder) break; folder = above; }
///   const looked = await Promise.all(folders.map(async (folder) => ({
///     folder,
///     kind: await pathKindOf({ path: join(folder, path) }),
///     marker: await pathKindOf({ path: join(folder, checkoutMarkerName) }),
///   })));
///   for (const candidate of looked) {
///     if (candidate.kind === 'folder') return { kind: 'found', root: candidate.folder };
///     if (candidate.marker !== 'missing') return { kind: 'missing' };
///   }
///   return { kind: 'missing' };
/// }
/// ```
fn folder_holding_path(
    path: &str,
    from: &str,
) -> Result<Option<String>, NativeGateError> {
    // What: `resolve_path` returns the lexical absolute starting folder.
    // Why:  the upward search names absolute folder strings.
    let resolved = resolve_path(Path::new(from));
    let absolute = match resolved {
        Ok(found) => found,
        Err(error) => {
            // What: `Err(NativeGateError::new(...))` reports the folder that could not resolve.
            // Why:  the package search cannot proceed without a starting folder.
            return Err(NativeGateError::new(format!(
                "the path {} could not be looked at, so what it is stays unknown: {}",
                from, error
            )));
        }
    };
    // What: `to_string_lossy().into_owned()` stores the starting folder as owned text.
    // Why:  the loop joins parent paths with the POSIX rules.
    let mut folder: String = absolute.to_string_lossy().into_owned();
    // What: `Vec::new` stores the folders from the start upward.
    // Why:  the search visits the nearest folder first.
    let mut folders: Vec<String> = Vec::new();
    loop {
        // What: `.push(folder.clone())` records this folder in order.
        // Why:  a found root is one of these strings.
        folders.push(folder.clone());
        // What: `join_posix` computes the folder above this one.
        // Why:  the walk ends at filesystem root where `..` is the same folder.
        let above: String = join_posix(&[folder.clone(), String::from("..")]);
        if above == folder {
            break;
        }
        folder = above;
    }
    // What: `Vec::new` stores each folder's candidate path kind and marker kind.
    // Why:  both lookups are taken before the first matching folder is chosen.
    let mut looked: Vec<(String, PathKind, PathKind)> = Vec::new();
    for candidate in folders {
        // What: `join_posix` joins the candidate folder and the task's path with POSIX rules.
        // Why:  Node's `join` normalizes `..` in the task path.
        let candidate_path: String = join_posix(&[candidate.clone(), path.to_owned()]);
        // What: `path_kind_of` answers whether the joined task path is a folder or other.
        // Why:  only a folder holds the package the task names.
        let kind: PathKind = path_kind_of(Path::new(candidate_path.as_str()))?;
        // What: `join_posix` joins the candidate folder and the checkout marker name.
        // Why:  a checkout root stops the search so an outside package is never counted.
        let marker_path: String =
            join_posix(&[candidate.clone(), String::from(CHECKOUT_MARKER_NAME)]);
        // What: `path_kind_of` answers whether the marker is present.
        // Why:  any present marker ends the search after checking this folder's path.
        let marker: PathKind = path_kind_of(Path::new(marker_path.as_str()))?;
        // What: `.push((candidate, kind, marker))` keeps the answers in folder order.
        // Why:  the loop below needs to check the folder's path before its marker.
        looked.push((candidate, kind, marker));
    }
    for (candidate, kind, marker) in looked {
        if kind == PathKind::Folder {
            // What: `Ok(Some(candidate))` returns the nearest folder holding the task's path.
            // Why:  the package directory is joined to this root.
            return Ok(Some(candidate));
        }
        if marker != PathKind::Missing {
            // What: `Ok(None)` ends the search at a checkout's own folder.
            // Why:  a package above the run's checkout is not counted.
            return Ok(None);
        }
    }
    // What: `Ok(None)` says no folder up to the filesystem root held the path.
    // Why:  the expectation becomes a package-not-found refusal.
    return Ok(None);
}

/// What a check's output has to say,
/// read from its task and the folder it ran in.
///
/// What:
///     splits the task name,
///     answers the type check or an unstated task directly,
///     and otherwise looks for the package folder up to a checkout root.
/// Why:
///     the task names the package whose files its run is held against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expectationOfTask({ task, worktree });
/// ```
pub fn expectation_of_task(
    task: &str,
    worktree: &str,
) -> Result<RanExpectation, NativeGateError> {
    // What: `task_parts_of` returns the task's path and name.
    // Why:  the name selects the check kind and the path names its package.
    let parts: TaskParts = task_parts_of(task);
    if parts.name == TYPE_CHECK_TASK_NAME {
        // What: `RanExpectation::TypeCheck` selects the type checker's statement.
        // Why:  a type check reports no count of the files it checked.
        return Ok(RanExpectation::TypeCheck);
    }
    // What:     `.contains(&task)` asks whether the list holds this name (`&` only lends it);
    //           `&&` and `!` are TS's.
    // Why:      the gate runs the sidecars' `test` targets one by one,
    //           and each has to show that it ran tests, as `test.unit` did for all of them.
    //           A `test` target nobody recorded stays unstated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isRecordedTest = parts.name === 'test' && recordedCheckTasks.includes(task);
    // ```
    let is_recorded_test: bool =
        parts.name == RECORDED_TEST_TASK_NAME && RECORDED_CHECK_TASKS.contains(&task);
    if parts.name != UNIT_TEST_TASK_NAME && !is_recorded_test {
        // What: `RanExpectation::Unstated` selects no extra lines.
        // Why:  any other task's status alone is all its output can say.
        return Ok(RanExpectation::Unstated);
    }
    if parts.path.is_empty() {
        // What: `RanExpectation::UnitTestsOfNoPackage` selects suite counting alone.
        // Why:  a repository task names no package whose test files could be counted.
        return Ok(RanExpectation::UnitTestsOfNoPackage);
    }
    // What: `folder_holding_path` searches from the worktree folder upward.
    // Why:  a package task's working directory is often the package itself.
    let found: Option<String> = folder_holding_path(parts.path.as_str(), worktree)?;
    let Some(root) = found else {
        // What: `RanExpectation::PackageNotFound` carries the task's path to the refusal.
        // Why:  the refusal names the path no folder held.
        return Ok(RanExpectation::PackageNotFound {
            path: parts.path,
        });
    };
    // What: `join_posix` joins the root and the task's path into the package directory.
    // Why:  the harness pattern is read below this directory.
    let package_directory: String = join_posix(&[root, parts.path]);
    // What: `RanExpectation::PackageUnitTests` carries the package directory.
    // Why:  the caller counts the unit test files below it.
    return Ok(RanExpectation::PackageUnitTests {
        package_directory,
    });
}

/// List the unit test files one package holds as the harness discovers them.
///
/// What:
///     walks the package directory with an explicit stack,
///     skips hidden entries and `node_modules` paths and expensive test names,
///     keeps files ending in the unit test suffix and sorts them in code unit order.
///     Its sibling a recursive walk could revisit linked folders and holds no sort order.
/// Why:
///     the count of files a package holds is the minimum suite count its run must report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function unitTestFilesOf({ packageDirectory }) {
///   const files = [];
///   for await (const file of glob('**/*.unit.test.ts', { cwd: packageDirectory, exclude: (name) => name.includes('node_modules') })) {
///     if (!file.includes('.expensive.')) files.push(file);
///   }
///   return files.toSorted();
/// }
/// ```
pub fn unit_test_files_of(package_directory: &str) -> Result<Vec<String>, NativeGateError> {
    // What: `Vec::new` is the explicit work stack of folders and their relative paths.
    // Why:  an iterative walk keeps the stack flat and never follows links.
    let mut stack: Vec<(PathBuf, String)> = vec![(PathBuf::from(package_directory), String::new())];
    // What: `Vec::new` collects the relative file paths the harness would run.
    // Why:  the caller compares their count with the reported suites.
    let mut files: Vec<String> = Vec::new();
    while let Some((directory, relative_directory)) = stack.pop() {
        // What: `fs::read_dir` lists one folder's entries.
        // Why:  the harness discovers files by walking each folder.
        let entries = match fs::read_dir(directory.as_path()) {
            Ok(list) => list,
            Err(error) => {
                // What: `Err(NativeGateError::new(...))` reports the folder that could not be read.
                // Why:  an unreadable package folder is no answer about its unit test files.
                return Err(NativeGateError::new(format!(
                    "the folder {} could not be read: {}",
                    package_directory, error
                )));
            }
        };
        for entry_result in entries {
            let entry = match entry_result {
                Ok(found) => found,
                Err(error) => {
                    // What: `Err(NativeGateError::new(...))` reports the folder entry read failure.
                    // Why:  a partial listing must not be counted as the package's files.
                    return Err(NativeGateError::new(format!(
                        "the folder {} could not be read: {}",
                        package_directory, error
                    )));
                }
            };
            // What: `entry.file_name()` returns the entry's own name as an OS string.
            // Why:  hidden names and file suffixes are read from it.
            let name: String = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                // What: `continue` skips a hidden entry.
                // Why:  the captured Node glob skips dotfiles and dot directories by default.
                continue;
            }
            // What: `file_type` reads the entry's own type without following a symbolic link.
            // Why:  the walk enters folders once and never follows a link.
            let file_type = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) => {
                    // What: `Err(NativeGateError::new(...))` reports the unreadable entry type.
                    // Why:  the walk cannot decide safely without knowing whether it is a folder.
                    return Err(NativeGateError::new(format!(
                        "the folder {} could not be read: {}",
                        package_directory, error
                    )));
                }
            };
            // What: `join_posix` builds the relative path with forward slashes.
            // Why:  excluded parts and the result use POSIX relative paths.
            let relative_path: String = if relative_directory.is_empty() {
                name.clone()
            } else {
                join_posix(&[relative_directory.clone(), name.clone()])
            };
            if relative_path.contains(NODE_MODULES_PART) {
                // What: `continue` skips any path holding the excluded `node_modules` part.
                // Why:  the captured glob exclude callback drops these entries and their children.
                continue;
            }
            if file_type.is_dir() {
                // What: `.push((PathBuf::from(entry.path()), relative_path))` adds one child folder to the stack.
                // Why:  the flat loop visits every nested folder without recursion.
                stack.push((entry.path(), relative_path));
                continue;
            }
            if !file_type.is_file() {
                // What: `continue` skips entries that are neither folders nor regular files.
                // Why:  a link is no file of the folder for this discovery.
                continue;
            }
            if !name.ends_with(UNIT_TEST_FILE_SUFFIX) {
                // What: `continue` skips a file the unit test pattern does not match.
                // Why:  only files ending in the unit test suffix are counted.
                continue;
            }
            if relative_path.contains(EXPENSIVE_TEST_NAME_PART) {
                // What: `continue` skips an expensive test path.
                // Why:  a package unit test run never passes `--all`.
                continue;
            }
            // What: `.push(relative_path)` records one discovered file.
            // Why:  the count is held against the suite lines a run reports.
            files.push(relative_path);
        }
    }
    // What: `sort_by` orders the paths with JavaScript's code unit comparator.
    // Why:  the TypeScript returns `files.toSorted()` in that order.
    files.sort_by(|left, right| {
        return compare_code_units(left.as_str(), right.as_str());
    });
    return Ok(files);
}

/// Count how many suites one check's output says reported `[PASS]`.
///
/// What:
///     for each line opening with the info prefix,
///     finds the stamp close after the opening prefix and checks for the exact pass tag after it.
/// Why:
///     a per-test pass is logged at debug and hidden,
///     so an info suite line counts one named describe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function suitePassCountOf({ output }): number {
///   let count = 0;
///   for (const line of output.split('\n')) {
///     if (!line.startsWith('[info] [')) continue;
///     const messageStarts = line.indexOf('] ', '[info] ['.length);
///     if (messageStarts === -1) continue;
///     if (line.includes(' [PASS] ', messageStarts)) count += 1;
///   }
///   return count;
/// }
/// ```
pub fn suite_pass_count_of(output: &str) -> usize {
    // What: `0usize` starts the count of suite pass lines.
    // Why:  the count is returned as a slice-length usable number.
    let mut count: usize = 0;
    for line in output.split('\n') {
        if !line.starts_with(SUITE_LINE_OPENS) {
            // What: `continue` skips a line that is no info record.
            // Why:  debug per-test passes and ordinary output are never suite lines.
            continue;
        }
        // What: `find` on the slice after the opening prefix locates the stamp close.
        // Why:  the TypeScript searches from the opening prefix length onward.
        let found = line[SUITE_LINE_OPENS.len()..].find(STAMP_CLOSES);
        let Some(relative) = found else {
            // What: `continue` skips a line with no closing stamp.
            // Why:  a truncated info line is no suite pass record.
            continue;
        };
        // What: `SUITE_LINE_OPENS.len() + relative` is the index where the TypeScript search starts.
        // Why:  the pass tag must stand after the stamp close.
        let message_starts: usize = SUITE_LINE_OPENS.len() + relative;
        if line[message_starts..].contains(PASS_TAG) {
            // What: `count += 1` counts one suite line for this line.
            // Why:  one info record with the pass tag stands for one named suite.
            count += 1;
        }
    }
    return count;
}

/// The counts one nextest summary line reports for its run.
///
/// What:
///     `NextestRunSummary` owns the number of tests a run started and the number it passed.
///     Its sibling a tuple would hide which number is which.
/// Why:
///     a passing Rust package's unit test check must prove its nextest runs ran tests and passed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NextestRunSummary = { testsRun: number; passed: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NextestRunSummary {
    /// How many tests the run started.
    pub tests_run: usize,
    /// How many of those tests passed.
    pub passed: usize,
}

/// Whether one package folder holds a Cargo manifest,
/// which marks a Rust package.
///
/// What:
///     joins `Cargo.toml` under the package directory and asks whether that path is present.
/// Why:
///     a Rust package's unit tests print nextest summaries,
///     while a TypeScript package's print suite lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function packageHoldsRustManifest({ packageDirectory }): Promise<boolean> {
///   return (await pathKindOf({ path: join(packageDirectory, 'Cargo.toml') })) !== 'missing';
/// }
/// ```
pub fn package_holds_rust_manifest(package_directory: &str) -> Result<bool, NativeGateError> {
    // What: `Path::new(...).join(...)` builds the manifest path below the package folder.
    // Why:  Cargo writes its manifest under that fixed name.
    let manifest_path: PathBuf = Path::new(package_directory).join("Cargo.toml");
    // What: `path_kind_of` answers whether that manifest is there.
    // Why:  a missing manifest leaves the package to the TypeScript unit test expectation.
    let kind: PathKind = path_kind_of(manifest_path.as_path())?;
    // What: `kind != PathKind::Missing` is true for any present manifest path.
    // Why:  a Rust package prints nextest summaries.
    return Ok(kind != PathKind::Missing);
}

/// Parse one whole-number count a nextest summary prints.
///
/// What:
///     checks that the token holds only ASCII digits and parses it as a `usize`.
///     Its sibling `u64` would need a cast to compare with slice lengths.
/// Why:
///     a count that is not a whole number is no evidence of a test run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeCountOf({ text }): number | null {
///   return /^\d+$/.test(text) ? Number(text) : null;
/// }
/// ```
fn whole_count_of(text: &str) -> Option<usize> {
    // What: `text.is_empty()` rejects an empty token.
    // Why:  no digits means no count.
    if text.is_empty() {
        // What: `None` says this token is no whole count.
        // Why:  an empty token cannot be a count.
        return None;
    }
    // What: `text.chars().all(...)` checks every character is an ASCII digit.
    // Why:  nextest prints counts as digits and nothing else.
    if !text
        .chars()
        .all(|character| return character.is_ascii_digit())
    {
        // What: `None` says this token is no whole count.
        // Why:  only digits form a count.
        return None;
    }
    // What: `.parse::<usize>()` converts the digits into a count and `.ok()` turns failure into `None`.
    // Why:  a value too wide for the count type is no proof of a run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number.parseInt(text, 10);
    // ```
    return text.parse::<usize>().ok();
}

/// Read every whole nextest summary line one check's output holds.
///
/// What:
///     for each line holding `Summary [`,
///     reads the text after `] `,
///     takes the count before ` test run:` or ` tests run:`,
///     and the count before ` passed` after it,
///     keeping one record per complete summary line.
///     Its sibling a count alone would not say whether a run passed every test it started.
/// Why:
///     nextest prints one summary line per run,
///     and a check's log must report the tests it ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nextestSummariesOf({ output }): NextestRunSummary[] {
///   const summaries = [];
///   for (const line of output.split('\n')) {
///     const summaryAt = line.indexOf('Summary [');
///     if (summaryAt === -1) continue;
///     const afterMark = line.slice(summaryAt + 'Summary ['.length);
///     const bracketAt = afterMark.indexOf('] ');
///     if (bracketAt === -1) continue;
///     const counts = afterMark.slice(bracketAt + 2);
///     const runAt = counts.indexOf(' run: ');
///     if (runAt === -1) continue;
///     const runWords = counts.slice(0, runAt).trim().split(/\s+/);
///     if (runWords.length !== 2 || !['test', 'tests'].includes(runWords[1])) continue;
///     const testsRun = wholeCountOf({ text: runWords[0] });
///     if (testsRun === null) continue;
///     const passedWords = counts.slice(runAt + ' run: '.length).trim().split(/\s+/);
///     if (passedWords.length < 2 || passedWords[1].replace(/,+$/, '') !== 'passed') continue;
///     const passed = wholeCountOf({ text: passedWords[0] });
///     if (passed === null) continue;
///     summaries.push({ testsRun, passed });
///   }
///   return summaries;
/// }
/// ```
pub fn nextest_summaries_of(output: &str) -> Vec<NextestRunSummary> {
    // What: `Vec::new` collects one summary record per complete nextest summary line.
    // Why:  the caller checks every run and adds up the tests they report.
    let mut summaries: Vec<NextestRunSummary> = Vec::new();
    for line in output.split('\n') {
        // What: `line.find(...)` locates nextest's summary marker in this line.
        // Why:  ordinary check output holds other lines that are not summaries.
        let Some(summary_at) = line.find(NEXTEST_SUMMARY_MARK) else {
            // What: `continue` skips a line that holds no summary marker.
            // Why:  only summary lines report the tests a run started and passed.
            continue;
        };
        // What: slicing after the marker leaves the duration and counts.
        // Why:  the counts follow the duration's closing bracket.
        let after_mark: &str = &line[summary_at + NEXTEST_SUMMARY_MARK.len()..];
        // What: `after_mark.find("] ")` finds where the duration closes.
        // Why:  a line without that close holds no complete summary.
        let Some(bracket_at) = after_mark.find("] ") else {
            // What: `continue` skips a truncated summary line.
            // Why:  no counts follow a missing duration close.
            continue;
        };
        // What: `counts` is the text after the duration bracket.
        // Why:  it begins with the tests-run count and then the passed count.
        let counts: &str = &after_mark[bracket_at + "] ".len()..];
        // What: `counts.find(" run: ")` splits the run count from what it reports.
        // Why:  nextest writes `N test run: M passed` or `N tests run: M passed`.
        let Some(run_at) = counts.find(" run: ") else {
            // What: `continue` skips a summary line with no run count.
            // Why:  a partial summary proves no run.
            continue;
        };
        // What: `run_words` holds the words before ` run:`.
        // Why:  `N test` or `N tests` is two words and the first is the count.
        let run_words: Vec<&str> = counts[..run_at].split_whitespace().collect();
        if run_words.len() != 2 {
            // What: `continue` skips a run count of another shape.
            // Why:  nextest's shape is one count word and one test word.
            continue;
        }
        if run_words[1] != "test" && run_words[1] != "tests" {
            // What: `continue` skips a count not followed by test or tests.
            // Why:  only those words name a nextest test count.
            continue;
        }
        // What: `whole_count_of` reads the number of tests the run started.
        // Why:  a summary with no readable count is no proof of a run.
        let Some(tests_run) = whole_count_of(run_words[0]) else {
            // What: `continue` skips a summary whose run count is unreadable.
            // Why:  a malformed count proves no run.
            continue;
        };
        // What: `after_run` is the text following ` run: `.
        // Why:  it begins with the passed count and the word `passed`.
        let after_run: &str = &counts[run_at + " run: ".len()..];
        // What: `passed_words` holds the words after ` run: `.
        // Why:  the count and `passed` open the list of status counts.
        let passed_words: Vec<&str> = after_run.split_whitespace().collect();
        if passed_words.len() < 2 {
            // What: `continue` skips a summary with no passed count.
            // Why:  nextest's summary always opens with a passed count.
            continue;
        }
        // What: `.trim_end_matches(',')` drops the comma nextest writes after the passed count when other counts follow.
        // Why:  nextest writes `1 passed, 1531 skipped` for a run with skipped tests.
        if passed_words[1].trim_end_matches(',') != "passed" {
            // What: `continue` skips a summary not naming passed tests.
            // Why:  the reader only compares a passed count with tests run.
            continue;
        }
        // What: `whole_count_of` reads the number of tests the run passed.
        // Why:  the caller compares it with the tests the run started.
        let Some(passed) = whole_count_of(passed_words[0]) else {
            // What: `continue` skips a summary whose passed count is unreadable.
            // Why:  a malformed count proves no pass.
            continue;
        };
        // What: `.push(NextestRunSummary { ... })` records this run's counts.
        // Why:  the caller checks each summary and adds them up.
        summaries.push(NextestRunSummary {
            tests_run,
            passed,
        });
    }
    return summaries;
}
