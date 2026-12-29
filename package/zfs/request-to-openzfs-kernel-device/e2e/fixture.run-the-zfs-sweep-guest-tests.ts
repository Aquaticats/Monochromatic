/**
 Exercise the root handler's sweep inside a prepared guest.
 Every check reads the nextest log because a test that returned early still passes.

 @example
 ```ts
 const steps = sweepTestSteps(runner);
 ```
 */

//region The tests this step runs

/**
 The tests of the binary's `zfs_sweep_guest` module that this step requires to pass.
 Their names are the ones `binary_zfs_sweep_guest_tests.rs` declares, including the case that refuses a slot folder
 holding files.
 */
export const SWEEP_GUEST_TEST_NAMES: readonly string[] = [
  'a_clones_line_is_found_by_its_whole_name_and_never_by_a_longer_name_that_holds_it',
  'a_slot_folder_holding_files_is_refused_and_left_uncovered',
  'the_built_sweep_attaches_the_designs_clone_and_refuses_each_mismatch',
];

/**
 The marker lines the sweep tests print for the branch's slot-contents refusal.
 They are copied from `binary_zfs_sweep_guest_tests.rs` in `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/`.
 */
export const SWEEP_SLOT_FILES_MARKERS: readonly string[] = [
  'SWEEP slot-files refused slot=notes recorded=false mounted=false entry=person-notes.txt',
  'SWEEP slot-files refused slot=recorded-notes recorded=true mounted=false entry=framed-notes.txt',
];

//endregion The tests this step runs

//region Requiring evidence from the tests that apply to this invocation

/**
 A nextest PASS must name the exact test. A filtered test, an ordinary libtest line
 and the start of a longer name cannot satisfy the check.

 @param name - fixed test name from this recipe

 @returns shell command checking the pass row in the selected log

 @example
 ```ts
 passed('a_slot_folder_holding_files_is_refused_and_left_uncovered');
 ```
 */
function passed(name: string,): string {
  return `grep --quiet --extended-regexp '^[[:space:]]*PASS[[:space:]].*::native_binary zfs_sweep_guest::${name}$' "$log"`;
}

/**
 Require proof for the sweep tests even when nextest exits successfully.
 A test that prints SKIP and returns can still receive a pass row.

 @returns shell lines checking the guest's captured nextest log under `set -eu`

 @example
 ```ts
 checkSweepLog();
 ```
 */
export function checkSweepLog(): readonly string[] {
  return [
    'if grep --quiet "^SKIP worktree_clone_mount_handler::sweep_guest:" "$log"; then echo "a sweep test returned without running"; exit 1; fi',
    ...SWEEP_GUEST_TEST_NAMES.map(passed,),
    'grep --quiet --fixed-strings "SWEEP done" "$log"',
    ...SWEEP_SLOT_FILES_MARKERS.map(function markerLine(marker: string,): string {
      return `grep --quiet --fixed-strings ${shellQuote(marker)} "$log"`;
    },),
  ];
}

/**
 Quote one text as one single-quoted shell word, so a marker's spaces stay in one argument.

 @param text - the text to quote

 @returns the quoted shell word

 @example
 ```ts
 shellQuote('SWEEP done'); // "'SWEEP done'"
 ```
 */
function shellQuote(text: string,): string {
  return `'${text.replaceAll(
    '\'',
    `'\\''`,
  )}'`;
}

//endregion Requiring evidence from the tests that apply to this invocation

//region Running the archived sweep tests

/**
 Run every test of `zfs_sweep_guest` one at a time and check the log for every test's pass row and the refusal markers.

 The tests share one guest's configuration, identity store and mount table, so they run on one thread in the order
 nextest lists them.

 @param runner - the nextest invocation, the prebuilt archive's

 @returns guest shell lines after entering the archived workspace and setting the guest variables

 @example
 ```ts
 sweepTestSteps(prebuiltRunner);
 ```
 */
export function sweepTestSteps(runner: string,): readonly string[] {
  return [
    'log=/root/step8-sweep-suite.log',
    `if ${runner} --test-threads 1 --no-fail-fast --status-level pass --filterset "test(zfs_sweep_guest::)" > "$log" 2>&1; then status=0; else status=$?; fi`,
    'tail --lines=100 "$log"',
    'test "$status" = 0',
    ...checkSweepLog(),
  ];
}

//endregion Running the archived sweep tests
