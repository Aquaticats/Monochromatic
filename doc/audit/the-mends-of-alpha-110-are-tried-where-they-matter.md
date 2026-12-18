# The mends of alpha.110 are tried where they matter

Unapproved and non-final:
a Pi writer session ran the checks below on 2026-12-17 and 2026-12-18,
changed no wrapper code,
closed no issue,
posted no comment,
built no release and dispatched no workflow.
The owner has not reviewed this report.
The installed wrapper is 0.6.1-alpha.110
(`git --version` printed `git version 2.56.1` and
`monochromatic-git-policy-cli 0.6.1-alpha.110, shadowing git at /usr/bin/git`).
Every probe ran under `systemd-run --user --scope --slice=agent-work.slice`
in a throwaway repository under the run's scratch folder,
with its own `HOME` and `XDG_RUNTIME_DIR` and without `DBUS_SESSION_BUS_ADDRESS`.
No probe ran in this checkout,
and none changed code or ZFS.

## Issue 6993: two merges at once in one checkout

The owner's decision is recorded in
[`doc/decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md`](../decision/cli-git-a-merge-in-conflict-is-parked-and-built-files-are-built-again.md).
The owner asked:
"Also,
make the wrapper don't blow up when running 2 merges at once,
even if conflicts."
The owner chose "Park it,
land it later" for a conflict in the main checkout,
and the record keeps `git merge --abort` mended as well.

The throwaway repository's `main` changed `shared.txt`,
branch `clean` added `clean.txt`,
and branch `conflict` changed `shared.txt`.
Both `git merge --no-edit ...` commands were spawned in the same event-loop tick,
one for `clean` and one for `conflict`.
Two rounds ran;
the second spawned `conflict` first.

Round 1 came back:

- `clean`:
  exit 0,
  stdout `Merge made by the 'ort' strategy.` and the `clean.txt` diffstat.
- `conflict`:
  exit 1,
  stderr starting `monochromatic-git-policy-cli: git merge conflict: merging it into main conflicts in shared.txt,
  so this merge is parked on refs/cli-git/kept/... and this command exits 1. main has not moved and nothing of this merge is in the checkout.`
- After both:
  `main` moved to the merge commit,
  `git write-tree` equalled `git rev-parse HEAD^{tree}`,
  `git status --porcelain=v2 --branch --untracked-files=all` listed no changed or untracked path,
  `git ls-files --unmerged` was empty,
  `.git/MERGE_HEAD` was absent,
  `shared.txt` held `main shared`,
  `clean.txt` held `from clean`,
  and no file held conflict markers.
- `git monochromatic-git-policy-cli parked-merges` printed `1 parked merge.`,
  naming `conflict` into `main`,
  `conflicts: shared.txt`,
  and the side ref under `refs/cli-git/kept/`.
- The merge record directory held only the parked merge's own records;
  no index lock remained.

Round 2,
with the conflicting merge spawned first,
came back with the same endings,
the same clean index equal to `HEAD^{tree}`,
one parked merge,
and no conflict markers.
Nothing was wrong in either round.

## Issue 6995: a commit when a thread start is refused

The throwaway repository had four tracked files,
`a.txt` to `d.txt`.
A warmup explicit-path commit through the wrapper started the commit service
outside the small scope.
Then `git commit --message=small-limit-plain -- a.txt b.txt c.txt d.txt`
ran inside
`systemd-run --user --scope --slice=agent-work.slice --property=TasksMax=5 --property=IOWeight=1`
with the fixture's wrapper environment.

The number was 5.
A scan at `TasksMax=4` refused required child program starts
(`[startRetry] starting /usr/bin/git was refused for lack of processes ...
The start was refused 15 times over 4632 ms after the first refusal`)
and did not land a commit.
A scan at 5 was the smallest cap at which the commit landed while pack worker thread starts were refused;
the traced scan at 7,
6 and 5 each landed and each recorded a refused thread start.

The plain run at `TasksMax=5` exited 0,
printed only `[main <short>] small-limit-plain` on stdout,
and printed nothing on stderr.
HEAD moved to the new commit,
`git show --stat` listed the four files changed,
and `git status --porcelain=v1` was clean.

A traced repeat at the same `TasksMax=5`,
with `strace -f -e trace=clone,clone3` outside the scope,
also exited 0 and printed `[main <short>] small-limit-strace`.
Its trace recorded two `clone3(...CLONE_THREAD...) = -1 EAGAIN
(Resource temporarily unavailable)` calls during the commit,
beside successful thread starts and the following Git child steps.
The commit did not panic and printed no internal error or refused-thread message.
Nothing was wrong.

## Issue 6996: a held worktree is not tried again by ordinary commands

A throwaway repository was made on the ordinary route,
not the ZFS clone route.
`git worktree add -b topic ...` through the wrapper succeeded
and wrote its wrapper creation record.
A `tail -f` process kept `tracked.txt` open in the worktree
while its working folder stayed outside.

First the removal itself was made held.
`git worktree remove <worktree>` exited 1 and said
`monochromatic-git-policy-cli: refusing to remove the worktree ...:
process <pid> has a file open in it, though its working folder is elsewhere, ...
Nothing was removed.`
The worktree stayed,
and the commit service log did not change.

The ZFS clone route is the only writer of a `held-worktrees/<slot>.held` record,
and a ZFS change on this host is forbidden to the run.
To test the installed release's held-record gate in the throwaway repository,
I wrote that record in the installed release's format at
`<common Git dir>/monochromatic-git-policy-cli/held-worktrees/topic.held`,
naming the live `tail` process with birth identity `none`.
This is a stand-in for the record the ZFS clone removal writes;
the real ZFS clone removal was not run.

With that record while `tail` lived:

- `git status --porcelain=v1 --untracked-files=all` exited 0 with no output.
- `git log --oneline -3` exited 0,
  printed the two commits,
  and printed one line on stderr:
  "monochromatic-git-policy-cli:
  1 held worktree(s) are left in place while the programs holding them run;
  list them with `git monochromatic-git-policy-cli doctor`".
- The worktree and the held record still stood,
  the work queue's pending,
  claimed and failed folders held no removal item,
  and the commit service's log file was byte for byte the same before and after the two commands.

So neither ordinary command tried the removal again,
and the commit service stayed quiet.
After `tail` was stopped and `git status` ran once more,
the held record was cleared and the service log gained a removal line,
showing the retry was handed over only once the recorded holder was gone.
That service removal then failed in this ordinary fixture
with `this command runs in a repository without a worktree`;
no conclusion about the held period rests on that last line.

## Guards

No code or guard was added,
removed or changed by this run,
so no guard could be shown red and restored.
No package build,
lint or test suite was run,
because no source,
test or package manifest changed;
every check above is a real invocation of the installed release.

## Left out and disagreements

- The real ZFS clone removal that writes a `held-worktrees` record was not run,
  because creating or changing a ZFS clone on this host is forbidden to the run.
  Issue 6996's held-period result therefore rests on a real open-file held removal
  plus the wrapper's own held-record format planted with a live holder process.
- During issue 6996 I ran `git monochromatic-git-policy-cli doctor` once for its holder listing.
  Its output hit the command buffer limit and it was ended by the terminator,
  and its output showed it opened `/dev/zfs`,
  which the run rules forbid a host probe to open.
  I did not run it again and no conclusion rests on it.
- No package build,
  lint or test was run,
  because no code or test changed.
- No processes of the probes remain running:
  each probe stopped its commit service,
  stopped its holder process,
  and the only process matching the run's scratch name is this run's own driver.

<!-- monochromatic-lint-disable markdown/semantic-line-breaks, markdown/semantic-line-breaks-at-no-boundary -- the report format requires one physical line per issue -->
## One line for each issue

6993 | used | Two merges started in one throwaway checkout ended with the clean merge landed, the conflicting merge parked with exit 1 and nothing changed, index equal to HEAD^{tree}, no MERGE_HEAD and no conflict markers; the owner's decision record quotes "make the wrapper don't blow up when running 2 merges at once, even if conflicts" and parks a conflict in the main checkout.
6995 | used | At TasksMax=5 the explicit-path commit exited 0 and printed "[main <short>] small-limit-plain" with empty stderr while strace recorded two clone3 CLONE_THREAD starts refused with EAGAIN and the commit landed; TasksMax=4 refused a required child program start instead.
6996 | used | A removal held by a live tail with a file open stayed in place, ordinary git status and git log did not retry it, the commit service log stayed byte for byte unchanged and log printed one held-worktree line; the held record was planted in the installed format because the ZFS clone route needs a forbidden ZFS change, and after the holder ended the next status cleared it and handed the retry over.
