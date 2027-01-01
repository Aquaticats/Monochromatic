# Scenario file hunks reference fixtures

## Boundary and revision

Unapproved reference capture for issue 6360.
It records the TypeScript behavior of the shared-file hunk content and expectation helpers before their Rust port.
The corpus was captured from checkout `3c11c520ae51ddc42d40df1d500548021d28169c`.
The last change to the captured TypeScript files is `03feeb79526185e3e9cfbbea28bb54d0b3b32a57`,
which prepared the shared-file agents independently behind the barrier;
this capture uses that corrected source state.

The captured files are:

- `package/git-policy/cli/e2e/shared-file-hunk-fixture.ts`
- `package/git-policy/cli/e2e/shared-file-hunk-expectations-fixture.ts`
- `package/git-policy/cli/e2e/content-fixture.ts`
- `package/git-policy/cli/e2e/prepared-commit-barrier-fixture.ts`
- `package/git-policy/cli/e2e/scenario-expectation-fixture.ts`
- `package/git-policy/cli/e2e/scenario-shared-file-fixture.unit.test.ts`

No live concurrency suite,
container workload,
wrapper invocation,
commit service or Git repository was part of the capture.
The capture only loaded the TypeScript modules with Node and called pure functions.

## Fixture files

- `hunk-cases.json`:
  exported constants,
  `overlappingSecondStart` over boundary and out-of-range starts,
  `editSharedHunk` over full,
  clipped,
  empty and unlabelled bases,
  `sharedHunkContent` over far-apart,
  overlapping,
  reversed and empty bases,
  and `linesOf` over canonical,
  empty,
  CRLF,
  Unicode and multiple-trailing-newline text.
- `expectation-cases.json`:
  fixed shared-file runs for `sharedNonOverlappingExpectations` and `sharedOverlapExpectations`,
  including the positive controls and planted failure cases from `scenario-shared-file-fixture.unit.test.ts`,
  plus standalone `preparedContentExpectation` cases.
  Each run records the TypeScript-computed `preparedAttemptsExpectation`
  and `capturedTextExpectation` results so the Rust composition can be
  replayed without duplicating the barrier prediction helpers.

## Reproduction steps

Run Node v26.15.1 with type stripping from any directory.
Import the captured TypeScript files by absolute path and build the fixed inputs in these files.
Call the exported constants and helpers,
then serialize each document with two-space JSON indentation and one final newline.
Run the capture twice into separate output folders and compare each file with `cmp`.
The two captures matched byte for byte for both files.
The TypeScript capture script is not committed because these files are the durable oracle.

## Normalization limits

No field is normalized.
All inputs are fixed strings,
numbers and line arrays,
and no output contains a path,
time,
process number,
random draw or host fact.
The recorded barrier expectation results depend only on the fixed attempt and arrival inputs.

## Covered behavior

`hunk-cases.json` covers:

- `SHARED_PATH`,
  `SHARED_LINES`,
  `HUNK_LINES`,
  `FIRST_HUNK`,
  `FAR_HUNK`,
  `LINE_SUFFIX_MAX`,
  `FIRST_AGENT_LABEL` and `SECOND_AGENT_LABEL`.
- `overlappingSecondStart` for starts inside,
  at the edges of and beyond the seeded ranges.
- `editSharedHunk` with labels containing spaces,
  Unicode lines,
  lines beyond the base end and an empty base.
- `sharedHunkContent` for far-apart hunks,
  overlapping hunks in both start orders,
  clipped hunks and an empty base.
- `linesOf` for an empty string,
  one or more trailing newlines,
  text without a trailing newline,
  CRLF endings and Unicode text.

`expectation-cases.json` covers:

- both far-apart independent hunks landing and the intended combined tip.
- a tip that lost the first agent hunk.
- a second agent that captured the combined text instead of its own hunk.
- a preparation arrival that timed out instead of reaching its marker.
- overlapping independent hunks where the first lands and the second reports
  `concurrent-commit/replay-conflict` naming the path.
- overlapping hunks where the second reports `concurrent-commit/already-committed`.
- overlapping hunks that both land,
  where the first fails and the second lands,
  and where both attempts fail.
- overlapping hunks whose tip is the second agent text.
- conflict failure details with multiple stderr lines,
  an unrelated last line and empty stderr.
- standalone `preparedContentExpectation` for matching attempts,
  the combined capture and an unexpected agent label.

## Limitations

- No scenario workload,
  repository setup,
  commit service,
  barrier signaling or Git command is captured here.
- The barrier expectation results in `expectation-cases.json` are the TypeScript oracle for composition only;
  the Rust barrier helper stays the responsibility of its assigned module.
- The pure helpers have no rejecting input path;
  out-of-range line starts clip the hunk as the TypeScript implementation does.
