# What places the `safe_file_saving` files, and what a decided row cannot place

Unapproved and non-final:
the owner declares completion.
A round on the placement data wrote this page on 2026-12-08,
from the worktree
`.claude/worktrees/pi-git-policy-cli-the-rows-that-place-the-twenty-test-files-the-splitting-reading-cannot-place-and-the-two-folders-never-visited`,
made from `main` at `d5501e948515327b2a3fa0527d3d4852d346e672`.
It changed one file:
the `folder_placement` table of `doc/planning/cli-git-source-layout-groups.json`.
It wrote no Rust line,
ran no build,
compiled nothing of the crate,
and started no machine,
container or guest.

Every count here is a line a command printed,
each named where it stands.

## What this round wrote

One entry,
and it is the whole of the data this round adds:

```json
"native/safe_file_saving/saving_files_so_a_crash_leaves_no_half_file": [
  {
    "target": "safe-file-saving/saving_files_so_a_crash_leaves_no_half_file",
    "files": 3
  }
]
```

The target is the one the single row of the folder's files gives
(`doc/planning/cli-git-source-layout-groups.json:8002`,
the row keyed `path_bytes`),
and it is the folder's whole path once the group file is read:
`waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/`,
which is the shelf its own sentence in the group file names.
The `files` count is what the tree holds:
one index,
one release file,
and the one sidecar that follows the release file.

## The two folders, before and after

`mise run //package/git-policy/cli:native:move:every-source-folder -- --dry-run`:

- at `d5501e9485`:
  `folders: 66 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 2 unnamed`
  and `placements: 4479 placed, 48 refused`;
- at `7e62f757a8`,
  which holds the entry:
  `folders: 67 read, 2 refused, 0 already at their target, 4 not in this crate, 0 left, 1 unnamed`
  and `placements: 4482 placed, 48 refused`.

So the child folder is read and its three files are placed,
and the parent folder stays `UNNAMED`
for the reason the fourth section gives.
The 48 refusals are the same before and after,
because the child folder was never visited before:
no refusal of it stood in that count to be removed,
and the three files it refused stand in it as three placements now.

`mise run //package/git-policy/cli:native:move:source-folder -- --dry-run`:

- `--source-folder safe_file_saving`:
  `0 placed, 4 refused` at `d5501e9485`,
  `3 placed, 1 refused` at `7e62f757a8`;
- `--source-folder safe_file_saving/saving_files_so_a_crash_leaves_no_half_file`:
  `0 placed, 3 refused` at `d5501e9485`,
  `3 placed, 0 refused` at `7e62f757a8`.

`mise run //package/git-policy/cli:split:left` prints the same thirteen lines at both commits,
every line equal,
and both runs end `exit-status=1` on the same count of rounds not done,
since this round moves no file.

## A decided row places no sidecar

The round this page belongs to was briefed to write a row of `layout-placement/decided/` for each of
twenty `mod <file>_tests;` lines of an index.
No such row can place its file.

The package's own guide says so at `package/git-policy/cli/layout-placement/README.md:53` to `:56`:
a sidecar,
a file whose name ends in `_tests.rs`,
has no row and follows its subject.
`package/git-policy/cli/layout-placement/README.md:73` to `:76` gives the case these twenty lines are:
a sidecar the folder's index declares with a `mod` line follows that index,
so an index no rule places leaves the file nowhere to follow,
and such a file "is refused with its index's refusal until the round that splits an index has merged".

The code reads the same way.
In `package/git-policy/cli/bin/native-source-folder-placement.ts`,
`placeOne` answers an index,
then answers every sidecar through `placeSidecar`,
and reads a row under `layout-placement/decided/` only for a file that is neither.
A sidecar's subject is found from its `#[path]` line,
then from its folder index's `mod` line,
then from the module its name begins,
and a `mod` line of the index claims the file before its own name does,
so the subject these twenty sidecars find is the index itself.
A row keyed to a sidecar is read by nothing.

The round measured that rather than reading it alone.
It wrote this row

```json
"native/lock/lock_holder_records_tests.rs": {
  "crate": "cli",
  "folder": "holding_the_index_lock_for_the_commit_service",
  "file": "lock_holder_records_tests",
  "why": "A planted row, written to measure whether a decided row places a sidecar at all."
}
```

into `package/git-policy/cli/layout-placement/decided/native__lock.json`,
ran `mise run //package/git-policy/cli:native:move:source-folder -- --dry-run --source-folder lock`,
and read the same six refusals,
the same three `mod` lines and `placements: 63 placed, 6 refused`,
with no placement of `lock_holder_records_tests.rs` anywhere in the output.
It then restored the file from the copy it took before the row,
and the row stands in no commit.

The three `mod` lines of `lock` are refused by the index's own reading:

```text
  REFUSED The index of 'lock' holds the line 158 that this reading cannot split, because it names no placed module: mod git_stop_lock_tests;
  REFUSED The index of 'lock' holds the line 323 that this reading cannot split, because it names no placed module: mod lock_holder_records_tests;
  REFUSED The index of 'lock' holds the line 328 that this reading cannot split, because it names no placed module: mod abandoned_lock_proving_tests;
```

## The 25 refused index lines and whose they are

The every-folder dry run at `d5501e9485` refused these lines,
read here from their indexes:

- Twenty `mod <file>_tests;` lines:
  `lock/mod.rs:158`,
  `lock/mod.rs:323`,
  `lock/mod.rs:328`,
  `push/mod.rs:354`,
  `push/mod.rs:359`,
  `push/mod.rs:364`,
  `push/mod.rs:369`,
  `testing/mod.rs:184`,
  `testing/mod.rs:205`,
  `testing/mod.rs:269`,
  `testing/mod.rs:360`,
  `testing/mod.rs:366`,
  `testing/mod.rs:381`,
  `testing/mod.rs:443`,
  `dependent_version/mod.rs:142`,
  `commit/mod.rs:707`,
  `repo_read/mod.rs:263`,
  `subvolume/mod.rs:670`,
  `subvolume/mod.rs:675`,
  `worktree_copying/mod.rs:883`.
  Their round is the one the record calls "the round that finds a subject for every test module",
  which changes the same file of the tool
  (`package/git-policy/cli/doc/the-two-briefs-on-splitting-a-folders-index-into-one-for-each-target-folder-and-a-verdict-for-every-old-index-measured-2026-12-08.md:19`).
- Nineteen of those twenty name a file the tree holds.
  `commit/mod.rs:707` names `commit/preparation_work_counted_tests.rs`,
  which no file of the tree holds,
  so no row could place it even if a row placed sidecars:
  that line is the index's own stale line,
  and it goes with the round whose index it is,
  either the tool round that splits the index or the round that moves the code out of the indexes.
- Three name a folder and not a file:
  `health/mod.rs:115 pub mod doctor_zfs_route;`,
  `health/mod.rs:126 pub mod sanoid_coverage;`,
  `invocation/mod.rs:238 pub mod typed_network_command_relay;`.
  Each of those two child folders holds a `folder_placement` entry already
  (`native/health/doctor_zfs_route`,
  `native/health/sanoid_coverage`,
  `native/invocation/typed_network_command_relay`),
  and the index's reading still cannot use it:
  it looks a declared module up among the placed files of the folder,
  and a child folder's index is the module `mod` and not a module of that name.
  These three are the index reading's,
  and no row ends them,
  because a row is keyed by a file and each of these lines names a folder.
- Two are `pub(crate) use` lines inside the body of `testing/mod.rs`
  (`:404` and `:408`),
  which an index may not hold:
  `pub(crate) use crate::worktree_clone_removal_proof_and_plan::plan_record::{`
  and `pub(crate) use crate::worktree_clone_removal_proof_and_plan::plan_words::SnapshotOutcome;`.
  They leave with the rest of that body,
  in the round that moves the code out of the two indexes.

## The parent folder's index has no data place

The `folder_placement` table gives a source folder one target,
and the move sends that folder's index to the target as `mod.rs`.
`src/safe_file_saving/mod.rs` and its child
`src/safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/mod.rs` would both end at
`waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/mod.rs`,
because there is exactly one target under that name.

The round wrote both entries and measured it.
`mise run //package/git-policy/cli:native:move:source-folder -- --dry-run --source-folder safe_file_saving` printed:

```text
native-move-source-folder: 'safe_file_saving/mod.rs' and 'safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/mod.rs' would both end at 'waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/mod.rs': the data places two source files at one target name
```

and the every-folder dry run then read
`folders: 67 read, 3 refused, 0 already at their target, 4 not in this crate, 0 left, 0 unnamed`
with `placements: 4482 placed, 48 refused`,
which trades an honest `UNNAMED` for a refusal a real sweep stops on.
So the parent entry is not written,
and the parent folder stays `UNNAMED` and is named as that.

Its index is no second copy of the child's:
it is the library's own root index,
written by the move of the folder the library came from
(`0438c730a8`),
and its one line declares its child folder.
Its words belong to the group's new index,
which the tool that moves folders writes from the group file
(`doc/planning/cli-git-source-layout-target-tree.md:7593`,
"Round 7:
where a folder of a folded library stands,
and who writes a group's files").
`folder_placement` holds a whole file's target and nothing else:
it cannot say "this index becomes the group's index",
or "this index goes".

An earlier page of this package reached the same conclusion from the other side and named these two folders
(`package/git-policy/cli/doc/the-mends-of-the-folder-movers-queue-and-a-files-own-folder-2026-12-08.md:294`).
What this round adds to it is that a `folder_placement` entry does place a folder's index,
so the child folder's three files are placed where that page expected none could be,
while the parent's index still has no place in the data.

## The row keyed `path_bytes` places nothing

The planning data's row keyed `path_bytes` gives its file as `paths_as_exact_bytes`,
and the file on disk is `paths_as_exact_bytes.rs`.
The tool reads a row of the planning data by the module's own name alone,
`data.placements.get(file.module)`,
so the row keyed by the module's older name is read by nothing and places nothing.
Before this round's entry the file was refused twice in one dry run of its folder;
with the entry it is placed,
and the dry run says so:

```text
  waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/paths_as_exact_bytes.rs <- safe_file_saving/saving_files_so_a_crash_leaves_no_half_file/paths_as_exact_bytes.rs (the one target of its source folder safe_file_saving/saving_files_so_a_crash_leaves_no_half_file)
```

So that file's placement rests on the folder's one target,
and the row under the older name is dead data.

## What was not verified

- No real move ran:
  this round writes data,
  and every check above is a dry run.
- No Rust was compiled and no test of the crate ran.
  The package's TypeScript checks ran on the files that read the placement data
  and on the group file's own check,
  and `mise run //package/git-policy/cli:test:unit --` printed `exit-status=0` for that run.
  A run of the group file's check with a fault planted in its record
  (`THE_GROUP_OF_EACH_TARGET_FOLDER_PLANTED`) failed by that fault's own name,
  which shows the check reads its cases,
  where a green run of it prints no case line.
- The parent folder's index has no place in the data and stays `UNNAMED`;
  the round names it rather than inventing one,
  and the place it needs is the group's index,
  which the tool that moves folders writes.
- The twenty sidecar lines and the three folder lines still refuse,
  since no row places a sidecar and no row ends a line an index carries.
  This page records the state and the owner of each line,
  and the round declares no part of the briefed 48 to 28 reached.
