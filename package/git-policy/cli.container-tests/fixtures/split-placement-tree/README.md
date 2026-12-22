# Split placement tree reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript placement data and tree fact modules before the Rust port;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `66113721af6f77512e14ffd87a215a8da8c31e95`.
`index.json` records that revision,
the captured TypeScript source files with their byte counts and SHA-256 digests,
the case names and each fixture file's digest and size.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-placement-data.ts`;
- `the-crate-split-rounds-left-placements-the-trees-facts.ts`.

The supporting TypeScript sources are listed under `sources` in `index.json`.
They define the shared row guard,
decided row reader,
lifted libraries reader,
target folder standing map,
sidecar subjects,
standing modules,
`#[path]` declarations,
and mover reading that these two modules join.

The corpus covers these exports:

- `placementDataOf`;
- `placementTreeOf`;
- `filesOfEachFolderOf`.

The Rust port adds public exports for the same three operations and reuses the
existing `PlacementTree`,
`PlacementDataWithTheFacts`,
`WhereEachTargetFolderStands`,
`TheMoversReading`,
`CrateSources`,
`SourceFile`,
`PlacementRow` and error types of the merged crate split siblings.

## Existing sibling coverage

The merged tree already covers these parts:

- `split_placement_inputs` covers the shared data shapes,
  decided rows,
  source walks,
  path questions and the reading constants;
- `split_rust_source_paths` covers source path names,
  module chains,
  standing modules,
  declared files,
  sidecar subjects,
  test targets,
  target folder standings and the mover reading;
- `split_lifted_crate_names` covers the lifted and folded library lists;
- `split_placement_destinations` covers the placement destination rules,
  placement index,
  row lookup,
  reporting and placement fault checks,
  and preserves the placement rule cases of the one-level-up and moved-file
  TypeScript unit suites.

This corpus does not copy those fixtures or their covered cases.
It covers the three producer functions and their rejected inputs.

## Fixture groups

- `bases/full-facts/`:
  a complete fixture tree with placement rows,
  folder placement targets,
  lifted and folded libraries,
  a group record,
  decided rows,
  a program manifest with test targets,
  and nested Rust sources with `#[path]` declarations and index `mod` lines.
- `bases/minimal/`:
  a tree holding only valid empty placement data,
  so a case can add one file,
  directory or removal at a time.
- `cases/<case>/case.json`:
  pure value cases for `placementTreeOf` and `filesOfEachFolderOf`.
  The input holds the source paths,
  source texts,
  source root and test targets;
  the expected outcome records the tree facts,
  each folder's own files and each folder's files with every folder below it.
- `trees/<case>/case.json`:
  `placementDataOf` cases with a request naming the base,
  standing rows to query,
  and any removals,
  directories,
  unreadable files or links.
- `trees/<case>/files/`:
  overlay files written over the chosen base before the operation runs.
  Rust and Cargo sample inputs keep the `.fixture` suffix and are stripped in
  the disposable copy.

The tree cases cover all data file shape branches,
missing data and directories read as files,
invalid JSON,
non-object and array JSON values,
missing `after_the_reformat`,
missing or scalar placement maps,
tolerant placement and folder target rows,
decided row rejection and array top-level values,
bad group shelves and invalid group JSON,
invalid and empty lifted library lists,
missing source folders,
a source root that is a file,
and a decided path that is a file.

## Normalizations

- The disposable fixture root in a string or map key is recorded as `<root>`.
- Operating system error detail is recorded as `<os-error>`.
  Node error names,
  codes and paths are kept where Node supplies them.
- JSON parser detail is recorded as `<json-parse-error>`.
- Sets are written in sorted order,
  and map keys are sorted in the JSON text and compared as object members.
- File lists and declaration lists keep the TypeScript order.
- No timings,
  process identifiers,
  host names,
  addresses or machine identifiers appear.
- No living Markdown file is hashed into `index.json`.
- Each capture ran twice into separate disposable fixture roots.
  `diff -r` reported no difference between the two corpora.

## Limitations and gaps

- The capture generator is not committed (`SCR`,
  `NMJ`).
  The committed corpus and `index.json` are the durable oracle.
- Map insertion order is not recorded because the shared Rust placement data
  types use `BTreeMap`.
  Arrays keep the TypeScript order.
- Parser wording differs between V8 and the Rust JSON parser.
  Only that detail is replaced by `<json-parse-error>`.
- Operating system error wording differs between Node and Rust.
  Only that detail is replaced by `<os-error>`.
- The existing mover `read_every_decided_row` treats only `NotFound` as a
  missing decided folder while TypeScript also treats `NotADirectory` as
  missing.
  The Rust binding supplies the same empty decided reading the TypeScript mover
  sees for a decided path that is not a folder.
- Cases of the repair,
  version-bump and parallel library suites reach `placementDataOf` only as
  setup,
  and their assertions belong to the pending library use modules.
- The two-readers suite reads the host checkout and is not fixture portable;
  the direct Rust case over `full-facts` covers its data producer reach.
- No move,
  host change,
  container run or benchmark was performed.
