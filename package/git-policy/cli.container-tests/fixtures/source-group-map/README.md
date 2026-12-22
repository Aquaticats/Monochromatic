# Source group map reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript source-group-map modules;
the Rust port and its tests use this corpus as their durable oracle.

## Boundary and revision

The captured source revision is `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
`index.json` records the capture revision,
the source files,
the case counts,
and each fixture file's SHA-256 digest and byte count.

The primary sources under `package/git-policy/cli/bin/` are:

- `the-group-of-each-target-folder.ts`
  and its siblings:
  `the-group-of-each-target-folder-what-the-record-holds.ts`,
  `the-group-of-each-target-folder-reading-the-record.ts`,
  `the-group-of-each-target-folder-the-sentence-a-row-holds.ts`,
  `the-group-of-each-target-folder-reading-the-row-sources.ts`
  and `the-group-of-each-target-folder-checking-the-record.ts`;
- `the-layout-block-a-lifted-package-owes.ts`
  and `the-layout-blocks-of-the-repository-configuration.ts`;
- `native-folder-rule-line.ts`,
  `native-folder-rule-tree.ts`
  and `native-write-uses-links.ts`.

The behavior also reaches these dependencies under `package/git-policy/cli/bin/`:

- `native-link-answers.ts`;
- `a-jsonc-configuration-read-as-json.ts`;
- `source-tree-files.ts`;
- `the-crate-split-rounds-left-data-shapes.ts`;
- `the-crate-split-rounds-left-decided-rows.ts`;
- `the-crate-split-rounds-left-sources.ts`
  and `the-crate-split-rounds-left-reading.ts`.

The matching TypeScript tests are:

- `the-group-of-each-target-folder.unit.test.ts`;
- `the-layout-blocks-of-the-repository-configuration.unit.test.ts`;
- `native-write-uses-links.unit.test.ts`.

The corpus captures the exported readers,
checkers,
table writers,
branch outcomes and command-line outcomes.
The Rust tests also check the live repository's group record and linter configuration,
as the two TypeScript tests do.

## Fixture groups

- `pure-cases.json`:
  cases whose input and expected answer are pure values.
  Each case names an `operation`,
  an `input`
  and an `expected` outcome.
  Success outcomes carry `ok` and `value`;
  rejections carry `ok`,
  `error.name`,
  `error.message`
  and,
  for a group record refusal,
  the findings array.
- `trees/<topic>/<case>/`:
  a disposable fixture tree and its `case.json`.
  The topics are `group`,
  `layout`
  and `links`.
  Copies into a disposable directory drop the `.fixture` suffix from `*.rs.fixture`
  and `Cargo.toml.fixture` samples.
  Symbolic links named by `links` are created in the disposable copy.
- `trees/group`:
  the group record,
  lifts file,
  placement data,
  decided rows,
  refusal cases
  and the eleven planted faults of the group unit test.
- `trees/layout`:
  linter configuration and allow-list trees,
  the planted faults of the layout unit test,
  direct block-fault cases
  and list-standing cases.
- `trees/links`:
  folder-rule tree readings,
  direct answer cases,
  write-uses-links reports
  and command-line runs.
  Write and command-line cases record the whole resulting tree's files and links.

## Normalizations

- A disposable fixture root in a message is recorded as `<root>`.
- Operating system error detail is recorded as `<os-error>`.
- JSON parse error detail is recorded as `<json-parse-error>`.
- Object member order is not significant in compared outcomes;
  arrays keep the TypeScript order.
- A refusal sentence from the placement-data readers keeps its exact bytes.
- No timings,
  process identifiers,
  host names,
  addresses or machine identifiers appear.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported no difference between the two trees.

## Limitations and gaps

- The capture helper is not committed (`SCR`,
  `NMJ`).
  The committed corpus and `index.json` are the durable oracle.
- Missing-file and other operating system failures keep only the stable sentence prefix;
  the operating system's own wording is replaced by `<os-error>`.
- A malformed JSON document keeps the error class name and the stable prefix;
  the parser's own wording is replaced by `<json-parse-error>`.
- Live repository readings are not copied into fixture trees because the Rust port checks them
  where they stand;
  every mutating or fault case uses a disposable tree of its own.
- No source layout of a real package changed,
  no container ran
  and no network request was made.
