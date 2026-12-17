# @monochromatic-dev/mutation-test-cli.fixture

Deliberately half-tested fixture for `cli-mutation-test` integration runs.

Expected outcomes when the mutation tester runs against this package:

- `src/calc.ts` `clampedSum`:
   fully tested,
   so every active arithmetic and conditional mutant must be killed;
   its `>` to `>=` swap is equivalent at a sum equal to the maximum and is suppressed as `equality:>=`.
- `src/calc.ts` `describeSign`:
   tested on negative and positive inputs only,
   so its `<` to `<=` swap,
   its forced-false zero-branch conditional,
   and its emptied `'zero'` string survive;
   its other mutants are killed.
- `src/untested.ts`:
   no tests select it,
   so every mutant short-circuits to untested without a container run.

The source stays intentionally tiny so integration assertions can pin exact expectations without churn.
