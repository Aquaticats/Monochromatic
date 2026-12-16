# The split-era scripts read the linter's rules

Unapproved and non-final:
the owner declares completion.
What this page reports was done and checked by round 852,
and what is open is named in its last section.

Round 852 of 2026-12-10/11 took `mise run //package/git-policy/cli:lint:oxlint` from `Found 2226 warnings and 1070 errors` to `Found 0 warnings and 0 errors`,
and left the package's behaviour as it was.
The gate that recorded the red run is `doc/the-gate-after-the-split-2026-12-10.md`.

## What the red run was made of

Measured on the round's base commit,
over `package/git-policy/cli/bin/`:

- 427 `tsdoc(require-tsdoc)`,
  171 `tsdoc(check-param-names)` and 2 `tsdoc(require-returns-check)`,
  all in the split-era scripts,
  which were written without the rule that every declaration carries a TSDoc block,
  local `const` included.
- 267 `no-restricted-syntax(no-nullish-union)`,
  in two shapes:
  local `const x: T | undefined = aLookup(...)` annotations the lookup had already decided,
  and object properties written `foo: T | undefined` where `foo?: T` is the shape this repository keeps.
- 76 `no-restricted-syntax(no-regex)`,
  and 30 `typescript(consistent-type-definitions)`.
- 25 `prefer-readonly-parameter-type(prefer-readonly-parameter-types)`,
  19 `no-restricted-syntax(no-sync)` and 19 `no-restricted-syntax(no-function-root-let)`.
- 9 `no-restricted-syntax(no-promise-catch)`,
  9 `eslint(no-useless-escape)`,
  6 `eslint(max-lines)`,
  4 `typescript(no-import-type-side-effects)`,
  and a handful of single findings.

The `no-unsafe-*` families the gate page guessed at from the log's first screens are 18 of the 1,070.

Six files stood over `eslint/max-lines`,
which counts code lines and skips blank lines and comments,
so the largest scripts had to be split before the rest of their findings could be read at a sane size:

- `native-source-folder-move.ts`:
  11,271 lines,
  about 6,600 of them code.
- `native-source-folder-placement.ts`:
  3,774 lines,
  about 2,020 code.
- `native-move-every-source-folder.ts`:
  1,184 lines,
  about 680 code.
- `the-group-of-each-target-folder.ts`:
  1,092 lines,
  about 610 code.
- `the-crate-split-rounds-left-placements.ts`:
  856 lines,
  about 450 code.
- `the-crate-split-rounds-left-sidecars-and-old-index-files.ts`:
  603 lines,
  about 350 code.

## What each module is now

Every split keeps the module's original file as its public surface,
holding the header doc and the re-exports,
and puts the code in siblings named `<the module>-<what it holds>.ts`,
as `native-one-index-per-target-folder-*` already was.
No two siblings import each other,
and each surface lists its siblings in dependency order.

- `native-source-folder-move.ts`:
  194 lines,
  and 58 siblings.
- `native-source-folder-placement.ts`,
  and 21 siblings.
- `native-move-every-source-folder.ts`,
  and 12 siblings.
- `the-group-of-each-target-folder.ts`,
  and 6 siblings.
- `the-crate-split-rounds-left-placements.ts`,
  and 9 siblings.
- `the-crate-split-rounds-left-sidecars-and-old-index-files.ts`,
  and one sibling.

`bin/` holds 539 TypeScript files after the round,
103 of them new.

## What the rules changed in the code

- Absence that travels out of a reader is a `unique symbol` sentinel rather than a nullish union:
  `NO_FILE_AT_THE_PATH` (`textOrNothing`),
  `NO_ALLOW_LINE_ANSWER` (the allow list's per-line reading),
  `NO_OLD_TOP_DOCS_PAGE` (the page of the indexes a move replaced),
  `NOT_A_TABLE` and `NOT_AN_ASSIGNMENT` (this package's `Cargo.toml` reading),
  and `NO_GIT_ANSWER` (`UndoAnswer.index`).
- `UndoLog` is a type and `undoLog()` its factory,
  its steps held by the closure,
  the returned object frozen,
  which is what `no-restricted-syntax/no-class` asks of a long-lived stateful object.
- `SourceFolderMoveRefusal` is `SourceFolderMoveRefusalError`,
  so `unicorn(custom-error-definition)` accepts it.
- The tree is read with `stat`,
  `node:fs/promises` and `pathKindOf` rather than `existsSync` and `statSync`,
  and a folder inside a folder is read from the crate's own source paths where a module path is what is being read.
- Regexes that stayed are the ones a scan cannot read as well,
  and each carries the rule's own justification:
  its `why`,
  its `input` and its `backtracking` argument.

## Two defects the round made and mended

Changing a reader's absence from `null` and `undefined` to a sentinel leaves every caller that still tests `=== null` or `!== undefined` silently wrong,
and `tsc` reports no error for the comparison.
Round 852 made that mistake twice:

- `theIndexOfOneTargetFolder` kept `standing === null` and split an index it should have retired,
  so a moved parent folder's index went to the splitting module,
  which refused its own `mod.rs` list line.
- `filesLeavingWith` kept `standing !== undefined` and threw a refusal whose message was empty on every file move that had such an index.

The movers' own suites found both,
which is what those suites are for,
and each is mended in its own commit.

## Verification

- `mise run //package/git-policy/cli:lint:oxlint`:
  `Found 0 warnings and 0 errors`,
  exit 0,
  and the task denies warnings,
  so the bar is zero of both.
- `mise run //package/git-policy/cli:lint:types`:
  exit 0.
- The suites of every module the round touched pass whole.
  Four are red,
  and each fails the same test with the same assertion as on the round's base commit,
  which the round proved by running untouched copies of the two files:
  - `bin/native-source-file-move.unit.test.ts`:
    `moves one file into a folder the tree did not hold, ...`,
    over `src/native/third_folder/uses/testing`.
  - `bin/native-move-every-source-folder.unit.test.ts`:
    `places every file of the two folders a real sweep refused, ...`,
    over `the source folder 'testing' is not in this crate`.
  - `bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`:
    `reads every test file the placement data places in the repair library`.
  - `bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`:
    three children naming `run_process` and `search_path_for_real_git`.

  The first two are round 851's.
  The last two read this repository's own planning data against the post-split tree,
  and are no regression of this round.

## What this leaves open

- The four red suites named above,
  which belong to round 851 and to the planning data those last two read.
- The movers' three suites carry one justified `no-await-in-loop` per fixture loop,
  and the repository's own `format:oxlint` reformatted them;
  the round that owns their functional fixes should read that formatting as its own.
