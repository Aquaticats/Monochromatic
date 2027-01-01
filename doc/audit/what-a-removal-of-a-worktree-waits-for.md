# What a removal of a worktree waits for

Unapproved and non-final.
Written by Claude on 2027-01-01T15:40:00-05:00.
Decided by none.
Owner acceptance,
rejection or edit:
none.
Checked by Claude with the commands,
strace output and source lines named here.
Read on branch `docs-audit-what-a-removal-of-a-worktree-waits-for` at commit `9fa59256685`.
No program was changed on this page.

## The answer in plain words

A removal of a bound ZFS clone runs entirely inside one invocation of the wrapper;
nothing is handed to the commit service.
Of 32.05 s of traced syscalls around `git worktree remove` on one fresh clone,
the ZFS side took 0.35 s:
`ZFS_IOC_SET_PROP` for the unmount intent 12 ms,
`ZFS_IOC_DESTROY` of the clone 298 ms and `ZFS_IOC_DESTROY_SNAPS` of the origin snapshot 38 ms.
The other 31.7 s were local reads,
most of them file-tree walks and two git questions the wrapper asks before it starts its own removal order:

- the audit line's `git status --porcelain=v1 --untracked-files=no` (1.47 s,
  20 worker threads statting every tracked file),
- the Git-work question's `git reflog expire --dry-run --verbose` over the repository's references (2.98 s),
- the same question's second reference and object walk (0.56 s;
  8,108 `stat` calls of `packed-refs`),
- `old_half_removed_plain_worktree`'s `git status --porcelain -z --untracked-files=normal`,
  which refreshes and rewrites the registration's index (4.79 s),
- the cleanliness proof's in-process content check (4.48 s),
- the cleanliness proof's `git ls-files --others --exclude-standard --directory --no-empty-directory -z` (2.84 s),
- the two fresh all-namespace holder scans after the unmount (10.88 s in all:
  5.19 s after the unmount and 5.69 s before the head destroy),
  which read `/proc` of every task,
- the 0.90 s wait for the unmount receipt (50 ms polls).

A person waits for the whole command.
The one part of the ZFS work that runs after the command answers is none:
`chromapm forget` runs after the answer in the same process (11 ms here),
and the commit service does no removal work for this route.
The page names the single change that would save most below,
as a suggestion only.

## What the evidence there says first

The timing records under the main checkout's Git directory hold add and commit lines only;
there is no removal timing file:

```sh
# main checkout, 2027-01-01T15:10-05:00
ls /home/user/Monochromatic/.git/*timing* | sed 's/.*\///' | sed 's/\.[0-9]*$//' | sort | uniq -c
```

```text
# .git/*timing* at 2027-01-01T15:10-05:00
     32 monochromatic-git-policy-cli-commit-timing.jsonl
     24 monochromatic-git-policy-cli-worktree-add-timing.jsonl
```

The commit service's logs in `/run/user/1000/monochromatic-git-policy-cli/` record
the hand-over route of a worktree whose files wait for the service
(`handed the removal of the worktree ... to the commit service`,
`worktree_remove_hand_over.rs:205`) and the service's own later destroy
(`the ZFS worktree clone at ... is destroyed`,
29 such lines in 62 hand-over lines at 2027-01-01T15:10-05:00).
No line there measures a bound clone's typed removal,
because a bound clone never takes that route
(`SPEC.md:8277`,
`SPEC.md:8690` to `:8691`).
Two removals on 2027-01-01 took 16.8 and 76.6 s on a busy disk,
as the brief says;
the five runs measured here spread 7.68 to 35.48 s,
so single times on this disk are noise and only counts are compared.

## The steps of a removal in source order

For a mounted bound clone the typed removal runs `run_served` in
`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/worktree_copy_forward.rs`.
The wrapper's audit of a typed removal runs first
(`policy_audited.rs::record_audited`):
`removal_facts` (`worktree_audit.rs`) asks `git worktree list --porcelain -z` for the target and
`git status --porcelain=v1 --untracked-files=no` for the changed-path count
(`worktree_audit.rs:274`).
Then `a_typed_removal_of_git_work_refused`
(`worktree_copy_forward_the_removal_a_command_serves.rs:374`) asks for a mounted bound copy its Git-work question:
`the_worktrees_it_takes`,
`git_work_a_removal_would_strand` with `git reflog expire --dry-run --verbose` over references
(`worktree_removal_the_entries_gits_own_expiry_keeps.rs:103` to `:120`),
`git cat-file --batch-check`,
`git rev-list --objects --no-object-names --stdin`
(`worktree_removal_what_no_surviving_name_reaches.rs:338` to `:344`),
and `hidden_edits_beneath`;
when that answer is nothing it also asks `old_half_removed_plain_worktree`
(`worktree_removal_of_a_plain_worktree_old.rs:66`),
which runs `git status --porcelain -z --untracked-files=normal`
(`worktree_removal_only_deletions.rs:128`) and lets Git rewrite the registration's index.
Only then `the_removal_of_a_bound_clone`
(`worktree_removal_of_a_bound_clone.rs`) runs its own order:
`refusals_before_the_removal` (`a_bound_slots_removal_refusals.rs`) asks
`written_trash_refusal` and `the_slot_is_clean`
(`the_slots_cleanliness.rs:150`),
whose content-counting proof
(`worktree_clean_a_removals_proof.rs:230`) hashes every tracked file whose index stat data cannot vouch for,
then runs `scan_for_untracked_file`'s `git ls-files --others --exclude-standard --directory --no-empty-directory -z`
(`worktree_clean_untracked_scan.rs:52` to `:58`).
The opening line is printed (`worktree_removal_said_before_it_runs.rs`) and
`complete_the_bound_clones_removal` (`removal_command_path.rs:167`) runs:
the claim files and the staging folder (`fsync` six times),
the unmount intent (`ZFS_IOC_SET_PROP`) and its receipt wait
(`PROVISIONAL_MOUNT_REQUEST_DEADLINE` 30 s,
`MOUNT_REQUEST_POLL_INTERVAL` 50 ms,
`mount_request_wait.rs:71` and `:79`),
the plan publication,
`holders_after_the_unmount` (`removal_completion_holder_scan.rs:89`,
only without force),
which calls the wrapper's fresh all-namespace scan
(`fresh_holder_scan.rs::holders_of` over `/proc`),
the deferred-origin checks,
`ZFS_IOC_DESTROY`,
the origin `ZFS_IOC_DESTROY_SNAPS`,
the record removals with five `fsync`s,
the Git settle,
the report and `chromapm forget`.

## What the trace counted

One removal of `try-removal-time-1` was traced:

```sh
# main checkout, 2027-01-01T15:15-05:00
strace --follow-forks --relative-timestamps --syscall-times --output=<scratch>/remove-1.strace \
  git -C /home/user/Monochromatic worktree remove \
  /home/user/Monochromatic/.claude/worktrees/try-removal-time-1
```

The trace held 1,034,091 completed syscalls in 32.05 s of wall time
(the shell measured 32.72 s with strace).
Its syscall time by function,
top rows (`futex`,
`epoll_wait` and `wait4` are waiting,
not work):
`newfstatat` 206,793 calls 25.8 s,
`epoll_wait` 157 calls 14.8 s,
`futex` 378 calls 57.8 s (threads overlap),
`wait4` 17 calls 3.6 s,
`getdents64` 59,757 calls 2.6 s,
`readlink` 260,405 calls 2.2 s,
`read` 163,502 calls 2.1 s,
`statx` 104,754 calls 1.2 s.
A single `futex` wait of 10.1 s was the tokio worker keep-alive after the work;
it is no person wait.
ZFS ioctls:
678 in all,
258 `ZFS_IOC_SNAPSHOT_LIST_NEXT`,
213 `ZFS_IOC_OBJSET_STATS`,
202 `ZFS_IOC_DATASET_LIST_NEXT`,
one each of `ZFS_IOC_POOL_GET_PROPS`,
`ZFS_IOC_GET_BOOKMARKS`,
`ZFS_IOC_SET_PROP` (12 ms),
`ZFS_IOC_DESTROY` (298 ms),
`ZFS_IOC_DESTROY_SNAPS` (38 ms).
No `sync`,
`syncfs` or `fdatasync`;
11 `fsync`s,
each under 0.2 ms.

## The wall time by step

Times are from the trace's cumulative relative stamps of process 2619552 and its children.

- `0.012` to `0.440` s:
  wrapper startup and command resolution.
- `0.440` to `0.556` s (0.115 s):
  `git worktree list --porcelain -z` for the audit target.
- `0.577` to `2.048` s (1.471 s):
  `git status --porcelain=v1 --untracked-files=no`
  (20 worker threads statting every tracked file of the clone).
- `2.219` to `2.268` s (0.049 s):
  three small Git reads of references.
- `2.702` to `5.680` s (2.978 s):
  `git reflog expire --dry-run --verbose` over the references:
  1,326 `unlink` calls of lock files,
  each about 2 ms here.
- `5.993` to `6.551` s (0.558 s):
  the second reference and object walk (8,108 `stat` calls of `.git/packed-refs`;
  the wrapper's `objects_no_surviving_name_reaches` runs `git cat-file --batch-check` and `git rev-list --objects`).
- `6.896` to `11.685` s (4.789 s):
  `git status --porcelain -z --untracked-files=normal` of `old_half_removed_plain_worktree`,
  which wrote `index.lock` in 131,072-byte `DIRC` chunks
  and replaced the registration's index.
- `11.685` to `16.160` s (4.475 s):
  the cleanliness proof's in-process content check
  (index read,
  blob reads from the packs,
  file stats through a held folder descriptor).
- `16.160` to `18.997` s (2.837 s):
  `git ls-files --others --exclude-standard --directory --no-empty-directory -z`
  (21,575 `getdents64` and 16,369 `openat` calls).
- `18.997` to `19.032` s:
  opening lines,
  claim files,
  staging folder,
  six `fsync`s,
  then `ZFS_IOC_SET_PROP` (12 ms).
- `19.032` to `19.928` s (0.896 s):
  wait for the root handler's unmount receipt,
  polled every 50 ms.
- `19.928` to `20.476` s:
  plan publication,
  hold checks;
  the first plan file went out at `19.928` s.
- `20.476` to `25.669` s (5.193 s):
  the fresh all-namespace holder scan after the unmount
  (`holders_after_the_unmount`,
  `removal_completion_holder_scan.rs:89`):
  `/proc/<pid>/status`,
  `/proc/<pid>/task/<tid>/mountinfo`,
  `readlink` of task descriptors and namespaces for every readable process.
- `25.670` to `31.359` s (5.689 s):
  the fresh all-namespace scan before the head destroy
  (`refuse_the_holders`,
  `removal_completion_holder_scan.rs:190`),
  the second `holder-scan` read of `/run/git-worktree-clone-mount-results/3203440443283164956.holder-scan` at 25.67 s.
- `31.362` s:
  `ZFS_IOC_DESTROY` (0.298 s).
- `31.831` s:
  origin `ZFS_IOC_DESTROY_SNAPS` (0.038 s).
- `32.021` to `32.035` s:
  record removals with five `fsync`s,
  Git settle,
  staging removal.
- `32.036` to `32.047` s:
  `chromapm forget` (11 ms).

## Four removals without strace

Made from `origin/main` and removed one at least a minute apart
(`git -C /home/user/Monochromatic worktree add -b try/removal-time-<n> ... origin/main`):
removal 2 took 35.48 s,
removal 3 7.68 s,
removal 4 10.25 s,
removal 5 25.76 s.
Adds took 9.97,
17.98,
12.22,
8.08 and 6.17 s.
The spread is this loaded disk's (README's `NNB` and `TVC`:
single times compare nothing;
counts do).

## What a person waits for and what could go afterwards

Every step above lies between the typed line and its answer,
except `chromapm forget`,
which `worktree_copy_forward.rs` runs after the answer.
A plain clean worktree takes a different route:
it is renamed aside and handed to the commit service,
which deletes the renamed folder later (`SPEC.md:5468`,
`worktree_remove_hand_over.rs:118`).
A bound ZFS clone takes no such hand-over:
the typed command unmounts,
scans holders,
destroys the clone and its snapshots,
settles Git and removes its records itself
(`SPEC.md:8690` to `:8691`,
`removal_command_path.rs:167`).
The service's own ZFS removal exists only for a landed or queued clone
(`worktree_remove_hand_over_managed_clone.rs::remove_the_queued_clone`,
`ClaimPurpose::ServiceRemoval`).

If the computer stopped after the command answered nothing remains for a person to finish.
If it stopped between the unmount and the destroys,
the plan written at `19.928` s stands,
and the next removal of that slot resumes it;
the clone is unmounted with its plan,
snapshots,
binding,
registration and staging folder kept
(`removal_entry_unmount_and_plan.rs::the_plan_a_resumed_removal_writes`;
the command's own closing line names the state:
"A removal killed between the unmount and the end of the record leaves that one name on an ordinary checkout until a removal that root serves,
the same one run again included,
ends the record.").

### Could the service do the destroy afterwards?

Yes in the shape the plain route uses:
after the unmount receipt is verified and the plan is published,
the command could queue the destroy of the clone,
its own snapshots and the origin snapshot
and let the service,
or the next command's wake,
do it.
What a person would see:
the slot is unmounted and the plan and records stand,
but the path and its storage stay until the service round runs;
the report of what was destroyed would arrive later,
not in this command.
What a person would lose if the computer stopped in between:
nothing is lost,
because the plan,
binding,
snapshots and registration remain,
and a later round or removal finishes them;
the person loses only the immediate report and the space until then.
What speaks for it:
the plain worktree route already does exactly this hand-over and its decision record
(`doc/decision/cli-git-worktree-removal-not-woken-warning-names-the-way-out.md`) records that a hand-over
needed a wake,
and the merged-clone automatic removal already lets the account's own unforced removal destroy
the clone and its snapshots (`doc/decision/managed-zfs-removal-after-merge-and-cargo-mount-retirement.md`).
What speaks against it:
that same decision keeps the root handler's mount and unmount duties and forbids a fallback to Git;
and `SPEC.md:8690` to `:8691` states that a typed removal destroys the clone and snapshots
in the same invocation and leaves nothing for a second command.

## The single change ranked

Hand the destroy after the unmount to the commit service,
as the plain route does.
On the trace it removes from the person's wait the two post-unmount holder scans (10.88 s),
the `ZFS_IOC_DESTROY` (0.30 s),
the origin `ZFS_IOC_DESTROY_SNAPS` (0.04 s) and the record and settle work
(about 0.4 s):
about 11.6 s of 32.05 s here.
On the busy-disk removals the brief names (16.8 and 76.6 s),
it also removes the ZFS transaction-group waits of the unmount and destroys from the person's wait,
since all of those now run after the answer.
It does not shorten the pre-unmount checks (about 19 s here:
audit and Git-work questions,
the cleanliness proof,
and the unmount receipt wait),
which must stay before the unmount and the claim.
A smaller change that measured well is skipping `old_half_removed_plain_worktree`'s `git status` for a mounted
bound clone:
4.79 s of the trace and the only step that rewrote the clone's index.
Both are suggestions only;
nothing here was changed.
