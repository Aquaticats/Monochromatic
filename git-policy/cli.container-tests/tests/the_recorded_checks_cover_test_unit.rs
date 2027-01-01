//! What:
//!  Holds the gate's list of checks to what `test.unit` runs.
//! Why:
//!  the gate starts `test.unit`'s targets one by one,
//!  so a target added there and not to the list would never run in a gate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(recordedCheckTasks).toEqual([...testUnitDependencies, lintTypes]);
//! ```

use monochromatic_empty_home as _;

/// Import the list of the checks a gate runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordedCheckTasks } from './gate_verdict_constants.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_constants::RECORDED_CHECK_TASKS;

/// Import the reader of what a passing check has to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ranWhatItSaysOf } from './check_results_ran_what_it_says.ts';
/// ```
use git_policy_cli_container_tests::check_results_ran_what_it_says::ran_what_it_says_of;

/// The words the line of `test.unit`'s targets opens with,
/// after the line naming that task.
const DEPENDENCIES_OPENS: &str = "execution_dependencies=[";

/// What:
///  reads `test.unit`'s own `execution_dependencies` out of the wrapper's `BUILD` file.
/// Why:
///  the list the gate runs and the list `test.unit` runs are written apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the recorded checks are the targets of test.unit and the type check', () => { ... });
/// ```
#[test]
fn the_recorded_checks_are_the_targets_of_test_unit_and_the_type_check() {
    // What:     `env!` pastes the crate's folder in while the test is built.
    //           `.expect(...)` unwraps a success and stops the test with that sentence on a failure.
    // Why:      the file is read from the checkout under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const build = fs.readFileSync(join(packageRoot, '../cli/BUILD'), 'utf8');
    // ```
    let build = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../cli/BUILD"))
        .expect("the wrapper's BUILD file reads");
    // What:     `.split_once` cuts the text at its first match into `(before, after)`.
    // Why:      first the task, then its list, then the list's end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const list = build.split('name="test.unit",')[1].split('execution_dependencies=[')[1].split(']')[0];
    // ```
    let (_, task) = build
        .split_once("name=\"test.unit\",")
        .expect("test.unit is a target");
    let (_, after) = task
        .split_once(DEPENDENCIES_OPENS)
        .expect("test.unit lists its targets");
    let (list, _) = after.split_once(']').expect("the list closes");
    // What:     `.filter_map` keeps the items the closure answers `Some` for;
    //           `:name` is a target of the wrapper itself, `//package/…` one of another package.
    // Why:      `:sources` and `//:gitignore` are files a task reads, not checks,
    //           and a list with one item per line ends in a comma, after which nothing stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const targets = list.split(',').map(unquote).filter(isACheck).map(fullName);
    // ```
    let mut expected: Vec<String> = list
        .split(',')
        .map(|item| return item.trim().trim_matches('"'))
        .filter(|item| {
            return !item.is_empty() && *item != ":sources" && *item != "//:gitignore";
        })
        .map(|item| {
            if item.starts_with(':') {
                return format!("//package/git-policy/cli{item}");
            }
            return item.to_string();
        })
        .collect();
    expected.push(String::from("//package/git-policy/cli:lint.types"));
    expected.push(String::from("//package/git-policy/cli.fuzz:lint.types"));
    expected.push(String::from("//package/git-policy/cli.bench:lint.types"));
    assert_eq!(RECORDED_CHECK_TASKS, expected.as_slice());
}

/// What:
///  a sidecar's recorded `test` target that exits zero and printed no test summary is refused.
/// Why:
///  `test.unit` held that for all of them,
///  and each now runs as a check of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a recorded sidecar test that ran no test does not count as passed', () => { ... });
/// ```
#[test]
fn a_recorded_sidecar_test_that_ran_no_test_does_not_count_as_passed() {
    // The checkout this crate lies in,
    // three folders up.
    let worktree = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    // What:     `for &task in …` takes each borrowed name out of the list;
    //           `.filter` keeps the sidecars' `test` targets.
    // Why:      every one of them has to hold the proof.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const task of recordedCheckTasks.filter((one) => one.endsWith(':test'))) { ... }
    // ```
    for &task in RECORDED_CHECK_TASKS
        .iter()
        .filter(|task| return task.ends_with(":test"))
    {
        let ran = ran_what_it_says_of(task, "", worktree).expect("the task is read");
        assert!(ran.refused, "{task}: {:?}", ran.lines);
    }
}
