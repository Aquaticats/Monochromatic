# The ledger of unbounded test waits is one file for each source folder

Status:
unapproved and non-final.
The owner declares completion.
Written by a Pi run on 2026-12-08 on the branch
`refactor/git-policy-cli-the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder`,
from `main` at `2970f733fa56ba9cea3415083cfe85e34b2025e9`.

## Why the ledger was cut

Debt ledger item 7 is one branch for each target folder,
which the plan's twelfth step names
(`doc/planning/cli-git-source-layout-target-tree.md`),
and the debt ledger's round D
(`doc/debt-ledger-2026-11-25.md`).
Every one of those branches deletes its own folder's lines from the ledger,
so while the ledger was one file the branches shared it and could not run beside one another:
a three-way merge of the file with one side's `lock/` lines deleted and the other's `lfs/` lines deleted,
`diff3 -m` against the unchanged file,
reports one conflict because the two hunks meet.
The counts and the merge,
measured on `main` at `69300d43d2` on 2026-12-07,
are in `doc/the-fifteen-briefs-for-the-test-waits-of-split-round-12-and-why-they-wait-for-the-lifts-measured-2026-12-07.md`.

The plan's later decision makes the cut the first work of item 7 rather than the last:
round 12 runs now,
and the test waits wait neither for the move of every folder nor for the lifts
(`doc/planning/cli-git-source-layout-target-tree.md`).

## What stands now

The ledger is the folder `src/source_guard/test_waits_not_yet_bounded/`,
holding one `.txt` file for each round of the split that pays sites under `src`,
named after that folder or, where one folder's sites need more than one round, after the round,
and a `README.md` that says what a file holds.
The folder's 44 files hold the 771 entries the one file held,
in the order the one file held them,
and each file opens with the notes the one file's header held,
cut to say what that file holds.
The cut was made by a script of the run's own,
read once and not kept,
from the one file at `2970f733fa`.

A note of 2026-12-08: the level `native/` left this crate's sources in main's `9741d0e94d` (2026-12-08T06:06:18-05:00),
so the folder stands at `src/source_guard/test_waits_not_yet_bounded/` and every path here is relative to `src`;
the sentences below that name `src/native` record where the folder stood when the first run made it.

## The executable's test folder's second cut

The session ruled on 2026-12-08 that the executable's test folder's 447 entries stand in seven files,
one for each of the seven rounds that pay them,
because one file for that folder would have put all seven rounds in one file:
`binary.txt` keeps the test-support files' 23 entries,
and the six others hold 74, 28, 108, 72, 60 and 82,
by the ruling the session kept in
`the-brief-that-pays-each-test-file-of-the-binary-folder-2026-12-08.json` in `~/temp/agent/kept-evidence-of-the-coordinating-session-2026-12-08/`
(a path of the session's scratch, which expires, so this page carries the counts themselves).
The seven files' entries are the 447 the one `binary.txt` held, in the order it held them, and the folder's 771 did not
move.

The guard `every_test_wait_is_bounded_tests.rs` reads every `.txt` file of the folder at run time
(`ledger_texts`,
from the crate's source root) rather than folding one file in with `include_str!`:
a round that pays a folder's lines changes a file of the tree and no source of the guard,
and a message about a line names the ledger file that holds it.
The folder's `README.md` is a file of the folder the guard passes over,
because a ledger file is a `.txt` file.
A folder that holds no `.txt` file reads as no ledger,
which is the state the last paying round leaves.

The split command's round 12 reads the folder the same way:
`UNBOUNDED_WAIT_LEDGER` is replaced by `UNBOUNDED_WAIT_LEDGER_FOLDER`,
the name it looks for,
and the line counts the entries of every `.txt` file of the folder and names the folder and each file that still holds
one.
It reads done when none is left and the guard stands,
and reads not done with a tool failure when no file of the tree stands in a folder of that name,
so a tree whose ledger was removed whole never reads the round done.

## The 38 files and their counts

Measured by the run's script over the one file at `2970f733fa`,
and printed by the split command itself:
`account_companion.txt` 2,
`binary.txt` 447,
`candidate.txt` 4,
`checkout_boot_units.txt` 1,
`checkout_propagation.txt` 1,
`commit.txt` 36,
`conflict.txt` 2,
`foundation.txt` 2,
`health.txt` 1,
`index.txt` 3,
`invocation.txt` 10,
`landing.txt` 33,
`lfs.txt` 3,
`lock.txt` 19,
`merge.txt` 14,
`process.txt` 27,
`push.txt` 32,
`reading_what_a_commit_would_save.txt` 2,
`repair.txt` 6,
`repo_read.txt` 8,
`service.txt` 4,
`shadow.txt` 1,
`source_guard.txt` 1,
`standards_review.txt` 2,
`subvolume.txt` 4,
`testing.txt` 16,
`the_dataset_the_checkout_sits_on.txt` 1,
`transaction.txt` 1,
`worktree.txt` 23,
`worktree_clone_add_route.txt` 1,
`worktree_clone_forced_removal.txt` 29,
`worktree_clone_mount.txt` 1,
`worktree_clone_mount_protocol.txt` 6,
`worktree_clone_removal_proof_and_plan.txt` 5,
`worktree_clone_snapshot_batch.txt` 2,
`worktree_clone_unmount.txt` 2,
`worktree_copying.txt` 15,
`worktree_removal_deferred_origin_check.txt` 4.

The command's own line on that tree read, before the second cut and before the level left:

```text
round 12 split-test-waits-<folder>: not done (read 4817 files; 771 waits are given no bound in package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded: account_companion.txt 2, binary.txt 447, ...)
```

After the second cut the same line names the 44 files, `binary.txt` with 23 and the six beside it with 74, 28, 108, 72,
60 and 82.

## Where the folder goes

The folder stands beside the guard today,
as `items_nameable_from_outside_release.txt` and `test_children_not_yet_owned.txt` do.
The round that gives the source guards their target folder carries this folder with the other data files the guards read.
The places that name its path are this page,
the guard's `LEDGER_FOLDER` and its header,
the ledger folder's `README.md`,
`doc/how-to-write-this-packages-code-and-tests.md`,
and the TSDoc examples of `bin/the-crate-split-rounds-left-round-twelve.ts` and `bin/the-crate-split-rounds-left-lines.ts`
(the folder is found by its name there,
and never by its path).

## What the round did not decide

The fourteen paying rounds are briefed to name `test_waits_not_yet_bounded/<folder>.txt`,
which is the name each file holds,
and the seven of the executable's test folder are named as the session's ruling names them.
Payments are theirs:
this round deleted no entry and moved no wait.
