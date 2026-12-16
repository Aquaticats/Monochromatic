/**
 Exercise the snapshot request, the held name and the split budget in a disposable guest.
 Every check runs against nextest's uncaptured log since a test that returns early can still pass.

 @example
 ```ts
 const commands = batchTestSteps();
 ```
 */

//region Evidence the live arms print

/**
 These names are the exact suffixes of the guest's library tests.
 */
const required = [
  'snapshot_batch_arm_one_request_destroys_the_whole_set',
  'snapshot_batch_arm_a_hold_names_one_and_leaves_the_others_unsettled',
  'snapshot_batch_arm_a_budget_splits_the_set_across_requests',
];

/**
 Require each named test to pass, both live measurements to appear and no guest guard to return early.

 @returns shell commands for a guest that has set `log` to its nextest output

 @example
 ```ts
 checkBatchLog();
 ```
 */
export function checkBatchLog(): readonly string[] {
  return [
    'if grep --quiet "^SKIP " "$log"; then echo "a snapshot test returned without running"; exit 1; fi',
    ...required.map(function passed(name,) {
      return `grep --quiet --extended-regexp '^[[:space:]]*PASS[[:space:]].*::snapshot_batch_arm_tests::${name}$' "$log"`;
    },),
    'grep --quiet "^MEASUREMENT snapshot-batch requests=" "$log"',
    'grep --quiet "^MEASUREMENT held-snapshot=.* unreported=unknown$" "$log"',
  ];
}

//endregion Evidence the live arms print

//region The suite uses the library target the wrapper built

/**
 Run the live tests with the feature selection of the wrapper's prepared build.

 @returns guest commands after selecting its pool, module and checkout

 @example
 ```ts
 batchTestSteps();
 ```
 */
export function batchTestSteps(): readonly string[] {
  return [
    'log=/root/step16-suite.log',
    'if cargo nextest run --release --locked --lib --features test-only-switches --no-fail-fast --status-level pass --color never --no-capture --run-ignored all --filterset "test(snapshot_batch_arm_)" > "$log" 2>&1; then status=0; else status=$?; fi',
    'cat "$log"',
    'test "$status" = 0',
    ...checkBatchLog(),
  ];
}

//endregion The suite uses the library target the wrapper built
