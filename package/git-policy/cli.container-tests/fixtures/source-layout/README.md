# Source layout reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript layout modules;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures capture the layout and placement helpers of issue 6360.
The captured source revision is `2d62fe86f14607f7458401a242d814985ab8f450`.
`index.json` records each captured case,
fixture file,
source file digest and byte count,
the case names and the capture revision.

The boundary covers these sources:

- `package/git-policy/cli/bin/native-source-layout.ts` and
  `package/git-policy/cli/bin/native-source-layout-the-manifest-paths.ts`.
- `package/git-policy/cli/bin/source-root-paths.ts`.
- `package/git-policy/cli/bin/source-tree-files.ts`.
- `package/git-policy/cli/bin/rust-source-file-of-module.ts`.
- `package/git-policy/cli/bin/the-layout-block-a-lifted-package-owes.ts` and
  `package/git-policy/cli/bin/the-layout-blocks-of-the-repository-configuration.ts`.
- `package/git-policy/cli/bin/a-jsonc-configuration-read-as-json.ts`,
  as the configuration block parser the layout block reader calls.
- `package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`,
  with the crate-split round modules that test calls to read the repair library's test files.
- The shared mutation scanner calls behind `rustSourceFileOfModule`,
  recorded in `index.json` as `sources`:
  `parseCargoTargets` and `scanTargetModules`.

## Fixture groups

- `bases/layout-crate` and `bases/layout-crate-empty-manifest`:
  a crate manifest,
  planning-shaped data and libraries file for `readSourceLayout`.
- `bases/module-*`:
  synthetic crates with one module,
  a moved module,
  a `#[path]` sidecar,
  two declarers,
  a missing name and an unlisted file.
- `bases/repository-configuration`:
  a copy of this repository's linter configuration,
  with the two allow lists of every covered package.
- `bases/layout-lists` and `bases/layout-lists-without-disposable-file-rule`:
  allow lists for the layout block cases.
- `bases/repair-*`:
  the repair library test's fixture trees under the level and one level up,
  with no program name and with the lifted package.
- `cases/<case>/case.json`:
  the request and the normalized expected outcome.
  Success outcomes keep the value the TypeScript returned.
  Rejections keep the TypeScript error name and normalized sentence.
- `cases/<case>/files/`:
  overlay files written over the chosen base before the case runs.
- `bases/**/*.rs.fixture` and `bases/**/Cargo.toml.fixture`:
  source and manifest samples whose bytes stay unchanged.
  A test strips `.fixture` while copying one into its disposable folder.

## Normalizations

- The disposable fixture root in a path or rejection sentence is recorded as `<root>`.
- Operating-system error text is recorded as `<os-error>`,
  because Node and Rust spell the same kernel error differently.
- A JSON parse error detail after
  `The configuration cannot be read as JSON with comments: ` is recorded as `<json-error>`.
  The not-an-array sentence is this project's own text and stays exact.
- Object keys are sorted in the recorded JSON.
  Arrays keep the order the TypeScript returned.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.
- Each case ran twice into separate disposable directories.
  The two generated trees were byte-identical by `diff -r`.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The corpus and `index.json` are the durable oracle.
- The configuration fixture copies the repository configuration at the captured revision.
  A later configuration edit is not captured until the corpus is recaptured.
- The repair live cases read the checkout at the captured revision.
  Their expected names and placements are recorded here and do not change with a later source move.
- The repair cases record the TypeScript `programPaths` field,
  which waits on the crate-split library use counter.
  The layout port compares the `names` and `testFiles` fields and leaves `programPaths` to that dependency.
- No source-folder mover ran.
  No checkout was modified.
  No host change,
  container run,
  benchmark or network access was performed.
