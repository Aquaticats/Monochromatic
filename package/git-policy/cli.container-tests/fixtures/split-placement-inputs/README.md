# Split placement input reference fixtures

Status:
unapproved and non-final.
Captured from the shared reader modules of the crate split;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `41063927c02320efe81bf309daab4bad328c72aa`.
`index.json` records that commit,
the six captured TypeScript files with their byte counts and SHA-256 digests,
the case counts and each fixture file's digest and size.

The assigned sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-data-shapes.ts`;
- `the-crate-split-rounds-left-decided-rows.ts`;
- `the-crate-split-rounds-left-groups-of-program-folders.ts`;
- `the-crate-split-rounds-left-reading.ts`;
- `the-crate-split-rounds-left-sources.ts`.

The source walk behind `the-crate-split-rounds-left-sources.ts` is:

- `source-tree-files.ts`.

The corpus captures these exported contracts:

- `isAnObject`,
  `memberOf` and `rowOf`,
  with the `PlacementRow` shape;
- `decidedRowsOf` over `layout-placement/decided`;
- `groupsOfProgramFolders` over the plan's `program_groups` map;
- every constant of `the-crate-split-rounds-left-reading.ts`
  and `SOURCE_FOLDER`;
- `guarded` for a reading,
  a thrown `Error` and a thrown non-Error value;
- `sourceRootOf`,
  `readText`,
  `exists`,
  `isDirectory`,
  `manifestStands` and `readCrateSources`,
  including their rejected inputs.

Existing Rust modules already port parts of this area:
`crate_loop_reading` and `crate_loop_placement_data` read crate sources and
decided rows for the loops command,
`crate_loop_json_order` owns the document-ordered JSON tree,
`source_placement_reading_the_source_tree` owns the `source_tree_files` walk,
`source_groups_group_record` owns the group-record error and object test,
and `source_placement` owns the typed `PlacementRow`.
The new Rust modules re-export the exact shared pieces and add only the
missing source functions and contracts.
The `source-group-map` and `source-placement` corpora already cover the
group record and placement cycle paths that call some of these helpers;
this corpus does not duplicate their fixtures.

## Fixture groups

- `pure-cases.json`:
  cases whose input and expected answer are pure values.
  Each case names an `operation`,
  an `input`
  and an `expected` envelope.
  Success outcomes carry `ok` and `value`;
  rejections carry `ok`,
  `error.name`,
  `error.message`,
  and an operating system `error.code` and `error.path` when Node supplies them.
- `trees/<case>/`:
  a disposable fixture tree and its `case.json`.
  Copies into a disposable directory drop the `.fixture` suffix from
  `*.rs.fixture`,
  `Cargo.toml.fixture` and `*.bin.fixture` samples;
  the suffix keeps the binary fixture out of the repository's ignored `*.bin` pattern.
  Symbolic links named by `links` are created in the disposable copy.
  Each operation under `operations` records its request and expected envelope.
- Cases with pure inputs cover every branch of the object guard,
  member lookup,
  row guard,
  program-folder group map and guarded reading.
- Tree cases cover source reads,
  path predicates,
  symlink handling in the source walk,
  missing and malformed decided row files,
  and rejection paths for missing files,
  directories read as files,
  invalid JSON and non-object JSON.

## Normalizations

- A disposable fixture root in a path or message is recorded as `<root>`.
- Operating system error detail is recorded as `<os-error>`,
  while the Node error code and path remain.
- A JSON parse error keeps the `SyntaxError` name
  and records `<json-parse-error>` for its message.
- The decided-rows map is compared sorted by key because Node readdir order
  is not stable.
- The program-folder group map keeps the TypeScript insertion order
  as an array of pairs.
- No timings,
  process identifiers,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported no difference between the two corpora.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The committed corpus and `index.json` are the durable oracle.
- A decided row file read failure keeps its Node error code and path,
  but the operating system's sentence is replaced by `<os-error>`.
- Duplicate JSON member names inside one object are not part of the capture,
  because the shared document-ordered JSON tree keeps both entries while
  `JSON.parse` keeps the last.
- Duplicate decided-row keys across two files are not captured,
  because Node readdir order decides which file is applied last;
  the Rust reader sorts file names.
- The Rust `guarded` function takes a synchronous closure that returns a typed
  result,
  while the TypeScript function awaits either a value or a promise.
- The captured source digests in `index.json` record the source revision only;
  the Rust tests read committed fixtures and never this checkout's TypeScript.
