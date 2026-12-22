# Split file and library readings reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360.

This corpus freezes rounds three,
nine,
ten and eleven of the crate split before the Rust port.

## Boundary and revision

The capture ran at repository commit
`d2cc40ed30093e6bcac3a66870dc0ccec9da41ae`
with Node `v26.15.1`.

The assigned TypeScript files under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-file-readings.ts`
- `the-crate-split-rounds-left-library-and-folder-readings.ts`
- `the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`
- `the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`
- `the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`
- `the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`

`index.json` records the source revision,
the captured operations,
the case names,
the assigned and supporting TypeScript source digests,
and each fixture file's digest and size.
Living Markdown files are not hashed.

## Captured operations and cases

Every case lives under `cases/<case-name>/case.json`.
A case names a shared tree under `bases/<base-name>/`,
optional overlay files under `cases/<case-name>/files/`,
removed paths and directories made at materialization time.
The materializer copies the base into a disposable folder,
strips `.fixture` from every stored file name,
writes the overlay,
removes the named paths and creates the named directories.
It then runs one operation:

- `roundThree`:
  reads the program's file-loop allow list,
  every standing lifted package's file-loop allow list and the lifted library decision.
- `roundNine`:
  reads the program's folder-rule allow list,
  every standing lifted package's folder-rule allow list and the lifted library decision.
- `roundTen`:
  reads the program crate's sources and the test-folders library's lift.
- `roundEleven`:
  reads the program crate's sources and every library the plan lifts.

The captured cases cover:

- the named TypeScript controls of rounds three and nine over lifted packages:
  a tolerated file loop or folder finding in a package's own list,
  a standing package missing either list,
  empty program and package lists,
  a tree with no standing package,
  and every unusable lifted-library decision state.
- the named TypeScript controls of rounds ten and eleven:
  every library lifted,
  a manifest ahead of its move,
  the test-folders library still standing,
  a missing manifest,
  a package without source,
  a program file naming an undeclared library crate,
  one of three libraries lifted,
  a missing or malformed lifted-library decision,
  a library the placement data gives no row,
  the same tree with a row that names it,
  and a placed file one folder over.
- the manifest and package facts the lift reading prints:
  missing README and BUILD files,
  an unpinned sibling dependency,
  a manifest dependency on the program,
  a package file naming the program crate,
  a manifest that declares no package,
  and a program dependency naming a lifted library.
- the extra branches of rounds three and nine:
  program file-loop entries,
  several package lists with one missing,
  four package loops with the first-few ellipsis,
  and unreadable program allow lists by absence and by directory.
- the rejected inputs of rounds ten and eleven:
  missing or malformed placement data,
  and a missing program manifest.

## Relative position and existing coverage

The merged tree already covers the helpers this group reuses and binds to:

- `split_dependency_uses_library_and_folder_readings` covers
  `libraryManifestOf` and `namedInTree` under their Rust names
  `library_manifest_of` and `named_in_tree`.
- `split_lifted_path_claims` covers the lifted-library readings,
  expected files,
  owed paths,
  target paths,
  unplaced-file sentences
  and the TypeScript controls of the whether-a-library-has-left,
  no-file and lifted-file-path suites.
- `split_lifted_crate_names` covers the lifted library decision,
  standing package lists and the sentences rounds ten and eleven print.
- `split_library_source_rounds` covers the lifted package source reader.
- `split_file_placement`,
  `split_placement_tree` and `split_placement_inputs`
  cover placement data,
  placements,
  source walks and file probes.

This corpus adds the round outputs and rejection envelopes that those helper
groups did not freeze.

## Normalizations and limits

- A disposable fixture root in a string or path is recorded as `<root>`.
- Operating system error detail is recorded as `<os-error>`,
  while the Node error code and path remain.
- A JavaScript JSON parser detail is recorded as `<json-parse-error>`.
- Stored sample files carry the `.fixture` suffix
  so ignored component names and source extensions keep the corpus tracked
  in a fresh checkout.
- No timings,
  process identifiers,
  host names or machine addresses appear.
- The TypeScript capture generator stays in the run scratch and is not
  committed.
- The capture ran twice into separate output directories,
  and `diff --recursive` reported no difference.
- The Rust tests read only committed fixtures and never Node or this checkout.

## Reproduction

See `REPRODUCE.md`.
