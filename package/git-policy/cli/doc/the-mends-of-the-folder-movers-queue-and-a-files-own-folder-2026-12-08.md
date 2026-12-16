# The mends of the folder mover's queue and of a file's own folder

Unapproved and non-final.
The owner declares completion.
Round of 2026-12-08.
Branch `fix/git-policy-cli-the-every-folder-mover-visits-every-folder-the-data-places-and-asks-a-nested-folder-for-its-own-target`,
made from `main` at `59ee32d372`.
The index split's branch was merged first,
at `b1aedb6c9a`,
the round that splits one index into one index for each target folder.
`origin/main` was merged again at `8541709a53`,
before the last checks.
This round moves no file,
changes no Rust,
edits no row of the placement data,
and rents no machine.
It changes three TypeScript files and their two unit test files.

Every `mise` command and every dry run below ran from `package/git-policy/cli`,
once,
in its own capped systemd user scope.

## The three states this round ends

Each state was met by a real run of the every-folder sweep,
`node bin/native-move-every-source-folder.ts --dry-run`,
which reads the real tree and writes nothing.
On this round's base that run printed two summary lines,
`folders: 58 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 10 unnamed`,
and `placements: 4026 placed, 313 refused`,
and it exits 1,
because a count above zero fails it.

### The queue never reached a folder only the decided rows place

The queue was built from the `folder_placement` keys,
and from the folders of the source root that hold a placed Rust file.
So the ten folders the run printed as `UNNAMED <folder>: the order does not name this folder, and no move visits it`
were never reached,
though a single-folder dry run of each of them does place its files.
Eight of them hold files their rows under `decided/` place,
each row set naming exactly one target folder:

- `binary`,
  70 rows and 267 files.
- `machine_route_facts`,
  23 rows and 46 files.
- `checkout_propagation`,
  13 rows and 26 files.
- `worktree_clone_shutdown_unmount_pass`,
  11 rows and 19 files.
- `worktree_clone_cancel_and_settle_commands`,
  9 rows and 17 files.
- `worktree_clone_mount_sweep_merge`,
  5 rows and 12 files.
- `worktree_clone_mount_event_filter`,
  4 rows and 9 files.
- `group_drop_report`,
  2 rows and 5 files.

### The index of such a folder had no target

The index branch read the one target its own rows name from the planning data's rows alone,
and a folder the data's `folder_placement` table leaves out has none there.
So each single-folder dry run refused that folder's index with a sentence of its own,
`'<folder>/mod.rs' is the index of a folder the data gives no target, so the tool cannot tell which target folder's index it becomes`.
Seven of the eight folders hold an index,
and `binary` holds none.
The two folders left unnamed hold one each.

### A file of a nested folder took no target

`placeSourceFiles` computed one target from the folder the walk was handed,
once,
and handed it to every file under that folder.
So a file of `health/doctor_zfs_route`,
of `health/sanoid_coverage`,
or of `invocation/typed_network_command_relay` was refused,
though each of those folders' own `folder_placement` entry names one target.
The refusal was
`'<file>' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/`.
On this branch's base their three indexes were refused by the splitting module,
in 222 lines,
because the walk handed it a folder whose files go to several target folders.
On a base that does not hold the index split round,
each of them is refused with the sentence of the state above instead,
which is the sentence this round's brief quotes:
`'<folder>/mod.rs' is the index of a folder the data places into <n> target folders (...), so the file that follows it goes with no one of them`.

## The mends

The every-folder sweep reads the rows under `layout-placement/decided/` before it builds its queue,
and it queues the folders those rows place a file of.
Each key is resolved to the folder it names in this tree,
as the data's own keys are.
A folder that is itself a target folder stays out of the queue,
as `foldersPlaced` already left such a folder out.

The placement reading asks each file's own folder for its one target,
through `theFolderTheFileStandsIn`,
instead of asking the folder the walk was handed once.
The rule sentence a dry run prints names the folder it read,
so a nested file's line says `the one target of its source folder parent_folder/nested_folder`.

The index branch reads the one target its own rows name from two row sources,
the planning data's rows and the rows under `decided/`.
It refuses by name only a folder whose rows name several targets or none.
A folder whose own entry names several targets keeps the reading it had,
so a file of it falls through to its row,
the split rule and a decided row as before.

Cut as the mends landed:

- `placeOne`,
  `placeIndexFile` and `placeSidecar` no longer carry a one-target parameter from the caller,
  and `placeSourceFiles` no longer computes one,
  because each of the three reads the folder its own file stands in.
- The refusal sentence of an index whose folder has several targets used to say the data gives it no target,
  because the caller handed the index no target list at all.
  It now names the several targets.
- One case's expectation moved with the reading.
  The index of `both_declared_folder` takes the one target that folder's one decided row names,
  where the reading refused it before.

## The controls

Four controls,
each in the tool's own unit test files,
each in a fixture crate the test makes under a temporary folder of its own and takes away,
and none sharing a fixture with another test.
The first stands in `bin/native-move-every-source-folder.unit.test.ts`,
and the other three in `bin/native-source-folder-placement.unit.test.ts`.

### `queues a folder whose files only a decided row places, and prints no UNNAMED for it`

It reads a fixture folder whose one module only a row under `decided/` places,
and holds that a dry run names the folder and prints no `UNNAMED` line for it.
It failed on the base with `UNNAMED`.

### `gives the index of a folder whose files only decided rows place the one target those rows name`

It holds that such a folder's index takes the one target its own decided rows name.
It failed on the base with the refusal `the data gives no target`.

### `takes the one target of the folder a file immediately stands in, and the index of that folder with it`

It reads a walk folder that places its own files into two target folders,
and whose nested folder's entry names one.
It holds that the nested module and the nested index both take that one target.
It failed on the base with the refusal `has no placement`.

### `keeps the refusal of a nested folder whose own entry names several targets`

It holds that the same fixture with two targets on the nested folder still refuses the nested module and the nested
index,
so the mend widens nothing.
It passes on the base and after the mend.
It fails when the one-target guard is widened to any target,
which is the red that shows it guards something,
by `AGENTS.md` rule `GFP`.

### `reads no nested folder's decided row for the index of the folder above it`

It holds that an index reads the decided rows of its own folder alone.
The fixture's one decided row stands in the nested folder,
the walk's folder has several targets and no row of its own,
and so the walk folder's index is refused with the several-target sentence,
where a reading that took the nested row would place it at that row's one target.
It is the control of the filter this round added to the decided-row reading,
and it fails when that filter is taken out.

## The numbers

The every-folder dry run,
before and after,
each once on the real tree.

- Before:
  the round's three tool files put back to `b1aedb6c9a`,
  on the tree of the final commit:
  `folders: 58 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 10 unnamed`,
  and `placements: 4028 placed, 313 refused`.
- After:
  the same tree with this round's own tools:
  `folders: 66 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 2 unnamed`,
  and `placements: 4475 placed, 48 refused`.

The pair measured on the tree of `b1aedb6c9a` before `origin/main` was merged here:
its before arm reads `folders: 58 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 10 unnamed`,
and `placements: 4026 placed, 313 refused`.
Its after arm reads `folders: 66 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 2 unnamed`,
and `placements: 4473 placed, 48 refused`.
The two more on the merged tree are `origin/main`'s own pair in `src/foundation/`,
`the_bytes_that_separate_lines_paths_and_words.rs` and its sidecar,
which this round's mends have no part in.

The 447 placements added beyond the base's 4028,
by folder.
A dry run counts a placement for each folder's own walk,
so a nested folder's file is counted twice:
once in the walk of the folder above it,
and once in its own folder's walk,
which is how the two walks already counted the nested files that a row places.

- 401 in the eight folders the queue did not visit,
  read for the first time:
  `binary` 267,
  `machine_route_facts` 46,
  `checkout_propagation` 26,
  `worktree_clone_shutdown_unmount_pass` 19,
  `worktree_clone_cancel_and_settle_commands` 17,
  `worktree_clone_mount_sweep_merge` 12,
  `worktree_clone_mount_event_filter` 9,
  and `group_drop_report` 5.
  Of those 401,
  394 are release files and 7 are the index files of the folders that hold one.
- 44 more in `health`'s walk:
  42 files of `health/doctor_zfs_route` and `health/sanoid_coverage`,
  and those two folders' indexes,
  which the walk of the folder above them refused before.
- 2 more in `invocation`'s walk:
  one file of `invocation/typed_network_command_relay`,
  and that folder's index.

The 48 refusals,
by sentence.

- 27 lines of the 10 indexes this crate's splitting module cannot split,
  printed as `The index of '<folder>' holds the line <n> that this reading cannot split, because ...`:
  `testing` 11,
  `push` 4,
  `lock` 3,
  `health` 2,
  `subvolume` 2,
  `commit` 1,
  `dependent_version` 1,
  `invocation` 1,
  `repo_read` 1,
  and `worktree_copying` 1.
- 21 sidecars that follow one of those indexes,
  printed as `'<folder>/mod.rs' is the index of a folder the data places into <n> target folders (...)`:
  `testing` 8,
  `push` 4,
  `lock` 3,
  `subvolume` 2,
  `commit` 1,
  `dependent_version` 1,
  `repo_read` 1,
  and `worktree_copying` 1.

The 313 refusals of the base became those 48.

- 222 of them were the unsplittable lines of the three nested folders' indexes,
  66,
  12 and 144 lines,
  which the walk of the folder above them no longer asks the splitting module for,
  because each of those indexes now takes its own folder's one target.
- 43 of them were files nothing placed:
  40 modules with no row and no one target,
  and the three sidecars that followed one of those nested folders' indexes.
  Those 43 files and the three indexes are the 46 placements the two walks gained.

The two folders still refused are `worktree_clone_binding_record` and `worktree_clone_managed_lock`.
Both are refused before any file of theirs moves,
because both name the one target folder `cli/the_record_and_the_lock_the_zfs_clone_route_keeps`,
and its index file already stands there.
The sentence is
`'making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/mod.rs' already holds a file: the target of '<folder>/mod.rs' is not empty`.
No queue change mends that,
and this round's brief does not ask it to.
It is two source folders owing one index file,
which a row that renames one of them would mend.

The seven decided-only folders' own single-folder dry runs read `0 refused` after the mend,
where they read between one and three refusals before it.

- `machine_route_facts` 46 placed,
  where it read 45 placed and 1 refused.
- `checkout_propagation` 26 placed,
  where it read 23 placed and 3 refused.
- `worktree_clone_shutdown_unmount_pass` 19,
  where it read 18 and 1.
- `worktree_clone_cancel_and_settle_commands` 17,
  where it read 16 and 1.
- `worktree_clone_mount_sweep_merge` 12,
  where it read 11 and 1.
- `worktree_clone_mount_event_filter` 9,
  where it read 8 and 1.
- `group_drop_report` 5,
  where it read 4 and 1.

## The two folders the numbers still leave unnamed

They are `safe_file_saving` and `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`,
each printed as `UNNAMED <folder>: the order does not name this folder, and no move visits it`.

Their single-folder dry runs read what they hold.
`safe_file_saving` reads `0 placed, 4 refused`,
and its nested folder reads `0 placed, 3 refused`.
The refused lines are two indexes that no row places,
and `paths_as_exact_bytes.rs` with the sidecar that follows it.
That file's row in the planning data is keyed `path_bytes`,
the module's name before the file was renamed.
The file stands under the name its row's `file` gives,
and no row is keyed by the name it now has.
A row cannot place an index,
so nothing this round writes places those two folders,
and neither does any queue change.
They hold no file that the data or a decided row places under the name it stands with.

## What this round's reading makes untrue

Two sentences of the package's records no longer read true on this branch.

- The placement guide says it in `layout-placement/README.md`:
  two files are refused with their index's refusal
  until the round that splits an index has merged,
  and they are `push/push_minimum_rate_socket_tests.rs`
  and `testing/fixture_root_taking_any_name_of_unit_tests.rs`.
  That round is merged on this branch,
  and the every-folder dry run still refuses them,
  with the splitting module's own sentence for the line that names them,
  `The index of 'push' holds the line 372 that this reading cannot split, because it names no placed module`.
  What the file follows is the index,
  and the line that would place it is the line the module cannot split.
- `doc/the-index-splits-round-its-measurements-and-what-it-left-open-2026-12-08.md`,
  in what that round left open,
  says a child's index is read with the parent's rows and one target,
  as before this round.
  On this branch a child's index is read with the child folder's own rows and one target,
  which is what this round mends.

The placement guide's own order still reads true,
and it is what the tool now does for the folder the file stands in:
"A module no row and no split reaches takes the target of its source folder,
when `folder_placement` gives that folder one target."
That is what the tool now does for the folder the file stands in.
The checker `bin/the-crate-split-rounds-left-placement-rules.ts` already read it that way,
in `oneTargetOf` over `folderOf({ pathUnderSource, },)`.

## What this round leaves open

- The 48 refusals above stand.
  They are the splitting module's own limit on 10 folders' indexes,
  which a later round owns.
- The two refused folders above stand,
  because two source folders owe one index file.
- The two unnamed folders above stand.
  They hold a renamed file no row is keyed for,
  and two indexes no row places.
- `bin/native-source-folder-move.ts` was read and not touched,
  because the index split's round owns it.
- A dry run started from the package's folder prints a `require-root` finding of the installed wrapper,
  and the move's tree guard reads an empty `git status` there.
  The guard therefore checked no tree in any dry run of this round,
  on either arm,
  and in the rounds before it.
  No placement reads that guard,
  and the guard a real move owes is the fix its owner owes.
- No Rust was built,
  and no `mise` task of a cargo build ran.
