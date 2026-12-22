# Split dependency uses reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript manifest-use,
lifted-crate,
manifest-path and tree-name modules.
Open:
the Rust test binding and the planted-defect proof.

## Boundary and revision

The captured source revision is `dd1ed45fcae67083bfa38884487ccf4a7385bdee`.
`index.json` records each captured TypeScript source with its SHA-256 digest and byte count,
each case and base fixture file with its digest and size,
the case names and the capture revision.

The assigned sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-library-manifest-uses.ts`
- `the-crate-split-rounds-left-the-crates-the-lifted-packages-hold.ts`
- `the-crate-split-rounds-left-library-and-folder-readings.ts`

The supporting TypeScript modules those sources call are recorded under `sources` in `index.json`.
The matching TypeScript test sources at the same revision are:

- `the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`
- `the-version-bump-library-names-no-program-file.unit.test.ts`
- `the-repair-librarys-test-files-name-no-program-file.unit.test.ts`

## Operations in the corpus

The corpus captures the assigned public functions:

- `libraryManifestOf`:
  the manifest path of one lifted library under a root,
  with Node path-join normalization.
- `namedInTree`:
  a path relative to a root with forward slashes.
- `libraryManifestUsesOf`:
  every forbidden dependency entry of each standing lifted library's manifest,
  in library and manifest-line order,
  with its use,
  manifest path,
  table,
  key and package.
- `liftedCratesOf`:
  one crate record per lifted library,
  with its module chains and declared items,
  and the module chain of each source file by absolute path.

## Fixture groups

- `cases/<case>.json`:
  one request and its expected TypeScript envelope.
  A case derived from a named TypeScript `it` carries the source test path and name in `sourceTest`.
- `bases/`:
  materialized fixture trees.
  Stored sample Rust and manifest files end in `.fixture`,
  and the test materializer strips that suffix from each copied file or folder name.
- `index.json`:
  the capture revision,
  captured TypeScript source digests,
  and case and base fixture digests.
  Living Markdown files are left out of the index.

Cases cover:
missing and unreadable manifests,
manifests without `[package]`,
a directory at the manifest path,
dependency entries naming the program,
a folded crate,
the library's own package,
a library above or below in the order,
an unknown crate,
a crate name with only the program prefix,
`workspace = true` shared entries,
inline tables spanning lines,
inline tables closing on their line,
multiple dependency tables and libraries,
a missing library skipped in lift order,
and the rejection path for an unreadable standing manifest.

Lifted-crate cases cover:
one library with nested modules and a sidecar,
non-Rust files inside a package source folder,
comments and literals holding item text,
two lifted libraries,
an absent lifted package,
a tree with no lift decision,
and the lifted fixture scenarios of the version-bump and repair library tests.

## TypeScript test cases covered

- `the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
  each of its 15 cases has a captured `libraryManifestUsesOf` case with `sourceTest`.
  The cases named `manifest-use-extern-alias`,
  `manifest-use-use-alias`,
  `manifest-use-bare-use` and `manifest-use-renamed-file` reuse the manifest bases
  that share their manifest bytes.
- `the-version-bump-library-names-no-program-file.unit.test.ts`:
  the six sterile fixture cases that reach `liftedCratesOf` have captured cases with `sourceTest`.
  The first three tests read the live checkout and are not captured here;
  `fixtures/split-library-code-uses` already covers their counted-path outputs.
- `the-repair-librarys-test-files-name-no-program-file.unit.test.ts`:
  the six sterile fixture cases that reach `liftedCratesOf` have captured cases with `sourceTest`.
  The first three tests read the live checkout and are not captured here;
  `fixtures/split-library-code-uses` already covers their counted-path outputs.

No dedicated TypeScript unit test calls `namedInTree` directly.
`libraryManifestOf` is exercised through round thirteen and the manifest-use cases.

## Normalizations

- The disposable fixture root in a path or output map key is recorded as `<root>`.
- An operating system read error detail is recorded as `<os-error>`,
  while the error name,
  code and root-normalized path remain.
- Set-valued crate fields (`chains`,
  `items`,
  `programRoots`) are recorded sorted,
  because they are unordered sets.
- The crate map and `chainsOfFiles` map are recorded as key-sorted pair arrays,
  because the public Rust maps are ordered maps.
- No timing,
  temporary folder name or machine identifier is recorded.
