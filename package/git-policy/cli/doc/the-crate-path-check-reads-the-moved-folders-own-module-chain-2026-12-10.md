# The crate path check reads the moved folder's own module chain

UNAPPROVED AND NON-FINAL.
The owner declares completion.
This page records the false refusal a whole sweep met on 2026-12-10,
the reading that answers it,
and what the reading does not show.

The line numbers this page quotes are the ones its own commit leaves the file at.

## What the sweep refused

The whole sweep of `native:move:every-source-folder` over the tree of `a59e694c05`
(2026-12-09T20:41:48-05:00) refused `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`,
naming a file that names no part of the folder that move carried:

```text
REFUSED safe_file_saving/saving_files_so_a_crash_leaves_no_half_file: 'src/combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_tree.rs' writes the folder 'saving_files_so_a_crash_leaves_no_half_file' two ways: this move rewrote its path and left crate::saving_files_so_a_crash_leaves_no_half_file:: standing, where the folder's files stand at src/waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/ after this move; a file that names one folder as two paths is refused, so nothing of this move is written.
```

Two folders of the target tree carry that own name.
The move carried `src/safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/`,
and an earlier move had already filled
`src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/`:
`package/git-policy/cli/layout-placement/decided/native__foundation.json` sends four of `foundation`'s
files to the target folder `saving_files_so_a_crash_leaves_no_half_file`
of the group whose shelf is `waits_logs_names_and_checksums_used_everywhere`.

So the file on that tip held two `use` items that name a folder of that own name.
The moved folder's own path is one of them,
the `use` item at line 75 of `package/git-policy/cli/src/merge/merge_second_pass_tree.rs`,
which this move rewrote:

```text
use crate::safe_file_saving::saving_files_so_a_crash_leaves_no_half_file::paths_as_exact_bytes::path_message_text;
```

The other named the shelf's folder,
which this move carries no part of and left as it stood.
`spellingsOfAFolderIn` read the folder's own name after any ancestor chain at all,
`crate(?:::[A-Za-z_][A-Za-z0-9_]*)*::<name>::`,
so that second `use` counted as a spelling of the folder the move carried.
The refusal named a spelling no line of the file writes,
and the sweep stopped with that folder and every folder its order still owed unmoved.

## What reads the folder now

`spellingsOfAFolderIn` (`package/git-policy/cli/bin/native-source-folder-move.ts:4764`)
takes the chains a `crate::` path spells one folder by,
and reads each as `crate::<chain>::` with the boundary and the child-folder guard the move already had.
The chains come from `crateChainsOf` (`:5002`),
which builds them from the folder's own path under `src/` before the move
(`CarriedFolder.pathUnderSrc`,
`:503`) and the crate's source root:
the path without the source root's level,
which is what a move rewrites,
and,
while the folder stands under that level,
the same path with the level in front,
which the crate's own module tree spells after `crate::` beside the first.

`carriedFoldersOf` (`:4681`) reads that path from the whole-path rewrite a move makes from the crate's root,
which is the one rewrite that spells a folder's whole path;
the rewrite that names the folder by its own name alone,
for a page's sentence,
spells no path.
Both readings of a file this move refuses on pass the same carried folders:
the plan's,
before anything is written (`:3016`),
and the write loop's,
over the text on disk (`:10739`).

Two controls plant the shape in `package/git-policy/cli/bin/native-source-folder-move.unit.test.ts`.
`reads no crate path of a folder of the same name standing under another shelf`
moves `parent/shared_name` while `other_shelf/shared_name` stands,
and reads no refusal,
where the same text was refused before the change.
`refuses the crate path of the moved folder itself, which this move left where it stood`
keeps the moved folder's own `crate::parent::shared_name::` where it stood,
and the move still refuses it,
naming that chain.

## What a real tree met

A throwaway clone of the branch's tip (`git clone --shared`,
its push address set to `DISABLED`)
was swept whole with `node bin/native-move-every-source-folder.ts` and no check command:
13 folders moved,
0 refused,
876 placements,
and the walk stopped at `commit`.
That refusal is a true one and stands on `b7a3cc88e8` too:
`src/source_guard/service_lock_inventory_tests.rs` writes `"commit/"` as a folder of the lock inventory,
and a folder whose files land in eight target folders has no one path a move can write there.

The plan's order puts `commit` before the folders this page is about,
so a second clone of the same tip was walked folder by folder with
`node bin/native-move-source-folder.ts --source-folder <path>`,
in the order the plan gives:

- `foundation`:
  0 refused.
- `merge`:
  0 refused.
- `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`:
  `placements: 2 placed, 0 refused`,
  and it rewrote line 75 of
  `src/combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_tree.rs`,
  which is the file the sweep above refused.
- `safe_file_saving`:
  `placements: 0 placed, 0 refused`,
  its index retired,
  its line in `src/lib.rs` rewritten,
  and `src/safe_file_saving/` no longer stands afterwards.

Every one of those four runs ended EXIT 0.
No check command was given,
so no swept tree was compiled:
what these runs show is that the move reads the file and writes its paths,
not that the crate built afterwards.

## What this page does not decide

A dry run of one folder reads the tree without moving anything,
so the standing-child guard of `aRetiredIndexWhoseChildStillStands` (`:1285`) refuses `safe_file_saving`
while `src/safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/` stands,
which is the state a dry run always meets and the ordered walk never does.

That guard also makes this control fail,
on every tip from `689b56bfef` on:
`node bin/the-movers-checks-refuse-nothing-in-this-repositorys-own-planning-data.unit.test.ts`.
The control reads every folder of the order against the standing tree,
so the parent whose child has not moved yet is refused there.
The owner decides whether that control reads the tree the walk leaves,
or whether the guard learns which folders the order moves before this one.

The chains this check reads are the folder's own path under `src/`,
which is the chain a move rewrites.
A folder a `mod` line declares under a name of its own,
with a `#[path]` that names another folder's `mod.rs`,
would carry a `crate::` chain this check does not read,
and the broad pattern it replaces did.
No such line stands in this crate:
`rg '#\[path = "[^"]*/'` over `package/git-policy/cli/src` answers 5,
and all five name a file of another folder for a `mod tests`,
while `rg '#\[path = "[^"]*mod\.rs"'` answers none.

`bracedUseRewritesOf` (`:5484`) still reads a folder's own name after any ancestor chain at all,
in the braced `use` item a move of some files rewrites.
No run has met the file that reading would rewrite wrongly:
it needs another folder's item whose leaf is also a module name of the moved folder.
