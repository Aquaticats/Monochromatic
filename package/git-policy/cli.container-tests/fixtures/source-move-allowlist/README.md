# Source-move allow-list reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript allow-list family before the Rust port;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures capture the allow-list family of issue 6360.
The captured source revision is `8beea230590c9e5d389db7ae72e403ca8d77de26`.
`index.json` records the source revision,
the captured source file names,
the case names and the digest and size of `cases.json`.

The boundary covers these sources:

- `package/git-policy/cli/bin/native-source-folder-move-the-allow-list-lines.ts`.
- The allow-list line branches in
  `native-source-folder-move-a-folder-named-in-the-allow-list.ts`,
  `native-source-folder-move-a-group-line-in-the-allow-list.ts`,
  `native-source-folder-move-a-link-in-the-allow-list.ts`,
  `native-source-folder-move-a-missing-link-in-the-allow-list.ts` and
  `native-source-folder-move-a-two-ended-line-in-the-allow-list.ts`.
- `native-source-folder-move-the-folders-a-line-names.ts`,
  `native-source-folder-move-the-proof-of-an-allow-list-line.ts`,
  `native-source-folder-move-a-use-that-proves-a-line.ts` and
  `native-source-folder-move-summary-missing-lines.ts`.
- `native-source-folder-move-planning-the-allow-list.ts`,
  `native-source-folder-move-reconciling-the-allow-list.ts` and
  `native-source-folder-move-the-allow-list-graph.ts`.

The supporting behavior those sources call is captured through the same
boundary:
`wordOf`, `withoutLevel`, `folderAfterTheMove`, `targetsOf`, `lastSegment`,
`modulePathOfFolder`, `productionTextOf`, `everyEntryUnder`, `isALink`,
`foldersUsed`, `usesFolder` and the `ReadonlyMap` and `ReadonlySet` inputs.

The boundary excludes the mover commands,
the filesystem write and commit steps,
the group record validation module and the source rewrite modules.
Their needed behavior enters as narrow typed input records.

## Fixture shape

`cases.json` holds `sourceCommit` and `cases`.
Each case holds `name`,
`request` and `expected`.
`expected` is either:

- `{ "ok": true, "value": ... }`,
  with the TypeScript return value converted as the normalizations below state;
- `{ "ok": false, "error": { "name": ..., "message": ... } }`,
  with the exact TypeScript error class name and sentence.

Cases name every line branch:
`uses`, `missing-link`,
`link` out of and into the moved folder,
`glob`, `names-group`, `summary-missing`, `group-file` and `unused-link`.
They include the missing-link branches,
both ends of a nested two-ended line,
the empty answer of a line with both ends on the moved folder,
and the refusal sentences of malformed and unreachable shapes.
They also cover the folder graph,
loop reachability,
link discovery,
use proofs,
reconciliation,
line counting and full `planAllowList` outcomes.

## Normalizations

- Input maps are encoded as ordered `[key, value]` pairs,
  so JavaScript `Map` insertion order is preserved.
- Input sets are encoded as JSON arrays in iteration order.
- Group-record keys are supplied in code-unit order,
  which is the order `readGroupRecord` gives the TypeScript maps.
- Output maps are converted to JSON objects with code-unit sorted keys,
  except the folder graph and reconciliation graph,
  whose maps are encoded as ordered entry arrays to keep iteration order.
- `sourceFoldersInside` returns a set,
  which the capture writes in code-unit order.
- The source sentinel of a line no branch answers is written as
  `{ "sentinel": "every reading of the line answered none" }`.
- Disposable fixture roots are removed after each case and appear in no output.
- No timings,
  host names,
  addresses,
  machine identifiers or random values appear.
- Each case ran twice in two separate output directories.
  The two `cases.json` files were byte-identical by `cmp`.

## Limitations and gaps

- The capture helper is not committed (`SCR` and `NMJ`).
  The corpus and `index.json` are the durable oracle.
- Filesystem error sentences are not captured as exact text,
  because Node and Rust report operating-system errors differently.
  The one missing-folder case records the empty answer that
  `sourceFoldersInside` returns for `ENOENT`.
- The group record is supplied in the shape `readGroupRecord` consumes,
  while the reader and its validation stay outside this group.
- No mover ran against a live checkout,
  and no live source under `package/git-policy/cli/src` changed.
  Every filesystem case uses a disposable synthetic folder.
- The corpus records `planAllowList` outcomes only,
  not the moves that would follow them.
