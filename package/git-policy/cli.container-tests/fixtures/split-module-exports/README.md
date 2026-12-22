# Split module exports reference fixtures

Status:
unapproved and non-final.
This corpus freezes the TypeScript behavior of inline module shape reading
and of the round 6 re-export checks before any Rust port edit.

## Boundary and revision

The captured TypeScript source revision is
`9c793d149739949f0625f0e2066e4bed260034a3`,
the last commit that changed the assigned files.
The capture ran at repository commit
`01d55b912ae30d722a780a88bb96adcc417120cd`.

The boundary covers these assigned fields:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-inline-modules-in-a-text.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-path-stays-inside-a-body.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module.unit.test.ts`

The captures also exercised these non-owned TypeScript dependencies:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-code-scans.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-code-readings.ts`
- `package/git-policy/cli/bin/the-crate-split-rounds-left-sources.ts`

`index.json` records each captured source file with its SHA-256 digest and
byte count,
each fixture data file with its digest and size,
and the named test and extra case counts.
Markdown pages are not hashed because their line wrapping is formatter-owned.

## What each capture file holds

- `cases/named-tests.json` holds every call made by all 41 named tests of the
  assigned TypeScript test suite,
  grouped under the exact test name.
  Each recorded call keeps the function name,
  its borrowed input records and its output:
  `textOutsideItsCommentsAndLiterals`,
  `moduleShapeOf`,
  `reExportsANameOfAnInlineModule` or `roundSix`.
- `cases/extra-cases.json` holds 15 direct edge cases captured from the same
  live TypeScript functions:
  seven shape cases,
  six re-export path cases including a synthetic malformed shape and an empty
  use tree,
  and two blanking cases with nested comments,
  an unclosed comment and non-ASCII text.

## Normalizations and limits

- No field is normalized.
  Every captured output is deterministic:
  the pure functions return text,
  numbers and records,
  and the integration readings hold no disposable path.
- The disposable fixture trees were created under an isolated
  `HOME/temp/agent` in the run scratch folder and removed after each case.
- The TypeScript generator is not committed.
- The two non-owned behaviors,
  `textOutsideItsCommentsAndLiterals` and `roundSix`,
  are captured as reference data only.
  Their source ports stay with their own groups.
  The Rust tests here replay the captured calls through the two assigned
  modules and through a line-preserving test adapter over the existing
  `crate_loop_source_characters` comment readers and
  `crate_loop_source_literals` literal reader.
  The captured `roundSix` readings are checked against the counted re-export
  results that the assigned module produces for each recorded file text.
- No live service,
  network,
  Git repository,
  container,
  installer or host state was used.
  No Node runtime or host checkout path is needed by the Rust tests at
  runtime.

## Reproduce

See `REPRODUCE.md`.
The named suite ran twice into separate disposable directories and the two
captured record sets were byte-identical by `diff --recursive`.
