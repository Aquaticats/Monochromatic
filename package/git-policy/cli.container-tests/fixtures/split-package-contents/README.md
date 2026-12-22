# Split package contents reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript modules for issue 6360.
The Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `86929d2c810ddc67e06ae1cf30f467a7d29a8f37`.
The two primary TypeScript files were last changed at
`620864ef9052afb4ca69ff7abbe51b21b2e39c91` and their bytes are unchanged at the capture revision.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-crate-split-rounds-left-what-a-lifted-package-holds.ts`;
- `the-crate-split-rounds-left-what-the-program-may-take.ts`.

The behavior also reaches these dependencies under `package/git-policy/cli/bin/`:

- `the-crate-split-rounds-left-code-scans.ts`;
- `the-crate-split-rounds-left-lines.ts`;
- `the-crate-split-rounds-left-manifest-dependency-lines.ts`;
- `the-crate-split-rounds-left-manifest-names.ts`;
- `the-crate-split-rounds-left-manifest-tables.ts`;
- `the-crate-split-rounds-left-names-of-a-lifted-package.ts`;
- `the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts`;
- `the-crate-split-rounds-left-reading.ts`;
- `the-crate-split-rounds-left-sources.ts`;
- `source-tree-files.ts`.

The corpus captures the public operations of both primary modules:

- `programPackagesIn`;
- `whatALiftedPackageHolds`;
- `packageSourceCountOf`;
- `whyThePackageFallsShort`.

It also captures the exported `README_FILE` and `BUILD_FILE` checks through the package facts
and the fall-short sentences.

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
  `error.name` and `error.message`.
- `cases/<name>/files/`:
  overlay files written over the base tree before the operation runs,
  also stored with the `.fixture` suffix.
- `index.json`:
  the captured source revision and operations,
  the case names,
  and the SHA-256 digest and byte count of every committed fixture file except the living Markdown.
  The fixture index deliberately does not hash `README.md`,
  `REPRODUCE.md` or the live TypeScript sources.

The cases cover:

- program packages with folded lists,
  missing package names,
  comments,
  CRLF,
  quoting,
  spaces,
  malformed headers and trailing comments;
- package facts for standing and absent manifests,
  missing page or task files,
  directories in place of those files,
  an absent package folder,
  comments and literals that name a crate,
  pinned and unpinned path dependencies,
  renamed dependencies,
  workspace dependencies,
  program dependencies in dependency tables,
  program paths in code,
  substring boundaries and an absent program crate path;
- package source counts for a missing folder,
  a file in place of a folder,
  a folder with no Rust source,
  nested Rust source,
  non-Rust files,
  a directory named like a Rust file and an unreadable folder rejection;
- every ordering and length branch of the fall-short sentences,
  including the three-name limit and the ellipsis after four names.

## Normalizations

- A disposable fixture root in a string is recorded as `<root>`.
- Operating-system error detail is recorded as `<os-error>`.
  Missing files,
  directories in place of files,
  malformed inputs and the unreadable folder rejection are captured.
- Arrays keep the captured TypeScript order.
- Manifest fixtures are stored as `Cargo.toml.fixture` and Rust sources as `*.rs.fixture`.
- Source text maps are passed in sorted path order.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported no difference.

## Captured TypeScript test coverage

The matching TypeScript test sources under `package/git-policy/cli/bin/` at the same revision are:

- `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`;
- `the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`;
- `the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`;
- `the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`;
- `the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`.

The read-from-the-tree controls whose behavior crosses this boundary are:

- `every one of the thirteen rounds reads done on the fixture with no fault planted`;
- `round 5 does not read done when a file the placing gives a lifted library names the program`;
- round 5 does not read done when a file the placing gives a lifted library
  names a library the order puts below its own;
- `round 10 does not read done when the test-folders library holds a file that declares no package`;
- `round 10 does not read done when the test-folders library holds no README.md beside its manifest`;
- round 11 does not read done when a library's manifest holds no path dependency pinned to one version
  for a crate its files name;
- `round 11 does not read done when a library's manifest depends on the program`;
- `round 11 does not read done when a file of a lifted package writes the program crate's name`.

The library-has-left controls whose behavior crosses this boundary are:

- `every library the plan lifts reads lifted in a tree where its files have left the program crate`;
- `round 13 reads done beside round 11 when every library has left the program crate`;
- `a library whose files have left with no manifest does not read lifted`;
- `a package that holds no source of its own does not read lifted`.

The no-row control and fifth-fact controls exercise the same package source count and package
facts on their own fixture trees:

- `a library the plan's data gives no file does not read lifted, and the line names the plan's data`;
- `the same tree reads lifted once a row of the plan's data names the library`;
- `every placed file standing at the path its row names reads lifted, and both lines read done`.

Round 13's controls that cross the comment,
literal and dependency-table boundary include:

- round 13 reads done when a lifted library's file names a crate only in a comment,
  and no line is named as one the library took;
- round 13 does not read done when a lifted library's file names sysinfo,
  no program file names it,
  and the manifest holds sysinfo,
  and the line names the crate the library took;
- round 13 reads done when a lifted library's file's code names path_bytes only
  and the manifest holds the bytes line,
  and no line is named as one the library took.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The committed corpus and `index.json` are the durable oracle.
- The unreadable-folder rejection keeps the stable error name and a normalized operating-system
  detail.
- The live repository's own manifests and package folders are not copied into fixture trees.
- Round-level TypeScript tests reach these modules through other pending modules;
  the boundary branches they exercise are covered directly here.
