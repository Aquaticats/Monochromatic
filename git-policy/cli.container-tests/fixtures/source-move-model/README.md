# Source move model reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript source move model functions;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures capture the source move model group of issue 6360.
The captured source revision is `8beea230590c9e5d389db7ae72e403ca8d77de26`.
`index.json` records each captured TypeScript source file with its SHA-256 digest and byte count,
each fixture file with its digest and size,
the case names and the capture revision.

The boundary covers these TypeScript sources:

- `package/git-policy/cli/bin/native-source-folder-move-types.ts`,
  its runtime constants and its error class.
- `native-source-folder-move-the-path-of-each-move.ts`.
- `native-source-folder-move-the-folder-paths-of-a-move.ts`.
- `native-source-folder-move-the-paths-a-move-writes.ts`.
- `native-source-folder-move-the-files-a-target-folder-holds.ts`.
- `native-source-folder-move-the-files-a-folder-keeps.ts`.
- `native-source-folder-move-the-files-a-folder-leaves.ts`.
- `native-source-folder-move-reading-the-placement.ts`.
- `native-source-folder-move-reading-the-target-blocks.ts`.

The boundary excludes sibling modules the group calls at typed seams:
the path rewrites,
the old-index re-exports,
the source folders inside a moved folder,
the declared path pairs,
the collision checks,
the retired-index check,
the source layout reader,
the source file test predicate and the file reader.
Their answers on the fixture crates are recorded under `boundaryAnswers`
for the `the-paths-of-a-move` cases only,
and the other cases run against native Rust fixture stand-ins for those seams.

## Fixture groups

- `bases/crate`:
  a synthetic crate with a manifest,
  planning data,
  group record,
  library list,
  decided folder,
  source files,
  a target-tree page and a nested folder.
  Rust and manifest files are stored with a `.fixture` suffix and materialized without it in a disposable copy.
- `cases/<case>/case.json`:
  the request and the normalized expected outcome.
  Success outcomes hold the canonical wire value;
  rejections hold the error name and exact sentence.
- `cases/<case>/files/`:
  overlay files written over the base before the case runs.

## Normalizations

- The disposable fixture root in a rejection sentence is recorded as `<crate>`.
  No other part of a sentence is changed.
- Object keys and map keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned.
- Sets are recorded as arrays sorted by UTF-16 code units.
- Report shape cases are constructed from the TypeScript type declarations in `types.ts`,
  not from a move run.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each case ran twice into separate disposable directories.
  The two generated trees were byte-identical by `diff -r`.

## Limitations and gaps

- The capture helper is not committed.
  The corpus and `index.json` are the durable oracle.
- Missing file system errors are not compared as exact messages,
  because Node and Rust report operating system errors differently.
- The `readTargetBlocks` missing-file rejection is not captured for that reason.
- The `thePathsOfAMove` cases replay recorded TypeScript boundary answers for the sibling-owned seams,
  so they test this group's orchestration and its own path logic before the sibling ports land.
- The private unused `placementOf` helper of the target-blocks reader has no runtime caller and is not ported.
- No move,
  host change,
  container run or benchmark was performed.
