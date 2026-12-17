# GitHub rejects a Git 2.56.0 push with GH009 while retaining the local commit

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/push/push_retry_failure.rs` is now `package/git-policy/cli/src/pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/push_retry_failure.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `7aed534464`.

Note 2026-11-09T16:50:29-05:00:
`package/git-policy/cli/src/native/auto_push.rs` is now `package/git-policy/cli/src/native/push/auto_push.rs`,
moved 2026-11-03 in `d88fd7ab2a`.

## Symptom

On 2026-10-15,
auto-pushing commit `634b29b15e99197040ad12529cce848258f5a57c` failed with:

```text
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
 ! [remote rejected]       main -> main (pre-receive hook declined)
cli-git: commit saved locally, but auto-push to origin failed; run `git push` when ready.
```

The commit command completed successfully because the commit was saved locally.
A direct remote query still returned its parent,
`6d81bcc32121e4fc8c14ba6975b88c222d5ee0c4`.
This was an actual remote rejection,
separate from the advisory [push-wait notice](cli-git-push-wait-notice.md).

## Root cause boundary

The remote reported failure of its LFS integrity check.
The underlying GitHub server condition is unknown;
later success does not identify that cause.
A Git LFS maintainer attributes this diagnostic to GitHub in
[git-lfs/git-lfs issue 4787](https://github.com/git-lfs/git-lfs/issues/4787#issuecomment-995811913).
The deciding GitHub service implementation was not available for inspection.
No claim about its internal validation algorithm or a local LFS defect is established.

The local commit-preservation behavior is explicit in `package/git-policy/cli/src/native/auto_push.rs:265`:

```text
// package/git-policy/cli/src/native/auto_push.rs:265
///   The commit has happened by the time this runs and Git ignores a post-commit hook's status,
///  so a failed push or a failed coordination is printed and returned as `Failed`, and never fails the commit.
```

`package/git-policy/cli/src/native/auto_push.rs` moved on 2026-11-03 to
`package/git-policy/cli/src/native/push/auto_push.rs` in `d88fd7ab2a` (refactor(git-policy-cli):
move the push modules into a push folder).

The failure note is declared separately in `package/git-policy/cli/src/native/auto_push.rs:45`:

```rust
// package/git-policy/cli/src/native/auto_push.rs:45
pub const PUSH_FAILED_NOTE: &str =
    "cli-git: commit saved locally, but auto-push to origin failed; run `git push` when ready.";
```

The repository-owned wrapper source was inspected at the failed commit.
No third-party client patch was implicated by this evidence.

## Verification

The forwarded Git version was `2.56.0`.
The command entry was `.cache/cli-git-bin/git`.
GitHub's server version was not exposed.
The rejected commit changed only a TypeScript test and its Markdown handover.
That observation does not establish which historical LFS references the remote attempted to validate.

The following commands were run from the repository root:

```sh
# Repository root: read the actual remote instead of relying on a cached tracking ref.
git --version
git show --stat --oneline 634b29b15e
git ls-remote origin refs/heads/main
git rev-parse HEAD
```

Observed failure:

- The commit's automatic push returned `GH009` and a rejected remote update.
- The direct remote query still named the parent while local `HEAD` named the saved commit.

Observed success:

- One subsequent ordinary `git push origin main` exited zero.
- A fresh remote query and local `HEAD` both named `634b29b15e99197040ad12529cce848258f5a57c`.

No deliberate reproduction of the remote failure was available.
These are incident observations,
not a deterministic reproducer or a guarantee that retry always succeeds.

### A harness that reproduces the shape of the refusal and its clearance

Recorded 2026-11-29T22:44:00-05:00,
run by the round that wrote this section.
Approved by nobody;
the owner declares the work complete.

What it is:
a bare repository of the harness's own,
whose `pre-receive` hook prints the two lines the captured refusal printed and exits 1.
Git composes the third line,
` ! [remote rejected] <old> -> <new> (pre-receive hook declined)`,
from the hook's status and the ref it was given,
so the three lines a person reads need no GitHub and no Git LFS object.
A first push carries one commit into the bare repository with no hook in place,
which is the control that shows the harness can push at all;
the hook is then written,
the next commit is refused twice,
and the third attempt lands after the hook is moved aside.

What it shows:
the words of the refusal,
a nonzero exit status,
the local commit kept,
the remote ref unmoved,
and the same commit landing when the hook stops declining it.
What it does not show:
what GitHub's check reads.
The hook is a stand-in that says the same words,
and nothing in this record about GitHub's cause rests on it.

Run it with a `PATH` whose `git` is the Git you mean.
In this repository's shells `git` is the wrapper,
whose commit service answers a commit with waits of its own,
and the harness is meant to measure Git and not the wrapper.

```bash
# harness-refusal-shape-and-clearance.sh
# Run as: PATH=/usr/bin:/bin ./harness-refusal-shape-and-clearance.sh <working folder>
set -euo pipefail

work=$1
mkdir --parents "$work" "$work/client"
git init --quiet --bare "$work/refuser.git"
git init --quiet --initial-branch=main "$work/client"
cd "$work/client"
git config user.name "Harness"
git config user.email "harness@example.invalid"
git remote add origin "$work/refuser.git"

echo one > one.txt
git add one.txt
git commit --quiet --message "one" one.txt
git push --quiet origin main
parent=$(git rev-parse HEAD)
echo "== the first push landed, remote main is $(git ls-remote origin refs/heads/main | cut --fields=1)"

# The two lines the hook prints are the two `remote:` lines of the captured refusal, copied from the commit
# service's journal line of 2026-11-27T17:43:56-05:00.
cat > "$work/refuser.git/hooks/pre-receive" <<'HOOK'
#!/bin/sh
echo "error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support." >&2
echo "pre-receive hook declined" >&2
exit 1
HOOK
chmod 0755 "$work/refuser.git/hooks/pre-receive"

echo
echo "== attempt 1: the hook declines"
echo two > two.txt
git add two.txt
git commit --quiet --message "two" two.txt
refused=$(git rev-parse HEAD)
set +e
git push origin main > "$work/attempt-1-refused.txt" 2>&1
status1=$?
set -e
cat "$work/attempt-1-refused.txt"
echo "exit status: $status1"
echo "local head:  $refused"
echo "remote main: $(git ls-remote origin refs/heads/main | cut --fields=1)"
echo "parent was:  $parent"

echo
echo "== attempt 2: the same refusal again, the hook still in place (the control: one try says nothing)"
set +e
git push origin main > "$work/attempt-2-refused-again.txt" 2>&1
status2=$?
set -e
cat "$work/attempt-2-refused-again.txt"
echo "exit status: $status2"
echo "remote main: $(git ls-remote origin refs/heads/main | cut --fields=1)"

echo
echo "== attempt 3: the hook moved aside, the same commit pushed again"
mv "$work/refuser.git/hooks/pre-receive" "$work/refuser.git/hooks/pre-receive.declined"
set +e
git push origin main > "$work/attempt-3-cleared.txt" 2>&1
status3=$?
set -e
cat "$work/attempt-3-cleared.txt"
echo "exit status: $status3"
echo "remote main: $(git ls-remote origin refs/heads/main | cut --fields=1)"
echo "local head:  $(git rev-parse HEAD)"
```

Its own run,
on a throwaway folder under this round's scratch,
with Git `2.56.1`:

```text
== the first push landed, remote main is bf3490b9608f7f9c625f54140f9fcb373b98ba19

== attempt 1: the hook declines
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
remote: pre-receive hook declined
To .../fixture-refusal-and-clearance-2026-11-29-f/refuser.git
 ! [remote rejected] main -> main (pre-receive hook declined)
error: failed to push some refs to '.../fixture-refusal-and-clearance-2026-11-29-f/refuser.git'
exit status: 1
local head:  5dc0b04a80bb684c06a46fb943278598393b0baf
remote main: bf3490b9608f7f9c625f54140f9fcb373b98ba19
parent was:  bf3490b9608f7f9c625f54140f9fcb373b98ba19

== attempt 2: the same refusal again, the hook still in place (the control: one try says nothing)
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
remote: pre-receive hook declined
 ! [remote rejected] main -> main (pre-receive hook declined)
exit status: 1
remote main: bf3490b9608f7f9c625f54140f9fcb373b98ba19

== attempt 3: the hook moved aside, the same commit pushed again
To .../fixture-refusal-and-clearance-2026-11-29-f/refuser.git
   bf3490b..5dc0b04  main -> main
exit status: 0
remote main: 5dc0b04a80bb684c06a46fb943278598393b0baf
local head:  5dc0b04a80bb684c06a46fb943278598393b0baf
```

Two details of that output the harness does not reproduce byte for byte:
Git `2.56.1` ends the two `remote:` lines with spaces of its own
(`cat --show-all` shows them),
and the captured refusal's copy in this file carries none,
so a reader comparing the two compares words and not padding;
and the `To ...` lines name the harness's own path,
which is cut here.
The `! [remote rejected]` line prints the two refs with one space in the harness,
because both are `main`,
and with the wide gap of the capture when the two refs differ in length.

## Verified recovery

After verifying that the local commit was absent remotely,
the ordinary push succeeded without changing commits,
LFS configuration,
or repository history:

```sh
# Repository root: retry only the intended branch and verify the resulting ref.
git push origin main
git ls-remote origin refs/heads/main
git rev-parse HEAD
```

The retry can transfer the pending branch updates and remains subject to concurrent branch movement.
It does not diagnose or repair an unknown service-side condition.

## Counts and clearances measured on 2026-11-29

Recorded 2026-11-29T22:44:00-05:00.
Unapproved and non-final as a record.

This section continues this file's `GH009` sightings with the figures the planning page measured and the
re-readings this round made.
It sits after "Verified recovery" and before "What does not work" so that the seven sections keep the order the
skill lists them in.
The figures are here rather than beside the sighting of 2026-11-27 because another round's branch writes its own
section at that place,
and two sections added to one place merge into a conflict.

### The boot whose figures this record rests on

The only count of `GH009` refusals on record here came from one boot's user journal,
which the planning page read with a bounded `journalctl --user --since "2026-11-26 00:00"`
in the window 2026-11-26T09:53:47-05:00 to 2026-11-27T03:21:07-05:00.
Its journal is no longer retained,
so every figure in this section is copied from [the planning page][the gh009 planning page],
and none of them can be taken again from the journal.
The copies are what this record keeps,
because an external tool's quirk goes into this family and never into another record alone
(`AGENTS.md` rule `DL3`).

- `211113` journal lines held `1311` push records,
  `pushed branch="..." oid=... items=N outcome=...`.
- By outcome:
  `1203` landed,
  `61` were retried,
  `34` were skipped with nothing sent,
  and `13` failed.
  All `13` failures are the readable `GH009` shape.
- The `61` by cause:
  `9` carried `GH006: Protected branch update failed`,
  `49` were a server's pre-receive refusal whose reason is `failed` and whose output holds no code,
  and `3` were a push that stalled or was offline.
- The `13` fall between 2026-11-26T20:12:53-05:00 and 2026-11-27T03:19:13-05:00,
  and the `49` between 2026-11-26T16:46:32-05:00 and 2026-11-27T03:10:02-05:00,
  interleaved:
  `20:12:53` readable with `20:13:04` unreadable,
  `21:26:20` with `21:26:21`,
  `01:25:57` with `01:27:29`.
- The boot held `70` lines about a planned retry,
  which is not the count of the `61` records whose outcome is `retrying`,
  and what the difference was cannot be told now.
- Push times ran from `2.0` to `601.7` seconds with a median of `4.2`.

What is gone,
measured this round:
`journalctl --user --list-boots` now answers one boot,
whose first entry is 2026-11-29T11:22:35-05:00,
where the planning page read three on 2026-11-29 with the earliest at 04:19:27.
Neither the boot of 2026-11-26 nor the boot that started at 04:19:27 survives,
so the boot's figures have one copy and this record is it.

### What the retained journal holds now

Read at 2026-11-29T22:12:01-05:00,
with a command bounded by `--since` and by that boot's own last entry:

```sh
# Bounded by --since and by the boot's own last entry.
journalctl --user --since "2026-11-29 11:22:35" --no-pager --output=cat
```

- `279481` lines;
- `635` lines holding `pushed branch=`,
  of which `423` carry the record shape `items=N outcome=...`:
  `393` `done`,
  `58` `skipped`,
  `1` `retrying`,
  and none `failed`;
- no line holds `GH009`,
  `GH006` or `pre-receive hook declined`
  (`grep --count --extended-regexp -e GH009 -e GH006 -e 'pre-receive hook declined'` answers `0`).

The `1` retrying record names a cause no refusal explains:
it says the ref named no commit in this repository when the push read it.
That no refusal was recorded in this window is not evidence that no refusal happened in it:
the window is one boot and holds no `GH009` at all.

### What the refused pushes carried

Measured this round on 2026-11-29:

```sh
# Repository root: the patterns and the store this repository's LFS holds.
grep -c 'filter=lfs' .gitattributes             # 8, at .gitattributes:3 to .gitattributes:10
find "$(git rev-parse --git-common-dir)/lfs/objects" -mindepth 3 -maxdepth 3 -type f | wc --lines   # 2180
du --summarize --block-size=1 --apparent-size "$(git rev-parse --git-common-dir)/lfs/objects"        # 362688345
```

The eight patterns are `*.png`,
`*.jpg`,
`*.jpeg`,
`*.gif`,
`*.webp`,
`*.heif`,
`*.avif` and `*.jxl`.
This repository's LFS store is not GitHub's:
`.lfsconfig` at the root names this project's own LFS server,
and `git config --get-all lfs.url | wc --lines` answers `0`,
so no Git configuration key names another endpoint.

For each commit this repository names a refused push for,
the changed paths are read and each path's `filter` attribute asked for:

```sh
# Repository root: the path-level read behind the six commits' figures.
git diff --name-only <commit>^ <commit> | git check-attr --stdin filter | grep -c 'filter: lfs'
```

The six,
read again on 2026-11-29:

- `0bd15253d5`,
  the refusal of 2026-11-27T01:26:26,
  `3` changed files and `0` LFS paths;
- `0f69dbfe93`,
  the refusal of 2026-11-27T17:43:56,
  `35` changed files and `0` LFS paths;
- `634b29b15e`,
  the refusal of 2026-10-15,
  `2` changed files and `0` LFS paths;
- `f4e8d2fb9b`,
  `95f72f6d3b` and `bbc1d4d626`,
  the three bare refusals of 2026-11-26T19:44:26,
  `3`,
  `3` and `4` changed files,
  and `0` LFS paths each.

Each answers `gh api repos/Aquaticats/Monochromatic/commits/<oid>`,
and that answer is how this round reads them as on GitHub.
That is a path-level reading and what a push publishes;
whether a blob under a changed path is an LFS pointer is a second question,
and the planning page records that a blob-level check of five of the six found no LFS pointer either.

The thirteen of the measured boot were read the same way from the journal's own record of each branch's
previous landed push up to the refused commit,
and none carried a path under an LFS pattern.
That reading covers the eight whose journal lines are gone and cannot be rechecked.

### How each refusal ended

Copied from the planning page,
whose journal is gone,
except where a re-reading is named.

- All `13` refused commits of the measured boot were on GitHub when the journal was read.
- `11` of the `13` were carried by a later landed push of the same branch,
  `0.1` to `39.7` minutes after the refusal,
  median `3.8`.
- The other `2` are on GitHub by other paths:
  one is an ancestor of `main`,
  and the other's branch head on origin is a later commit.
- The refusal of 2026-11-27T17:43:56 is the one clearance with both ends timed:
  the refusal,
  then a person's `git push origin main` at 2026-11-27T17:47:20,
  `204` seconds later,
  which moved the remote to `0f69dbfe93`,
  and the commit answers `gh api` today.
- For comparison,
  the `9` `GH006` refusals were each carried by a later landed push of the branch,
  `0.1` to `218.7` minutes later,
  median `1.1`,
  and `46` of the `49` bare refusals were followed by a landed push of the branch,
  `0.1` to `66.8` minutes later,
  median `6.7`.
  What became of the other three bare refusals is not recorded and cannot be learned now.

Those spans measure when the branch next published the commit,
which is usually the next commit of the same session,
and never the clearance of the refusal itself.
So this record claims less than "every refusal cleared in minutes":
it claims that every refusal whose end it holds cleared,
and that none stayed refused once it was pushed again.
The journal cannot show a retry landing its own commit,
and the boot's reading of its plan lines found none that landed the oid it was planned for.
Whether a retry of the same commit would have landed is therefore unmeasured here,
and the one timed interval is a person's push.

Outside this repository,
the `git-lfs` thread holds one report of a retry that did land:
its author ran the push three times,
the first did not complete,
the second answered with a `GH010` warning and a `GH009` error,
and the third worked
([the thread's comment of 2024-03-21](https://github.com/git-lfs/git-lfs/issues/4787#issuecomment-2014016521),
whose anchor was confirmed in `agent-browser` on 2026-11-29).
The planning page's link to that comment names `#issuecomment-2012707001`,
which is not its anchor,
because `gh api repos/git-lfs/git-lfs/issues/comments/2012707001` answers `404`,
and no element of that id exists on the page,
and `2014016521` is the comment's own id.
That push carried `12108` LFS objects and 2.1 GB,
unlike any push measured here,
and it is not evidence about this repository's refusals.

### What `GH009` is, re-read on 2026-11-29

GitHub documents the condition and not the code,
on [Resolving Git Large File Storage upload failures](https://docs.github.com/en/repositories/working-with-files/managing-large-files/resolving-git-large-file-storage-upload-failures),
read in `agent-browser` on 2026-11-29:

> The Git LFS integrity check ensures that all referenced Git LFS files in a push have been uploaded properly.
> If the check detects referenced files that have not been uploaded,
> you will receive an error message and your push will be blocked.

Its source line is pinned in the docs repository at the commit that last touched it,
`github/docs` [`2bbf57a648`](https://github.com/github/docs/blob/2bbf57a64839909eac94b7c759e27576b81dd1f3/content/repositories/working-with-files/managing-large-files/resolving-git-large-file-storage-upload-failures.md#L16):
that page highlights line 16 and prints the sentence.
A `#:~:text=` fragment cannot be used on the docs site:
the site drops the fragment,
measured twice on 2026-11-29,
where `location.hash` answered `""` and the selection was empty.
The page names no error code anywhere:
a search of its rendered text for `GH0` answered nothing,
and the planning page's reading of 2026-11-27 and 2026-11-29 said the same.
Its remedy is client-side,
reinstall the client,
then `git lfs install` and `git lfs push --all origin`,
and it says nothing about whether such a refusal clears by itself.

The `git-lfs` maintainer reads the same text differently,
in [the maintainers' comment on issue 4787](https://github.com/git-lfs/git-lfs/issues/4787#issuecomment-995811913),
whose anchor was confirmed in `agent-browser` on 2026-11-29:

> This message comes from GitHub and it means that something went wrong on their end.
> You'll want to contact GitHub support as directed to see if they can help you figure out
> what's wrong.

The client's own source has none of these words.
Cloned at `ac128b57bc` (2026-11-27T11:16:15-07:00),
the tree answers nothing for `rg 'GH0[0-9][0-9]'`
and nothing for `rg --ignore-case 'object integrity'`,
so the code and its message are composed on the server and relayed by Git's own `remote:` prefix.
This round's harness prints the same two lines from a `pre-receive` hook of its own,
which is where Git's `remote:` prefix comes from.

The thread also holds the one measurement of how the server checks:
a warning the same server wrote on the second try of the retry that landed,

> remote:
> warning:
> GH010:
> Your push referenced at least 12108 Git LFS objects,
> but we only validated a random sample of 10000.
> It is very likely that the remaining files have been uploaded successfully too.

so the check validates a random sample of the objects a push references,
and a push that references none has nothing in that sample.
That is consistent with the refusals this file records and is not proof of them:
the same server refused pushes that referenced no LFS path,
and no reading here shows what it read instead.

**A refusal that will never succeed cannot be told apart from one that will**:
GitHub documents no marker,
the client's output carries none,
and the two shapes measured here differ in nothing this record can show to be the cause.
The only way to learn whether a given refusal would have cleared is to try again,
which is the owner's answer of 2026-11-29 recorded next.

### The owner's answer of 2026-11-29, and where its change lives

The owner answered the question of [issue 6559](https://github.com/Aquaticats/Monochromatic/issues/6559)
with "Keep trying (Recommended)",
recorded in
[the owner's answers of that day](../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md),
"A push GitHub refuses with GH009:
keep trying".
It amends,
for that one refusal,
the decision of 2026-11-03 that a hook's decline is final.

What the commit service now does with such a refusal is recorded in this file's section
"What the commit service does with this refusal since 2026-11-29T20:58:46-05:00",
and this record does not repeat it.
That section arrived in `main` with the round's branch,
merged at `dfd3eab2b5` (2026-11-29T22:46:01-05:00),
and the classifier it describes reads the code with its own words at
`package/git-policy/cli/src/native/push/push_retry_failure.rs:155`,
from `final_failure` at `:243`.
Before that merge,
the same function read a `pre-receive hook declined` reason as final unless GitHub's protected-branch code stood
in the push's output.

### What could not be measured

- What any of the thirteen would have done on a second try seconds later,
  which needs a live server answering the same way twice.
- When the refusal of 2026-11-27T17:43:56 actually cleared:
  the record holds a refusal and a landing `204` seconds apart and nothing between them.
- Whether the readable `GH009` shape and the bare `(failed)` shape are one condition.
- What became of the three bare refusals whose branch never published again.
- How often a push on this host takes longer than the seconds a bounded retry would have to wait,
  beyond the one boot's `2.0` to `601.7` seconds.
- What GitHub's check reads for a push that references no LFS object.
  Measuring it would mean offering objects to a real repository's LFS server.


## What does not work

- A successful commit exit status alone did not prove successful backup to GitHub.
- The narrow tracker query containing both `GH009` and `integrity` returned no results.
  The broader exact phrase `LFS object integrity` found the existing Git LFS issue.
- No force push,
  history migration,
  LFS reinstall,
  or configuration bypass was tried or needed.
  Such changes are not justified by this incident's evidence.
- The client-side remedy GitHub's page gives,
  reinstall the client and run `git lfs push --all origin`,
  has nothing these refusals point at:
  the six commits this repository names for a refused push change `0` paths under an LFS pattern
  (read on 2026-11-29,
  the command under "What the refused pushes carried"),
  and the upload that precedes every push of the commit service already ran before the server answered.
  A reinstall was therefore not a thing to try and not a thing that was tried.
- A retry of the same commit was nobody's experiment here:
  every clearance this record holds is a later push of the same branch or a person's push,
  and the journal cannot show a planned retry landing its own commit.

## Upstream filing decision

The `.out-of-scope/` inventory contains no matching exemption.
The existing issue and its comments were read in full.
Its later commenter also reports eventual push success,
but that separate incident does not establish this incident's cause.
There is no new source diagnosis or deterministic reproduction to add.
No upstream message was sent.

1.  Fault:
    a remote rejection is observed;
    the responsible internal condition is unestablished.
2.  Fixability:
    the service implementation is unavailable,
    so no specific upstream fix is established.
3.  Supported use:
    an ordinary existing-branch push was attempted and subsequently accepted.
4.  Contribution policy:
    no client-code contribution or new report is proposed;
    the maintainer directs this diagnostic to GitHub support.
5.  Likely correction:
    the available thread gives no decision about this incident.
6.  Prototype:
    none;
    there is no identified source defect to patch.

The filing artifact is an explicit nothing-to-add record for
[issue 4787](https://github.com/git-lfs/git-lfs/issues/4787).

## Three refusals of 2026-11-26, and the shape the commit service recorded

Written 2026-11-27T03:46:57-05:00 from the commit service's own journal,
for [issue 6559](https://github.com/Aquaticats/Monochromatic/issues/6559),
which asked for these three sightings.

Three pushes were refused on 2026-11-26 in one minute,
from three worktrees,
for commits made at 2026-11-26T19:44:15-05:00:

- `f4e8d2fb9b`,
  round `split-wrapper-start-probe-files-over-the-line-budget-1`;
- `95f72f6d3b`,
  round `split-wrapper-worktree-files-over-the-line-budget-4`;
- `bbc1d4d626`,
  round `split-wrapper-foundation-files-over-the-line-budget-1`.

Each round reported `remote: error: GH009: Git LFS object integrity could not be checked`
and a plain `git push` that landed the commit at once.

The commit service's journal holds all three at 2026-11-26T19:44:26-05:00,
with no `remote:` line at all,
and the refusal reading as a bare `(failed)`:

```text
# the commit service's journal for one of the three, 2026-11-26T19:44:26-05:00, as the push printed it
To https://github.com/Aquaticats/Monochromatic
 ! [remote rejected] f4e8d2fb9b22b0aebf1db770c7ae8c1bb9a01772 -> refactor/git-policy-cli-split-wrapper-start-probe-files-over-the-line-budget-1 (failed)
error: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'
```

That shape carries no `hook declined` in the reason,
so the service read it as a refusal whose reason it does not know,
and planned the first retry of each of the three:
`push will be tried again ... next_try=2 in_seconds=10`.
These three were therefore not stopped by the service,
and the `GH009` words the rounds quoted are not in these records,
which hold no `GH009` line at all.

The same boot's journal holds thirteen refusals of the other shape,
in which GitHub's own line arrives:

```text
# the commit service's journal, 2026-11-27T01:26:26-05:00, one of the thirteen
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
remote: pre-receive hook declined
 ! [remote rejected] 0bd15253d5db8d2dfc3a522868582cec24c5abb4 -> main (pre-receive hook declined)
error: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'
```

All thirteen were stopped and none was retried.
All thirteen commits are on GitHub now,
eleven of them carried by a later landed push of the same branch,
0.1 to 39.7 minutes after the refusal.
None of the thirteen pushed a path under any of the eight patterns `.gitattributes` marks for Git LFS,
so no refused push referenced a Git LFS object.

Neither shape's cause is established,
and this record does not claim they are one condition of GitHub's or two.
What the wrapper does with each,
and what it could do instead,
is measured and proposed in [the GH009 proposal](../planning/cli-git-push-refused-by-the-server-with-gh009.md).

## A refused push of `main` on 2026-11-27T17:43:56-05:00, cleared by a push by hand

Written 2026-11-27T17:48:05-05:00 from the commit service's journal and the coordinating session's own commands.

The automatic push of a merge commit on `main`,
`0f69dbfe93`,
was refused:

```text
# the commit service's journal, 2026-11-27T17:43:56-05:00
pushed branch="refs/heads/main" oid=0f69dbfe932f8c95605e5f523538ee80253b7e2b items=1 outcome=failed push_ms=3513: monochromatic-git-policy-cli: the server refused this push: a hook on the server (a check the server runs before it accepts a push) declined it, with the message shown below. The commit service stops pushing this branch until your next commit.
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
remote: pre-receive hook declined
 ! [remote rejected]       0f69dbfe932f8c95605e5f523538ee80253b7e2b -> main (pre-receive hook declined)
```

The push carried six commits and 35 changed files,
none under a pattern `.gitattributes` marks for Git LFS
(`git diff --name-only 0997c27674 0f69dbfe93` through `git check-attr filter --stdin`).
The branch those commits came from had been pushed under its own name minutes earlier with no refusal.
`git ls-remote origin refs/heads/main` still named `0997c27674`,
and the commit service did not try again,
as its line says.
One `git push origin main` at 2026-11-27T17:47:20-05:00,
with nothing changed,
moved the remote to `0f69dbfe93`,
3.4 minutes after the refusal.
This sighting has the `remote:` line in the journal,
where the three of 2026-11-26 had none.
It adds no cause.

## What the commit service does with this refusal since 2026-11-29T20:58:46-05:00

Recorded 2026-11-29T20:58:46-05:00.
Unapproved and non-final as a record;
the owner declares the work complete.

The owner answered the question of [issue 6559](https://github.com/Aquaticats/Monochromatic/issues/6559) on 2026-11-29,
"Keep trying",
and the answer is recorded in
[the owner's answers of that day](../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md),
"A push GitHub refuses with GH009:
keep trying".
It amends,
for this one refusal,
the decision of 2026-11-03 that a hook's decline is final.

The commit service now reads a push whose output carries `GH009: Git LFS object integrity could not be checked`
as a refusal it retries instead of one it stops on:
that push takes the schedule every unclassified refusal already gets,
with pauses of 10,
20,
40 and 80 seconds and on up to ten minutes,
until the push lands or something moves the branch,
and it is given no count of tries.
Every other hook decline stays final.
The code is matched with its own words and not alone,
as GitHub's protected-branch code is,
because the reason beside it (`pre-receive hook declined`) is where that server writes any of its own rules.
The `GH009` line arrives on a `remote:` line of its own and names no reference,
so the reading covers the push and not one of its references.

The record the person reads after such a try is new in that it says the server refused the push,
where the record of any other retried failure says the push did not finish and the remote may or may not have taken the commit.
Here is what a control of the package printed for a plan's third try,
from `landing/service_push_retry_tests.rs`
(`a_lfs_refusal_the_server_keeps_answering_is_not_the_end_of_the_plan`).
Every line is that run's own,
save the commit name,
which the fixtures' own commits make different on every run and which is written here as the refused commit of this record,
and the two places its fixture's own remote path stands as `<the fixture's remote>`:

```text
The backup push of branch main for commit 3be63266569e2c76aaef3cfd4e89e36a11f61093 was refused by the server, so that commit exists only on this computer for now. It is saved in this repository and nothing was lost, and the commit service keeps trying this push by itself.
monochromatic-git-policy-cli and the server said:
    monochromatic-git-policy-cli: the commit service tries this push again by itself in 1 seconds (try 3), and keeps trying with longer pauses until the push lands or something moves this branch. The server refused this push because it could not check the integrity of the Git LFS objects the push references: that check runs on the server, so nothing the commit service sends can make it pass, and trying the push again is all the service can do.
    remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
    remote: pre-receive hook declined
    To <the fixture's remote>
     ! [remote rejected] 3be63266569e2c76aaef3cfd4e89e36a11f61093 -> main (pre-receive hook declined)
    error: failed to push some refs to '<the fixture's remote>'
That account is what monochromatic-git-policy-cli found and what the server said when it refused the push; if it does not show the commit on the remote, run `git push`.
```

The pause in those words is the plan's own value,
which that control set to one second;
a shipped service reads `CLI_GIT_PUSH_RETRY_SECONDS` and defaults to ten.

What ends such a plan is what ends every other one:
the push landing,
which clears the branch's records,
and the branch moving,
because the retry pushes the branch's tip whatever commit its record names and the next commit's push takes the plan of the branch.
No count,
no last try and no stop record was added.

The refusal of `2026-11-27T17:43:56-05:00` recorded in section `What the commit service does with this refusal since 2026-11-29T20:58:46-05:00` would have been tried again 10,
30,
70 and 150 seconds after it,
at 17:44:06,
17:44:26,
17:45:06 and 17:46:26,
and the commit landed by hand 204 seconds after the refusal,
at 17:47:20:
a service left alone would still have been trying when that push landed.
The bare `(failed)` shape is unchanged by this answer,
and so is the hand push it teaches:
those three of 2026-11-26 were already retried on this uncounted schedule,
and a person who pushes by hand meets no change either.

## Separate protected-branch rejection on 2026-10-15

A later automatic push of `6973251c8342005567353fad9e1c7b3cb4ebdb51` failed at a different visible boundary:

```text
remote: error: GH006: Protected branch update failed for refs/heads/main.
remote: error:
 ! [remote rejected]       main -> main (protected branch hook declined)
```

This incident is not attributed to the LFS failure.
The server provided no specific rejected requirement.
The local commit remained saved,
while the direct remote query still named parent `ef8f58d9226db6b10e45c0676aa41597c5b1111c`.

Read-only checks used the same Git `2.56.0` and repository-owned wrapper:

```sh
# Repository root: inspect the actual required policy and original local signature.
git verify-commit 6973251c83
gh api repos/Aquaticats/Monochromatic/branches/main/protection
gh api repos/Aquaticats/Monochromatic/commits/6973251c8342005567353fad9e1c7b3cb4ebdb51 --jq '{sha: .sha, verification: .commit.verification.verified, reason: .commit.verification.reason}'
```

Local signature verification succeeded.
The protection response required signatures,
reported strict status checking with empty context/check arrays,
required conversation resolution,
and reported `lock_branch: false`.
The commit endpoint returned HTTP `422` with `No commit found for SHA`.
These reads do not identify the rejected requirement or prove a GitHub signature-verification result.

One unchanged ordinary `git push origin main` then exited zero,
reporting `ef8f58d922..6973251c83 main -> main`.
No protection setting,
commit signature,
or history was changed.
As with the LFS incident,
successful retry establishes recovery only.
The internal cause and deterministic reproduction remain unavailable;
no backend patch or new upstream report is justified by these observations.

## Protected-branch rejection followed by concurrent publication on 2026-10-15

The automatic push for local commit `2447ba4224` emitted the same visible
`GH006: Protected branch update failed for refs/heads/main`
and `protected branch hook declined` messages.
The commit remained saved locally.
The diagnostic again did not identify a rejected requirement.

Before retrying,
`git ls-remote origin refs/heads/main` returned `9e4b09e2d180020194cfbabc9d5d8d38c9c8e449`.
The local log showed concurrent repository work had published that commit,
and `git merge-base --is-ancestor 2447ba4224 9e4b09e2d180020194cfbabc9d5d8d38c9c8e449` exited zero.
The rejected local commit was therefore already reachable from the actual remote branch.
No additional push,
protection change,
or history rewrite was needed.
This establishes delivery through concurrent publication,
not the cause of the preceding rejection.

## Another protected-branch rejection during the Depot evidence closeout

The automatic push of documentation commit `d50e251a09756504fa07ac004cf3cfc66a1ebffe` on October 15 local time,
or October 16 UTC,
emitted:

```text
# GitHub remote response relayed by the repository-owned Git wrapper.
remote: error: GH006: Protected branch update failed for refs/heads/main.
remote: error:
 ! [remote rejected]       main -> main (protected branch hook declined)
error: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'
cli-git: commit saved locally, but auto-push to origin failed; run `git push` when ready.
```

The source commit remained saved.
Before any retry,
`git ls-remote --heads origin main` returned `c34b44410c5df10f0dd1b5c1a27e76d92d3d0182`.
Both containment checks returned exit status zero:

```sh
# Repository root, Git 2.56.0, against the directly queried remote head.
git merge-base --is-ancestor d50e251a09 c34b44410c5df10f0dd1b5c1a27e76d92d3d0182
git merge-base --is-ancestor a361d83d11 c34b44410c5df10f0dd1b5c1a27e76d92d3d0182
```

The rejected commit and its preceding evidence commit were already delivered through concurrent publication.
No additional push was performed for this incident.

Read-only API inspection found:

- The rejected commit's signature was `verified: true` with reason `valid`.
- Main's classic protection required signatures and conversation resolution.
  Strict status checking was enabled,
  but both required context and check arrays were empty.
- Required pull-request reviews and restrictions were absent;
  administrator enforcement and branch locking were disabled.
- The effective rules endpoint listed an automatic Copilot review rule.
- The commit had zero check runs and zero status contexts.
  The combined status endpoint reported `pending` with an empty status array;
  that alone does not identify a failed required check.

The inspected endpoints were the commit,
its check-runs and status,
`branches/main/protection`,
and `rules/branches/main` under `repos/Aquaticats/Monochromatic`.
The server did not name a rejected requirement.
These post-rejection observations establish delivery and current policy,
not a transient signature,
required-check,
or other backend cause.
Protection settings and history were not changed.
This remains separate from the LFS rejection despite sharing the troubleshooting file.
The unexplained protected-branch rejection is tracked in
[repository issue 1032](https://github.com/Aquaticats/Monochromatic/issues/1032).

## Protected-branch rejection on a feature branch on 2026-10-18

The rejection is not limited to `main`.
The automatic push of documentation commit `a2903488bf` to `translation-repair-rebased` on 2026-10-18 (UTC) emitted:

```text
# GitHub remote response relayed by the repository-owned Git wrapper.
remote: error: GH006: Protected branch update failed for refs/heads/translation-repair-rebased.
remote: error:
 ! [remote rejected]       translation-repair-rebased -> translation-repair-rebased (protected branch hook declined)
error: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'
cli-git: commit saved locally, but auto-push to origin failed; run `git push` when ready.
```

The pushes before it to the same branch that day went through.
`gh api repos/Aquaticats/Monochromatic/rules/branches/translation-repair-rebased`
listed only the repository ruleset's automatic Copilot review rule.
Before retrying,
`git ls-remote origin refs/heads/translation-repair-rebased` returned the commit's parent
`dcfb4fefd4cc436edda0136f7e06be666ec6c29f`,
so nothing concurrent had published it.
A plain `git push` then delivered `dcfb4fefd4..a2903488bf`.
As with the incidents on `main`,
the retry establishes recovery only,
and the server named no rejected requirement.

## Upstream filing decision, re-read on 2026-11-29

Recorded 2026-11-29T22:44:00-05:00.
Unapproved and non-final as a record.
This continues the decision of the earlier section of the same name:
nothing there is withdrawn,
and what follows is what a second reading on 2026-11-29 found and what it adds.
The decision is unchanged:
**nothing is filed**,
and filing anything is the owner's decision.

### What was searched, and what each search answered

All queries were run at 2026-11-29T22:34:00-05:00 with `gh` `2.106.0`:

- `gh search issues GH009 --limit 20` answered nine issues,
two of them this repository's (`#6559`,
  `#6723`),
one the Git LFS report `git-lfs/git-lfs#4787`,
and six whose titles or names hold the string `gh009` by accident.
- `gh search issues --repo git-lfs/git-lfs GH009 --limit 30` answered `#4787` alone,
in both state values,
and `--repo git-lfs/git-lfs '"integrity could not be checked"'` answered the same one.
- `gh search prs --repo git-lfs/git-lfs 'integrity' --limit 20` answered three merged pull requests from 2015,
  2018 and 2024,
none about this message,
and `gh search prs --repo git-lfs/git-lfs GH009` answered nothing.
- `gh pr list --repo git-lfs/git-lfs --state open --search GH009` answered nothing,
so no open pull request claims this message.
- `gh search issues --repo github/docs GH009` answered nothing,
so the docs repository holds no report that its page omits the code.
- The clone of `git-lfs/git-lfs` at `ac128b57bc` shows no `GH0` string and no "object integrity" phrase,
so there is no code path for a client-side fix,
and its recent commits touch `AGENTS.md`,
  CI and Windows builds.

### The six constraints, walked again

1.  Is it upstream's fault?
    Not Git LFS's:
    the words are composed by GitHub's server,
    and the client's source holds neither the code nor the phrase.
    Whether it is a fault of GitHub's or behaviour of its check is unestablished,
    which is why the earlier section's first constraint reads as it does.
2.  Can upstream fix it?
    GitHub could change its check,
    and its implementation is not available for inspection.
    Git LFS cannot:
    the failing decision happens after its upload and outside its process.
3.  Are they supporting this use case?
    The use case is an ordinary push of an existing branch.
    These refusals went further than the documented cause:
    no refused push carried a path under an LFS pattern,
    where GitHub's page describes a push whose referenced LFS files were not uploaded.
4.  Would the repo welcome our contribution?
    `CONTRIBUTING.md` asks for focused changes and welcomes bug reports and feature requests,
    and `.github/ISSUE_TEMPLATE/` holds `bug_report.md` and `other-issue.md`;
    nothing in those files,
    in `AGENTS.md` or in the workflows bans a report written with an agent's help,
    and no trust list or blocklist file exists in the repository's `.github/`.
    Constraint 4 does not fail on policy;
it fails on venue,
    because a client repository's tracker is not where a server's message is fixed.
5.  Will they likely fix it?
    The only thread is closed,
    four comments long,
    and its maintainer answer points at GitHub support.
    No signal of a client-side change exists.
6.  Have we prototyped a minimal fix?
    None,
    and none is possible at this boundary:
    the decision is inside GitHub's check,
    and this round will not send objects to a real LFS server to probe it.

### Why this record files nothing

The refusal is GitHub's to answer,
and GitHub's channel for it is support,
which a person posts to and which no draft here can stand in for.
A comment on `#4787` would reach a closed issue about a client that cannot act on the message,
and it would put the poster's account in front of strangers to no end the maintainer has not already refused.
The observations that are new are these:
every refused push whose commit this repository names carried no path under an LFS pattern,
and one clearance is timed at 204 seconds.
They are kept in this section's fenced draft in case the owner decides that GitHub support should have them,
and they are not a message to `git-lfs/git-lfs`.

Risk to the poster,
which the owner weighs and this record does not:
a report to any GitHub-hosted tracker carries the poster's account to strangers,
some repositories run trust or blocklist systems that close reports from unvouched users,
and an agent-written report judged low effort is the case such systems exist for.
A reproduction and a source trace lower that risk and do not remove it.
The duplicate search and the in-progress search were run on 2026-11-29;
the trust-list search covered this clone's `.github/` on the same day;
anyone posting later checks those again on the day.

### The draft, kept and marked do not file

Nothing is sent.
The fenced draft at the end of this section is what a person would post to GitHub support if the owner decided to,
and it is marked do not file as-is because this round filed nothing and because its venue is not a tracker.

~~~md
Title: GH009: Git LFS object integrity could not be checked, on pushes that carried no LFS path

Pushes of one private repository were refused with
`remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.`
and `remote: pre-receive hook declined`
on 2026-10-15,
three times in one minute on 2026-11-26,
and twice on 2026-11-27.
Every refused commit is on the remote today:
one was carried there by a person's `git push` 204 seconds after the refusal,
eleven by a later push of the same branch 0.1 to 39.7 minutes after it,
and the others by other paths.

None of the refused pushes referenced a Git LFS object.
The eight kinds the repository tracks through LFS are `*.png`, `*.jpg`, `*.jpeg`, `*.gif`, `*.webp`,
`*.heif`, `*.avif` and `*.jxl`,
and the changed paths of each refused push whose commit is known (six of them) were read with
`git diff --name-only <commit>^ <commit> | git check-attr --stdin filter`,
which answered `filter: lfs` for no path in any of them;
a blob-level read of five of the six found no LFS pointer either.
The repository's LFS endpoint is its own server, named in a tracked `.lfsconfig`,
and the upload that precedes each push had already run.

What I am asking:
the documented cause is a push that references LFS files which were not uploaded,
and these pushes referenced none.
Is there a condition of the integrity check that refuses a push carrying no LFS object,
and is a refusal of that kind meant to clear on its own?
~~~

[the gh009 planning page]: ../planning/cli-git-push-refused-by-the-server-with-gh009.md
