# Split lifted crate names reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript modules;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `41063927c02320efe81bf309daab4bad328c72aa`.
`index.json` records each captured source file with its SHA-256 digest and byte count,
each fixture file with its digest and size,
the case names and the capture revision.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-lifted-libraries.ts`;
- `the-crate-split-rounds-left-names-of-a-lifted-package.ts`;
- `the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts`;
- `the-crate-split-rounds-left-allow-lists-of-the-lifted-packages.ts`.

The behavior also reaches these dependencies under `package/git-policy/cli/bin/`:

- `the-crate-split-rounds-left-reading.ts`;
- `the-crate-split-rounds-left-lines.ts`;
- `the-crate-split-rounds-left-data-shapes.ts`;
- `the-crate-split-rounds-left-sources.ts`.

The matching TypeScript test sources at the same revision are:

- `the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`;
- `the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`;
- `the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`;
- `the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`;
- `the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts`;
- `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`.

The corpus captures the public operations of the four primary modules:

- `liftedLibrariesReadingOf`,
  `liftedLibrariesIn` and `liftedLibrariesOf`;
- `libraryPackageFolderOf`,
  `libraryManifestPathOf`,
  `libraryCrateNameOf` and `cratePathOf`;
- `oneLibrarySentenceOf` and `everyLibrarySentenceOf`;
- `standingLiftedPackagesOf`.

## Fixture groups

- `bases/lifted-*`:
  fixture trees holding the plan's decision file in good and rejected shapes,
  including missing files,
  invalid JSON,
  arrays,
  primitives,
  object-valued members,
  duplicate keys,
  integer-like keys,
  directories in place of the file and an unreadable file.
- `bases/standing-*`:
  fixture trees holding a decision and package manifests,
  with standing,
  undeclared,
  missing and directory manifests.
- `cases/<case>/case.json`:
  the request and the normalized expected outcome.
  Success outcomes carry `ok` and `value`;
  rejections carry `ok`,
  `error.name` and `error.message`.
- `cases/<case>/files/`:
  overlay files written over the base tree before the operation runs.
- Sample Rust and Cargo inputs carry the `.fixture` suffix,
  which the test materializer strips into its disposable tree.

## Normalizations

- A disposable fixture root in a string is recorded as `<root>`.
- Operating-system error detail is recorded as `<os-error>`.
- The JSON parser detail after the lifted libraries path and `is not valid JSON: ` is recorded as `<json-error>`.
- Arrays keep the TypeScript order;
  object member order is not significant in compared outcomes.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported no difference.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The committed corpus and `index.json` are the durable oracle.
- Missing-file and other operating-system failures keep the stable sentence prefix;
  the operating system's own wording is replaced by `<os-error>`.
- A malformed JSON document keeps the stable prefix;
  the parser's own wording is replaced by `<json-error>`.
- The round-level TypeScript tests reach these modules through many other pending modules;
  their cases that exercise this boundary directly are covered here.
- The live repository's own decision file and packages are not copied into fixture trees.
