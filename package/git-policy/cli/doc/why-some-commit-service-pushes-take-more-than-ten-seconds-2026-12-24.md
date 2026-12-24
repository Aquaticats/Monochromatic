# Why some commit service pushes take more than ten seconds

2026-12-24T08:44:29-05:00.

Status:
unapproved and non-final.
Written and measured by one agent round,
and a later round of the same day made the repair and measured it again
("The repair,
and the push of such a commit before and after it").
The sections up to it describe the wrapper before the repair.
Written and measured by the first round.
Done and checked:
the journal count of the task is verified,
the push path in `package/git-policy/cli/src` is read,
the steps of 93 commit-service pushes are timed from Git trace records,
the waiting of a person is measured,
and one slow push is reproduced and timed by its steps.
This page records measurements;
no decision rests on it.

## The count in the user journal

Read with `journalctl --user --output=cat --since 2026-12-23T07:00 --lines 500000` at 2026-12-24T07:40:32-05:00,
1,858 lines match `pushed branch="refs/heads/..." oid=... items=... outcome=done push_ms=...`
on a branch name holding a slash.

- 292 are the first push of their branch and 1,566 are later pushes of the same branch,
  counted by the first appearance of the branch name in the file.
- First pushes:
  median 3,677.5 ms,
  95th percentile 35,607 ms,
  31 over 10 s,
  highest 123,778 ms.
- Later pushes:
  median 3,579.5 ms,
  95th percentile 31,090 ms,
  112 over 10 s,
  highest 193,163 ms.
- All 1,858:
  median 3,597 ms,
  143 over 10 s.
- The 143 over 10 s run from 10,320 ms to 193,163 ms with median 39,730 ms.

The same file holds 407 more `outcome=done` lines whose branch name has no slash,
all `main` or `master`.
Read again with `--identifier=monochromatic-git-policy-cli-service --no-hostname`,
those lines come from services of test fixtures below `/home/user/.cargo/build/`
or `test-fixtures`,
while the slashed pushes come from services of this repository's worktrees.
One slashed push came from another real repository at
`/home/user/temp/agent/odytty-pr-12-maintainer-requested-changes-2026-12-23/odytty`.
Lines with `outcome=skipped`,
`outcome=retrying` or `outcome=failed` are not counted.
The count grows as the journal grows;
the figures name this reading's snapshot.

The `push_ms` field is written by `service_work_drain_pushes_of_each_branch.rs:152`
around the awaited push and logged in line 190,
so it covers everything inside one push of one branch and nothing the command that asked for the commit waited for.

The two line numbers name the code these pushes ran.
The line held no other duration then;
what it holds since is in "What the journal line holds".

## What a push runs

The push of one branch starts in `service_work_pushes.rs:56`.
Its tasks are the following,
in the order they run.
The durations come from 93 pushes of this worktree on 2026-12-24,
each measured with `GIT_TRACE2_PERF` inherited by the commit service:
92 ordinary pushes (12 first,
12 second,
68 later) and one slow reproduction.
The ordinary pushes took 2,859 to 4,810 ms with median 3,282.5 ms.

### Push entry, configuration and planning

- The service reads repository configuration in process,
  through `read_config_snapshot_awaiting` (`config_snapshot.rs:555`),
  called from `push_git_awaiting` (`service_work_git_handlers.rs:269`).
- It fixes the commit to send with a `git rev-parse --verify --quiet refs/heads/<branch>^{commit}`
  in `branch_tip_awaiting` (`service_work_branch_questions.rs:78`),
  called at `service_work_pushes.rs:86`.
- A branch with no upstream asks whether another remote-tracking branch holds the commit:
  `git for-each-ref --contains=<tip> --format=%(objectname) %(refname) refs/remotes/origin/`
  at `deciding_what_a_push_would_send.rs:169`,
  from line 159 and line 317.
- The same first push asks for the branch name again with a second
  `git rev-parse --verify --quiet refs/heads/<branch>^{commit}`,
  at `deciding_what_a_push_would_send.rs:200` and line 340.
- All of this is inside `prepare_push_awaiting`
  (`deciding_what_a_push_would_send.rs:269`),
  called from `auto_push_awaiting.rs:92`.

Measured over 92 ordinary pushes:
40 to 249 ms,
median 65 ms,
90th percentile 108 ms.
The 12 first pushes took 87 to 249 ms with median 106 ms;
the 80 later pushes took 40 to 138 ms with median 63 ms.
The first-push `--contains` question and second `rev-parse` account for that difference.

### The stable transfer directory questions

`verified_transfer_awaiting` (`where_a_service_transfer_starts.rs:257`) runs:

- `git remote get-url --push --all -- origin`,
  from `address_query` at `where_a_service_transfer_starts.rs:32`;
- two `git config --null --list --includes` in parallel,
  from `settings_query` at `where_a_service_transfer_starts.rs:236`.

Measured over 92 ordinary pushes:
25 to 75 ms,
median 37 ms,
90th percentile 58 ms.
The step proves the worktree can serve as a stable working directory for the push.

### The Git LFS settings and the destination's branch list

- `git config --get-regexp <the LFS and remote settings>`,
  in `read_settings_awaiting` (`settings_the_upload_plan_reads.rs:226`),
  called at `lfs_bounded_push.rs:311`.
- `git for-each-ref --format=%(objectname)%09%(symref)%09%(refname) refs/remotes/origin`,
  in `read_tracking_refs_awaiting` (`lfs_destination_confirms_tracking_refs.rs:407`).
- `git ls-remote --heads origin`,
  in `read_destination_heads_awaiting` (`lfs_destination_confirms_tracking_refs.rs:472`,
  the query at line 476),
  reached from `tracking_refs_confirmed_by_awaiting` at line 528 and line 542,
  called by `plan_upload_awaiting` at `lfs_upload_plan_awaiting.rs:151`.

Measured over 92 ordinary pushes:
441 to 815 ms,
median 590 ms,
90th percentile 706 ms.
A separate sample of 25 `git ls-remote --heads origin` runs of this repository took
0.454 to 1.479 s with median 0.618 s.
The step is a second HTTP connection to GitHub on every push,
separate from the push's own connection,
and it exists only for the large-file upload plan.

### The in-process pointer scan and any LFS upload

`narrow_plan` (`exact_large_files_a_push_introduces.rs:41`)
calls the scan at line 196 and `new_pointer_objects` at line 239
with `SCAN_BUDGET` (`large_files_found_in_the_commits_to_push.rs:55`,
3 seconds).
The scan marks every confirmed tracking-ref commit as known in the stop loop at
`large_files_found_in_the_commits_to_push.rs:145`,
then marks the pushed tip at line 148,
and walks only commits not behind those stops.

Measured over 92 ordinary pushes:
the whole section between `git ls-remote` and `git push` took 75 to 753 ms,
median 127 ms,
90th percentile 278 ms.
No `git-lfs` process started in any of those 92 pushes.
The first page push of the day,
with cold caches,
spent 1,740 ms in this gap.
The cost follows the 3,083 confirmed tracking refs,
not the size of the pushed commit;
each stop commit is read to get its committer time.

When the scan cannot answer,
the wrapper runs a `git-lfs` upload instead,
which is the long step of the measured slow push in "What makes a slow push different".

### The push itself

`git push` is started at `lfs_bounded_push.rs:359`,
through `run_bounded_push_awaiting` (`bounded_push.rs:318`)
and the lock clearing in `clearing_locks_around_a_push.rs:78`.
Its arguments come from `push_arguments` (`pushing_a_landed_commit.rs:269`);
the awaited command starts at `auto_push_awaiting.rs:113`,
through `run_push_command_awaiting` at line 188 and `run_push_awaiting` at `lfs_bounded_push.rs:273`.
Hooks are switched off by `hooks_off.rs:53` and line 246,
so the `pre-push` hook `git-lfs install` writes never runs for a service push.

Measured over 92 ordinary pushes:
2,017 to 3,199 ms,
median 2,406 ms,
90th percentile 2,629 ms.
Inside the same trace:

- `get_refs_list`,
  connection and remote-head negotiation:
  792 to 1,806 ms,
  median 1,020 ms.
- `pack_objects`:
  22 to 121 ms,
  median 30 ms.
  The measurement commits changed one small file.
- `receive_status`,
  upload and GitHub's answer:
  1,059 to 1,887 ms,
  median 1,200 ms.

The wait is bounded by the push's stall window of 30 s
(`how_long_a_push_may_show_nothing.rs:63`) and the connected quiet window of 150 s (`longest_waits.rs:595`),
and each query before it by the same 30 s window
(`query_window` at `bounded_query.rs:57`).

### After the push

A first push ends with the push.
A later push runs `pushed_tracking_ref` (`pushing_a_landed_commit.rs:436`)
and `bring_up_to_date_awaiting` (`push_tracking_ref_repair.rs:390`) from `auto_push_awaiting.rs:129` and line 137:

- `git rev-parse --symbolic-full-name --verify origin/<branch>`,
- `git rev-parse --verify --quiet refs/remotes/origin/<branch>^{commit}`,
- `git update-ref -m 'update by push' refs/remotes/origin/<branch> <oid> <old>`.

Measured over 92 ordinary pushes:
1 to 226 ms.
The 12 first pushes took 0.8 to 2.7 ms;
the 80 later pushes took 38 to 226 ms with median 57 ms.

### The sum

For each of the 92 ordinary pushes the sections partition the journal's `push_ms`:
the step sums differ from the journal's whole by less than 0.001 ms.
Median whole:
3,282.5 ms;
the sum of the median sections is 3,278.7 ms.
The service's same round also runs review and kept-reference prune beside the push;
their commands appear in the trace (`show --no-patch --format=%B`,
`rev-list --objects ... --exclude=refs/cli-git/kept/*`,
`cat-file --batch-check=%(objectsize:disk)`),
they are not part of these steps and do not add to `push_ms`.

## The first push and the later push

Measured over 12 first pushes and 80 later pushes:

- First pushes:
  2,964 to 4,170 ms,
  median 3,277 ms.
- Later pushes:
  2,859 to 4,810 ms,
  median 3,287 ms.

The journal over 1,858 pushes agrees:
3,677.5 ms against 3,579.5 ms.
The first push spends 87 to 249 ms on configuration and the two first-push questions;
the later push spends 38 to 226 ms on the three tracking-reference commands.
The task's starting premise,
that a first push takes far longer,
is not what the journal or these measurements show.

## What makes a slow push different

### What the journal shows about the slow pushes

- Slow branches are concentrated in one kind of work:
  `git-policy-cli` branches have 87 slow pushes of 386 (22.5%),
  `music-player` 33 of 895 (3.7%),
  `mvm` 6 of 165 (3.6%),
  `agent` 1 of 28 (3.6%),
  other branches 15 of 374 (4.0%),
  `chromapm` 0 of 8 and `monochromatic-lint` 1 of 2.
- In a sample of all 143 slow commits and 150 randomly chosen quick commits,
  80 of the 143 slow commits (56%) changed at least one blob whose zlib-compressed content is larger than 512 KiB,
  against 7 of the 150 quick commits (5%).
  The common such file is `package/git-policy/cli/SPEC.md`,
  which is about 1.68 MB;
  when a commit adds it as a loose object it compresses to 846,165 bytes,
  and a zlib level-6 compression of its content is 539,356 bytes.
- The other 63 slow commits changed no blob above that cutoff.
  Their branch names and commit contents do not by themselves separate them;
  they were not traced individually.

### One slow push measured by its steps

One commit-service push of `chore/git-policy-cli-measurement-push-steps-bigspec`
took 16,127 ms in the journal and was traced by `GIT_TRACE2_PERF`.
Its one commit changed only `package/git-policy/cli/SPEC.md`.
The steps partition its `push_ms` as follows:

- setup and planning:
  101.7 ms;
- stable transfer queries:
  30.8 ms;
- LFS settings and destination:
  553.5 ms;
- pointer scan and LFS upload:
  12,741.0 ms;
- `git push`:
  2,698.7 ms (inside it:
  `get_refs_list` 1,044.0 ms,
  `pack_objects` 36.9 ms,
  `receive_status` 1,497.6 ms);
- after push:
  1.2 ms.

The long step is pointer scan and LFS upload.
The wrapper's in-process scan took about 0.12 to 0.17 s and declined.
Then `git-lfs push --all origin <branch>` ran for about 12.4 s:
its git-lfs startup took about 0.7 s,
and its child `git rev-list --objects --do-walk --stdin --` together with
`git cat-file --batch-check` ran from 08:28:18.619 to 08:28:30.365,
11.75 s,
in this same trace.

### Why that push fell back to the whole history

- `package/git-policy/cli/SPEC.md`'s new blob is 1,688,918 bytes.
  Its loose object is 846,165 compressed bytes.
- The in-process object reader looks at only the first 512 KiB of a zlib stream:
  `INFLATE_INPUT_LIMIT` is 512 << 10 at `object_shapes_and_zlib.rs:132`,
  and `inflate_zlib` truncates the input to that limit at line 156.
  A loose object whose compressed stream exceeds it fails to inflate.
- `new_pointer_objects` reads each changed blob with `database.read(...)?` at
  `large_files_found_in_the_commits_to_push.rs:228`;
  a `None` makes the scan decline.
  A `Verdict::Decline` at line 237 also declines.
- `narrow_plan` (`exact_large_files_a_push_introduces.rs:41`) maps a declined scan to the unmodified plan at line 51,
  and `run_push_awaiting` then calls `run_upload_bounded_awaiting` at `lfs_bounded_push.rs:339`,
  which runs `git-lfs push`.
- This clone had one unconfirmed tracking ref among its 3,084 tracking refs
  (3,083 were confirmed by `git ls-remote --heads origin` and one was stale).
  `lfs_upload_plan_awaiting.rs:155` sets `full_scan = everything || !evidence.every_tracking_ref_is_confirmed()`,
  so the fallback ran with `--all` (`lfs_upload_plan_itself.rs:118`).
- `--all` makes `git-lfs` walk objects reachable from the pushed ref,
  not only objects not referenced by local remote-tracking refs.
  On this repository's history it listed 2,659 to 2,661 LFS objects.

The cost of that fallback was measured directly,
without an upload,
by `git lfs push --dry-run --all origin <branch>` on this repository:

- `--all`:
  10.7,
  12.8 and 13.2 s over three runs,
  listing 2,659,
  2,659 and 2,661 objects;
- without `--all`:
  1.28 s and 0 objects listed on the same branch.

The trace of the slow push and these dry runs agree:
the fallback is local whole-history scanning,
not a slow `git push` to GitHub.
In the normal pushes `git push` stayed within 2.0 to 3.2 s and
the 25 sampled `git ls-remote` queries within 0.45 to 1.48 s.

What this leaves unmeasured:
the 63 slow commits in the sample without a blob above the 512 KiB cutoff were not traced,
so their split between the 3 s `SCAN_BUDGET` decline
(`large_files_found_in_the_commits_to_push.rs:55` and line 162),
another read refusal,
a failed destination query,
or a rare slow GitHub response is not separated.
The measured slow push is a reproduction,
not one of the journal's 143 pushes.

### What the journal line holds

The pushes counted on this page were logged with the whole `push_ms` and no duration of a step,
so the journal they were read from cannot say which step of one of them was long.
The line now holds,
after `push_ms`,
one whole number of milliseconds for each step:
`plan_ms`,
`verified_ms`,
`lfs_query_ms`,
`pointer_scan_ms`,
`lfs_upload_ms`,
`git_push_ms` and `after_push_ms`.
They add up to `push_ms` but for rounding,
and a step that did not run is 0.
`git_lfs=<word>` says whether `git-lfs` was started and,
when the wrapper's own scan declined,
why.
A try the retry plan makes writes a line with the same fields,
whether it lands or not.
`README.md` of this package explains each field and word.

## Does a person wait for the push

No,
the commit command does not wait for the automatic push:
`commit_command.rs:254` says the push runs after the command returns,
and `service_handoff.rs:10` says the wrapper starts no program and waits for no one.
Measured over the 8 commits of the first round,
the `git commit` command ended 11 to 53 ms after the service's push started
and 1,339 to 3,701 ms before it ended;
the commit command took 1.4 to 3.3 s while the push took 3.0 to 3.5 s.
A push that the person types with `git push` is a different command and waits for itself.

## The repair, and the push of such a commit before and after it

Written by the round that made the repair,
2026-12-24.

A changed blob is now read only as far as a pointer can be long
(`reading_no_further_than_a_short_object.rs`):
a longer one is no pointer,
whether it stands loose,
whole in a pack or as a delta,
so the scan answers and no `git-lfs` starts.

Measured with a typed `git push` of the wrapper built in release form from commit `be07017f58c` (before)
and from the branch `fix/git-policy-cli-a-large-ordinary-file-starts-no-lfs-push` (after),
taking turns,
each push sending one new commit that appends a line to `SPEC.md`
(1,697,673 to 1,697,806 bytes,
850,509 to 850,530 bytes as a loose object)
to the throwaway branch `chore/git-policy-cli-measurement-large-file-lfs-2026-12-24`,
deleted from the remote afterwards.
These are typed pushes,
which a person waits for,
not commit service pushes,
so their `git push` wall time is not the `push_ms` of the other sections and is not comparable with it.

- Before:
  32,277,
  17,542,
  15,600 and 19,868 ms;
  each started `git-lfs`,
  whose `git rev-list --objects --do-walk` walked the history.
- After:
  5,615,
  4,653,
  4,599 and 5,172 ms;
  none started `git-lfs`
  (no history walk in the push's Git trace).

The pairs' ratios,
before to after,
run from 3.4 to 5.7.
The first push was the slowest of its arm and ran before anything had warmed the caches.

### When `git-lfs` still has to scan

The wrapper's `--all` came from one tracking reference the destination did not confirm.
`git-lfs` itself leaves out a tracking reference whose branch the destination no longer names,
and stops at one whose branch it names at whatever commit this clone last saw
(`calcSkippedRefs`,
git-lfs 3.8.1).
So the wrapper now drops `--all` where every unconfirmed branch is gone and at least one reference is confirmed,
and keeps it where a tracked branch stands at another commit on the destination,
or none is confirmed.
It does not ask whether such a commit is merely behind the destination's,
so a branch a teammate moved forward still keeps `--all`.

At 09:47 this clone held 3,109 tracking references,
3,107 confirmed,
one of a branch gone and one of a branch moved,
so the new rule would still have scanned the whole history had the scan declined then.
`git lfs push --dry-run` of this repository at that time,
three runs each,
taking turns:
with `--all` 13,148,
14,844 and 12,477 ms naming 2,659 objects;
without it 1,157,
869 and 898 ms naming none.

## The companion change

Dropping the one unconfirmed reference before computing `full_scan`,
whatever its state,
was not made:
where the branch stands elsewhere on the destination,
`git-lfs` without `--all` leaves out an object that only the stale commit reaches
(`lfs_destination_confirms_tracking_refs_tests.rs`,
`git_lfs_names_what_the_destination_may_lack_in_the_form_the_evidence_chooses`).
