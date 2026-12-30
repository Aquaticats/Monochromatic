# Which older wrapper repairs real use has met, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
Read only:
no case was provoked,
no service was started or stopped,
nothing in `.git` was changed,
and no issue was closed or commented on.

## Sources and version times

- Issues 6383,
  6426,
  6996,
  7022,
  7191,
  7213,
  7263,
  7277 and 7313 were read with `gh issue view <number> --format json` for their number,
  title,
  state,
  body and comments.
- Issues 7213 and 7277 are closed by now (`closedAt` `2026-12-25T15:41:50Z` and
  `2026-12-25T15:41:54Z`) and are left out.
- The user journal was read with
  `journalctl --user --since 2026-12-26 --lines 1000000 --no-pager --output=json --no-hostname`,
  filtered to `SYSLOG_IDENTIFIER` `monochromatic-git-policy-cli` or `monochromatic-git-policy-cli-service`.
  Its rows run from `2026-12-26T05:00:02.186434Z` to `2026-12-30T12:10:38.131687Z`.
- The files starting `monochromatic-git-policy-cli` in `.git` were searched with their rotations:
  `monochromatic-git-policy-cli-commit-timing.jsonl` runs from
  `2026-12-26T20:50:25.283Z` to `2026-12-30T12:24:51.252Z`;
  `monochromatic-git-policy-cli-push-trigger.jsonl` from `2026-11-02T19:48:24.367Z` to `2026-12-30T12:23:06.429Z`;
  `monochromatic-git-policy-cli-worktree-add-timing.jsonl` from
  `2026-11-03T08:55:46.633Z` to `2026-12-30T12:23:02.487Z`;
  `monochromatic-git-policy-cli-worktree-deletions.jsonl` from
  `2026-12-28T19:25:27.885Z` to `2026-12-30T12:01:18.895Z`;
  and `monochromatic-git-policy-cli-audit.jsonl` from `2026-12-28T20:14:30.194Z` to `2026-12-30T10:38:24.975Z`.
- Install times are the commits touching the toolchain lock,
  converted to UTC.
  `git log --follow --summary -- chromapm.lock.json` shows that
  `f6f0e0ef8b9` renamed `toolchain.lock.json` to `chromapm.lock.json` on 2026-12-14,
  so versions before that date are commits touching `toolchain.lock.json`.
- `0.6.1-alpha.61`:
  commit `942e25663fe`,
  `2026-12-04T10:12:53Z`.
- `0.6.1-alpha.62`:
  commit `f0d07e13343`,
  `2026-12-06T17:57:12Z`.
- `0.6.1-alpha.109`:
  commit `0d8ab828765`,
  `2026-12-16T22:06:54Z`.
- `0.6.1-alpha.110`:
  commit `3c0cd287f8f`,
  `2026-12-17T16:28:21Z`.
- `0.6.1-alpha.130`:
  commit `11744a4c279`,
  `2026-12-22T05:33:29Z`.
- `0.6.1-alpha.133`:
  commit `f2f73ecef77`,
  `2026-12-22T09:54:26Z`.
- `0.6.1-alpha.145`:
  commit `e7af0ea6677`,
  `2026-12-25T23:50:57Z`.
- `0.6.1-alpha.147`:
  commit `f5d76e09836`,
  `2026-12-26T11:55:44Z`.
- `0.6.1-alpha.148`:
  commit `83aa7ad8f4b`,
  `2026-12-26T23:59:23Z`.
- `0.6.1-alpha.149`:
  commit `8bed57f3e89`,
  `2026-12-27T09:40:10Z`.
- `0.6.1-alpha.150`:
  commit `ddd5358b4c1`,
  `2026-12-28T12:59:49Z`.
- `0.6.1-alpha.151`:
  commit `9bcc7d5110e`,
  `2026-12-29T10:27:18Z`.
- `0.6.1-alpha.152`:
  commit `5406e15a8d9`,
  `2026-12-30T01:25:29Z`.

## Issue 6383: met in part

Title:
`Review and merge the Git wrapper's guard against discarding work (held)`.

The repairs named by the issue and its comments are:
`66d4fb87655` and `33cf2f34383` in `0.6.1-alpha.61` (`942e25663fe`);
`874f4a832bd` and `04de0369a3` in `0.6.1-alpha.62` (`f0d07e13343`);
`cf852f4a510`,
`e92de9ef453` and `073c13b75db` in `0.6.1-alpha.110` (`3c0cd287f8f`);
and `852c4cc2843` and `cc8e389d29b` in `0.6.1-alpha.151` (`9bcc7d5110e`).
`git log main --format='%h %cI %s%n%b'` shows `cc8e389d29b` says
`run the discarded-copies pass in the service upkeep` and `Refs #6383`.

The discarded-copy upkeep part was met and went well.
At `2026-12-29T10:27:19.395Z`,
installed `0.6.1-alpha.151`,
`monochromatic-git-policy-cli-audit.jsonl` has 55 rows whose fields are
`"form":"PruneDiscarded","outcome":"pruned","reason":"age","limit":30`.
The first names `<checkout>/.git/monochromatic-git-policy-cli/discarded/2026-11-04T03-16-01`
and the last names `<checkout>/.git/monochromatic-git-policy-cli/discarded/2026-11-14T01-30-40`.
All 55 rows have `"outcome":"pruned"`,
with no other outcome,
so the upkeep pass removed the old discarded copies it named and reported no failure.
This is the part the issue's 2026-12-29 comment describes:
`The copies that earlier releases set aside go after 30 days, by the commit service's own upkeep`.

The guard states themselves are not met in the retained logs.
In the audit file,
`jq` gives 8 `CheckoutPaths` rows with `"outcome":"rejected"`:
7 have `"dirty":true` and one has `"dirty":null`;
none has `"dirty":false`.
The repaired refusals `hiddenByAMark` and `submoduleWork` record their audit rejection with `Some(false)` at
`package/git-policy/cli/src/running_every_check_in_order/the_built_in_policies/`
`policy_linked_worktree_entries_in_the_way_refusal.rs:242` through `:257`,
and no audit row carries `hiddenByAMark`,
`submoduleWork` or `nestedRepositories` facts.
The audit file also has no `Clean` or `CleanIgnored` form,
so the `git clean` nested-repository case of `852c4cc2843` has no audit row.
Searches of the journal and all those JSONL files for `nested repository`,
`assume-unchanged`,
`skip-worktree` and `outside the worktree` matched nothing.
The audit log starts at `2026-12-28T20:14:30.194Z`,
and the journal at `2026-12-26T05:00:02.186434Z`,
so the earlier fault states and the December 4 and 17 installs precede the retained logs.

## Issue 6426: not met in the retained logs

Title:
`git-policy-cli: held branches for a push of an unchecked-out branch,`
`the relink wake, the landing, the retiring service and the stopped push,` `with their review state`.

The commits carrying `Refs #6426` in `git log` are
`71bd7ac7b1b` and `11a07721603` in `0.6.1-alpha.130` (`11744a4c279`),
and `67730806571`,
`2e367e84490` and `c36d9946e6a` in `0.6.1-alpha.151` (`9bcc7d5110e`).
The issue's 2026-12-28 comment also names `97de3f20596` and `3a12c27855` on main and installed `0.6.1-alpha.150`.

The retry-plan repair records an error when a push's end notice cannot be written:
`the failed push of {commit} ... could not be recorded for the person` and
`the skipped push of {commit} ... could not be recorded for the person`
(`service_work_drains_awaiting_the_due_push_retries.rs`,
seen in `git diff 71bd7ac7b1b^ 71bd7ac7b1b`).
Searches of the journal and all the JSONL files for `could not be recorded for the person`,
`failed push of` and `skipped push of` matched nothing.
A positive control in the journal is the real stalled push at `2026-12-26T06:41:13.991907Z`,
installed `0.6.1-alpha.146`,
with `outcome=retrying` and the sentence
`The push is queued: the commit service keeps it in its retry plan and tries it again`;
the same branch then has `outcome=done` at `2026-12-26T06:41:17.225205Z`.
That shows retry-plan lines exist in the log,
but it is the stall path,
not the refused notice write the repair protects.

The typed-push repair prints,
from `git show 67730806571`,
`{branch} was fast-forwarded to it.`,
`{branch} and the worktree were fast-forwarded to it.` and
`is not moved because the operation would find a tip it does not expect at its end`.
Searches of the journal and all the JSONL files for `fast-forwarded to it`,
`was fast-forwarded`,
`and the worktree were fast-forwarded`,
`published reconcile merge`,
`is rebasing`,
`is bisecting` and `is not moved` matched nothing.
The only alpha.151 push of a branch not checked out that the journal shows is a test fixture:
at `2026-12-29T12:38:59.365854Z` the wrapper logs `git fetch --no-tags origin ... said: From ../remote`,
and at `2026-12-29T12:39:08.104344Z`,
installed `0.6.1-alpha.151`,
it logs `pushed branch="refs/heads/feature" ... outcome=done push_ms=18`.
Its remote is `../remote`,
so this is not real use.
The issue's own comments say the F18 repair had not reached the installed
wrapper on 2026-12-22 and the typed push had no trial on a newer release on 2026-12-15;
the fault times precede the retained journal,
while the alpha.151 window from `2026-12-29T10:27:18Z` to
`2026-12-30T12:10:38.131687Z` is covered and shows no real use of it.

## Issue 6996: met in part

Title:
`git-policy-cli: every command tries to remove a held worktree and prints` `a line for each leftover staging record`.

The repair commit with `Closes #6996` is `1f660d80b36`,
merged by `a8401087369`,
in `0.6.1-alpha.110` (`3c0cd287f8f`).
The staging-count line of the issue's case was repaired by `70aab3b2f3c`,
whose message names issue `6987`,
in `0.6.1-alpha.109` (`0d8ab828765`),
merged before the `1f660d80b36` repair.

The counted staging notice part was met and went well.
The service journal has 8 real removal reports with
`Git checked other staging entries of this repository (1); list any that remain with`
`git monochromatic-git-policy-cli doctor` from `2026-12-27T03:45:40.254754Z` to `2026-12-28T10:42:44.292075Z`,
installed `0.6.1-alpha.148` and `0.6.1-alpha.149`.
The first at `2026-12-27T03:45:40.254754Z` continues:
`Git removed the empty staging folder monochromatic-git-policy-cli-staging-<staging-id> and its claim`,
then `the ZFS worktree clone at ci-core-exec-no-rust-landing (dataset <dataset>) is destroyed,`
`with 1 of the snapshot(s) this removal recorded.` Six of the eight end with the clone destroyed;
the other two end with `is removed from its slot and its Git entry, and its destruction is owed`.
All show the one counted line rather than one line per staging record,
so this part of the issue's own case is met.

The held-worktree skip,
retry and one-line holder notice of `1f660d80b36` are not met in the retained logs.
Searches of the journal and all the JSONL files for `held worktree`,
`held-worktrees`,
`still held by the programs recorded`,
`recorded for it` and `holder(s)` matched nothing,
and `monochromatic-git-policy-cli/held-worktrees` in the main checkout's `.git` is empty.
The issue's 2026-12-18 comment says its alpha.110 trial planted the held record in a throwaway repository,
so that trial is not real use.
The concrete fault is dated 2026-12-16 in the issue,
before the journal starts on `2026-12-26T05:00:02.186434Z`,
so I could not search the fault's own time.
The holder notice is written to standard error by `wrapped_command_notices_snapshots_and_manual_push.rs:427`,
so its absence from the journal cannot prove that no person met it.

## Issue 7022: not met in these logs

Title:
`ssg-aquati.cat: a commit that only moves line breaks marks posts as updated and reorders the front page`.

This is not a Git wrapper repair.
Its repair commits are `bfef3b9480f`,
`76133997ece`,
`4542af2544d` and `007aac4dd11`
(`git log main --grep=7022`),
and `git show --stat 007aac4dd11` names only `package/ssg/aquati.cat/README.md`,
`package/ssg/aquati.cat/src/lib/git-dates-words.ts` and its unit test.
The issue's 2026-12-19 comment says it stays open until a published site build carries the commits.
The wrapper journal and wrapper log files cannot show a site build,
so no wrapper real use of this repair is met in the logs read.

## Issue 7191: not met in the retained logs

Title:
`git-policy-cli: removing an unmounted settling clone discards its registration and leaves its dataset`.

The repair `2d3147fc104` is in `0.6.1-alpha.133` (`f2f73ecef77`).
The issue was created at `2026-12-22T09:02:48Z`,
before the install at `2026-12-22T09:54:26Z`,
and both precede the retained journal and the audit log.

Searches of the journal and all the JSONL files for the repair's refusal and the old cleanup line,
`unmounted from its slot`,
`clone bound to the slot` and `removed the cut-off folder` matched nothing.
The unmounted-clone state itself appears in the journal,
but not on this removal path:
10 lines say `is a ZFS clone that is not mounted`,
for example at `2026-12-28T11:00:21.215938Z`,
installed `0.6.1-alpha.149`,
and they say the build-directory fill was left pending until the clone is mounted again.
Searches also found 48 lines at `2026-12-26T11:55:45.851731Z`,
installed `0.6.1-alpha.147`,
reading
`removed the cut-off add record of \`<slot>\`: no clone, no snapshot, no registration, no mount and no folder is left`;
those are the unfinished-add sweep of `c059fcf689c`, not the removal of an unmounted settling clone repaired here.
The audit log has 78 `WorktreeRemove` rows,
but their facts hold only `worktree`, `force`, `head`, `changed` and `counted`,
with no state naming an unmounted clone. The fault on 2026-12-22 precedes the retained logs,
so I could not run the search over its own time; the alpha.133 window from `2026-12-26T05:00:02.186434Z` to
`2026-12-30T12:10:38.131687Z` has no matching line.

## Issue 7263: not met in these logs

Title:
`crate-release-await gives up when GitHub has no machine for a build job`.

This is not a Git wrapper repair.
Its repair commit is `98283bb7c4c`,
and `git show --stat 98283bb7c4c` names only files under `package/crate-release/cli/src/`.
The issue's 2026-12-23 comment says `Not seen yet: the command doing it on a live run.`
The wrapper journal and wrapper log files hold no line from `crate-release-await`,
so no wrapped real use of this repair is met in the logs read.

## Issue 7313: not met in the retained logs

Title:
`A merge wrote conflict markers into files nobody was editing`.

The repairs in `0.6.1-alpha.145` (`e7af0ea6677`) are `3a1683886bc`,
`ce1b36fd233`,
`018271bd7c9`,
`a31818aa87f` and `14e6794c033`.
`c059fcf689c` also carries `Refs #7313` in `0.6.1-alpha.147`,
but its change and message are the cut-off add record sweep,
not this issue's merge markers or stale paths.

Searches of the journal and all the JSONL files for the repair's words,
`holds what commit`,
`keeps this one`,
`takes the merged content`,
`conflict markers`,
`holds the content of an earlier commit`,
`settled the owed index record` and `record of its owed index update`,
matched nothing.
The journal does contain 48 lines from `c059fcf689c` at `2026-12-26T11:55:45.851731Z`,
installed `0.6.1-alpha.147`,
beginning `the unfinished add settle: ... removed the cut-off add record of ...`,
but those show only the add-record sweep and no part of the merge-marker case.
A positive control for merge messages is in the journal itself:
it has `word-level merge: ...` lines,
and the timing log has thousands of `"outcome":"landed"` records with `policy entry write` spans,
so those logs do receive merge and policy work;
none records a stale-path keep or an owed-index settlement.
The merge notice is written to standard error by `merge_isolation_apply.rs:359` from the lines of
`merge_isolation_apply_moved.rs:136`,
which the journal does not keep,
so the search cannot show whether a person saw the notice.
The issue was filed at `2026-12-25T08:57:10Z`,
before the alpha.145 install at `2026-12-25T23:50:57Z` and before the journal starts at `2026-12-26T05:00:02.186434Z`,
so the fault's own time is not covered;
the post-install window to `2026-12-30T12:10:38.131687Z` has no matching line.
