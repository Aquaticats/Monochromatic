# The folder mover splits an index into one index for each target folder

Unapproved and non-final.
The owner declares completion.
Round of 2026-12-08,
branch `feat/git-policy-cli-the-folder-mover-splits-an-index-so-a-folder-of-several-targets-moves-whole-in-one-move`,
made from `main` at `486d75fa38ca75626d51123b1028853a2a9b3055`,
with `origin/main` at `3ebca85667` merged at `0fef960188`,
and `origin/main` at `59ee32d372` merged at `d4e325b2db`;
every commit after that merge changed this page alone.

The round's own commits,
each with `git log --format=%cI`:

- `beab4ce99b` (2026-12-08T09:09:00-05:00):
  the mover splits an index into one index for each target folder,
  writes each,
  merges into an index that already stands,
  removes the old one,
  rewrites a path through the old re-exports,
  and refuses only what the module cannot split,
  with both controls' files.
- `5408a592d5` (2026-12-08T09:15:20-05:00):
  the pages and the header docs,
  the page the replaced top docs are kept on,
  and the move that appends to it.
- `39efd58c8e` (2026-12-08T09:18:57-05:00):
  the list entries are read without a regular expression,
  and the reads a standing index needs are one `Promise.all`.
- `f57a3a8069` (2026-12-08T09:24:04-05:00):
  the `missing-link` line the allow list writes is rewritten at either end,
  which a real run met.
- `0fef960188` (2026-12-08T09:36:09-05:00):
  `origin/main` at `3ebca85667` merged;
  no conflict.
- `fc737dcaba` (2026-12-08T09:38:41-05:00):
  the two pages take the semantic line breaks the repository's linter reads.

Every log this page names is a file of the round's kept folder,
`/home/user/temp/agent/git-policy-cli-the-folder-mover-splits-an-index-so-a-folder-of-several-targets-moves-whole-in-one-move-scratch/keep/`,
under the name given beside the claim.

## 1. The state confirmed, and this brief's numbers corrected

Read on `486d75fa38`,
the tip of `origin/main` when the round fetched:

- The two refusal sentences stood at `bin/native-source-folder-placement.ts:1356` and
  `bin/native-source-folder-move.ts:746`,
  the command's own words at `bin/native-move-source-folder.ts:20`,
  and the control
  that asserted today's words at `bin/native-source-folder-move.unit.test.ts:1535`.
  The brief's lines (734,
  506,
  20, 1428) were measured before the level `native/` left the crate's sources,
  so every line was found by its text.
- `planIndexes` stood at `bin/native-source-folder-move.ts:2837` with the doc the brief quotes.
- The module `bin/native-one-index-per-target-folder.ts` (141 lines) stands on `main` with its seven part files,
  its unit test and its page `doc/the-index-a-split-writes.md`.
  It answers one index for each target folder that receives material,
  every line it cannot split with one of three reasons,
  every target folder it reports,
  and the old top doc's paragraph and note,
  and it reads nothing.
- `bin/native-source-layout.ts` reads the program crate's name and the source root from the data and `Cargo.toml`:
  on this tree `programCrate` is `cli` and `sourceFolder` is the empty text.
  This round types neither.
- The linter's rule "Index files hold only the index" is `package/linter/monochromatic-lint/README.md:1510` to `:1535`.
- The decision the brief's note adds stands at `doc/planning/cli-git-source-layout-target-tree.md:7649`.

The old index files the brief counts were recounted,
each folder read alone as the mover reads it
(`index-fates.ts` of the round's;
its answer is `index-fates-after-change.json`,
made at `9ad0a0e` of the branch before the mend of `f57a3a8069`):

- 80 folders of `src/` hold an index file;
- 25 were refused by the several-target sentence at that moment:
  15 split cleanly into 99 new indexes with no finding
  (`candidate` 2,
  `command` 5,
  `config` 2,
  `conflict` 4,
  `foundation` 19,
  `index` 3,
  `landing` 12,
  `lfs` 2,
  `merge` 4,
  `process` 5,
  `repair` 2,
  `service` 14,
  `shadow` 2,
  `transaction` 7,
  `worktree` 16),
  and 10 stay refused for a line of their own index (`commit`,
  `dependent_version`,
  `health`,
  `invocation`,
  `lock`,
  `push`,
  `repo_read`,
  `subvolume`,
  `testing`,
  `worktree_copying`),
  which is the module's own list;
- 17 are refused by the sentence for a folder the data gives no target,
  which stays as it is;
- 38 go to one target folder and are placed as they were.

So the brief's 24 is 25 here,
and the module's page's 24 of 79 is 25 of 80:
placement rows merged after those measurements moved four folders from "no target" to "several targets".
The recount's command:

```sh
node <scratch>/index-fates.ts <worktree>/package/git-policy/cli --json <scratch>/keep/index-fates-after-change.json
```

## 2. The placement

`bin/native-source-folder-placement.ts`:

- `PlacementAnswer` gains `splitIndexes` (each with the old index's path,
  the target folder,
  the new index's path,
  the segments a `crate::` path names the folder by,
  the module's whole text,
  the lines it carries,
  the names it re-exports and the old top doc's paragraph and note),
  `removedIndexes`,
  and `reportedTargetFolders`.
- A folder the data gives one target keeps today's placement of its `mod.rs`.
  A folder whose own rows name several is handed to `oneIndexPerTargetFolder`,
  with the placement of every module the index looks up keyed by the name the index gives it:
  a module's own name,
  and a `#[path]` declaration's declared name mapped to the file it names.
- Each new index's first line is the target folder's `what_it_holds` from the group file,
  handed in as one `//!` line,
  so the module invents no sentence and a folder no row holds a sentence for refuses the folder by name.
- A line the module cannot split refuses the folder,
  one `RefusedFile` per finding,
  in the module's own words.
- `placeSourceFiles` places the folder's files in two passes,
  so an index that sorts before the files it declares reads all of their placements,
  and the answer's order stays the walk's.
- `placeOne` keeps an index branch for the chain a sidecar walks to its subject,
  and `indexTargetOf` answers the one target of the data's `folder_placement` row or the folder's one row target,
  with `found`,
  `crate`,
  `folder` and `fromTheRow` as named fields rather than a union.

## 3. The move

`bin/native-source-folder-move.ts`:

- `WritePlan` gains `removed` and `oldTopDocs`,
  and the second copy of the several-target refusal is gone.
- `planIndexes` writes the module's own text where the target folder holds no index.
  Where one already stands it keeps its own top doc,
  its own `mod` lines and its own entries,
  gains the carried ones after them,
  and its list is rewritten to the dependency order of every file the folder holds after the move,
  each entry keeping its own lines or taking the target tree block's sentence (`indexWithEntries`,
  `docEntriesOf`,
  `entryNameIn`,
  `isAnIndentedDocLine`,
  `entryLine`).
- `applyPlan` unlinks each removed path after recording its text for the undo,
  and answers `ENOENT` with try/catch;
  `everyWrittenPath`,
  `stageEveryPath` and `formatRewrittenRust` name the removed path and every `.rs` text,
  so the deletion is staged with the writes and a written index is formatted.
- `planOldTopDocs` appends the old `What:`/`Why:` paragraph to
  `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md`,
  under the old index's path and the commit's own message,
  in the same commit as the move,
  and refuses the move when that page is not there.
- `allowLine` now rewrites a `missing-link` line in the shape the folder rule writes (see "What a real run met" below).

## 4. The paths that named an item through the old index's re-exports

`rewriteText` gains `reexports`,
applied with the other path rewrites,
and `planMove` builds one rewrite per name each split index answered:
`<old folder>::<name>` becomes `<target folder's segments>::<name>`.
The fixture carries `use crate::split_folder::the_split_window;` to `use crate::target_two::the_split_window;`,
which is the shape `src/service/mod.rs:890` writes with its alias.

## 5. The refusals

The several-target sentence and its second copy are gone (`git grep` finds neither).
What stays,
printed by a dry run and a real move as every other refusal is,
is the module's own list:
the folder,
the index,
the line's number,
the line's text and one of three reasons.
The sentence for a folder the data gives no target at all is unchanged.
The dry run of `repair` at
`f57a3a8069` prints `placements: 65 placed, 0 refused` (`dry-run-of-repair-at-f57a3a8069.log`),
and the dry run of `index` prints `56 placed, 0 refused` with three indexes and `removed src/index/mod.rs`
(`dry-run-of-index-at-f57a3a8069.log`).

## 6. The controls

All but one stand in `bin/native-source-folder-move.unit.test.ts`,
in the fixture crate `makeFixture` builds,
each in its own temporary folder;
the placement's own control stands in `bin/native-source-folder-placement.unit.test.ts`.
Each red log was made by taking the guarded code out for one run and putting it back:

- `moves a folder whose index goes to several target folders whole, writing each target folder its index and removing the
  old one` (the control that asserted today's refusal,
  rewritten):
  red in `red-1-the-split-is-not-there.log`,
  green in `green-controls-after-the-missing-link-mend.log`.
- `keeps the index a target folder already holds, its own 'mod' lines and its own list, and gains the carried ones`:
  red in `red-2-the-carried-lines-are-not-merged-into-a-standing-index.log`.
- `carries a 'mod' line with its visibility, its '#[cfg(test)]', its '#[path]' and its doc lines, renamed, and its path
  follows the file`:
  red in `red-1-the-split-is-not-there.log`.
- `carries a 'use' item with an alias, renames the module it names and keeps the alias`:
  red in `red-1-the-split-is-not-there.log`.
- `rewrites a path that names an item the old index re-exported to the folder that now carries the re-export`:
  red in `red-3-a-path-through-the-old-indexs-re-exports-is-not-rewritten.log`.
- `refuses an index the splitting module cannot split, naming the line and its reason, and writes nothing`:
  red in `red-4-a-line-the-module-cannot-split-does-not-refuse-the-folder.log`.
- `answers a dry run of such a folder with each target folder and the lines its index carries, and writes nothing`:
  red in `red-1-the-split-is-not-there.log`.
- `rewrites a 'missing-link' line at either end of a folder that goes to several target folders`:
  red in `red-5-a-missing-link-line-at-either-end-is-not-rewritten.log`.
- `answers one index for each target folder a folder's declared modules go to, and names the old index as removed`
  (placement file):
  red in `red-1-the-split-is-not-there.log`.

The green run `green-controls-after-the-missing-link-mend.log` ends `exit 0` with one `[PASS]` line naming every control of
the suite and no `[FAIL]` line;
`test-unit-two-files-at-0fef960188.log` is the same at the merged tip and prints two `[PASS]` lines,
one per file.

## 7. The proof on a real folder, and what it found

`index` (57 files,
29 `mod` lines,
3 target folders,
no finding,
no crossing `mod` line,
and no allow-list line of a shape the tool cannot rewrite) is the folder the round proved the move on.
The keep log is `proof-index-move-and-put-back-at-f57a3a8069.log`,
whose first line is `git rev-parse HEAD: f57a3a8069896...`;
the run is `proof-index-move-and-put-back-at-f57a3a8069.log` with `rented-source-guard-at-0fef960188.log` beside it.

- The dry run printed `56 placed, 0 refused`,
  three indexes (`the_background_commit_helper/landing_commits`,
  `reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git`,
  `reading_what_git_saved_on_disk/settings_that_decide_how_the_index_is_read`) and `removed src/index/mod.rs`
  (`dry-run-of-index-at-f57a3a8069.log`).
- The real move wrote the folder:
  154 paths written,
  three indexes written,
  the old `mod.rs` removed,
  every path recorded
  for the undo.
  The check command then ran on the moved tree on the rented machine `hw-r1`:
  the machine's own line names the 154 changed sources it unpacked,
  and `cargo check --locked --offline --all-targets` there failed with 13 errors,
  all `error[E0624]: associated constant NONE is private` on `IndexStamp::NONE`,
  which
  `src/reading_what_git_saved_on_disk/reading_and_writing_the_index_file_of_git/stat_fields_of_an_entry.rs:85` declares
  `pub(super)`:
  after the split its users stand in another target folder,
  where `pub(super)` no longer reaches them.
- The move refused before its commit and put all 154 paths back to `f57a3a8069896...`;
  `git status --porcelain` reads as it did before the run (no path),
  and `src/index/` stands again as it stood.

So the tool writes the split whole,
and the crate's check says why the folder cannot be moved yet:
a split widens the reach of every `pub(super)` item away from its users,
and the project's rule is that a split keeps each item's reach
(`doc/how-to-write-this-packages-code-and-tests.md`,
section "A split keeps each item's reach and its platform gate").
The round that moves a folder must widen such an item to `pub(crate)` in the same commit;
this round may not change a file under `src/`.

A second real run found the other shape:
`repair`'s move is refused by the check that same way
(`proof-repair-move-and-put-back-at-f57a3a8069.log`),
on `src/.../package_repair_cargo.rs:101`'s `#[path = "package_repair_cargo_hand_over.rs"] mod hand_over;`,
whose declared file lands in the other target folder,
so the moved file names a sibling the folder no longer holds.
The same holds for `foundation` and `worktree`.
That rewrite (a
`#[path]` that reaches another target folder) is no part of this round and is named here for the round that owns it.

What stops the rest,
measured on this base,
folder by folder:

- 10 of the 15 have a `names-group` line of the folder rule,
  which the tool refuses for a folder that goes to several target folders,
  because one line names one folder;
- 4 have a `summary-missing` line,
  and `lfs` and `process` have both;
- `repair` has the crossing `#[path]`,
  and `index` has the `pub(super)` item;
- so `index` is the only folder of the 25 that the tool can move at all today,
  and it is the one the proof names.

## 8. The tool's page and its header docs

- `doc/the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md` is this round's page:
  what the tool does with an index,
  what it refuses,
  what the module decides,
  and what a dry run prints.
- One line naming it was added to `doc/the-mover-that-moves-a-source-folder-by-the-placement-data.md`.
- `bin/native-source-folder-move.ts`'s module doc and `bin/native-move-source-folder.ts`'s header say the same in the
  code's own words.
- `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md` is written once here,
  with one sentence of what it is.

## 9. The checks

At `0fef960188`,
the merged tip,
and after the last commit `fc737dcaba` (which changed only two pages):

- `mise run //package/git-policy/cli:format:rust -- --check`:
  exit 0 (`format-rust-check-at-0fef960188.log`).
- `mise run //package/git-policy/cli:lint:types`:
  exit 0 (`lint-types-at-0fef960188.log`).
- `mise run //package/git-policy/cli:test:unit -- <the tool's two unit test files>`:
  exit 0,
  two `[PASS]` lines,
  no `[FAIL]` (`test-unit-two-files-at-0fef960188.log`).
- `mise run //package/git-policy/cli:lint:oxlint:paths -- <the five files>`:
  exit 1,
  `Found 870 warnings and 450 errors` over those five files (`oxlint-at-0fef960188.log`).
  Of those findings,
  145 stand on lines this round added and 1175 on lines `main` wrote,
  of which the same two files held about 1160 before the round:
  the package's oxlint is red on `main`'s own lines of these two files,
  and the merge message of `0665434f6f` already names "a later round that clears the package's oxlint findings".
  The 145 by rule:
  `stylistic(chain-per-line)` 27,
  `stylistic(no-mixed-operators)` 18,
  `no-restricted-syntax(no-nullish-union)` 18,
  `tsdoc(check-param-names)` 13,
  `stylistic(argument-per-line)` 13,
  `stylistic(destructure-per-line)` 9,
  `stylistic(indentation)` 6,
  `typescript(consistent-generic-constructors)` 4,
  `tsdoc(require-tsdoc)` 4,
  `tsdoc(multiline-blocks)` 4,
  `stylistic(type-property-per-line)` 4,
  `eslint(no-magic-numbers)` 4,
  `eslint(no-await-in-loop)` 4,
  `no-restricted-syntax(no-regex)` 3,
  and 2 each of `stylistic(tuple-per-line)`,
  `stylistic(object-property-per-line)`,
  `stylistic(array-element-per-line)`,
  `no-restricted-syntax(no-function-root-let)`,
  `eslint(prefer-destructuring)`,
  one `unicorn(prefer-string-replace-all)`.
  This round mended the findings whose rules it could satisfy without reshaping the file's own style:
  the entry reading's regular expressions,
  the sync file test,
  the promise `.catch`,
  one single-line doc block,
  and the type that became a `type`.
  The rest stand,
  named here,
  and no line of a control or of a page carries one.
- The whole `source_guard` module on the rented machine at the merged tip:
  `Summary [ 23.059s] 293 tests run: 293 passed, 12359 skipped`,
  exit 0 (`rented-source-guard-at-0fef960188.log`).
  The crate's check at `beab4ce99b` on the same machine was green
  (`rented-check-at-beab4ce99b.log`:
  `Finished dev profile ... in 1m 52s`,
  and the fuzz sidecar's in 49.71s).
- The repository's linter on every file the round changed:
  exit 0 on the five TypeScript files with no finding,
  exit 0 on the mover's page,
  and exit 1 on the two pages it wrote until `mise run //:format:monochromatic-lint` applied the
  linter's own semantic line breaks,
  after which both are clean and the mover's page is still clean.
- Each Markdown file changed was rendered once with `pandoc --from=gfm --to=html5`,
  and the count of backticks left outside `<code>` and `<pre>` is 0 for all three.

## What a real run met, and what it cost

`missing-link`:
the folder rule holds 323 `missing-link` lines,
every one of them `missing-link <a> -> <b>`,
and the tool read a three-word shape the list no longer writes,
so the branch could never match and any move of a folder such a line
names refused with "in a shape this tool does not rewrite".
`transaction`'s proof refused on it before the first write
(`proof-transaction-move-and-put-back-at-39efd58c8e.log`,
refused before writing anything).
`f57a3a8069` rewrites both ends,
drops a line whose link the move wrote,
and its control is `red-5-a-missing-link-line-at-either-end-is-not-rewritten.log`.

## The lines the round wrote

`git diff --numstat 486d75fa38 HEAD` over the round's own nine files:

- 2098 lines added and 92 removed outside test files;
- of those,
  1443 added and 92 removed are TypeScript that is not a test file;
- the two unit test files gained 603 and lost 20;
- the four pages hold 655 lines.

What the round cut,
sized to its state:
the two refusal sentences and their second copy are gone,
the branch a `missing-link` line of the three-word shape took is dead code and still stands unread,
because it names a shape the list no longer writes and another round may restore it;
and the placement's index branch lost its union-of-shape returns to the named fields of `IndexTargetChoice`.

## The two questions the module reports, carried unchanged

The module's page reports the round's two questions,
and the coordinating session decided both on 2026-12-08T00:33:28-05:00
under the owner's "Make decisions yourself until after the split",
with the owner's veto open
(`doc/planning/cli-git-source-layout-target-tree.md:7649`).
Carried here unchanged:

- What a new index's top doc holds for a target folder no record gives a sentence for.
  The options:
  A (the entries only,
  the marker and no `What:` paragraph,
  and the folder named in the report),
  B (the session writes each folder a sentence into the data first,
  and the mover writes it),
  C (the old index's `What:`/`Why:` paragraph copied into each target folder's index),
  D (the move refuses a folder whose every target folder has no sentence).
  The decision is B's shape with the sentence kept in the group file's `what_it_holds`:
  this round hands it in,
  and a target folder no row holds a sentence for refuses the folder by name.
- What becomes of the old index's `What:`/`Why:` paragraph and of the `In TS you'd write (pseudocode)` fence its top doc
  ends with.
  The options:
  A (neither is carried),
  B (the fence is carried with the folder's name rewritten,
  and the paragraph is not),
  C (both are carried whole into every target folder's index).
  The decision is B:
  the paragraph is carried into no new index and is kept on the page above,
  and the fence is carried into every new index with the folder's name rewritten.

## What this round chose that its brief did not decide

- The old paragraph is appended under a `###` heading naming the old index's path,
  with one sentence naming the commit by its message,
  and the paragraph in a four-backtick `text` fence.
  Not taken:
  a bare Markdown quote,
  which would read a `//!` doc as prose and could break on a line holding backticks.
  Its cost:
  one heading per replaced index,
  and a reader sees the doc's own `//!` marks.
- A move that replaces an index and finds no page refuses.
  Not taken:
  writing the page when it is missing,
  which would guess
  where the package's documents stand.
  Its cost:
  a crate,
  or a fixture,
  must hold the page before such a move.
- The folder's files are placed in two passes so an index that sorts before its files reads their placements.
  Not taken:
  placing the index last,
  which would have changed the order a dry run prints.
  Its cost:
  every other file is placed once
  and read once more.
- `placeOne` keeps an index branch for the chain a sidecar walks to its subject,
  so a sidecar of a folder's index keeps its refusal instead of a new sentence.
  Its cost:
  12 `mod` lines of the 10 refused folders still name a sidecar no rule places,
  and their folders stay refused.

## What this round did not verify, and why

- A folder that moves **and builds**:
  none exists on this base (section 7),
  so the round's proof is the write,
  the check's verdict,
  and the tree put back,
  not a green build of a moved tree.
- `native-move-every-source-folder.ts`'s sweep:
  it moves every folder and commits each one;
  this round moved one folder and put the tree back,
  as the plan's decision on the group level asks.
- A child folder's own index inside a moved folder:
  `readSourceFiles` walks a folder recursively,
  and a child's index is read with the parent's rows and one target,
  as before this round.
  None of the 15 has one;
  `health` does,
  and `health` is refused for its own lines.
- The package's `lint:oxlint` clean:
  see section 9;
  145 findings stand on this round's lines.

## Nothing of this round is left running

- The rented machine `hw-r1` was destroyed:
  `mise run //package/git-policy/cli:native:rented:destroy -- hw-r1` answered
  `'hw-r1' is destroyed and nothing of it is left` (`rented-destroy-hw-r1.log`),
  and
  `mise exec -- mvm --backend ovh list --prefix hw-` names no machine (its listing is one header line and no `hw-` name,
  kept in the scratch folder outside `keep/`).
- No scope,
  unit or process of the round stands:
  every run was a `systemd-run --user --scope` in `agent-work.slice` that ended with its command,
  and no `native-rented-machine` process of the round's prefixes runs.
- The worktree is clean (`git status --porcelain` names no path) and stands at the tip this page names.
