# Source move index planning fixtures

## Boundary and revision

These fixtures capture the live TypeScript behavior of the source-folder move index group for issue 6360.
The captured source revision is the branch commit named in `source-move-indexes-cases.json`'s `captureRevision` field (`2d62fe86f14607f7458401a242d814985ab8f450`).

The boundary covers these sources under `package/git-policy/cli/bin/`:

- `native-source-folder-move-planning-the-indexes.ts`
- `native-source-folder-move-an-indexs-file-list.ts`
- `native-source-folder-move-the-index-of-one-target-folder.ts`
- `native-source-folder-move-the-indexes-of-a-split-folder.ts`
- `native-source-folder-move-the-crate-root-and-its-reexports.ts`
- `native-source-folder-move-the-crate-roots-text-of-a-move.ts`
- `native-source-folder-move-the-published-name-list.ts`
- `native-source-folder-move-the-reexports-of-the-old-indexes.ts`
- `native-source-folder-move-the-top-docs-of-a-shelf.ts`
- `native-source-folder-move-the-top-docs-of-the-indexes-a-move-replaced.ts`

The capture uses the live TypeScript modules' existing placement data and group record readers for the shared input shapes.

## What the corpus holds

`source-move-indexes-cases.json` holds one list of cases.
Each case names an `operation`,
an `input` and the `expected` outcome from the TypeScript function.

An outcome is `{ ok: true, value }` for an answer or `{ ok: false, error: { name, message } }` for a refusal.
The operations cover:

- index file list reading and rewriting,
  dependency order,
  entries and lines,
- shelf doc line breaking,
  level sentences and shelf index writing,
- crate root declarations and replacement,
  manifest text,
  relative include and path attributes,
- the crate root's text after a whole-folder move or a move of some files,
- published-name list rewriting and item row rewriting,
- re-exports of files leaving an index and re-exports of moved indexes,
- the page keeping replaced index top docs,
  including its missing-page refusal,
- one target folder's index,
  including the standing-index merge and its unsplit-line refusal,
- the indexes of a folder whose files leave it,
  including both split and standing merge branches and both refusal paths,
- planning every target folder's index,
  including the leaving delegation and the child-folder declaration merge.

## Normalizations

- The disposable fixture root in a rejection sentence is recorded as `<crate>`.
- The TypeScript sentinels `NO_OLD_TOP_DOCS_PAGE`,
  `NO_ROW_NAMED_A_RENAMED_MODULE` and `NO_INDEX_FOR_THIS_FOLDER` are recorded as those strings.
- TypeScript `Map` values returned by an operation are recorded as arrays of `[key, value]` entry pairs in insertion order.
- No timings,
  temporary paths,
  host names,
  addresses or machine identifiers appear.

## Limitations and gaps

- The capture script is not committed,
  as the port protocol forbids committing TypeScript generators.
- Input files are embedded in each case's `input.files` map and materialized into a disposable folder by the Rust tests.
  No standalone sample Rust source or manifest file is committed under this fixture folder,
  so no formatter can alter input bytes.
- The capture does not run the mover itself,
  touch a real checkout,
  or modify live source files.
- Only rejection paths that raise `SourceFolderMoveRefusalError` are captured;
  operating-system read failures are not treated as portable oracle messages.

## Reproduction

The capture ran twice into two separate output directories under the run scratch folder and the resulting JSON files were byte equal.

Run the committed corpus through the package test target:

```sh
# package/git-policy/cli.container-tests/fixtures/source-move-indexes/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test source_move_index_cases
```
