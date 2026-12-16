# The mends a moved tree needed, measured on the tree the every-folder sweep moves

Unapproved and non-final:
the owner declares completion.
Round 7's build round,
2026-12-08,
wrote this page.
It holds what a tree the every-folder sweep moves needs of the mover before the crate's check passes on it,
each cause with the function it stands in,
so a round that meets the same state finds the answer without a build.

## What was measured

A fresh `git clone` of the round's branch,
the real sweep (`node bin/native-move-every-source-folder.ts`,
66 of the 70 folders moved,
one commit per folder,
closing line,
exit 0),
and `mise run //package/git-policy/cli:native:rented:check` on a rented `c3-16-flex` machine,
which builds the worktree's snapshot.
Six builds were made as the mends landed;
the error count went 247,
45,
39,
148,
64, 25.
The counts by kind stood as this page was written.

## Each cause, and the function it stands in

1. **An index placed whole at a folder's own one target.**
   A folder with a `folder_placement` row whose own files' rows
   send some of them elsewhere kept one index in the folder its row names,
   so a `mod` line stood in a folder that did not
   hold its file (`E0583`) and the folder that received the file declared it nowhere (`E0432`,
   `E0433`).
   `indexTargetOf` in `bin/native-source-folder-placement.ts`:
   a folder whose files land in more than one target folder splits its index over every one of them.
   This also ends the piece a split answers for a target folder that already
   held an index (`planIndexes`' skipped target folder),
   because the split then always has a piece to write.
2. **A `mod` line a `#[path]` declares,
   renamed to the file's stem.**
   The module a `#[path]` declares is named by that line alone;
   renaming it breaks every `crate::<folder>::<name>` path (`carriedItemsOf` in
   `bin/native-one-index-per-target-folder-carrying-the-lines.ts`).
   The declaration keeps its name;
   only the `#[path]` value follows the file.
3. **A whole `crate::<folder>::<module>::<item>` path in an index,
   carried with the folder's old name.**
   A nested folder's index re-exports at `<outer>::<nested>::<item>`,
   and a one-folder index's re-exports were not read at all
   (`reexports` in `moveSourceFolder`,
   and `reexportedItemsOf`).
   Every index a move carries contributes the names it re-exports and its own folder's path,
   rewritten after the module paths.
4. **A path replacement that met the same name inside a longer one.**
   `super::fs_beneath` stood inside `super::fs_beneath_names`;
   a folder named `markdown` stands at the end of a module named `policy_markdown`
   (`rewriteText`'s `replaceWholePath`).
   A path is replaced only where it stands whole:
   no name character before it,
   and
   after it only where it ends at a separator;
   a module path's `crate::` root is written by a rule of its own.
5. **A folder's target segments written in front of a path that already carried them.**
   The folder-form rewrite and the per-module rewrite met each other (`rewriteText`).
   The folder's own path is written once,
   and the rewrites are ordered longest-old-path first.
6. **An `include_str!`,
   `include_bytes!` or `include!` literal the formatter laid out over three lines.**
   The rewrite matched an exact string (`rewriteText`);
   the literal is now found after the macro's name whatever whitespace stands there.
   A folder-form rewrite also reached inside a quoted filesystem path,
   and a match inside a double-quoted literal is now left as it is.
7. **A `#[path]` value that spells the way from the old folder.**
   A file-path rewrite turned it into a path relative to the folder the file left (`pathAttributeRewritesOf`).
   The value is read as a path from the folder the attribute's file stood in,
   and becomes the path of the one file of the crate whose name it ends with,
   from the folder it lands in.
8. **A `super::` path whose sibling stays beside the file under another name.**
   The name a declaration takes is the name a path uses (`superRewritesOf`).
9. **The crate root's declaration of a folder a move takes out.**
   `crateRootText` found only `pub mod <folder>;`;
   any visibility is matched now,
   and the doc lines and attributes above the declaration go with it.
10. **An index whose list the move rewrites,
   read back from disk.**
   The text the move's own rewrite answered was written
    again from the folder the index left (`planIndexes`' one-index branch);
   the text is the move's own now.

## What a moved tree still needs, measured but not mended

Two causes stood in the last build's 25 errors:

- **A module that takes another name where it lands,
  named by its bare name in a body.**
  `use crate::process::quiet_ledger;`
  followed by `quiet_ledger::note(...)` leaves the call naming the module the move renamed to `longest_quiet_gaps`
  (10 `E0433`).
  The smallest mend is for the rewrite of a `use` item whose last segment is renamed to write it
  `as <the name the file wrote>`,
  so no body's bare name changes.
- **A path that names a module a `#[path]` declares by the declaration's name.**
  The module's file takes the file's own stem in the placements,
  so a user's path naming the declared name reaches no placement (9 `E0433`).
  The smallest mend is to key the move's placement table by the declared name too,
  read from the declaring file's `#[path]` mod lines.

The round also left the dry run's widening as it stands:
`userInAnotherFolderOf` widens an item to `pub(crate)` when another folder's file holds the item's word in a comment,
which widens more than it needs and breaks no build.

## What the layout rules report on a moved tree

The repository linter's two layout rules,
run once on each tree (`monochromatic-lint package/git-policy/cli/src`,
in a capped scope):

- the tree before the move:
  48 `rust/folder-uses-links` and 15 `rust/file-order-in-folder` findings;
- the tree the sweep moved:
  693 `rust/folder-uses-links` and 129 `rust/file-order-in-folder` findings.

That growth is what the split's round on folder lists and links meets after the move;
no mend of it stands here.

## What the resumed run measured

The round stood again on 2026-12-09 on the branch merged with `main` at `00a1826333`,
and the mover moved the whole tree again on a fresh clone of its tip (66 folders,
0 refused,
4,386 placements,
exit 0).
Four builds followed,
and the error count went 15,
15,
8,
and 8 on the last tree:
the counts below are measured,
not read.

What the resumed run ended:

- a module that takes another name where it lands,
  named by its bare name in a body (`useNamesKept`):
  the `use` item of a renamed module keeps the name the file wrote it under,
  written `as <the name the file wrote>`;
  the ten errors of `package_repair_command.rs` naming `quiet_ledger` are gone from the build after it;
- a path that names a module by the name a `#[path]` line declares (`declaredPairs`):
  the move reads every declaring file,
  the files it places and the indexes a split answered,
  and writes the declared name's pair to the file's own target folder;
- a child folder that stays inside its parent (`planIndexes`):
  the target folder's index gains the child's `pub mod` line.
  This mend has no unit fixture:
  the small fixture's data shape gives a child folder no target folder of its own.

What the resumed run could not end,
and where it stopped:

- an index placed whole at the folder's one entry while one of the folder's files lands elsewhere.
  The rule that splits the index was written and measured:
  it ends 43 of the first build's errors,
  and it turns three cases of the placement's
  own unit test red (`takes the one target of the folder a file immediately stands in, and the index of that folder with
  it`,
  `keeps the refusal of a nested folder whose own entry names several targets`,
  and `reads no nested folder's decided row for the index of the folder above it`),
  because the split of a folder that holds a child folder must follow that child's own entry.
  The rule is reverted and belongs to a round of its own,
  with those three cases as its controls.
- the last build's eight errors stand in five kinds:
  four name `source_scan_tests::tree` from
  `checking_the_source_tree_against_the_rules/mod.rs:526` (the release function stands in the index beside a `#[cfg(test)]`
  gate the split carried with a mod line),
  one `unresolved import` at `:614`,
  one `super::crate::` path at
  `worktree_process_inside_tests.rs:1535` (a rewrite wrote `super::` in front of a crate path),
  one private function at `package_repair_cargo_hand_over.rs:19` (a user mounted by `#[path]` into another folder,
  which the widening reads as the
  folder it lands in) and one private method at `worktree_copy_stage_claim_reaping.rs:160` (the mover widens no method).

The two layout rules on the moved tree read 693 `rust/folder-uses-links` and 129 `rust/file-order-in-folder` against 48
and 15 on the tree before the move,
as the first run measured;
this run ran the linter over its own changed files and got no finding on them.

Unapproved and non-final:
the owner declares completion.
