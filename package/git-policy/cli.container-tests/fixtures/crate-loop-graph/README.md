# Crate loop graph reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360;
open:
the Rust port and its proof run under `src/crate_loop_*`.

## Boundary and revision

The captured source revision is
`ce365d5d720bc7de3d96568c809fa2a108bbd734`.
`index.json` records the SHA-256 digest and byte count of each captured source file
and of each fixture file in this directory.

The boundary covers the complete `the-crate-split-loops-*` group:

- source characters and literals:
  `the-crate-split-loops-source-characters.ts`,
  `the-crate-split-loops-source-literals.ts`
- `use` declarations and one-file scans:
  `the-crate-split-loops-use-declaration.ts`,
  `the-crate-split-loops-written-in-one-file.ts`,
  `the-crate-split-loops-written-in-one-file-the-names-and-paths.ts`
- module declarations,
  locations,
  manifests,
  module trees and path resolution:
  `the-crate-split-loops-module-declarations.ts`,
  `the-crate-split-loops-module-file-location.ts`,
  `the-crate-split-loops-crate-manifest.ts`,
  `the-crate-split-loops-module-tree.ts`,
  `the-crate-split-loops-path-resolution.ts`,
  `the-crate-split-loops-defining-file.ts`,
  `the-crate-split-loops-uses.ts`
- graph construction,
  strongly connected sets,
  loops and mutual pairs:
  `the-crate-split-loops-graph-sets.ts`,
  `the-crate-split-loops-graphs.ts`
- folders,
  cuts between folders,
  mutual folder pairs and reading steps:
  `the-crate-split-loops-folders.ts`,
  `the-crate-split-loops-folders-cut.ts`,
  `the-crate-split-loops-folder-pairs.ts`,
  `the-crate-split-loops-reading-shapes.ts`,
  `the-crate-split-loops-reading-steps.ts`,
  `the-crate-split-loops-reading.ts`
- printed lines and the command entry point:
  `the-crate-split-loops-printed.ts`,
  `the-crate-split-loops-from-the-tree.ts`
- controls:
  `the-crate-split-loops-from-the-tree.unit.test.ts`
- the dependencies the captured reading calls:
  `the-crate-split-rounds-left-lines.ts`,
  `source-tree-files.ts`,
  `the-crate-split-rounds-left-sources.ts`,
  `the-crate-split-rounds-left-placement-data.ts`,
  `the-crate-split-rounds-left-placements.ts`,
  `native-gate-arguments.ts`,
  `native-gate-main.ts`,
  `native-gate-error.ts`

The placement reader behind `readLoops` is wider than the loops group;
this corpus captures only the placement shapes the loops fixtures exercise:
planning rows keyed by module name,
optional group data under the target-folder spelling or the flat map spelling,
and no decided rows or moved-tree rows.

## What each capture file holds

- `cases/pure-inputs.json` and `cases/pure-results.json`:
  direct vectors for character readers,
  literal readers,
  `useTreeAt`,
  `scanOf`,
  `isTestGate`,
  `moduleNameOf`,
  `declarationsOf`,
  `crateRootsOf`,
  `libraryNameOf`,
  `joinNames`,
  `underSource`,
  `locate`,
  `moduleTreeOf`,
  graph construction,
  strongly connected sets,
  loops,
  loop membership,
  mutual pairs,
  folder ids,
  group map parsing,
  group lookup,
  uses between two folders,
  least-move cuts,
  and the sorted mutual pair records for the `CODE` and `ROW` endings.
- `cases/direct-resolution.json`:
  direct `reachedByPath`,
  `usesOfPath` and `definingFilesOf` outcomes covering module,
  item,
  outside,
  missing module,
  nothing,
  glob re-export,
  macro export,
  duplicate macro export,
  re-export cycle,
  private `use` alias and a context without a root file.
- `cases/direct-steps.json`:
  direct `readFolders`,
  `countUses`,
  `fileLoopsOf`,
  `folderGraphOf`,
  `folderLoopsOf` and `groupLoopsOf` outcomes.
- `trees/*.json`:
  disposable fixture trees with their manifest,
  lifted-libraries record,
  placements rows and source texts.
  `baseline`,
  `one-folder`,
  `cut`,
  `edge` and `group-shelf` are the inputs.
- `cases/readings/*.json`:
  full `readLoops` results and `linesOf` output for each fixture:
  `baseline` has one file loop,
  two folder loops and both `CODE` and `ROW` mutual pairs;
  `one-folder` has no loop and exits zero;
  `cut` exercises the cut over every use among a pair's files;
  `group-stands` exercises flat group data;
  `group-target` exercises `target_folders`/`stands_under` group data;
  `edge` exercises unfollowed reasons,
  test-only and unreached files,
  unplaced files,
  literals and comments holding path-like text,
  path attributes,
  glob and macro exports,
  re-export cycles and groups.
- `cases/printed-edge-cases.json`:
  constructed readings that exercise every printed diagnostic branch:
  unfollowed kinds,
  unreached names,
  unplaced names,
  group data absent,
  group data with loops and ungrouped folders,
  `CODE` for a file loop and for every file of one folder,
  `ROW` with zero,
  one and several moved files,
  and singular and plural use counts.
- `cases/cli.json`:
  the live TypeScript command on the baseline fixture,
  on the one-folder fixture,
  with `--json`,
  and on rejected command lines:
  unknown option,
  positional word,
  repeated `--repository`,
  missing value for `--repository`,
  missing value for `--json`,
  positional after `--`,
  and unknown option before `--repository`.

## Normalizations

- The capture replaces the disposable work base path with `<WORK_BASE>`
  and the repository root with `<ROOT>` in command stdout and stderr.
  The `--json` final line carries `<WORK_BASE>` because the option resolves its
  output path;
  the JSON text written to the file has no path.
- Nothing else is normalized.
  The pure inputs and readings contain no timings,
  host names,
  process identifiers,
  addresses or random values.
- The TypeScript `parseArgs` refusal sentence is kept verbatim in
  `cases/cli.json` as the live reference.
  The Rust command parses options with `clap`;
  its tests compare the exit status and the structured refusal kind or offending
  option rather than the Node and `clap` wording.

## Limitations and gaps

- The TypeScript generator is kept only in the run's scratch `keep/` folder
  and is not committed here.
- The loops reading calls placement and source-reading modules outside the
  loops group;
  only their simple fixture path is captured.
  Sidecar placement,
  decided rows,
  old-index splitting and lifted-library
  targets outside these fixtures are not covered by this corpus.
- `fewestFilesToMove` returning `found: false` was not reached by the captured
  inputs;
  all captured cuts return `found: true`.
- The TypeScript command is a script and the Rust port is library code;
  no release executable is added by this workspace.
- No real source tree,
  host service,
  network,
  container,
  installer or mutation campaign was touched.

## Reproduce

See `REPRODUCE.md`.
The capture ran twice into separate disposable directories and byte-compared
with no differences.
