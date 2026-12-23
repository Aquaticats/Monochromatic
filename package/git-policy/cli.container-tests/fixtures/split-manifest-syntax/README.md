# Manifest dependency syntax reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript implementation for issue 6360.
Open:
the Rust port and its planted-defect proof run under `src/split_manifest_syntax*`.

## Boundary and revision

The captured source revision is `41063927c02320efe81bf309daab4bad328c72aa`.
The capture covers the complete manifest grammar group:

- names,
  quotes,
  dotted paths and inline-table fields:
  `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-names.ts`
- dependency tables and section headers:
  `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-tables.ts`
- walked entries,
  line entries,
  `dependencyOn` and `packageOf`:
  `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-dependency-lines-the-dependency-entries.ts`
- `dependencyLinesIn` and the dependency entry record:
  `package/git-policy/cli/bin/the-crate-split-rounds-left-manifest-dependency-lines.ts`
- `packageNameOf` and `pathDependencyOf`:
  `package/git-policy/cli/bin/the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts`

## What each capture file holds

`cases.json` holds deterministic vectors under these members:

- `nameLength`,
  `namesOfPath`,
  `isQuoted`,
  `unquoted`:
  direct character and name cases,
  including malformed and incomplete quotes.
- `fieldsOfValue`:
  inline tables,
  nested tables,
  arrays,
  quoted separators,
  malformed pieces and comments.
- `sections`,
  `dependencyTables`:
  section headers,
  top-level tables,
  target tables,
  crate-owned tables,
  deeper tables,
  workspace tables and ignored tables.
- `crateOfLines`:
  bare,
  quoted,
  dotted,
  tight,
  commented,
  blank and malformed entry lines.
- `dependencyOns`:
  package prefix matching on entry lines and crate-owned headers,
  with missing matches.
- `entriesWalked`:
  walked shared and non-shared entries,
  including crate headers and fields below them.
- `packageOfs`:
  package field selection and first-package precedence on walked entries.
- `dependencyLines`:
  full error and rejection behavior of the dependency table walk,
  including incomplete inline tables,
  multiline entries,
  workspace lookups,
  duplicate entries,
  quoted names and cases taken from the TypeScript unit tests.
- `packageNames`:
  `[package]` name detection,
  ignored tables,
  malformed values and captured manifests.
- `pathDependencies`:
  crate-owned,
  dotted,
  quoted,
  renamed,
  workspace and malformed path dependency cases.

Every manifest input is stored as `manifests/<case-name>/Cargo.toml.fixture`
so its bytes survive formatting and checkout rules.
The `.fixture` suffix avoids ignored component names such as `target`.

## Captured TypeScript test cases

The fixtures keep the manifest inputs of these TypeScript cases:

- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts`:
  `round_five_manifest_own_name`,
  `round_five_manifest_renamed`,
  `round_five_manifest_workspace`,
  `round_five_manifest_dev`,
  `round_five_manifest_below`,
  `round_five_manifest_above`,
  `round_five_manifest_fuzz`,
  `round_five_manifest_absent`,
  `round_five_manifest_extern`,
  `round_five_manifest_alias`,
  `round_five_manifest_bare_use`,
  `round_five_manifest_renamed_file`,
  `round_five_manifest_spans_lines`,
  `round_five_manifest_shared_spans_lines`,
  and `round_five_manifest_closes_on_its_line`.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts`:
  the thirteen taken shapes,
  the three library shapes for `parallel-work-within-a-budget`,
  the commented shape,
  the deeper table shape,
  the workspace and metadata shape,
  the base manifest,
  a manifest with the library line,
  a manifest with a `bytes` line,
  and the manifest with binstall metadata removed.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-round-six-over-the-lifted-packages.unit.test.ts`
  and `package/git-policy/cli/bin/the-crate-split-rounds-left-round-two-over-the-lifted-packages.unit.test.ts`:
  the manifest with a declared package and the manifest declaring no package.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`:
  the program manifest and that manifest with a library dependency line.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`:
  the fixture program manifest with a test target and a version library dependency.

Round 5's absent-manifest case has no manifest text,
so its case captures empty text.
The absence check itself belongs to the outer source reading,
not to this grammar.

## Normalizations and limits

- No timestamps,
  host names,
  process identifiers or absolute paths were captured.
- Manifest inputs were extracted from the TypeScript test constants with the same text.
- A manifest is referenced by its fixture-relative path rather than an absolute path.
- Nothing else is normalized.
- The TypeScript functions are total readers:
  malformed lines,
  comments and incomplete inputs return empty or absent records,
  and those rejected shapes are captured.
- No Markdown file is hashed by these fixtures.

## Reproduce

See `REPRODUCE.md`.
The capture ran twice into fresh directories and byte-compared with no differences.
