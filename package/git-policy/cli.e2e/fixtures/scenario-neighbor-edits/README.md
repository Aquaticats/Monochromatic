# Scenario neighbor edits reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the adjacent-edit subsumption content and expectations.
The owner has not accepted the Rust port or these fixtures.
What was done,
what was checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for `package/git-policy/cli/e2e/subsumption-adjacent-edits-fixture.ts`
and `package/git-policy/cli/e2e/subsumption-adjacent-edits-expectations-fixture.ts`.
They cover the shared-file constants,
adjacent edit placement for the line after,
the line before and an inserted line after,
both edit operations on valid and out-of-range indexes,
and the adjacent-run expectation records for the successful run and the planted failures of
`package/git-policy/cli/e2e/scenario-subsumption-fixture.unit.test.ts`.
The scenario workload in `scenario-subsumption-fixture.ts` is not part of this capture.
The fixtures define no Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

## Captured revision

Captured from the checkout at `19c8ea515295aff8a610a5db84657ed54e8e2b7f`.
The last changes to the captured TypeScript files are `03feeb79526185e3e9cfbbea28bb54d0b3b32a57`
for `subsumption-adjacent-edits-fixture.ts`,
`subsumption-adjacent-edits-expectations-fixture.ts`,
`prepared-commit-barrier-fixture.ts`
and `scenario-subsumption-fixture.unit.test.ts`.
The capture ran with Node v26.15.1.
No live service,
Git repository,
network,
wrapper invocation or real user state was used.

## Files

- `adjacent_edits_cases.json`:
  the exported constants,
  the base lines of the unit-test shared file,
  `adjacentEditContent` for every line from the minimum to the maximum first line and every placement,
  one sample built from the scenario's shared base-line text,
  and direct `applyFirstLineEdit` and `applySecondLineEdit` cases.
  Those direct cases cover ordinary and negative indexes and the out-of-range rejections.
- `adjacent_expectations_cases.json`:
  adjacent runs and their `adjacentExpectations` records plus the direct `preparedContentExpectation` result.
  The cases include the TypeScript unit-test cases,
  one success at the maximum line with the before placement,
  and one success at a middle line with the insert placement.

## Reproduction steps

The capture script is deliberately not committed.
At the captured revision,
run Node with a scratch script outside the repository that imports `subsumption-adjacent-edits-fixture.ts`
and `subsumption-adjacent-edits-expectations-fixture.ts` by absolute path.
Build the fixed line arrays,
attempt records and planted runs recorded in these files,
serialize both documents with two-space JSON indentation and a final newline,
and write each document into an output folder.
Run the script twice into separate folders and compare every file with `cmp`.
The two captures matched byte for byte for both files,
including every rejected index path and every expectation failure detail.

## Normalization limits

No output field was normalized.
Inputs are fixed line arrays,
integer line indexes,
fixed attempt records and fixed intended content.
Captured bytes use the JSON Buffer wire shape produced by Node.
Line index inputs are integers;
JavaScript fractional `number` truncation is outside this capture because scenario callers draw integer line indexes.
The `detail` field of `second-landed-as-captured` is computed for holding runs too,
exactly as the TypeScript object literal builds it.
No timing,
temporary path,
runtime version,
user,
host or machine identifier is stored in either file.
