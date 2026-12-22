# Split sidecar positions reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript sidecar,
old-index,
target-folder and round-seven readings before the Rust port;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `dd1ed45fcae67083bfa38884487ccf4a7385bdee`.
`index.json` records that revision,
the case names,
the base names,
and the byte count and SHA-256 digest of every committed data file.
No Markdown file is hashed.

The captured TypeScript files under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-sidecars-and-old-index-files.ts`;
- `the-crate-split-rounds-left-sidecars-and-old-index-files-the-folders-the-rows-name.ts`;
- `the-crate-split-rounds-left-round-seven.ts`;
- `the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts`;
- `the-crate-split-rounds-left-round-seven-reads-the-whole-path-from-the-group-file.unit.test.ts`.

The corpus stores two fixture trees as bases under `bases/`:
`whole-path`,
matching the fixture tree of the whole-path unit test,
and `one-level-up`,
matching the fixture tree of the one-level-up unit test.
Each case under `cases/` names its base,
its overlay files under `files/`,
its removals,
and its expected outcome.
Stored files carry a `.fixture` suffix,
which the Rust materializer strips in a disposable folder.

The boundary excludes the placement destination rules and placement tree facts,
which are covered under `fixtures/split-placement-destinations`,
`fixtures/split-placement-tree`,
`fixtures/split-file-placement`,
`fixtures/split-rust-source-paths`,
`fixtures/split-placement-inputs`,
and `fixtures/split-library-source-rounds`.

## Existing sibling coverage

The merged tree already covers these assigned TypeScript cases:

- `split_file_placement_cases` covers the first seven cases of
  `the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts`:
  the decided row under the level,
  the one-target folder under the level,
  the split rule one level up,
  the sidecar following a subject one level up,
  the moved file at the whole path of its row,
  the file under the level,
  and the path standing twice refused by name.
- `split_placement_tree_reference_corpus` covers the placement tree producer,
  folder file lists and placement data reader these readings stand on.

This corpus adds the eighth one-level-up case
(`round 7 reads not done on a tree where one path stands twice, and names that path`),
all eight cases of
`the-crate-split-rounds-left-round-seven-reads-the-whole-path-from-the-group-file.unit.test.ts`,
and direct sidecar,
old-index,
target-folder and rejection controls.

## Cases

The whole-path TypeScript cases map to these fixture cases:

- a program file under its shelf,
  under another shelf and directly under `src`:
  `whole-path-baseline`,
  `whole-path-program-file-another-shelf`,
  `whole-path-program-file-directly-under-src`;
- a lifted library's file with and without its spelled folder:
  `whole-path-baseline`,
  `whole-path-lifted-library-without-spelled-folder`;
- a folded library's folder under its shelf and under its own name:
  `whole-path-baseline`,
  `whole-path-folded-library-under-its-name`;
- a target folder the group file holds no row for:
  `whole-path-unheld-folder`;
- a missing or invalid group file:
  `whole-path-group-file-missing`,
  `whole-path-group-file-broken`;
- a test target root at its old path:
  `whole-path-baseline`,
  `whole-path-test-target-at-its-old-place`;
- an untouched tree and one file moved back:
  `whole-path-baseline`,
  `whole-path-one-file-moved-back`;
- a crate root row under the level:
  `whole-path-root-file-under-the-level`.

The round-seven and direct sidecar,
old-index and target-folder controls are:

- `one-level-up-round-seven-twice`;
- `leftovers-stale-old-index-left-behind`;
- `leftovers-old-index-in-shelf-parent`;
- `leftovers-sidecar-without-subject`;
- `leftovers-sidecar-follows-old-index-in-target-folder`;
- `leftovers-sidecar-follows-old-index-left-behind-folder`;
- `leftovers-sidecar-follows-test-target-root`;
- `leftovers-sidecar-subject-unplaced`;
- `leftovers-sidecar-chain-without-subject`;
- `leftovers-sidecar-chain-circle`;
- `leftovers-sidecar-chain-too-long`;
- `leftovers-sidecar-chain-too-long-to-a-placed-subject`;
- `target-folders-folder-targets-and-malformed`.

Each case records the round-seven reading,
the sidecar leftover reading and/or the leftover target folder set its
`operations` list names.
The target folder case adds a folder named only by a source folder target,
a missing shelf row,
a target with no slash,
a leading slash and an empty folder name.

## Normalizations

- The disposable fixture root is written as `<root>`.
- The JSON parser detail after `is not valid JSON: ` is written as
  `<json-parse-error>`.
- The operating system detail after `could not be read: ` is written as
  `<os-error>`.
- Set values are written as sorted string arrays.
- Object keys are sorted in the stored JSON text.
- Other arrays keep the TypeScript order.
- Absent optional fields are omitted rather than written as null.
- Every non-empty fixture file ends with one LF byte.
- No Markdown file is hashed,
  and no timings,
  temporary paths,
  host names or machine identifiers appear.

## Limitations and gaps

- The capture script imported the live TypeScript modules over disposable
  trees,
  ran twice into two output folders,
  and `diff -r` reported no difference.
- The capture generator is not committed;
  the committed JSON is the durable oracle.
- Native Windows separators are out of scope.
- The corpus does not duplicate the seven one-level-up placement cases already
  frozen under `fixtures/split-file-placement`.
- The corpus uses sterile fixture trees only and runs no Git,
  container,
  service or network action.

## Rust implementation and test files

The Rust implementation lives in these files under `src/`:

- `split_sidecar_positions_target_folders.rs`:
  the target folder path set the sidecar and old-index checks compare.
- `split_sidecar_positions_leftovers.rs`:
  `LeftoversReading`,
  the sidecar placement and chain rules,
  and `leftovers_read`.
- `split_sidecar_positions_tree_sources.rs`:
  the typed conversion from the shared source walk to the tree source
  record.
- `split_sidecar_positions_round_seven_error.rs`:
  `RoundSevenError` and its wrapped refusals.
- `split_sidecar_positions_round_seven.rs`:
  `round_seven` and its real-input reading over the placement tree and
  placement modules.
- `split_sidecar_positions.rs`:
  the public facade re-exporting these exports and the shared reading types.

The Rust tests live in `tests/split_sidecar_positions_cases.rs`
and its support folder `tests/split_sidecar_positions_support/`:
`split_sidecar_positions_fixture_tree.rs`,
`split_sidecar_positions_envelopes.rs`,
`split_sidecar_positions_leftovers_operation.rs`,
`split_sidecar_positions_outcomes.rs` and
`split_sidecar_positions_index.rs`.
