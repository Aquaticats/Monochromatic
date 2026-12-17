# A kill leaves the pack directory holding files Git calls garbage

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/binary/binary_commit_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_commit_tests.rs`,
moved 2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/binary/binary_fault_support.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_fault_support.rs`,
moved 2026-12-10 in `c1a4756ef4`.
the files under `package/git-policy/cli/src/native` are now under `package/git-policy/cli/src`,
moved 2026-12-08 in `0438c730a8`.

Status:
unapproved and non-final.
The owner declares completion.
Written 2026-12-07 by the round whose branch is
`fix/git-policy-cli-a-kill-sweep-reads-an-unrecovered-repository-by-the-wrappers-own-leftovers-not-by-a-killed-gits-temporary-packs`.

## What a reader meets

A fault control that kills the commit service,
or breaks one of its writes,
reports a repository as unrecovered,
and the whole of what it names is a `git count-objects -v` line in section `What a reader meets` zero.
The block here is a stand-in,
assembled from the words a red prints and the two names the census measured,
not copied from one log:

```text
1 of N calls left the repository unrecovered (<call> count N):
<label>-<call>-<position>: count: 8
...
garbage: 2
size-garbage: 1
pack directory: [..., "multi-pack-index.lock", "multi-pack-index~pid.lock"]
```

Nothing the wrapper writes is in that directory.
The files are Git's own,
written while it packs a repository or writes a multi-pack-index,
and a `SIGKILL` or a failed write ended it between the write and the rename.

## The shapes, and the lines of Git 2.56.1 that write them

The Git this crate tests against is 2.56.1:
`git version 2.56.1` answered on this round's rented machine and on the workstation,
and the source read is the `v2.56.1` tag of `git/git`.

- `tmp_pack_XXXXXX`,
  `tmp_idx_XXXXXX`,
  `tmp_rev_XXXXXX` and `tmp_mtimes_XXXXXX` are the pack,
  its index,
  its reverse index and its mtimes file,
  made by `odb_mkstemp` in `pack-write.c`:
  `create_tmp_packfile`
  (`pack-write.c:537`),
  `write_idx_file` (`pack-write.c:88`),
  `write_rev_file` (`pack-write.c:264`) and `write_mtimes_file` (`pack-write.c:347`).
  `stage_tmp_packfiles` renames each into place
  (`pack-write.c:562` to `pack-write.c:599`).
- `.tmp-<pid>-pack-<checksum>.{pack,idx,rev,mtimes,bitmap,promisor}` is the pack a repack wrote before it installed it,
  from `builtin/repack.c:454`'s `xstrfmt(".tmp-%d-pack", (int)getpid())` and `repack.c:350`'s `"%s-%s%s"`.
- `pack-<checksum>.{pack,idx,rev,mtimes,bitmap,promisor}`,
  one name whose pair is gone,
  is a pack Git had written but not finished installing:
  `stage_tmp_packfiles` renames the pack before its reverse index and its mtimes file,
  and `rename_tmp_packfile_idx` renames the index last,
  so a kill between two of those renames leaves `pack-<checksum>.pack` with no `.idx` beside it.
  `git count-objects -v` counts it as `no corresponding .idx`,
  which the census in section `The shapes, and the lines of Git 2.56.1 that write them` measures.
- `multi-pack-index.lock` and `multi-pack-index~pid.lock` are the lock a multi-pack-index write holds and the
  pid file beside it,
  from `midx-write.c:1650`'s `repo_hold_lock_file_for_update` and `lockfile.c`'s
  `LOCK_SUFFIX` (`lockfile.c:102`) and `LOCK_PID_INFIX` (`lockfile.c:108`,
  `lockfile.h:136`).
  The infix spells the three letters `pid`;
  the number of the writing process is written inside the file,
  not in its name.
- `pack-<checksum>.mtimes` is a finished mtimes file whose pack the same read no longer sees.
  It is counted
  because `odb/source-packed.c`'s `report_pack_garbage` (`odb/source-packed.c:714`) groups names by their stem,
  cut at the last dot (`odb/source-packed.c:737`),
  and a group that holds neither a `.pack` nor an `.idx` is reported.
- `multi-pack-index.d` is the folder an incremental chain stands in,
  exempted by name at `odb/source-packed.c:771` to `odb/source-packed.c:772`,
  and the names ending in `.idx`,
  `.rev`,
  `.pack`,
  `.bitmap`,
  `.keep`,
  `.promisor` and `.mtimes` are the ones collected for that grouping
  (`odb/source-packed.c:776` to `odb/source-packed.c:784`).

## The files Git counts, measured

`git count-objects -v` counts such a name and says which file it counted on standard error,
as `garbage found: <path>`,
`no corresponding .idx: <path>`,
`no corresponding .pack: <path>` or `no corresponding .idx or .pack: <path>`.
Measured on repositories holding one commit and one real pack,
with `/usr/bin/git` reached through a `PATH` of its own:

- `tmp_pack_pHtaa2`:
  counted,
  `garbage found`.
- `tmp_idx_wrqLBB`,
  `tmp_rev_aWNzhb`,
  `tmp_mtimes_w3rj8t`:
  counted,
  `garbage found`.
- `multi-pack-index.lock`:
  counted,
  `garbage found`.
- `.tmp-126738-pack-<checksum>.pack` alone:
  counted,
  `no corresponding .idx`.
- `.tmp-126738-pack-<checksum>.pack` with its `.idx`:
  not counted at all.
- `pack-<checksum>.mtimes` alone:
  counted,
  `no corresponding .idx or .pack`.
- `pack-<checksum>.mtimes` beside its `.pack` and `.idx`:
  not counted.
- `pack-<checksum>.pack` alone:
  counted,
  `no corresponding .idx`.
- `pack-<checksum>.keep` alone:
  counted,
  `no corresponding .idx or .pack`.
- `multi-pack-index.d`:
  not counted.
- `tmp_obj_qwo8er` in `.git/objects`:
  not counted,
  because the loose walk descends only the two-hex folders.

## A repository in this state works, and no command here clears it

Measured twice on 2026-12-07,
on the workstation,
with `/usr/bin/git` and Git 2.56.1:

- a repository holding three real packs and the planted names;
- a repository of about 96 MiB whose own `git repack -a -d --write-midx` was killed with `SIGKILL` to its
  whole process group once `tmp_pack_*` stood in the pack directory.

Each of the six commands ran on its own copy of the state,
and each was followed by a fresh `git count-objects -v`:

- `git repack --quiet -a -d`:
  exits 0,
  leaves every temporary name,
  count unchanged.
- `git gc --quiet`:
  exits 0 on the killed-repack state,
  leaves them,
  count unchanged.
- `git maintenance run --task=gc`:
  exits 0,
  leaves them,
  count unchanged.
- `git maintenance run --auto --no-detach`:
  exits 0 on the killed-repack state,
  leaves them,
  count unchanged.
  A repository whose maintenance rewrites its multi-pack-index is the exception:
  with a `multi-pack-index.lock` left by a kill it exits 1 with
  `fatal: Unable to create '.../multi-pack-index.lock': File exists.`,
  and the lock stays.
  Measured 2026-12-08 on both states:
  a repository holding a multi-pack-index and three packs exits 1,
  and a repository of one pack and no multi-pack-index exits 0,
  because its maintenance writes no multi-pack-index.
- `git fsck --strict --no-dangling`:
  exits 0,
  leaves them,
  count unchanged,
  and that is the check the wrapper's own recovery makes before it reaches the pack directory.
- `git status --porcelain`:
  exits 0,
  leaves them,
  count unchanged.

A commit made after the state lands,
and the count is still above zero afterwards.

An empty planted `.tmp-<pid>-pack-<checksum>.idx` is not the shape a kill leaves:
`git gc` exits 128 and `git fsck --strict --no-dangling` exits 1 over it,
both with `error: index file ... is too small`,
while the same name holding what a killed repack had written is passed by both.
So the content of these files matters to a later command,
and only the files a writer really left can be measured this way.

`git prune --expire=now` is not a way forward:
it is one of the commands
`package/git-policy/cli/SPEC.md:23196` to `package/git-policy/cli/SPEC.md:23204` does not allow while a
commit is prepared or landed,
and on the planted state it exited 128 here.

## What this means for the fault controls

`assert_nothing_left` (`package/git-policy/cli/src/binary/binary_commit_tests.rs`) reads
`git count-objects -v` at the end of `verify_recovery_with_the_packs_before`
(`package/git-policy/cli/src/binary/binary_fault_support.rs`:
its `assert` is the read).
Until 2026-12-07 it failed on any count above zero,
so a kill that landed inside Git's own packing failed a control that had already proved the repository recovers:
the next command,
the branch's commits,
`git fsck`,
a further staged file and a further commit all passed before that line was reached.
Two of them read the count for two scopes since 2026-12-08.
`assert_nothing_left`,
which the eighty callers that plant no fault use,
requires `garbage: 0` and excuses no name:
a repository with a commit landed and no fault has no writer a fault could have cut.
`assert_nothing_left_with_the_packs_before`,
the sweeps' read,
is the one that excuses the names above.

The read sets aside the shapes this page lists,
taken from Git's source,
and reports everything else:
the temporary pack of this wrapper's own commit writer (`commit_objects_pack.rs` writes `tmp-<name>` before it renames,
so a kill in the middle of it leaves `tmp-pack-<checksum>.pack`),
an entry in `.git/cli-git-transactions`,
`.git/index.lock`,
a shadow repository and a `.keep`.
A count that names fewer files than it counts is itself a failure,
said in those words,
so no counted file leaves the answer silently.

A finished name without its pair is decided by the pack directory as it stood before the fault.
`commit_objects_pack.rs` renames `tmp-pack-<checksum>.pack` onto `pack-<checksum>.pack` and only then its index,
so a kill between those two renames leaves a pack with no `.idx`,
under a name that is exactly the one a repack's own rename window leaves.
The name itself cannot tell them apart:
measured 2026-12-08 with Git 2.56.1,
a lone `pack-<hex>.pack` is counted whatever length its hex part has,
40 or 50 or 64 characters alike,
so the two are told apart by what stood there before the command the fault hit began,
which each caller reads as `packs_a_directory_holds_complete` (`binary_commit_tests.rs`):

- a pack that stood complete before the fault and lost its index after it is a pack Git's own removal or rename
  was cut in,
  and the read sets it aside.
  One whole run met exactly that:
  `fault_trace::a_service_killed_at_each_rename`,
  case 1 of 12,
  counted `pack-9a74….pack` with no `.idx` where   the listing had held the pack whole.
- a pack with no index whose checksum also stands under a repack's own temporary name,
  `.tmp-<pid>-pack-<checksum><ext>`,
  is the pack that repack was installing:
  it renames the pack into place before its index,
  and this wrapper's own writer never writes a `.tmp-<pid>-pack-` name
  (`commit_objects_pack.rs` writes `tmp-<name>`),
  so that shape proves Git wrote the pack.
  The read sets it aside and says so,
  and one whole run met it twice:
  `fault_trace::a_service_killed_at_each_renameat2`,
  case 2 of 5,
  and its `..._ftruncate`,
  case 4 of 4.
- a pack with no index that neither of those describes is a new pack nothing here wrote,
  and the read reports it with those words.
- a caller that passes no listing sets nothing of that shape aside,
  so a lone pack fails it,
  and that is the sweeps' read with an empty listing rather than the strict read below.

The sweep that kills at each `renameat2` aims at that last window,
so `a_new_pack_with_no_index_is_reported_when_no_listing_is_given` and the fifth shape of
`a_leftover_the_wrapper_owns_is_still_reported` hold it,
`a_new_pack_a_repack_was_installing_is_not_a_leftover` holds the repack's own window,
and `a_pack_a_fault_had_installed_whole_is_left_alone_when_its_index_goes` holds the first.

A writer alive at the read is waited for,
not judged.
The sweeps' recovery runs commands with `run_unsettled`,
so the service those start can still be packing when the last read comes:
its repack renames a pack before its index and takes the multi-pack-index lock while it works,
and a count taken then names files the next instant's listing no longer holds.
`read_the_pack_directory` (`binary_commit_tests.rs`) therefore reads the pack directory before the count and after it,
and looks again while the two disagree,
for twenty seconds at most;
a directory that still moves at the bound is judged once more and its failure carries the line
`the pack directory changed while the count ran and still changed after …`,
so a reader knows a writer was alive.
Before 2026-12-08 the count and the listing were two instants and disagreed in every red of that day.

The limit this comes with:
a Git whose temporary names change makes the read count them again,
and the controls stay red until the name table in `binary_commit_tests.rs` is brought to that Git's source.
Nothing detects that change by itself,
which is why the table names the file and line of each shape.

## The paths this page names, and the level the crate lost

Every path here was written while the crate's sources stood under `package/git-policy/cli/src/native/`.
On 2026-12-08 that level was taken out (`9741d0e94d`),
so `src/native/binary/binary_commit_tests.rs` is now `src/binary/binary_commit_tests.rs`,
and the citations in section `The paths this page names, and the level the crate lost` were re-pointed the same day.
A measurement this page records from before the move keeps the text it was written with.

## The record this stands beside

`doc/handover/cli-git-native-integration.md:293` to `doc/handover/cli-git-native-integration.md:317`
recorded the same reading for a repack that outlived the wrapper,
and its fix was test support only:
the fixture sets `maintenance.autoDetach false`,
so the wrapper returns after the maintenance finished.
That covers a maintenance still running when the wrapper returns.
This page covers the other class,
a packing that a kill or a failing write ended,
whose files outlive every command this page measured.
