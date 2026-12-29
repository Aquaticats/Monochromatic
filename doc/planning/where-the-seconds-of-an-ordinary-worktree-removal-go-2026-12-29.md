# Where the seconds of an ordinary worktree removal go

**Written by Claude**,
not decided.
Unapproved and non-final.

What was done and checked:
the source of the installed `git` wrapper (`monochromatic-git-policy-cli 0.6.1-alpha.151`) was read,
two throwaway repositories were measured with an ordinary linked worktree of 20,000 and 100,000 tracked small files,
and the page passed `monochromatic-lint` and the repository document claims test.
Candidate 1 was built afterwards and is on `main` since 2026-12-29 11:25 -05:00,
by choice of the coordinating session and with no decision of the owner;
the last section measures it.
The sections before it describe the program as it was in 0.6.1-alpha.151.

## The answer

An ordinary `git worktree remove` of a clean,
unforced,
non-subvolume worktree is synchronous today.
The command waits first for a per-file audit,
a per-file cleanliness proof,
a per-entry list of what stood there,
and then for one `unlinkat` per file and directory while it deletes the folder.
On the same trees it took 1.31 to 1.35 times as long as `rm --recursive` for 20,000 files,
and 1.35 to 1.42 times as long as `rm --recursive` for 100,000 files,
in three alternating pairs for each size.
No part of an ordinary worktree's own deletion currently ends after the command has answered:
the path is gone,
its files are gone,
and its registration is gone before the wrapper returns.
The deletions that already can end after an answer are the deletion of a subvolume worktree,
which is renamed aside and left to the commit service,
and the emptying of an add's trash folders by the commit service.

## The measured numbers

### How the measurement ran

The installed `git` on `PATH` was run on throwaway repositories under the run's scratch folder,
with a disposable `HOME`,
`XDG_RUNTIME_DIR` and `XDG_CACHE_HOME`,
and with `DBUS_SESSION_BUS_ADDRESS` unset.
Each worktree was added with `git worktree add --detach`,
left 1.2 seconds,
and refreshed with `git update-index --refresh`,
so its cleanliness proof used the recorded stat data and not a content read.
Each measured worktree held only tracked two-byte files,
one empty `.git` pointer file at its root,
and its directories,
under one commit;
the 20,000-file tree has 40 directories and the 100,000-file tree has 200.

Counts were taken with `strace --follow-forks --summary-only` around one removal of each size.
The per-file meaning of each call was checked on a 200-file tree with a detailed `strace --follow-forks` trace and
`execve` boundaries.
Timings were taken in three rounds for each size with shell `time`,
with the wrapper removal and `rm --recursive -- <literal path>` of the same tree shape alternating order between
rounds.
No absolute times are reported here;
each row is the wrapper time divided by its paired `rm` time.

### Syscall counts first

20,000 tracked files in 40 directories:

- `newfstatat`:
  20,941 calls.
- `statx`:
  41,915 calls.
- `unlinkat`:
  20,054 calls.
- `getdents64`:
  1,199 calls.
- `openat2`:
  292 calls.
- `openat`:
  2,892 calls.
- `readlink`:
  9,531 calls (fixed host process-table scanning;
  9,036 calls on the 100,000-file tree).
- all syscalls:
  105,665 calls.

100,000 tracked files in 200 directories:

- `newfstatat`:
  101,101 calls.
- `statx`:
  203,828 calls.
- `unlinkat`:
  100,214 calls.
- `getdents64`:
  3,427 calls.
- `openat2`:
  1,412 calls.
- `openat`:
  4,152 calls.
- `readlink`:
  9,036 calls.
- all syscalls:
  436,087 calls.

The counts that scale with the file count are:

- `newfstatat` once per tracked file plus per-directory and fixed overhead:
  the audit runs `git -C <worktree> --no-optional-locks status --porcelain=v1 --untracked-files=no`,
  and Git stats each tracked file (`worktree_audit.rs:274`,
  `:281` to `:291`,
  called at `policy_audited.rs:86`).
- `statx` about twice per file:
  once per tracked file in the removal's cleanliness proof (`worktree_clean_tree_walk.rs:108`,
  `:136`),
  and once per entry in the plain-removal list written before deletion
  (`worktree_removal_what_stood_when_it_was_allowed.rs:195`,
  `:228`).
- `unlinkat` once per file and directory plus the registration's own files:
  20,000 files,
  40 directories and 14 registration files give 20,054;
  100,000 files,
  200 directories and 14 registration files give 100,214 (`removing_a_folder_tree_below_a_held_parent_folder.rs:331`,
  `:358`).
- `statx` also includes a fixed amount per directory from handle metadata lookups;
  the raw count grows faster than `2 * files` as directory count grows.
- `getdents64` and `openat2` scale with directories,
  not with files:
  `getdents64` batches directory entries,
  and `openat2` opens directories on the walks below.
- `readlink` and the fixed part of `openat` do not scale with the tree;
  the process-table scan reads `/proc` entries and is not a walk of the worktree.

### Ratio to `rm --recursive`

20,000 tracked files:

- round 1,
  wrapper then `rm`:
  1.33.
- round 2,
  `rm` then wrapper:
  1.31.
- round 3,
  wrapper then `rm`:
  1.35.
- median 1.33,
  range 1.31 to 1.35.

100,000 tracked files:

- round 1,
  wrapper then `rm`:
  1.37.
- round 2,
  `rm` then wrapper:
  1.35.
- round 3,
  wrapper then `rm`:
  1.42.
- median 1.37,
  range 1.35 to 1.42.

The wrapper's extra work over `rm` is therefore a minority of the wall time on these fixtures,
while the deletion that `rm` also does is the common part.
The counts alone do not split the elapsed time between steps;
no step timer was sampled in these runs,
so the exact share of the audit,
the proof,
the list and the deletion is not named here.

## The steps of an ordinary removal, before and after the deletion

The removal that runs is the wrapper's own plain-directory route,
entered at `worktree_copy_forward_the_removal_a_command_serves.rs:250` through `remove_subvolume_worktree`
(`worktree_remove.rs:62`) and `remove_with` (`worktree_remove_when_every_condition_holds.rs:209`).
The plain route is chosen when the worktree is unforced,
is not a subvolume,
is not a cut-off add,
and has no foreign volume below it (`worktree_remove_what_the_conditions_allow_before_the_hold.rs:305` to `:309`).

### Before the first deletion

1. The audit line records the removal:
   `git worktree list --porcelain -z` and `git -C <worktree> --no-optional-locks status --porcelain=v1
   --untracked-files=no` (`policy_audited.rs:64` to `:99`,
   `worktree_audit.rs:274` to `:292`).
   This asks the disk once per tracked file through the child `git status`.
2. The wrapper resumes a plain removal a kill left,
   if a plain record exists (`worktree_remove_when_every_condition_holds.rs:214` to `:218`;
   `worktree_removal_of_a_plain_worktree_resume.rs:74`).
3. The conditions before the hold ask the registration and its lock
   (`worktree_remove_the_conditions_before_the_destroy.rs:198`),
   the process table (`:300`),
   Git work that a removal would strand (`:380`),
   the worktree's registration children (`:439`),
   a conversion record (`:492`),
   and the cut-off-add gate (`worktree_remove_what_the_conditions_allow_before_the_hold.rs:274`).
   The process-table scan reads `/proc` and is the fixed `readlink` count above.
4. `what_stands_below(target)` walks every directory below the tree once
   (`worktree_remove_what_the_conditions_allow_before_the_hold.rs:287`;
   `worktree_removal_goes_around_a_foreign_volume.rs:121`;
   `look_for_boundaries` at `subvolume_remove_around_look.rs:103`).
   It lists directory entries to find directories and nested Git pointers,
   opens directories with `openat2`,
   and reads each directory's own metadata.
   It does not stat every file on this clean tracked fixture.
5. The removal holds the parent,
   target and registration directories open (`worktree_remove_when_every_condition_holds.rs:251`;
   `hold`).
6. The cleanliness proof runs (`worktree_remove_when_every_condition_holds.rs:276`;
   `worktree_remove_operations.rs:271`;
   `check_clean_for_a_removal` at `worktree_clean_a_removals_proof.rs:177`).
   It reads the index and tree,
   stats every tracked file through `tree_refusal_beneath` and `entry_metadata_at`
   (`worktree_clean_tree_walk.rs:108` to `:139`),
   and then runs `git ls-files --others --exclude-standard --directory --no-empty-directory -z` for the untracked check
   (`worktree_clean_a_removals_proof.rs:353`).
   For a fresh worktree whose stat data is too new,
   the proof can fall back to reading content,
   which is not this measured fixture.
7. The names and lock are checked again,
   the submodule registration check runs,
   pending deletions below are taken,
   the ahead pool is cleared,
   the registration's volumes are proved removable,
   the caller's last look runs,
   and the Git-work and nested-worktree questions run again (`worktree_remove_when_every_condition_holds.rs:314` to
   `:421`).
   These read registrations,
   process state,
   Git refs and directory handles,
   not the worktree's files one by one.
8. The ignored entries a removal takes are logged before deletion (`worktree_remove_when_every_condition_holds.rs:423`;
   `worktree_removal_deletions.rs:503`,
   `:482`).
   `ignored_output` runs `git ls-files --others --ignored --exclude-standard --directory --no-empty-directory -z`
   (`worktree_removal_deletions.rs:124` to `:148`).
   A whole ignored directory is one entry and one line,
   so this is not once per file in an ignored directory;
   an ignored loose file is one line.
9. The plain route writes its durable record,
   then calls `keep_what_stands` (`worktree_removal_of_a_plain_worktree.rs:298`,
   `:308`,
   `:136`,
   `:182`).
   `keep_what_stands` walks every entry below the tree with `read_dir` and `symlink_metadata`
   (`worktree_removal_what_stood_when_it_was_allowed.rs:195` to `:234`,
   `:249`) and writes the list and its newest change time beside the record (`:306`).
   This is the second per-file `statx` call on the measured trees.

### The deletion itself

The plain route calls `remove_tree_beneath` on the held parent (`worktree_removal_of_a_plain_worktree.rs:331`,
`:338`;
`removing_a_folder_tree_below_a_held_parent_folder.rs:132`).
`remove_tree_beneath` first opens the top directory and runs `verify_below_entering` (`:265` to `:269`;
`emptying_a_held_folder_step_by_step.rs:328`),
which lists every directory again and checks boundaries without deleting anything.
Then its removal loop lists every directory and calls `remove_at` for each file
(`removing_a_folder_tree_below_a_held_parent_folder.rs:331`) and for each directory after its children (`:358`).
`remove_at` is the `unlinkat` call;
there is one per file and directory.

### After the last deletion

1. `mark_destroyed` rewrites the plain record with `destroyed=1` (`worktree_removal_of_a_plain_worktree.rs:357`,
   `:369`).
2. `finish` clears the registration (`worktree_removal_of_a_plain_worktree.rs:358`;
   `worktree_remove_clears_the_registration.rs:166`):
   it checks the registration identity (`:172`),
   clears the ahead pool (`:216`),
   verifies and empties the registration with `empty_directory_taking_last` (`:224` to `:225`),
   removes the registration directory (`:235`),
   and tries to remove the empty `worktrees` directory (`:246`).
   This touches the registration's small files,
   not the worktree tree.
3. `forget_plain_record` removes the list and the record (`worktree_removal_of_a_plain_worktree.rs:360`,
   `:381`).
4. The wrapper then stops the removed worktree's commit-service units and clears its shadow pool before returning
   (`worktree_copy_forward.rs:251` to `:258`;
   `worktree_removal_stops_units.rs:148`;
   `worktree_removal_clears_the_pool.rs:94`).
   The freed-name look is skipped because this served route already answered for the name
   (`worktree_copy_forward.rs:268`;
   `worktree_copy_forward_the_removal_a_command_serves.rs:290` to `:294`).

Nothing in this ordinary route hands a deletion to the commit service after the command answers.
The only deferred worktree deletion in the current wrapper is the subvolume hand-over
(`worktree_remove_hand_over.rs:164` to `:193`),
which renames a subvolume aside and queues its delete,
and the trash disposal queued by an add (`worktree_trash_hand_over.rs:206`;
`worktree_trash_dispose.rs:267`).

## What the written rules say

### Who deletes and what may go

`package/git-policy/cli/SPEC.md` lines 3967 to 3981:
for an unlocked,
clean (unless forced) subvolume worktree the wrapper "destroys the subvolume and deletes the administrative directory",
and "Every other case" is described there as "Git's own removal".
`SPEC.md` lines 5319 to 5322 are more specific for the plain case:
"A clean plain worktree (one that is no subvolume) is removed entry by entry only after a record of the clean
judgment at HEAD and index is written under `monochromatic-git-policy-cli/plain-worktree-removals`".
The current source follows the latter:
the wrapper writes that record and removes the tree itself (`worktree_removal_of_a_plain_worktree.rs:298` to `:361`).
`SPEC.md` lines 5331 to 5352 forbid the loss of a folder real Git leaves after ending the registration:
the wrapper writes a record before Git starts,
and after Git ends it deletes what stands there with the held-parent walk.
`SPEC.md` lines 5646 to 5667 require that every ignored entry a removal takes is logged before anything goes:
"A removal this wrapper performs writes a line before its destroy or rename",
and a write failure costs the record and never the removal.
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md` lines 84 to 98 record the owner's rule:
Git work is never destroyed,
an untracked non-ignored file keeps the worktree,
and "Everything else a person put into the worktree goes with it and is logged".

### When the command may answer

`doc/decision/owner-answers-of-2026-12-25-on-the-overloaded-computer.md` lines 24 to 28 record the rule after an add
copied ignored files for 45 minutes:
"Some ops can wait and should be async.
Some ignored files can't wait;
but some can."
For a subvolume worktree,
`SPEC.md` lines 3983 to 3995 say:
"The destroy is not run in the person's command",
the removal instead "renames the worktree's directory out of the way inside its own parent in one `rename(2)`",
"writes a durable work item that names the renamed subvolume",
and wakes the commit service,
"which deletes it later";
"The path the person named is gone at once and every file of it is still under a name this wrapper chose".
`SPEC.md` lines 5749 to 5771 say a removal reports success only for a folder that is gone,
and it looks at the freed name for a folder one of the wrapper's writers put back.
`SPEC.md` lines 5699 to 5701 say a removal that goes around a volume someone else put inside exits 0 while reporting
the path still taken and what frees it.

### What a killed removal leaves and how it is finished

`SPEC.md` lines 5319 to 5322 say the plain record makes a kill leave "either the whole worktree or a recorded removal
the next one finishes when only deletions stand and nothing newer arrived",
while an older half-removed worktree without a record is named as half removed and given the `--force` command.
`SPEC.md` lines 5381 to 5443 say a later finish of what Git left is made by the commit service alone:
the next command whose notices a person reads queues one record and walks nothing,
the service asks who works in the folder,
and deletes only what stood there when the removal was allowed;
"Anything newer deletes nothing",
and "A service killed while it removed a worktree holds that record until its claim runs out".
`SPEC.md` lines 5471 to 5480 say a typed removal killed during Git's own deletion before Git ended the registration
is not finished by that machinery:
the person types the removal again,
or uses `git worktree prune` and deletes the folder by hand.
The current plain-removal source resumes its own record before any proof
(`worktree_removal_of_a_plain_worktree_resume.rs:74` to `:190`),
and every later command finishes records whose folder is gone (`:313` to `:336`).

### Trash folders and the service that empties them

`SPEC.md` lines 2338 to 2355 say everything a leave-out sets aside "goes into the trash by rename only,
and the command that made it never empties it",
and "The add never waits for that deletion".
`SPEC.md` lines 2370 to 2394 say the record names the trash,
"The service empties one worktree's trashes in order at idle I/O priority",
a ZFS clone's trash is kept until the worktree is removed,
and "a worktree removal destroys a clone's dataset or removes the worktree folder with its kept trash in one step,
also when the service is not running".
`SPEC.md` lines 2428 to 2462 require the recorded identity before emptying,
let the recorded entries be removed "side by side within the host budget",
and run every step at I/O priority class `idle`.
`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md` lines 314 to 318 record the choice
that a copied `.git` "goes to a hidden trash in the new worktree,
emptied after the add returns",
not deleted before returning because that is the slower add.
`doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md` lines 19
to 20 say `.claude/cli-git-trash` "stands only while the Git wrapper has something in its trash".

## The candidates

### Candidate 1: rename the whole folder beside the worktree and let the commit service delete it

How it works on concrete files:
after every refusal and proof and after the ignored-entry log,
the wrapper renames the held worktree directory inside its held parent to a reserved sibling name,
for example the existing `cli-git-deleting-<hexadecimal id>` shape
(`worktree_removal_leaves_a_subvolume_for_the_service.rs:57`,
`:70` to `:72`),
writes a durable queue item and a leaving record before the rename (`worktree_remove_hand_over.rs:164` to `:193`;
`worktree_removal_leaving_that_outlives_its_record.rs:210`),
removes the registration,
and answers.
The commit service's handler for the new item deletes the renamed plain directory later with the held-parent walk
(`removing_a_folder_tree_below_a_held_parent_folder.rs:132`),
at idle I/O priority and within the existing host budget,
as the trash disposal already does (`worktree_trash_entries.rs:381` to `:423`;
`worktree_trash_dispose_the_trash_held_open.rs:80`).
The existing leaving record,
pending queue,
wake,
service claim,
lease recovery,
and `worktree_trash_dispose` worker budget are the parts it would use;
a plain-directory delete handler and its item reference are the new part.
The per-entry `keep_what_stands` list is no longer needed to finish a partial deletion at the original path,
because the rename is atomic and leaves no half-tree at the original path;
only the ignored-entry log from `worktree_removal_deletions.rs` must stay before the rename,
since after the rename Git no longer resolves the worktree at the person's path.

What a person sees looking into the folder's place right after the answer:
the path is gone,
as with a subvolume handover;
the files still exist under the hidden sibling name beside the parent directory;
`git worktree list` no longer names the worktree;
the disk space is still used until the service empties the hidden directory.

Who frees the disk space and when:
the commit service's next claimed round for that repository deletes the hidden directory entry by entry at idle I/O
priority;
if the service is not running,
space remains used until the next command wakes it or the service starts.

What is left after a kill or a reboot at each step:
before the records and rename,
the worktree and registration stand and the next removal starts over;
after the records but before the rename,
the leaving record names a path that does not exist yet and is dropped as gone,
the worktree and registration still stand,
and the person reruns the removal;
after the rename but before registration removal,
the original path is gone and the leaving and plain records name the hidden directory,
so the next removal or service finishes the registration and queues the delete again
(`worktree_removal_leavings_a_command_queues_again.rs:111`);
during service deletion,
the claim lease expires and the queue retries the plain-tree delete up to its try bound,
while a second pass sees already-deleted entries as absent and finishes the remainder;
after the deletion before the queue settles,
the next pass sees the path gone and settles done;
a reboot leaves the durable records and a half-deleted hidden directory,
and the next service round resumes the same walk.

What it gives up:
the command answers before disk space is freed;
a large deleted tree can fill the volume while a new add or build starts;
the hidden sibling name is visible in the parent listing until the service catches up;
the service may be off or behind,
so the person cannot rely on space being free at the answer;
and the wrapper must exclude that hidden sibling name from its own scans and ensure no writer starts using it after
the rename.

Which refusals of today must come before the rename:
the registration served and unlocked (`worktree_remove_the_conditions_before_the_destroy.rs:198`),
no process works in the worktree (`:300`),
no Git work is stranded (`:380`),
no registered worktree inside (`:439`),
no conversion record (`:492`),
the cut-off gate (`worktree_remove_what_the_conditions_allow_before_the_hold.rs:274`),
the foreign-volume look (`:287`),
the clean proof (`worktree_remove_when_every_condition_holds.rs:276`),
the names-and-lock checks (`worktree_remove_the_conditions_before_the_destroy.rs:567`;
called twice),
no submodule repository in the registration (`:323`),
pending deletions below (`worktree_remove_when_every_condition_holds.rs:332`),
the registration-volume proof (`worktree_remove_what_the_conditions_allow_before_the_hold.rs:371`),
the caller's last look (`worktree_remove_when_every_condition_holds.rs:388`),
the stranded-Git-work and nested-worktree checks after the proof (`:396`,
`:404`),
the cut-off recheck (`:408`),
and the ignored-entry log (`:423`).
The plain route's `keep_what_stands` list is the one precondition a whole-folder rename makes unnecessary;
the target must also be the same object on its parent's device so the rename stays inside the held parent.

### Candidate 2: delete with more workers inside the command

How it works on concrete files:
the same checks and the same durable plain record stay;
the deletion walk `remove_tree_beneath` splits independent top-level directories,
or batches of entries inside one directory,
across the wrapper's existing worker budget,
with each worker holding its own directory descriptors and checking boundaries and object identities before removing.
The existing `worker_budget`,
`places_a_round_may_take`,
and ordered side-by-side machinery of trash disposal (`worktree_trash_entries.rs:24` to `:43`,
`:381` to `:423`) are the parts it would use.
The clean proof's per-file stats and the `keep_what_stands` walk could use the same workers,
while `git status` stays one Git child.

What a person sees looking into the folder's place right after the answer:
nothing;
the path is gone and its files are gone,
exactly as today.

Who frees the disk space and when:
the command's workers free it during the command,
and the answer arrives only when the last worker has finished.

What is left after a kill or a reboot at each step:
the same plain record and resume path as today;
a kill leaves some entries deleted at the original path,
a later unforced removal resumes only when only deletions stand and nothing newer arrived,
and a reboot leaves the same durable record.

What it gives up:
the person still waits for every entry to be unlinked;
parallel unlink and stat work competes with the ZFS transaction and other commands;
a worktree with one directory holding many entries gains less because one directory's changes serialize there;
the code gains worker failure paths and non-deterministic first-error order;
and the same protection checks have to hold per worker.

### Candidate 3: leave it as it is

How it works on concrete files:
the current plain route writes the plain record and its list,
walks the tree to verify boundaries,
deletes every entry with `unlinkat`,
and clears the registration before answering (`worktree_removal_of_a_plain_worktree.rs:298` to `:361`).

What a person sees looking into the folder's place right after the answer:
nothing;
the path is gone and the disk space is already free.

Who frees the disk space and when:
the person's own command frees it before it answers.

What is left after a kill or a reboot at each step:
a kill before the record leaves the whole tree and registration for a fresh removal;
a kill after the record leaves either a recorded partial tree the next removal finishes when only deletions stand and
nothing newer arrived,
or a registration whose folder is gone finished by the next command or removal
(`worktree_removal_of_a_plain_worktree_resume.rs:74`,
`:313`);
a reboot leaves the same record on disk and the existing resume path finishes it.

What it gives up:
the person waits for one `unlinkat` per entry and the preceding per-file disk work on every ordinary removal;
on the measured fixtures that is 1.31 to 1.42 times `rm --recursive`,
and on a larger or busier volume it grows with the entry count;
it leaves the owner's "some ops can wait and should be async" rule unanswered for plain worktrees,
even though subvolume removal already renames and defers.

## Ranking

Ranking:
**Candidate 1 > Candidate 2 > Candidate 3**.

Candidate 1 over Candidate 2:
Candidate 1 removes both the rm-sized deletion and the per-entry list from the command's waiting path with one
`rename`,
reuses the existing subvolume hand-over and trash-service machinery,
and makes the person's wait independent of how many files a worktree holds;
Candidate 2 still makes the person wait for every unlink and only divides that same disk work among workers,
with new contention and ordering complexity.

Candidate 2 over Candidate 3:
Candidate 2 at least shortens the measured deletion on trees with independent directories without adding hidden state
or deferred disk space,
while Candidate 3 leaves the full per-entry wait on every ordinary removal;
the gain of Candidate 2 is bounded and unmeasured here,
so it is a weaker improvement,
not a replacement for Candidate 1.

## What would have to be true for Candidate 1 to be wrong

Candidate 1 would be wrong if the commit service usually does not run or lags enough that hidden worktree folders
fill the volume and make the next add or build fail,
because the command would answer with the disk still occupied.
It would also be wrong if the wrapper cannot keep the hidden sibling name out of its scans and people's way,
or if a writer can put new files into the hidden folder after the rename and the service deletion would lose them
without another check.
It would be wrong for most worktrees if the pre-rename checks and records cost more than the deletion saved,
for example on small worktrees or on ignored-state trees whose `keep_what_stands` and audit checks dominate.
It would be wrong if the filesystem cannot rename the worktree directory within its parent,
or if the service cannot delete a plain directory with the same held-handle and identity safety as the existing walk.

## What was not checked

No program change was built,
so the candidates are not measured.
No ZFS clone or subvolume worktree was timed here;
only ordinary plain linked worktrees were measured.
No ignored-files-heavy fixture was timed,
so the ignored-entry log and ignored-tree write cost are not in the ratios.
No killed process or reboot was exercised;
the kill and reboot paths are read from source and `SPEC.md`.
No commit-service process was run for these measurements,
so the service speed,
wake latency and backlog are not measured.
No step timer was sampled,
so the page gives syscall counts and paired ratios,
not a per-step time split.
No absolute wall times are reported;
the ratios come from one machine under its load at that moment.

## What the faster removal does, measured on 2026-12-29 from 12:33 to 13:04 -05:00

The coordinating session measured this on rented machines at Beam (8 processors,
an overlay file system),
with release builds of version 0.6.1-alpha.151 and of `main` at `737eb165a19`,
and of `92b904eae21` where the disk waits are counted.
Old and new took turns.

- 50,000 small files,
  three rounds:
  the old command answered after 0.62,
  0.57 and 0.50 s,
  the new one after 0.32,
  0.29 and 0.28 s.
  The files were gone after 0.50 to 0.62 s with either.
- 1,000 files,
  three rounds each:
  the old command makes 1,028 to 1,030 deletions itself,
  the new one 15 to 17.
  With each deletion made to take one millisecond longer,
  the old command took 1.34 to 1.35 s,
  the new one 0.21,
  0.24 and 0.61 s.
- 18 removals one after the other,
  1,000 files each:
  three took 1.73,
  3.66 and 1.92 s,
  the others 0.03 to 0.17 s.
- The cause:
  the new command wrote one record three times and asked the disk to keep both the file and its folder each time,
  six `fsync` calls,
  and the old command made none.
  In ten removals the slowest took 4.73 s,
  4.55 s of it in those six calls,
  while the service was still deleting the files of the removal before it.
- Since `4a2e74361be` the records no longer wait for the disk.
  Nineteen removals in turns on another machine of the same kind,
  1,000 files each:
  the new command took 0.057 to 0.079 s and made no `fsync` call,
  the old one 0.073 to 0.103 s,
  and none of either stood out.

A worktree whose files are as new as its index,
as right after `git worktree add`,
is not proven clean by its times,
so the program leaves its removal to Git and the old speed applies.
Any `git status` in it ends that.
