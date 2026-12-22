# Source placement reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript placement cycle;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures capture the placement cycle of issue 6360.
The captured source revision is `ce365d5d720bc7de3d96568c809fa2a108bbd734`.
`index.json` records each placement source file with its SHA-256 digest and byte count,
each fixture file with its digest and size,
the case names and the capture revision.

The boundary covers these sources:

- `package/git-policy/cli/bin/native-source-folder-placement.ts` and its sibling modules
  whose names begin `native-source-folder-placement-`.
- `readSourceFiles`,
  `readPlacementData`,
  `readDecidedRows`,
  `readEveryDecidedRow`,
  `pathDeclarationsIn`,
  `placeSourceFiles`,
  `moduleOfFile`,
  `isSidecar`,
  `isIndex` and `targetPath`.
- The group record consumed by the placement reading,
  read from the fixture `group.json` by `readGroupRecord` during capture.
- The old index splitting behavior used by `splitIndex`,
  reached through the placement answer and direct `oneIndexPerTargetFolder` cases.
- The old top doc helper `theTopDocWithoutTheList`,
  the old-index parsing module family and the index `mod` lines reader.
- The supporting line and comment scanners those readers call.

The boundary excludes the move command,
the `the-crate-split-rounds-left-*` modules,
the group record validation module and the old-index module family as public port targets.
Their needed behavior is reported as a missing shared dependency.

## Fixture groups

- `bases/main`:
  the planning-shaped data,
  group record,
  one decided row file,
  manifest and source tree based on the fixture of
  `native-source-folder-placement.unit.test.ts`.
- `bases/nested-one` and `bases/nested-several`:
  the nested-folder fixture with one and with several targets for the nested folder.
- `bases/level`:
  a crate whose sources stand at `src/` while data keys keep the `native/` level.
- `cases/<case>/case.json`:
  the request and the normalized expected outcome.
  Success outcomes list the complete placement answer or old-index answer.
  Rejections keep the TypeScript error name and exact sentence.
- The split cases record `oneIndexPerTargetFolder` answers,
  including carried lines,
  refused lines,
  reported target folders,
  the old paragraph and the old note.
- The retired top-doc case records `theTopDocWithoutTheList` text.
- The index `mod` lines case records declared and body-local name sets.
- `cases/<case>/files/`:
  overlay files written over the chosen base before the case runs.

## Normalizations

- The disposable fixture root in a rejection sentence is recorded as `<crate>`.
  No other part of a sentence is changed.
- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- The group record is constructed from `group.json` by the capture helper.
- Each case ran twice into separate disposable directories.
  The two generated trees were byte-identical by `diff -r`.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The corpus and `index.json` are the durable oracle.
- Missing file system errors from `readFile` are not compared as exact messages,
  because Node and Rust report operating system errors differently.
  Missing decided rows and missing decided folders are captured as their empty answers.
- The group record reader validation is outside the captured public boundary.
- The move tools are excluded.
- The old-index splitting dependency is ported inside the source-placement prefix
  only where the placement cycle reaches it.
- No move,
  host change,
  container run or benchmark was performed.

## Exact input bytes at 2026-12-21T23:19:53-05:00

Codex compared the integrated fixture trees with the capture in `f855612eca5`.
The Markdown formatter changed five Rust files after the capture,
splitting a paragraph that the mover must carry unchanged.
Both nested folder checks caught the difference.
The 69 Rust and Cargo inputs now have a `.fixture` suffix.
The tests strip it while copying the original bytes into a private crate.
Release discovery and Markdown formatting must leave the captured inputs alone.
The expected TypeScript outputs are unchanged.
