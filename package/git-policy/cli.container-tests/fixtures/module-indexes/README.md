# Module index split fixtures

## Boundary and revision

These fixtures capture the pure TypeScript behavior of splitting one old Rust folder index into one index per target folder for issue 6360.
The captured source revision is `ce365d5d720bc7de3d96568c809fa2a108bbd734`.

The boundary covers these sources under `package/git-policy/cli/bin/`:

- `native-one-index-per-target-folder.ts`
- `native-one-index-per-target-folder-parts.ts`
- `native-one-index-per-target-folder-reading-an-old-index.ts`
- `native-one-index-per-target-folder-reading-the-body.ts`
- `native-one-index-per-target-folder-reading-the-lines.ts`
- `native-one-index-per-target-folder-reading-the-lines-identifiers-and-spaces.ts`
- `native-one-index-per-target-folder-reading-the-reexports.ts`
- `native-one-index-per-target-folder-carrying-the-lines.ts`
- `native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts`
- `native-one-index-per-target-folder-carrying-the-lines-of-the-list.ts`
- `native-one-index-per-target-folder-carrying-the-lines-saying-why-a-line-is-refused.ts`
- `native-one-index-per-target-folder-renaming-a-carried-line.ts`
- `native-one-index-per-target-folder-writing-each-index.ts`

## What the corpus holds

`one-index-per-target-folder-cases.json` holds one list of cases.
Each case names an `operation`, an `input` and the `expected` answer from the TypeScript function.

The cases cover:

- the whole split answer from `oneIndexPerTargetFolder`,
  including accepted splits, reported target folders and every refused-line reason,
- the retired top doc from `theTopDocWithoutTheList`,
- parsing with `parseOldIndex` and `readBody`,
- the line readers and predicates,
- the re-export name reader and re-exported item reader,
- the renamers for `mod` lines, `#[path]` values, `use` items, list entries and fences,
- the carried body and list items,
- the refusal sentences and their line ordering.

The corpus also records the four marker and fence constants.

## Normalizations

None.
Every input is pure text and maps.
Each input index was written to and read back from a disposable file under the run scratch directory before the TypeScript functions saw it.
No timings, temporary paths, host names, addresses or machine identifiers appear.

## Limitations and gaps

- The module writes no file, so no file-writing behavior is captured.
- Folder names in the corpus are ASCII,
  because JavaScript string sorting and byte sorting agree there and the Rust port matches ASCII ordering.
- Calls that need a caller-owned parsed object directly, such as a bare `writeEachIndex` call,
  are captured through the top-level operation that builds those parts.
- No source was moved and no live repository state was read or changed.

## Reproduction

See `REPRODUCE.md` for the verification command.
The capture ran twice over the same cases into two disposable directories and the two output files were byte equal.
