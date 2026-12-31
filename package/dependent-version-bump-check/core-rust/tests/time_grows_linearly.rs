//! What:
//!  Planning the version bumps of a workspace and of the packages one commit changed
//!  are timed at two numbers of packages,
//!  and each test fails when the time grows much faster than the number.
//! Why:
//!  Both run while a person waits for a commit or a push,
//!  and packages keep being added.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-linearly.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     This crate is built into `git-policy-cli`.
///     A dependency on that package,
///     also one for tests alone,
///     would have to be in every folder that program is built in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/index.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import the failing form of the measurement.
/// What:
///     `assert_time_grows_linearly` times the work at two sizes and fails the test when it grew too much.
/// Why:
///     It is the whole of each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from 'time-growth-with-input-size';
/// ```
use time_growth::assert_time_grows_linearly;
/// Import one tracked file.
/// What:
///     `TrackedPath` is a path the repository tracks,
///     with its kind.
/// Why:
///     The planner asks for the list of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackedPath } from '../src/content.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::TrackedPath;
/// Import the kinds a tracked file can have.
/// What:
///     `TrackedMode` says plain file,
///     program,
///     link or submodule.
/// Why:
///     Every file here is a plain one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TrackedMode } from '../src/content.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::TrackedMode;
/// Import the question the planner could not get an answer to.
/// What:
///     `ContentUnavailable` is the failure of a read.
/// Why:
///     The fake repository below answers with it for a path it does not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ContentUnavailable extends Error {}
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::ContentUnavailable;
/// Import what the planner reads a repository through.
/// What:
///     `WorkspaceContent` is a trait,
///     Rust's interface,
///     with one method for each question.
/// Why:
///     The tests answer from memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkspaceContent } from '../src/content.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_content::WorkspaceContent;
/// Import the planner of a whole workspace.
/// What:
///     `plan_workspace_bumps` plans a bump for everything that depends on a raised package.
/// Why:
///     The first test times it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planWorkspaceBumps } from '../src/plan.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_plan::plan_workspace_bumps;
/// Import what that planner answers.
/// What:
///     `PlanOutcome` is either a plan or a version it cannot bump.
/// Why:
///     The test reads the number of bumps out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlanOutcome } from '../src/plan.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_plan::PlanOutcome;
/// Import the planner of the changed packages.
/// What:
///     `plan_changed_package_bumps` plans a bump for each package a change would publish differently.
/// Why:
///     The second test times it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planChangedPackageBumps } from '../src/changed-packages.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_changed_packages::plan_changed_package_bumps;
/// Import what that planner answers.
/// What:
///     `ChangedPackagePlanOutcome` is either a plan or a version it cannot bump.
/// Why:
///     The test reads the number of bumps out of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChangedPackagePlanOutcome } from '../src/changed-packages.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_changed_packages::ChangedPackagePlanOutcome;
/// Import the text of the publishing configuration.
/// What:
///     `config_text` writes a registry configuration that lists the given package names.
/// Why:
///     Only listed packages are bumped,
///     and the crate already has this writer for its tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configText } from '../src/test-support.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_test_support::config_text;
/// Import the path of that configuration.
/// What:
///     `CONFIG_PATH` is where the planner looks for it.
/// Why:
///     The fake repository holds it there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONFIG_PATH } from '../src/test-support.ts';
/// ```
use monochromatic_dependent_version_bump_check::planning_version_bumps_of_dependents::dependent_version_test_support::CONFIG_PATH;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import a map.
/// What:
///     `HashMap` is the standard library's map,
///     like a TS `Map` (its sibling `BTreeMap` keeps keys in order).
/// Why:
///     The fake repository must find a file at once,
///     or its own search would be timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<string, Uint8Array>()
/// ```
use std::collections::HashMap;

/// What:
///     A repository held in memory:
///     the tracked paths,
///     their current content and their content at the base.
///     `Vec<u8>` is a growable list of bytes,
///     which is what a path and a file are here (not `String`).
/// Why:
///     The planner reads through this,
///     and every answer costs the same however many files there are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Repository = { tracked: TrackedPath[]; current: Map<string, Uint8Array>; base: Map<string, Uint8Array> };
/// ```
struct Repository {
    /// Every tracked path,
    /// in the order it was added.
    tracked: Vec<TrackedPath>,
    /// What each path holds now.
    current: HashMap<Vec<u8>, Vec<u8>>,
    /// What each path held at the base commit.
    base: HashMap<Vec<u8>, Vec<u8>>,
}

/// What:
///     `impl WorkspaceContent for Repository` says this record answers the planner's questions.
///     `&mut self` lends the record itself,
///     and `&[u8]` lends a path.
///     `Result<T, E>` is either `Ok` with a value or `Err` with a failure.
/// Why:
///     The planner takes anything that implements the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Repository implements WorkspaceContent {}
/// ```
impl WorkspaceContent for Repository {
    /// The list of tracked paths.
    fn tracked_paths(&mut self) -> Result<Vec<TrackedPath>, ContentUnavailable> {
        // What:     `Ok(x.clone())` is success carrying a copy of the list.
        // Why:      The planner owns what it is given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...this.tracked];
        // ```
        return Ok(self.tracked.clone());
    }

    /// The same list:
    /// no path is added or removed here.
    fn base_tracked_paths(&mut self) -> Result<Vec<TrackedPath>, ContentUnavailable> {
        return Ok(self.tracked.clone());
    }

    /// What a path holds now.
    fn candidate_bytes(
        &mut self,
        path: &[u8],
    ) -> Result<Vec<u8>, ContentUnavailable> {
        // What:     `.get(path)` looks the path up and answers `Some(content)` or `None`.
        //           `match` handles the two, and `Err(..)` is the failure.
        // Why:      A path this repository does not hold is a mistake of the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = this.current.get(path); if (content === undefined) throw new ContentUnavailable(path);
        // ```
        return match self.current.get(path) {
            Some(content) => Ok(content.clone()),
            None => Err(ContentUnavailable {
                path: Some(path.to_vec()),
                reason: "not tracked".to_string(),
            }),
        };
    }

    /// What a path held at the base commit,
    /// or nothing.
    fn base_bytes(
        &mut self,
        path: &[u8],
    ) -> Result<Option<Vec<u8>>, ContentUnavailable> {
        // `.cloned()` copies the content inside `Some`, and leaves `None` as it is.
        return Ok(self.base.get(path).cloned());
    }
}

/// What:
///     Adds one file that holds `now` and held `before` at the base.
///     `&mut Repository` lends the repository so that it can be changed.
/// Why:
///     Both repositories below are built from such files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function track(repository: Repository, path: string, now: string, before: string): void
/// ```
fn track(
    repository: &mut Repository,
    path: &str,
    now: &str,
    before: &str,
) {
    // What:     `.as_bytes().to_vec()` copies a text into an owned list of bytes.
    // Why:      The planner's paths and contents are bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = new TextEncoder().encode(path);
    // ```
    let key: Vec<u8> = path.as_bytes().to_vec();
    repository.tracked.push(TrackedPath {
        path: key.clone(),
        mode: TrackedMode::Regular,
    });
    // `.insert(key, value)` stores one entry in the map.
    repository
        .current
        .insert(key.clone(), now.as_bytes().to_vec());
    repository.base.insert(key, before.as_bytes().to_vec());
}

/// What:
///     A workspace of `packages` published packages.
///     The first one's version was raised;
///     every other one depends on it,
///     also for its development,
///     and has a source file and a test file.
/// Why:
///     Every package is then bumped,
///     and each one's sources are read for imports of the raised package:
///     the planner does all of its work for every package.
///     Looking through every name,
///     manifest or tracked file again for each package would grow with the square of their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceOf(packages: number): Repository
/// ```
fn workspace_of(packages: usize) -> Repository {
    // What:     `HashMap::new()` and `Vec::new()` are empty.
    // Why:      The files are added one by one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = { tracked: [], current: new Map(), base: new Map() };
    // ```
    let mut repository: Repository = Repository {
        tracked: Vec::new(),
        current: HashMap::new(),
        base: HashMap::new(),
    };
    // The names the registry configuration lists.
    let mut names: Vec<String> = Vec::new();
    for index in 0..packages {
        // `format!` builds an owned text with the number in it.
        names.push(format!("@scope/package-{index}"));
    }
    // What:     `names.iter().map(|name| ...).collect()` turns each owned text into a borrowed one, in a new list.
    //           `.as_str()` is that borrowing.
    // Why:      `config_text` takes borrowed names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const borrowed = names;
    // ```
    let borrowed: Vec<&str> = names.iter().map(|name| return name.as_str()).collect();
    let config: String = config_text(&borrowed);
    track(&mut repository, CONFIG_PATH, &config, &config);
    for index in 0..packages {
        // What:     `if index == 0 { a } else { b }` is a value here, like TS `?:`.
        //           `r#"..."#` is a text that may hold `"` without escaping; `{{` is a literal `{`.
        // Why:      The first package is the raised one and depends on nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const manifest = index === 0 ? raised : dependent;
        // ```
        let now: String = if index == 0 {
            r#"{"name": "@scope/package-0", "version": "1.1.0", "files": ["dist"]}"#.to_string()
        } else {
            format!(
                r#"{{"name": "@scope/package-{index}", "version": "1.0.0", "files": ["dist"], "dependencies": {{"@scope/package-0": "workspace:*"}}, "devDependencies": {{"@scope/package-0": "workspace:*"}}}}"#
            )
        };
        // What:     `.replace(a, b)` answers a copy with every `a` replaced by `b`.
        // Why:      At the base every version was 1.0.0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = now.replaceAll('"1.1.0"', '"1.0.0"');
        // ```
        let before: String = now.replace("\"1.1.0\"", "\"1.0.0\"");
        let folder: String = format!("package/library/package-{index}");
        track(
            &mut repository,
            &format!("{folder}/package.json"),
            &now,
            &before,
        );
        track(
            &mut repository,
            &format!("{folder}/README.md"),
            "words\n",
            "words\n",
        );
        track(
            &mut repository,
            &format!("{folder}/src/index.ts"),
            "export const a = 1;\n",
            "export const a = 1;\n",
        );
        track(
            &mut repository,
            &format!("{folder}/src/index.unit.test.ts"),
            "it();\n",
            "it();\n",
        );
    }
    // The finished repository.
    return repository;
}

/// What:
///     `#[test]` marks a test.
///     `|repository: &mut Repository| { ... }` is the work timed,
///     on the input built by `workspace_of`.
/// Why:
///     This is the plan a raised version needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('plans a workspace in time that grows with its packages', () => { ... });
/// ```
#[test]
fn planning_the_bumps_of_a_workspace_is_linear() {
    assert_time_grows_linearly(
        "every package depends on the one whose version was raised",
        100,
        workspace_of,
        |repository: &mut Repository| {
            // What:     `.expect("...")` takes the value out of a result and stops the test on a failure.
            // Why:      A plan refused early would be timed for almost no work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outcome = planWorkspaceBumps(repository);
            // ```
            let outcome: PlanOutcome =
                plan_workspace_bumps(repository).expect("the workspace is planned");
            // What:     `match` takes the plan out of the answer; `panic!` fails the test for the other answer.
            //           `/ 4` because each package has four tracked files and one more file is the configuration.
            // Why:      Every package but the raised one must have been bumped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(outcome.bumps.length).toBe((repository.tracked.length - 1) / 4 - 1);
            // ```
            match outcome {
                PlanOutcome::Planned(plan) => {
                    assert_eq!(plan.bumps.len(), (repository.tracked.len() - 1) / 4 - 1);
                    black_box(plan);
                }
                PlanOutcome::Unsupported(_) => panic!("every version here can be bumped"),
            }
        },
    );
}

/// What:
///     One commit changed a test file in every package,
///     and the description of the second package.
/// Why:
///     A change across the whole repository looks like this.
///     No test file is published,
///     so each package's changed paths are all looked at,
///     and going through every changed path for every package would grow with the square of their number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('plans a commit that touches every package in time that grows with their number', () => { ... });
/// ```
#[test]
fn planning_a_commit_that_touches_every_package_is_linear() {
    assert_time_grows_linearly(
        "one commit changes a test file in every package",
        100,
        |packages: usize| {
            // What:     `Vec<Vec<u8>>` is a list of paths, each a list of bytes.
            // Why:      The planner is told which paths the commit changed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const changed: string[] = [];
            // ```
            let mut changed: Vec<Vec<u8>> = Vec::new();
            for index in 0..packages {
                changed.push(
                    format!("package/library/package-{index}/src/index.unit.test.ts").into_bytes(),
                );
            }
            // `.into_bytes()` turns an owned text into its bytes.
            changed.push(
                "package/library/package-1/README.md"
                    .to_string()
                    .into_bytes(),
            );
            // What:     `(a, b)` is a pair, like a TS tuple.
            // Why:      The timed work needs both.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [workspaceOf(packages), changed];
            // ```
            return (workspace_of(packages), changed);
        },
        |input: &mut (Repository, Vec<Vec<u8>>)| {
            // `input.0` and `input.1` are the pair's halves; `&input.1` lends the list.
            let outcome: ChangedPackagePlanOutcome =
                plan_changed_package_bumps(&mut input.0, &input.1)
                    .expect("the changed packages are planned");
            // Only the package whose description changed publishes something else.
            match outcome {
                ChangedPackagePlanOutcome::Planned(plan) => {
                    assert_eq!(plan.bumps.len(), 1);
                    black_box(plan);
                }
                ChangedPackagePlanOutcome::Unsupported(_) => {
                    panic!("every version here can be bumped")
                }
            }
        },
    );
}
