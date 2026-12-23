# Split lifted path claims reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript modules before the Rust port;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `dd1ed45fcae67083bfa38884487ccf4a7385bdee`,
which includes `d941dd868e8`.
The five primary TypeScript files under `package/git-policy/cli/bin/` were last
changed at `620864ef9052afb4ca69ff7abbe51b21b2e39c91`:

- `the-crate-split-rounds-left-the-path-a-lifted-file-stands-at-shapes-and-paths.ts`;
- `the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts`;
- `the-crate-split-rounds-left-the-paths-a-lift-owes.ts`;
- `the-crate-split-rounds-left-whether-a-library-has-left-the-library-readings.ts`;
- `the-crate-split-rounds-left-whether-a-library-has-left.ts`.

The corpus covers these public operations:

- `liftedLibraryReadingsOf`;
- `expectedFilesOf`;
- `pathsThePlacingGivesALibrary`;
- `pathsNoFileStandsAtOf`;
- `noExpectedFiles`;
- `libraryTargetPathOf`;
- `unplacedFilesSentenceOf`.

## Fixture groups

- `bases/<name>/`:
  shared fixture trees,
  stored with every file name suffixed `.fixture`.
  The materializer strips that suffix into a disposable folder.
  The suffix keeps ignored component names such as `target` and `meta.json` out of the corpus,
  and keeps sample Rust and manifest bytes unchanged by formatters.
- `cases/<name>/case.json`:
  the operation request and the normalized expected outcome.
  Success outcomes carry `ok` and `value`;
  rejections carry `ok`,
  `error.name`,
  `error.message`,
  and `code` or `path` when the TypeScript error carried one.
- `cases/<name>/files/`:
  overlay files written over the base tree before the operation runs,
  also stored with the `.fixture` suffix.
- `index.json`:
  the captured source revision and operations,
  the case names,
  and the SHA-256 digest and byte count of every committed fixture file except the living Markdown.
  The fixture index deliberately does not hash `README.md` or `REPRODUCE.md`.

## Cases covered

The reading cases cover:

- every library of the left-program crate reading lifted,
  a manifest written while a file still stands in the program crate,
  the test-folders file still standing,
  a missing manifest,
  a package holding no Rust source,
  a program file naming an undeclared library crate,
  one of three libraries lifted,
  a library no plan row names,
  the same tree read lifted once a row names it,
  placed files standing where their rows name them,
  one file written one folder over,
  a placed file and a still-standing copy counted apart,
  a planning row and a decided row that name no file,
  a sidecar test file lost or written elsewhere,
  a split-rule file lost,
  an unreadable shelf file,
  invalid shelf JSON,
  a shelf file holding no row for a target folder,
  a missing list of lifted libraries;

the lower-level path cases cover:

- expected files from rows,
  from given files,
  from `#[path]` sidecar declarations,
  from a folder index `mod` line,
  from package declarations,
  and when a shelf row is missing or the shelf file is unreadable;
- `libraryTargetPathOf` for grouped,
  lifted,
  crate-root,
  missing-shelf,
  planning-key,
  decided-key,
  deep-key and old-index-key rows;
- every branch of `unplacedFilesSentenceOf`,
  including the three-name limit and the ellipsis after four names;
- `pathsNoFileStandsAtOf` treating a directory as no file.

The rejected inputs cover:

- a missing placement data file;
- malformed placement data JSON;
- placement data holding no `after_the_reformat` object;
- a placement data path that is a directory;
- a missing program manifest;
- a program manifest path that is a directory.

## Normalizations

- The disposable fixture root in a string or path is recorded as `<root>`.
- An operating-system error detail is recorded as `<os-error>`.
- A JSON parser detail is recorded or compared as `<json-parse-error>`.
- Arrays keep the captured TypeScript order.
- Manifest fixtures are stored as `Cargo.toml.fixture`,
  Rust sources as `*.rs.fixture`,
  and every other tree sample with `.fixture` appended.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate disposable directories.
  `diff --recursive` reported no difference.

## Captured TypeScript test coverage

The matching TypeScript test sources under `package/git-policy/cli/bin/` at the same revision are:

- `the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`;
- `the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`;
- `the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`.

The reading and path cases above preserve those controls,
including the library whose files have left,
the manifest ahead of the move,
a missing manifest or source,
an undeclared program dependency,
the fifth-fact path faults,
the no-row controls and the sidecar and split-rule files.
This corpus adds direct lower-level controls and rejected inputs for the three
exports that the TypeScript unit suites reach only through the round lines.

## Existing sibling coverage

The merged tree already covers the shared inputs and helpers this group binds to:

- `split_placement_tree` covers placement data and tree facts;
- `split_file_placement` covers the file placing,
  target path and level;
- `split_lifted_crate_names` covers the lifted libraries list and package names;
- `split_placement_inputs` covers the reading context,
  source walk,
  file probes and shared constants;
- `split_rust_source_paths` covers source paths,
  declarations,
  target folder standings and the mover reading;
- `split_package_contents` covers the program packages,
  lifted package facts,
  source count and fall-short sentences;
- `split_library_source_rounds` covers the lifted libraries' own sources.

This corpus does not copy those fixtures or their covered cases.
It covers only the path claims,
expected files,
owed paths and combined lifted library readings of this group.

## Rust implementation and test files

The Rust implementation lives in these files under `src/`:

- `split_lifted_path_claims_error.rs`:
  `LiftPathClaimsError` and its conversion from the shared refusals;
- `split_lifted_path_claims_types.rs`:
  the public records and map aliases;
- `split_lifted_path_claims_conversions.rs`:
  conversions into the shared tree facts and declaration maps;
- `split_lifted_path_claims_shapes.rs`:
  `no_expected_files`,
  `library_target_path_of`,
  `unplaced_files_sentence_of` and `paths_no_file_stands_at_of`;
- `split_lifted_path_claims_sidecars.rs`:
  `hold_sidecar_of`;
- `split_lifted_path_claims_expected_files.rs`:
  `ExpectedFilesInput` and `expected_files_of`;
- `split_lifted_path_claims_owed.rs`:
  `PathsALiftOwesInput` and `paths_the_placing_gives_a_library`;
- `split_lifted_path_claims_manifest_names.rs`:
  `manifest_names_library` and `program_files_naming_of`;
- `split_lifted_path_claims_readings.rs`:
  `LiftedLibraryReadingsInput` and `lifted_library_readings_of`;
- `split_lifted_path_claims.rs`:
  the facade re-exporting the public surface.

The Rust tests live in `tests/split_lifted_path_claims_reference_corpus.rs` and its
`tests/split_lifted_path_claims_support/` modules.
