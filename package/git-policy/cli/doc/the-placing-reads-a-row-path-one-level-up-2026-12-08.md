# The placing reads a path the plan's data spells with the level the source root lost

Unapproved and non-final:
the owner declares completion.
What is done,
and what is checked,
is named at the end of this page;
what is open is named beside it.

This page records how the command that says whether the crate split is finished reads a file that stands one level up
from the path a row of the plan's data spells it with,
and what its two commands read on the branch that takes the `native` level out of the crate.
The reading is `bin/the-crate-split-rounds-left-level-a-data-path-carries.ts`,
`bin/the-crate-split-rounds-left-placement-rules.ts` (`placementIn`,
`oneTargetOf`),
`bin/the-crate-split-rounds-left-placements.ts` (`placementsIn`),
and the line of round 7 in `bin/the-crate-split-rounds-left-round-seven.ts`.

## The failure the level's removal left

The plan's rows are the record of a move and are not rewritten when a file moves
(`layout-placement/README.md`,
"Where a file's placement comes from";
`the-placement-reading-places-a-file-at-either-end-of-its-row-and-a-sidecar-by-its-subject-2026-12-08.md`).
A decided row is keyed `native/<folder>/<file>.rs`,
and a source folder's one target is keyed `native/<folder>`,
because the crate's sources stood under `src/native/` when the rows were written.

The folder mover's third round takes that level out of the crate,
and every file moves from `src/native/<folder>/` to `src/<folder>/`.
Both keys then named no standing file,
so every placement that comes from a path was lost while no file changed its place in the plan.

Measured on that round's branch at `946762d1bc`,
with `mise run //package/git-policy/cli:split:left`:

- round 7 read 494 of 2698 release files as having no placement,
  where the branch's base (`9934f07a8d`) reads none;
- round 5 read 211 library files,
  170 paths naming the program,
  and 290 paths it could not place,
  where the base reads 279,
  322,
  and 3;
- `mise run //package/git-policy/cli:split:loops` named 5356 paths covered by no placement,
  where the base names 1255,
  and read 11 loops between files where the base reads 14.

## The level's name comes out of the data, and never out of a typed word

`levelOfDataPaths` reads the leading segment every path key of the plan's data carries:
the keys under `layout-placement/decided/` and the keys of `folder_placement`.
Today both sets begin with `native` (358 decided keys and 60 folder keys at `01cb13a82c`),
so the level's name is `native` without this code naming it.
Data that keys no path,
and keys that disagree about what stands above them,
answer the empty text,
and then every path is read exactly as the tree spells it.

`keyOfStandingPath` spells a file or a folder the way a key of the data spells it:
a path that already begins with the level is left as the tree writes it,
and a path under the source root one level up takes the level in front of it.
So `lock/index_lock_evidence.rs` is read against the key `native/lock/index_lock_evidence.rs`,
and `native/lock/index_lock_evidence.rs` is read against that same key as before.

`placementIn` asks both path-keyed sources through it:
the decided row at the file's path,
and the one target of the file's source folder.

The split rule needed no such reading,
and the planted controls show it:
both of its readings of a folder ask the folder's own name,
which `folderNameOf` takes from the last segment with or without the level,
and the modules that stand in a folder are keyed by the tree's own paths,
so a file standing at `<folder>/<name>.rs` joins the placed module standing beside it exactly as it did under
`native/<folder>/`.

## A path that stands twice is refused, not guessed

One key of the data would name two standing files if the same path stood both under the level and one level up.
`standingTwiceUnder` asks the tree's own paths for that,
and `placementsIn` refuses by name when it finds it,
naming both paths and saying that the placing cannot say which file the row places.
Round 7 hands the reading no tree,
so it asks the same question of the paths it walked itself,
reads `not done` on such a tree,
and names the paths in its reason.

## What the two commands read on that branch

With these files copied into the branch's tree at `946762d1bc` and nothing else changed,
and the branch's base `9934f07a8d` read beside it:

- round 7 reads no release file without a placement,
  and 2632 of 2698 stand at another path than the whole path their placement names,
  where the base reads 2698 of 2698 at another path;
- round 5 reads 279 library files,
  322 paths naming the program,
  5 naming a library the order puts below their own,
  and 3 that cannot be placed,
  which are the base's counts to the number;
- `split:loops` reads 14 loops between files over the same sets of files with the level taken off each path,
  the same one loop of 110 target folders,
  the same one loop of groups,
  and the same 123 pairs of folders that use each other.

Two counts differ from the base for a reason that is the level's own and not a defect:

- **a file that stands at the whole path its placement names.**
  66 release files stand exactly where the data sends them,
  because the folder they stand in already stands at its whole target path:
  a group folder the tree already holds,
  as `running_every_check_in_order/running_policies_and_settling_their_corrections/` and five beside it,
  or the crate's own `src` for `lib.rs` and `main.rs`,
  and the file name their row gives is the name they have.
  The level's removal alone put them there.
  Every file on the base stands under `native/`,
  which no placement's path holds,
  so none of them can read as standing in place there.
- **a sidecar whose subject's placement names its own folder.**
  1545 sidecars stand at another folder than their subject's placement,
  where the base's line reads 1591,
  and the 46 that leave that count stand in the folder their subject's placement names for the same reason.

The old index files read 72 of 80 left behind,
where the base reads 79 of 79,
and the branch's own move of `native/worktree_clone_move_refusal` into the group the data gives it
(`0438c730a8`) is what makes 80 where the base holds 79.

## What is open

- The loops command hands the placing no tree at its line 229,
  so the loops reading cannot refuse a path that stands twice,
  and it reads a double as one placed file.
  A tree that holds both spells of one path is a state nobody has met.
- Round 7 hands no tree either,
  so it asks the doubling question of the paths it walked itself rather than through the tree the placing takes.
- The level's name is read from the data alone.
  A tree whose manifest still names a level under `src` while the data names none is read as the tree spells it,
  which is right,
  and no reading compares the two.
- The mover's own placing of these files is that round's to prove;
  this page reads the branch's tree,
  not the tool.

## What is checked

On `main`'s tip at `01cb13a82c` the two commands' whole outputs are byte-identical before and after this change,
by `diff`,
and the loops reading's data is the same file by `sha256sum`;
the same comparison at `main`'s tip `25a3e132fe` gives the same answer,
and again after the branch merged that tip.
On the level-less branch the counts above are the branch's own reading with these files copied in.
The eight cases of `bin/the-crate-split-rounds-left-placements-of-a-file-one-level-up.unit.test.ts` pass on this branch,
and five of them fail by name on `main`'s code at `3fb311df2f`:
the decided row at its path,
the one target of a folder,
the sidecar that follows its subject,
the path that stands twice,
and round 7's line on that tree.
The three that read green there too are the split rule's case,
the row's other end,
and a file still standing under the level.
The fourth standing unit test file of these two commands passes beside it,
`lint:types` passes,
and `lint:oxlint` reads the package at the same 1341 findings as `main`'s tip,
none of them in a line this round writes.
The logs,
the exact counts and the whole lines are in the round's report,
which is kept with that round and not in this repository.
