# What the commit service should do with a push the server refuses with GH009

**Unapproved and non-final.**
The owner declares completion,
and nothing here is a decision.

Written 2026-11-27T03:39:42-05:00 by the Pi round working in
`.claude/worktrees/pi-issue-6559-proposal-for-pushes-the-server-refuses-with-gh009`,
on branch `docs/planning-issue-6559-proposal-for-pushes-the-server-refuses-with-gh009`,
from `main` at `e0521efb8c`,
for the owner's answer to [issue 6559](https://github.com/Aquaticats/Monochromatic/issues/6559).
Revised 2026-11-29T06:48:36-05:00 by the Pi round working in
`.claude/worktrees/pi-cli-git-push-refused-by-the-server-with-gh009-revised-against-its-gate-read-with-what-changed-since-and-questions-that-stand-alone`,
on branch
`docs/planning-cli-git-push-refused-by-the-server-with-gh009-revised-against-its-gate-read-with-what-changed-since-and-questions-that-stand-alone`,
from `main` at `7935651326`,
against the gate read of 2026-11-29,
which is a second pass by a reader of the same vendor as the coordinating session
and not an independent review.
This revision changes no code,
builds nothing,
and settles nothing.

The LFS note this page points at is `doc/troubleshooting/github-lfs-integrity-rejection.md`,
linked as [the LFS note][].

What is not known yet,
and what this page therefore cannot settle:

- what the owner decides;
- whether the readable refusal and the bare `(failed)` refusal are one condition of GitHub's or two.
  The only two readable refusals whose commits are recorded are pushes of `main`,
  and the three bare ones are pushes of branch names,
  so the target ref is a candidate the page's measurements never separated;
- whether a retry of a refused commit ever lands that same commit.
  Every recorded landing of a refused commit was by a later push,
  most of them a new commit of the same branch,
  and one by a person's `git push` by hand.
  The 70 planned retries the measured boot recorded were each followed by a push of a tip
  that had moved,
  so no retried record landed the oid it was planned for;
- where the rounds quoted in the issue read their `GH009` line from,
  since the commit service's own record of those three pushes holds no `GH009` line at all.

## The order the questions must be answered in

Question 1,
what the service does with a readable `GH009` refusal,
is answered before any work starts:
it is the choice between staying final,
one more try,
five tries,
and trying until the push lands,
and every other answer here is read against it.

Question 2,
whether a plan born of a bare `(failed)` refusal is bounded too,
is answered after question 1 and before the code is written,
because "the same rule for both shapes" is one of its answers.

Question 3,
what the stop record names,
follows question 1 and is not asked if question 1 is the answer that never stops.

Question 4,
whether the service offers the repository's LFS objects again on a refusal,
can wait:
it changes no answer to question 1,
and it can be built in a later round.

Nothing else on this page is the owner's.
What follows from an answer,
or from the owner's recorded words,
is work,
and it is listed under "Work that is not the owner's" rather than asked.

## What the gate read found, and what changed since this page was written

The read was made 2026-11-29T06:09 to 06:30 (-05:00) against `3487c07d65`,
in which this file was the one `8530a844f3` added and was unchanged since.
It is a same-vendor second pass:
the reader is Claude Sonnet,
the proposal's author was also Claude,
so it is a second pass and not an independent review.
It changed nothing and ran no build,
test or container.

Each finding below is given in the reader's own words,
and beside it what this revision did with it.
The report of this revision says,
finding by finding,
whether it holds,
does not hold,
or holds and is left open.

### What is no longer true, merge by merge

The classification and the plan are untouched,
which is most of what the page says about today.
`git log e0521efb8c..HEAD -- <the six files the options name>` returns one commit,
and it touches only one of their import lists,
so `push_retry_failure.rs`,
`push_retry.rs`,
`push_retry_pauses.rs`,
`service_work_planned_retry.rs`,
`service_work_settling_a_verdict.rs` and `service_work_drains_awaiting_the_due_push_retries.rs` hold no change at all.
Every one of the six `push_retry_failure.rs` line numbers this page cites still matches its declaration.

`03cad3178d` (2026-11-27T05:14:39-05:00,
before release alpha.49) moved `push_once` and `fnv_hex` to break a file loop,
and the import list of `service_work_pushes.rs` lost two lines with it.
The block this page quoted at line 165 of that file now stands at line 163,
with the same text.
To the options:
nothing,
except that option A's cost names the new line.

`c95613e116`,
merged by `be93c14734` (2026-11-27T10:20:28-05:00) and released in `0.6.1-alpha.49` (`dcb2bcd6a5`,
2026-11-27T16:57:37Z),
makes a person's failure record outlive the line that carries it:
the record is removed once its words are known written,
never before.
What this page said of the record,
that the next command "removes it as it shows it",
is true only after that confirmed write.
To the options:
it changes no mechanism,
and it is why an unwritten record is not lost.

`41353d736c`,
`d356c58a03`,
`41d82a677e` and `7e1f15376d` (2026-11-27) are file splits,
a loop break and a control repair.
Their messages claim and show no change to push,
retry or refusal handling,
and the paths the options name did not move.

`e5e097e4c9` (2026-11-28T20:25:25-05:00) and `0fdded5bda` (2026-11-28T21:50:53-05:00),
with `2a4c6ace3d` (2026-11-28T23:02:38-05:00) repairing Clippy on them,
are crate split rounds four and five.
The lock sweep after a stopped step is handed to the push folder's watch,
and a step now answers with a `NextCommand` the top level runs,
which is how the stacking of a failed explicit push and the reconcile's merge push are expressed.
None of them reads a refusal:
`final_failure`,
`out_of_tries` and the pauses are the same code at the same paths.
To options A,
B,
C and E:
nothing,
but their cost lists now name the file where the verdict is written rather than a call chain,
because the chain is what changed.

Releases `0.6.1-alpha.49` to `0.6.1-alpha.56`,
`package/git-policy/cli/Cargo.toml` naming `0.6.1-alpha.56`,
are read by subject only here:
aliases,
ZFS slot removal,
final-newline hints,
the merge pass,
the Pi type check.
None of them names push retry or refusal classification.

Three things are no longer true of this page's text,
and they change what an option delivers rather than what the code does.

The first is a sighting of 2026-11-27T17:43:56-05:00 with a timed clearance.
[The LFS note][] records it,
written 2026-11-27T17:48:05-05:00,
and a comment on the issue records it as well.
The commit service's push of the merge commit `0f69dbfe93` on `main` was refused with the
readable `GH009` words and `pre-receive hook declined`,
after a push of `3.513` seconds;
the service stopped;
`git ls-remote origin refs/heads/main` still named the parent `0997c27674`;
and one `git push origin main` at 2026-11-27T17:47:20-05:00,
with nothing changed,
landed the commit,
`204` seconds after the refusal.
The page said thirteen,
and it said no recorded clearance existed to size a bound from.
Both are withdrawn.
What replaces them is this:
the one timed clearance is an upper bound of `204` seconds,
the moment the refusal actually cleared is not recorded,
and this landing was a person's push and not a retry,
so a retry's landing is still unmeasured.
To option B:
its five tries end about `164` seconds after a refusal,
so its whole bound ends inside the one timed interval,
and the figure it borrowed from `GH006` is not a figure measured on `GH009`.
To option E:
its single try ends about `14` seconds after a refusal.
To option C:
its first try after `204` seconds comes at about `324` seconds,
so it reaches past the only timed clearance,
and that is the one delivery it has that B and E do not.
To option A:
the person who pushed by hand did what the routine now tells a session to do,
which makes A's cost a recorded cost in people's routine and not a hypothetical one.

The second is a standing manual step.
`doc/handover/cli-git-rust-implementation.md:4876` to `:4879` tells the coordinating
sessions that after a run of merges,
"when the commit service's push of `main` is refused with `GH009`,
it does not try again,
and one `git push origin main` clears it",
and `:3446` says a wait for the service's push is not repeated by a `GH009` refusal.
To option A:
its cost is now paid,
in the open,
by the sessions that merge `main`.
To options B,
C and E:
it is the practice they would replace,
and none of them is needed to keep it.

The third is the journal behind every count here.
This page read the user journal of one boot,
from 2026-11-26T09:53:47-05:00 to 2026-11-27T03:21:07-05:00.
`journalctl --user --list-boots` now holds four boots,
the earliest starting 2026-11-28T19:15:30-05:00,
so that boot's lines are gone and no figure taken from them can be taken again.
To option B:
its pro said the count could be measured against this machine's record,
and it cannot.
To every option:
each journal figure below is marked as a one-time reading.

Line cites moved between the tree this page was written in and this one.
The clause `A hook decline with no such code anywhere in the push's output stays final.`
stood at line 9732 of the package `SPEC.md` and stands at line 10880;
the two other `SPEC.md` passages this page quotes stood at lines 9760 and 9771 and stand at 10908 and 10919;
the two `README.md` passages stood at lines 5889 and 5898 and stand at 6542 and 6551;
and the block quoted from `service_work_pushes.rs` stood at line 165 and stands at 163.
At the tree that added this page each of them matched,
except that the clause quoted from `SPEC.md` stood two lines after the line the page cited.
This revision cites each passage at the line it stands at in the worktree it was written in,
and a script beside the page's own report checks every one.

### Each finding of the read, and what this revision did with it

#### High

- H1,
  the page predates a timed clearance that bears on the size of the bound.
  Held.
  The sighting of 2026-11-27T17:43:56 and its `204` seconds are now in front of every option that has a bound,
  and option B's borrowed figure is named as not measured on `GH009`.
  The page also shows the walk of that case through each option,
  which is what the read asked for.
- H2,
  option C changes every server hook decline and the page did not say so.
  Held.
  C is now matched on GitHub's `GH009` words,
  as B is,
  so every other hook decline keeps the decision of 2026-11-03.
  Widening C to every decline is named in C's own section as a further change that amends
  that decision,
  and is not what C is.
  C's "nothing new is built" and "smallest change" are withdrawn with it.
- H3,
  the bound of B and E does not hold across the two shapes,
  so question 1 could not be answered without question 2.
  Held in part.
  The last-try rule is now written down as part of B and E:
  a plan born of a readable `GH009` refusal stops at its last try whatever words that try came back with,
  and its record says what the server last said and whether that last answer carried a code.
  With that rule written,
  question 1 is answerable alone,
  and question 2 is the separate question of a plan born of a bare `(failed)` refusal.
  The read's own suggestion,
  a control that feeds `out_of_tries` a fifth try holding `(failed)` after four holding the code,
  is named as work.
- H4,
  three of the four adjacent ranking reasons fail the repository's rule or contradict the page.
  Held.
  The ranking is rebuilt in delivered terms section by section,
  and option D's place in it is gone with D,
  because D repeated B's retry and was therefore a complement of B and not an alternative to it.

#### Medium

- M1,
  the owner decisions that already govern this are not named.
  Held.
  "The decisions that already bind the answer" quotes them,
  at the lines they stand at,
  and says for each option which of them it amends.
- M2,
  "same condition,
  different words" is written as measured.
  Held.
  The page now says what it has:
  two readable refusals whose commits are recorded were pushes of `main`,
  the three bare ones were pushes of branch names,
  and the target ref is an untested candidate,
  together with the rounds' reports of readable words on branch pushes that the service's
  own record holds as `(failed)`.
  The tabulation that would settle it is named as work,
  and the journal it needs is gone.
- M3,
  every journal figure is unrepeatable and most refused commits are named nowhere.
  Held.
  Every journal figure is marked as a one-time reading with the command that took it,
  the figures that can be taken again are taken again below,
  and the six commits whose ids the repository records are listed with what each one's push carried.
- M4,
  the options' examples show where each starts,
  not what it ends in,
  and none shows the bare shape.
  Held.
  Each option now shows the record it writes first and the record it writes when it stops,
  one `(failed)` example stands beside all four,
  and the case of 2026-11-27T17:43:56 is walked through each option.
- M5,
  option D's mechanism misses the upload the wrapper already runs.
  Held.
  The upload that precedes every service push is now described under "What happens today",
  D is no longer an answer to the retry question,
  and the add-on carries what the documented tools do:
  `--all` covers every local ref,
  the default batch is a hundred objects a request,
  and `--dry-run` exists.
- M6,
  the questions are not separable as put,
  and one is not the owner's.
  Held.
  Question 1 now offers staying final,
  and "no count" is no longer an answer to it;
  question 2 is the bare shape alone;
  question 3 is asked only where a stop happens;
  question 4 is the upload add-on and is asked on top of any answer to question 1;
  and the acceptance of the sights is gone from the owner's list into work.
- M7,
  the remedy words overclaim and send a person to an action the page's own evidence says is irrelevant.
  Held.
  Option A's record no longer says "GitHub's own page for this refusal",
  which linked a page that names no code to a code it never names;
  question 3 asks whether the page's steps should be named at all,
  and states what the measurements say about them.

#### Low

- L1,
  line drift.
  Held and corrected,
  with a script that checks every `path:line` the page cites.
- L2,
  "395 MB" is not the objects.
  Held.
  The store is given as `2180` objects and `362688345` bytes,
  which is what `find` and `du --apparent-size` answer for the objects folder,
  and `395M` is named for what it is,
  the whole `.git/lfs` folder in disk blocks.
- L3,
  two counts for one thing.
  Held.
  The `61` is named as the records whose outcome is `retrying`,
  the `70` is withdrawn with its explanation,
  and the page says that a reconciliation is not possible because the journal is gone.
- L4,
  a search that could not find what it looked for.
  Held.
  The page now names where a record lives,
  which is the Git directory of the worktree whose commit it was (`push_failure_notice.rs` top doc),
  and says that the search of the service's state folder could never have found one,
  so the zero it returned proves only that the folder holds no copy.
  The conclusion that an old refusal is not recoverable stands on the record's own removal
  rule and on the journal's retention,
  not on that search.
- L5,
  build-cost lists are incomplete.
  Held.
  B and E now list the words chosen by the code,
  the drain's question,
  the last-try words,
  and the two controls the read named.
- L6,
  "the person's next commit" is not the only trigger.
  Held.
  The page says "a commit or another command that moves the tip",
  and names the commands the wrapper hands a push after.

### The figures this page uses, and whether they can be taken again

Taken again for this revision,
with the command named:

- the LFS patterns in `.gitattributes`:
  `grep -c "filter=lfs" .gitattributes` answers `8`,
  at lines 3 to 10,
  and no nested `.gitattributes` file holds one;
- the LFS store's object count and size:
  `find .git/lfs/objects -mindepth 3 -maxdepth 3 -type f | wc --lines` answers `2180`,
  and `du --summarize --block-size=1 --apparent-size .git/lfs/objects` answers `362688345`;
- the whole LFS folder in disk blocks,
  `du --summarize --human-readable .git/lfs`,
  answers `395M`;
- the journal's retention:
  `journalctl --user --list-boots` answers four boots,
  the earliest starting 2026-11-28T19:15:30-05:00;
- the state folder's size and its lack of a refusal's words:
  the folder is `8805884` bytes and `grep -rl -e GH009 -e GH006` over it answers nothing,
  read on 2026-11-29 by the gate read and again for this revision;
- the two external texts this page quotes are re-read on 2026-11-29:
  GitHub's page "Resolving Git Large File Storage upload failures" names no error code,
  and the `git-lfs` maintainer's comment of 2021-12-16 reads as quoted below.

One-time readings,
which cannot be taken again because the boot's journal is gone.
Each was taken from the user journal of the boot of 2026-11-26T09:53:47-05:00 to 2026-11-27T03:21:07-05:00,
with a bounded `journalctl --user --since "2026-11-26 00:00"`:

- `211113` lines and `1311` push records in that window;
- `1203` records whose outcome is `done`,
  `61` `retrying`,
  `34` skipped,
  `13` `failed`;
- the `61` by cause:
  `9` with `GH006`,
  `49` with a bare `(failed)` reason and no code,
  `3` a stall or an offline failure;
- the spans of `0.1` to `39.7` minutes for the thirteen,
  of `0.1` to `218.7` for the nine,
  and of `0.1` to `66.8` for the forty-nine,
  with medians of `3.8`,
  `1.1` and `6.7`;
- push times of `2.0` to `601.7` seconds with a median of `4.2`;
- the two windows the thirteen and the forty-nine fall inside,
  and the three pairs of timestamps that show them interleaved.

One-time readings of a fixture,
which no longer exists:
the `0.4` seconds a plain `git push` took against a bare repository whose `pre-receive` hook
printed the two captured lines and exited 1.

## What the issue asks

The issue reports three pushes refused on 2026-11-26 with
`remote: error: GH009: Git LFS object integrity could not be checked`,
and says each cleared on a plain `git push` moments later,
as one earlier refusal did on 2026-10-15.
It reads the package's `SPEC.md` as making such a refusal final for the commit service,
and asks the owner
"whether a `GH009` refusal gets a bounded retry as `GH006` does",
and for the three sightings to be added to [the LFS note][],
which recorded only the one of 2026-10-15.
The note now holds that sighting,
the three of 2026-11-26,
and a fourth of 2026-11-27,
each under its own heading,
and the issue carries one comment recording the fourth.
Adding them was the issue's second request and is done;
what remains is its question.

## What happens today

### The words the refusal arrives in

GitHub's own message reaches a push as `remote:` lines,
and Git prints a line of its own for every refused reference,
`! [remote rejected] <old> -> <ref> (<reason>)`.
The service reads both,
in `../../package/git-policy/cli/src/native/push/push_retry_failure.rs:192`:

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:192
pub fn final_failure(output: &str) -> Option<FinalFailure> {
    if output.contains(CONFLICT_PHRASE) {
        return Some(FinalFailure::Conflict);
    }
    let protected: bool = protected_branch_refusal(output).is_some();
    for line in rejection_lines(output) {
        if !protected && line.contains(HOOK_DECLINED) {
            return Some(FinalFailure::Declined);
        }
    }
    for phrase in LOGIN_PHRASES {
```

`HOOK_DECLINED` is the pair of words the reason carries,
declared at line 72:

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:72
pub const HOOK_DECLINED: &str = "hook declined";
```

When GitHub sends the reason `pre-receive hook declined`,
as it did for the thirteen readable refusals the measured boot recorded and for the one of 2026-11-27,
the push is read as a decline,
unless the push's output also holds GitHub's protected-branch words,
which it does not
(`../../package/git-policy/cli/src/native/push/push_retry_failure.rs:96`):

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:96
pub const PROTECTED_BRANCH_REFUSAL: &str = "GH006: Protected branch update failed";
```

Only that one code is exempt from the decline rule,
and it is given a counted retry instead
(`../../package/git-policy/cli/src/native/push/push_retry_failure.rs:127`,
five tries whose default pauses add up to two and a half minutes).
`SPEC.md:10880` states the rule the classifier implements:
"A hook decline with no such code anywhere in the push's output stays final."
`README.md:6542` says the same to a reader of the package:

```markdown
<!-- package/git-policy/cli/README.md:6542 -->
   and a hook on the server that declined the push (a `[remote rejected]` line whose reason ends in "hook declined",
  with no protected-branch code anywhere in the push's output).
```

The verdict becomes a failure the service stops on,
in `../../package/git-policy/cli/src/native/landing/service_work_pushes.rs:163`:

```text
// package/git-policy/cli/src/native/landing/service_work_pushes.rs:163
            Ok(result) => match final_failure(result.shown.as_str()) {
                Some(cause) => Verdict::Failed(match plain_words(cause) {
                    Some(words) => format!("{words}\n{}", result.shown),
```

No plan is written for such a push,
so nothing tries it again until something moves the branch:
the person's next commit is a new push of the branch,
and that push carries the refused commit with it,
and so is every other command the wrapper hands a push after,
which are a merge,
a pull's merge,
a cherry-pick,
a revert and an applied patch
(`../../package/git-policy/cli/src/native/push/auto_push_trigger.rs:1`,
whose top doc names them).

### What the person reads

The failure record starts with the decline's plain words
(`../../package/git-policy/cli/src/native/push/push_retry_failure.rs:409`),
above GitHub's own lines.
This is the journal line of the refusal at 2026-11-27T17:43:56-05:00,
as [the LFS note][] prints it,
and its words after the colon are the source's own at that line:

```text
# the commit service's journal, 2026-11-27T17:43:56-05:00
pushed branch="refs/heads/main" oid=0f69dbfe932f8c95605e5f523538ee80253b7e2b items=1 outcome=failed push_ms=3513: monochromatic-git-policy-cli: the server refused this push: a hook on the server (a check the server runs before it accepts a push) declined it, with the message shown below. The commit service stops pushing this branch until your next commit.
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
remote: pre-receive hook declined
 ! [remote rejected]       0f69dbfe932f8c95605e5f523538ee80253b7e2b -> main (pre-receive hook declined)
```

`SPEC.md:10910` lists what needs the person,
"for a hook on the server that declined the push without a protected-branch code",
and `SPEC.md:10919` says such a decline "may succeed if the cause has cleared,
since a decline says what the server answered then and nothing about a later try".

The record lives in the Git directory of the worktree whose commit it was,
and the next wrapper command in that worktree shows it once on standard error,
removing it only once its words are known written
(`../../package/git-policy/cli/src/native/push/push_failure_notice.rs:1`,
its top doc).
It is not a file in the service's own state folder,
which holds landing journals,
retry plans and claim watches.

### The upload that already precedes every push

Every push the service makes is preceded by the Git LFS upload when the repository has one,
and the upload sends the LFS objects the pushed commits point to,
"exactly as a typed `git push` does" (`../../package/git-policy/cli/src/native/lfs/lfs_bounded_push.rs:7`,
in its top doc).
The upload runs "only when the Git configuration holds LFS keys"
(`../../package/git-policy/cli/src/native/lfs/lfs_pre_push.rs:12`,
in its top doc),
which this repository's configuration does,
and it names objects in runs of `500`
(`../../package/git-policy/cli/src/native/lfs/lfs_upload_plan_itself.rs:79`).
So a push that references no LFS object has nothing for that step to send,
and a push that references one has already sent it before the server sees the push.
Whatever `GH009` is,
it is answered after that upload ran.

### The second shape of refusal, the bare `(failed)`

A refusal also arrives in another shape,
with no `remote:` line and the reason `failed`,
`! [remote rejected] <old> -> <ref> (failed)`.
`final_failure` reads no `hook declined` in that shape,
so the push is retried on the plan's own schedule,
which has no count of tries
(`README.md:6551`):
"A rejection by the server whose reason is none of these is tried again,
and the journal names its line."
Here is one of the three of 2026-11-26,
as the commit service's journal recorded it
and as [the LFS note][] prints it:

```text
# the commit service's journal for one of the three, 2026-11-26T19:44:26-05:00, as the push printed it
To https://github.com/Aquaticats/Monochromatic
 ! [remote rejected] f4e8d2fb9b22b0aebf1db770c7ae8c1bb9a01772 -> refactor/git-policy-cli-split-wrapper-start-probe-files-over-the-line-budget-1 (failed)
error: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'
```

That output names no code and no hook,
so nothing the service receives in that shape says which cause answered,
and the label "pre-receive" is this repository's reading and not the output's.

The two shapes are not shown to be one condition.
What the record holds is this:

- the two readable refusals whose commits are recorded,
  `0bd15253d5` and `0f69dbfe93`,
  are merge commits pushed to `main`;
- the three bare ones are pushes of round branches,
  one of them the first push of a new branch;
- the readable and the bare records fall within seconds of each other in the measured boot,
  three times,
  which is consistent with one condition and is not proof of it;
- the rounds of 2026-11-26 reported readable `GH009` words on pushes of their branches,
  while the service's own record of those same pushes holds only `(failed)`.

The third and fourth points pull in opposite directions,
and a tabulation by target ref,
and by whether the ref was new on origin,
is what would separate them.
The journal that held the sixty-two records is gone,
so the tabulation has to be made from the next refusals.

## What was measured

### The count, one boot

The service writes its journal to journald.
A bounded read of the user journal of the boot of 2026-11-26T09:53:47-05:00 to
2026-11-27T03:21:07-05:00 gave `211113` lines,
and `1311` push records among them,
`pushed branch="..." oid=... items=N outcome=...`.
That boot's journal is no longer retained,
so every figure in this section is a one-time reading.

By outcome:

- `1203` landed (`outcome=done`);
- `61` retried (`outcome=retrying`);
- `34` skipped,
  nothing was sent;
- `13` failed (`outcome=failed`),
  and all 13 are the readable `GH009` shape.

The `61` retried records are,
by why:

- `9` with `GH006: Protected branch update failed`;
- `49` a server's pre-receive refusal whose reason is `failed` and whose output holds no code,
  the shape the issue's three pushes arrived in;
- `3` a push that stalled or was offline.

So every failure the service stopped on in that boot is a `GH009` refusal,
and `13` of them happened in about seven hours.
The `13` fall between 2026-11-26T20:12:53-05:00 and 2026-11-27T03:19:13-05:00,
and the `49` unreadable refusals fall between 2026-11-26T16:46:32-05:00 and 2026-11-27T03:10:02-05:00,
interleaved with the readable ones and often within the same minute:
`20:12:53` readable with `20:13:04` unreadable,
`21:26:20` with `21:26:21`,
`01:25:57` with `01:27:29`.
The interleaving is consistent with one condition of GitHub's and is not proof of it.

The boot's journal also held `70` lines about a planned retry,
which is not the same count as the `61` records whose outcome is `retrying`;
what the difference between the two counts was cannot be told now,
because the journal is gone,
so this page uses the `61` alone.

### What the refused pushes carried

The repository tracks eight image kinds through Git LFS,
at `.gitattributes:3` to `.gitattributes:10`:
`*.png`,
`*.jpg`,
`*.jpeg`,
`*.gif`,
`*.webp`,
`*.heif`,
`*.avif` and `*.jxl`,
and its LFS store holds `2180` objects,
`362688345` bytes.

For each of the thirteen refused pushes,
the commits the push carried were read from the journal's own record of the branch's
previous landed push up to the refused commit,
and none of the thirteen carried a single path under an LFS pattern.
The thirteen pushed between one and fifteen commits each.
That is a reading of changed paths,
which is what a push publishes;
the gate read rechecked five of the commits at blob level as well,
finding no LFS pointer blob in any of them,
and the other eight cannot be rechecked now.

Of the refusals this repository names a commit for,
there are six:
three readable ones,
`634b29b15e` of 2026-10-15,
`0bd15253d5` and `0f69dbfe93`,
and the three bare ones of 2026-11-26.

- `0bd15253d5`,
  the refusal of 2026-11-27T01:26:26,
  three commits,
  three changed files;
- `0f69dbfe93`,
  the refusal of 2026-11-27T17:43:56,
  six commits,
  thirty-five changed files;
- `634b29b15e`,
  the refusal of 2026-10-15,
  one commit,
  two changed files;
- `f4e8d2fb9b`,
  `95f72f6d3b` and `bbc1d4d626`,
  the three bare refusals of 2026-11-26T19:44:26,
  one commit each,
  of three,
  three and four changed files.

None of the six carries a patterned path.
The gate read rechecked five of them at blob level as well,
finding no LFS pointer blob in any,
and the sixth,
`634b29b15e`,
changes a handover file and a TypeScript test,
which `git check-attr filter` reads as `unspecified` for both.

That is the measurement GitHub's documented cause does not fit:
its LFS integrity check blocks a push whose referenced LFS files were not uploaded,
and these pushes referenced none,
while the upload that would have sent them ran before each push.

### How each refusal ended

All thirteen refused commits of the measured boot were on GitHub when the journal was read,
and `gh api repos/Aquaticats/Monochromatic/commits/<oid>` answered for each;
three of them were asked again by the gate read on 2026-11-29 and answered.

Of the thirteen,
eleven were carried by a later landed push of the same branch,
`0.1` to `39.7` minutes after the refusal,
median `3.8` minutes.
The other two are on GitHub by other paths:
one is an ancestor of `main` today,
and the other's branch head on origin is a later commit.
The one of 2026-11-27T17:43:56,
which came after that boot,
was carried by a person's `git push origin main` `204` seconds later.

For comparison,
the `9` `GH006` refusals were each carried by a later landed push of the branch `0.1` to `218.7` minutes later,
median `1.1` minutes,
and `46` of the `49` bare refusals were followed by a landed push of the branch,
`0.1` to `66.8` minutes later,
median `6.7` minutes.
Those spans measure when the branch next published the commit,
which is usually the next commit of the same session,
never the clearance of the refusal itself.

The journal cannot show a retry landing its own commit:
all `70` planned retries in that boot were followed by a push of a tip that had moved,
so no retried record landed the same oid.
Whether a retry of the same commit would have landed is therefore unmeasured,
and the one timed clearance is a person's push and not a retry.

### What GH009 is, from GitHub and from the LFS client's maintainers

GitHub documents the condition,
not the code,
on
[Resolving Git Large File Storage upload failures](https://docs.github.com/en/repositories/working-with-files/managing-large-files/resolving-git-large-file-storage-upload-failures),
fetched 2026-11-27 and read again on 2026-11-29:

> The Git LFS integrity check ensures that all referenced Git LFS files in a push have been
> uploaded properly.
> If the check detects referenced files that have not been uploaded,
> you will receive an error message and your push will be blocked.

Its remedy is client-side:
"you must reinstall your local Git LFS client",
then `git lfs install` and `git lfs push --all origin`.
The page names no error code anywhere,
so that its remedy belongs to the code `GH009` is an inference and not the page's own statement,
and it says nothing about whether such a refusal clears by itself.

The `git-lfs` maintainer reads the same text differently,
in
[the git-lfs maintainers' comment on issue 4787](https://github.com/git-lfs/git-lfs/issues/4787#issuecomment-995811913),
whose text and author were read again on 2026-11-29:

> This message comes from GitHub and it means that something went wrong on their end.
> You'll want to contact GitHub support as directed to see if they can help you figure out
> what's wrong.

GitHub's own page says nothing about the code,
and the package's own comment records that GitHub answers refusals of more than one kind with codes of one family
(`../../package/git-policy/cli/src/native/push/push_retry_failure.rs:88`),
so the code alone never identifies the condition.
The words after the code do,
and they say the server could not check the integrity of the push's LFS objects.

**A refusal that will never succeed cannot be told apart from one that will**:
GitHub documents no marker,
the client's output carries none,
and the two shapes measured here differ in nothing this page can show to be the cause.
The only way to learn whether a given refusal would have cleared is to try it again,
and this repository's records show every refusal whose end they hold clearing,
and none that stayed.

### Where the refusal is recorded

The service's own state folder
(`~/.local/state/monochromatic-git-policy-cli`) holds the instances' landing journals,
the retry plans and the claim watches,
it was `8805884` bytes when read on 2026-11-29,
and no file in it holds `GH009` or `GH006`
(`grep -rl -e GH009 -e GH006` over it answers nothing).
That search could not have found a refusal's record even if one were there:
a record is a plain file in the Git directory of the worktree whose commit it was,
not a file in this folder.
The refusal lives in journald,
in that worktree's record,
and in the failure words the next command prints,
and the record is removed once its words are written out.
An earlier refusal than the retained journal is therefore not recoverable from the service's own records,
and the one of 2026-10-15 survives only in [the LFS note][].

### What could not be measured

- Whether the retried shape clears faster than the final shape:
  both groups end at the branch's next push,
  which is usually a new commit.
- What any of the thirteen would have done on a second try seconds later,
  which would need a live server answering the same way twice.
- When the refusal of 2026-11-27T17:43:56 actually cleared:
  the record holds a refusal and a landing `204` seconds apart,
  nothing between them.
- The cost of the upload add-on,
  since probing it means offering objects to the real repository's LFS server.
  A `git lfs push --dry-run` is documented and was not run here:
  whether it contacts the server was not read in the client's source.
- Whether the two shapes are one condition,
  for the reasons under "The second shape of refusal,
  the bare `(failed)`".

## The decisions that already bind the answer

Each quotation below is checked against its file by a script,
and each line number is the line it stands at in the worktree this page was revised in.

### What an owner decision already settles

`SPEC.md:10217` to `SPEC.md:10225` records the owner's correction of 2026-11-03,
verbatim in its first two lines and in the project's words after them:

```text
// package/git-policy/cli/SPEC.md:10217
Owner correction (2026-11-03,
verbatim):
"never fail doesn't primarily mean retries!"
A failure that can happen is a design defect to remove by construction (one owner,
durable hand-over,
nothing to wait for).
A retry is at most the last resort for a cause outside the system,
and then the cause is named and why it cannot be
designed out is said.
```

`SPEC.md:10227` to `SPEC.md:10242` names this refusal as outside our control and allows both answers:

```text
// package/git-policy/cli/SPEC.md:10227
What is outside our control (owner,
question tool,
2026-11-03;
binding):
the wrapper may stop with a clear message,
or retry
where the cause can clear by itself,
and work already handed over stays on disk and the next run finishes it.
- network down (no route,
  DNS,
  reset,
  refused);
- the remote refusing (login or auth,
  a server hook,
  GitHub's GH009,
  branch protection);
```

So what the owner is deciding is not whether retrying is permitted,
which is allowed,
but which of the two answers is wanted for this cause,
how large a retry is,
and,
if a retry is chosen,
what the cause is named as,
which the correction of 2026-11-03 requires of any retry.

The decision of 2026-11-03 that a server hook's decline stops the branch
is quoted in the package's own words at `README.md:6531` to `README.md:6535`,
and it is what makes a `GH009` refusal final today:

```text
// package/git-policy/cli/README.md:6531
  Three failures stop the retry until the person's next commit
   (owner decision,
  2026-11-03:
  "Offline is retried,
  but auth and server hook declines stop until your next commit."):
```

`SPEC.md:10880` and `README.md:6542` are the classifier's reading of that decision,
quoted above.

The decision of 2026-11-11 that GitHub's `GH006` refusal is retried five times is the precedent options B and E copy,
at `SPEC.md:10869` to `SPEC.md:10877`:

```text
// package/git-policy/cli/SPEC.md:10869
One cause is tried a fixed number of times instead of until it passes:
a refusal GitHub answers with `GH006: Protected branch update failed for <ref>`
is the hosting service's own protected-branch rule,
which cleared by itself three times in this repository and can also refuse every push,
so a push answered with it is given `PROTECTED_BRANCH_TRIES` tries in all,
which the default first pause spreads over two and a half minutes,
and is then reported as failed (owner decision,
2026-11-11:
"Make the wrapper auto retry on GH006").
```

What sized that figure is recorded beside it,
at `doc/planning/cli-git-shipped-limits-audit.md:2380` to `doc/planning/cli-git-shipped-limits-audit.md:2383`,

```text
// doc/planning/cli-git-shipped-limits-audit.md:2380
  With the default first pause the last try comes 150 seconds after the first refusal,
  past the two minutes the refusal recorded at `2026-11-11T06:42-05:00` took to clear
  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
  A hook decline with no such words is still final.
```

and that is the figure a `GH009` bound cannot borrow:
the one timed `GH009` clearance is an upper bound of `204` seconds,
which is past the `150` seconds this figure covers.
The same record states what the plan does with every other cause,
at `doc/planning/cli-git-shipped-limits-audit.md:2372`:

```text
// doc/planning/cli-git-shipped-limits-audit.md:2372
  the pauses keep these values and stay uncounted for every cause but one.
```

The plan's own record of tries with no count is not a wait of a command,
and the owner's rule that nothing waits forever does not reach it,
at `doc/planning/cli-git-no-unbounded-waits.md:351` to `doc/planning/cli-git-no-unbounded-waits.md:356`:

```text
// doc/planning/cli-git-no-unbounded-waits.md:351
32. The push retry plan (`src/native/push_retry.rs`):
    by design it keeps trying;
    each try is bounded by entry 23,
    and the plan
    spaces the tries (10 s to 10 minutes).
    This is the owner's "keep retrying" and is not a wait of the command.
```

What the owner chose for a push that stops making progress is the same shape,
at `SPEC.md:12441` to `SPEC.md:12449`:

```text
// package/git-policy/cli/SPEC.md:12441
  "Bound it,
  keep retrying (Recommended)" ("A connected push that stops making progress for a measured time is
  ended;
  the service's retry plan keeps the push and tries again;
  the command returns with a line saying the push is
  queued.").
```

And the rule that bounds every wait of a command is the owner's,
at `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:271`:

```text
// doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:271
  "60s is fine for adding worktrees" and "nothing should ever wait forever or indefinitely" already decide that a 600-second window does not fit;
```

### Which decision each option amends

- A amends none of them.
  It keeps the decision of 2026-11-03 for this refusal,
  and it changes words,
  which the `SPEC.md` and `README.md` passages quoting them follow.
- E amends the decision of 2026-11-03 for this refusal,
  as the decision of 2026-11-11 amended it for `GH006`,
  and it leans on the correction of 2026-11-03 by naming the cause.
- B amends the decision of 2026-11-03 for this refusal and copies the shape of the `GH006` decision of 2026-11-11,
  whose figure does not fit the one timed `GH009` clearance.
- C amends the decision of 2026-11-03 for this refusal,
  and it gives this refusal the treatment `README.md:6551` already gives a rejection whose
  reason the release does not know,
  which the plan's own entry 32 already allows.
  It must name the cause in its retry record,
  by the correction of 2026-11-03.
- The upload add-on amends none of them,
  and adds a step to a push path whose upload step already exists.

## Options

Four ways the service can answer a readable `GH009` refusal,
and one add-on that can be laid on whichever of them is chosen.
Each example is a case from this repository's own record,
and each case is walked through all four under "The case of 2026-11-27T17:43:56,
in each option".

### A. Keep the refusal final, and rewrite the words

The service keeps stopping at a readable `GH009` refusal,
and the record says what the machine measured and what GitHub's page says,
without claiming that the page's remedy is this refusal's remedy.

#### How it works

`final_failure` and `out_of_tries` are untouched,
the decline's record is one string,
and every `SPEC.md` and `README.md` passage that quotes the record follows it.

#### What it stores or changes for good

One string of a person's record,
and the two passages that quote it.
No plan,
no child,
no count,
no new file.
For good:
a person who meets the refusal learns that the server could not check the push's LFS objects,
that every refusal this repository recorded cleared,
and that a push by hand is the action the record shows working;
and the service never pushes that branch again until something moves its tip.

#### What a person reads

Today:

```text
monochromatic-git-policy-cli: the server refused this push: a hook on the server (a check the server runs before it accepts a push) declined it, with the message shown below. The commit service stops pushing this branch until your next commit. A push by hand may succeed if the cause has cleared: fix what the message names, or wait, then push by hand or commit again.
```

What A would write instead,
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server refused this push: it could not check the integrity of the Git LFS objects this push references, with the message shown below. Those objects were uploaded before this push was tried, and every refusal of this kind this repository recorded cleared within minutes. The commit service stops pushing this branch until a commit or another command moves it; pushing by hand needs no new commit and has cleared every recorded one.
```

#### What it gives up

Publication without a person.
A branch nobody touches again stays unpublished until someone pushes it,
and on this machine that has cost a session's own hand push,
which the handover now tells every session to make.

#### The case of 2026-11-27T17:43:56

The record appears at once;
the branch stays at `0997c27674` until a person pushes at 17:47:20,
`204` seconds later,
which is what happened.

### B. Give it the shape GH006 gets, with the count and the record made true

A readable `GH009` refusal becomes a counted cause:
`LFS_INTEGRITY_TRIES` tries in all,
counted on the push's own try number,
with the pauses the plan already makes,
and the record after the last try names the tries,
the span,
both ways out,
and what the server last said.

#### How it works

`final_failure` gains a cause matched on GitHub's `GH009` words,
the counted path `PROTECTED_BRANCH_TRIES` already has is generalised to a second cause,
and the last-try rule is written with it:
a plan born of a readable `GH009` refusal stops at its last try whatever words that try came back with,
which is what makes "five tries" a bound at all.
Today the stop cannot fire on a try whose words carry no code,
because `out_of_tries` asks the words of the try that just ended
(`../../package/git-policy/cli/src/native/push/push_retry_failure.rs:349`):

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:349
pub fn out_of_tries(
    output: &str,
    try_number: u32,
) -> bool {
    return protected_branch_refusal(output).is_some() && try_number >= PROTECTED_BRANCH_TRIES;
```

#### What it stores or changes for good

A new cause in the classifier,
a count constant,
the generalised counted path,
a first notice and a last-try notice,
and a control that puts a code-less fifth try behind four coded ones.
The plan file keeps the shape it has.
For good:
at most four extra pushes per refusal,
a stop with a count and a span,
and a record that names what the server said on the try that used up the count.

#### What a person reads

The first notice,
modelled on the one the plan writes for `GH006`
(`../../package/git-policy/cli/src/native/landing/service_work_planned_retry.rs:107`),
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the commit service tries this push again by itself in 10 seconds (try 2 of 5). The server could not check the integrity of the Git LFS objects this push references, and that refusal can clear by itself; if the server refuses try 5 as well, the service stops trying this branch and tells you what the server said.
```

The record after the last try,
modelled on `out_of_tries_words`
(`../../package/git-policy/cli/src/native/push/push_retry_failure.rs:501`),
which for `GH006` names the count,
the span and both ways out,
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server refused the last try of this push, and the commit service has stopped trying this branch, after 5 tries over 2 minutes and 30 seconds. The server could not check the integrity of the Git LFS objects this push references; that refusal was the server's answer at that moment, and every one this repository recorded cleared. What the server said on the last try is below. Fix what the message names and commit again, or run `git push` by hand, which needs no new commit.
```

#### What it gives up

A clearance that comes after its last try has ended,
about `164` seconds after the refusal.
The one timed clearance closed somewhere inside `0` to `204` seconds,
so the record neither shows B covering it nor shows B missing it,
and the figure is the `GH006` figure and not a `GH009` figure.

#### The case of 2026-11-27T17:43:56

Tries after pauses of 10,
20,
40 and 80 seconds,
the last ending about `164` seconds after the refusal,
about `40` seconds before the hand push that landed the commit.
Its four new tries all fall before the moment the refusal is known to have cleared by,
and the last of them ends about `40` seconds before the hand push that landed the commit.
So this case does not show B failing and does not show it working.

### C. Give it the schedule every unclassified refusal gets

A readable `GH009` refusal stops being a decline.
Matched on GitHub's `GH009` words,
so every other hook decline keeps the decision of 2026-11-03,
it takes the path the bare `(failed)` refusal already takes:
the plan retries it with doubling pauses up to 600 seconds until it lands or something moves the tip,
and the retry record names the cause.

#### How it works

`final_failure` no longer answers `Declined` for a push whose output holds GitHub's `GH009` words,
which needs the same code match B needs.
Nothing else is built on the retry side:
the uncounted path `README.md:6551` describes is the path this refusal takes.
The retry notice must also name the cause,
which today's notice for an unclassified cause does not.

Widening this to every server hook decline is a different change,
which would amend the decision of 2026-11-03 for every hook on every server,
and it is not what C is.

#### What it stores or changes for good

The classifier's decline reading narrows,
and the retry notice gains the cause.
For good:
one schedule for both shapes,
as far as the words allow,
and a push that publishes whenever the server's condition clears,
with nobody watching.

#### What a person reads

The retry notice,
modelled on today's for an unclassified cause
(`../../package/git-policy/cli/src/native/landing/service_work_planned_retry.rs:114`),
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the commit service tries this push again by itself in 10 seconds (try 2), and keeps trying with longer pauses until the push lands or something moves this branch. The server could not check the integrity of the Git LFS objects this push references.
```

There is no stop record,
because there is no stop.

#### What it gives up

The end.
A person who is not watching learns nothing,
and a branch that stays refused is pushed again every ten minutes,
each push costing what a push costs on this host,
for as long as nothing moves the tip.
It also gives up the distinction between a cause that clears and one that does not,
so a refusal that would never clear is never reported as one.

#### The case of 2026-11-27T17:43:56

Tries after pauses of 10,
20,
40,
80 and 160 seconds,
the fifth starting about `324` seconds after the refusal.
The commit landed by hand at `204` seconds,
so in this case C's first try that could still have mattered came `120` seconds after the person had already done it,
and,
with nobody pushing by hand,
C would have kept trying.

### E. One more try after the first pause, then final

The refusal gets a second try at the first pause,
ten seconds by default,
and it is final if the server refuses that as well.

#### How it works

As B,
with a count of two,
and with the same last-try rule for the code-less case,
so that a code-less second try still ends the plan.
It is the smallest counted change:
the plan already numbers its tries and already has the first pause.

#### What it stores or changes for good

The same three pieces as B,
with a count of two instead of five.
For good:
one extra push per refusal,
and a stop about `14` seconds after it.

#### What a person reads

The first notice is B's with `2` in place of `5`;
the record after the last try,
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server refused the last try of this push, and the commit service has stopped trying this branch, after 2 tries over 10 seconds. The server could not check the integrity of the Git LFS objects this push references; that refusal was the server's answer at that moment, and every one this repository recorded cleared. What the server said on the last try is below. Fix what the message names and commit again, or run `git push` by hand, which needs no new commit.
```

#### What it gives up

Every clearance after about `14` seconds,
which is all but the fastest,
since the three refusals of 2026-11-26 cleared within a minute at the rounds' own telling
and the one of 2026-11-27 cleared no later than `204` seconds.

#### The case of 2026-11-27T17:43:56

One try ending about `14` seconds after the refusal.
On this case E spends one push and changes nothing else.

### The upload add-on, which was option D

The page's option D ran `git lfs push --all origin` on a refusal and then B's retry.
That repeated the retry of B,
so it was B plus a step and not a fifth answer,
and asking it as one of the retry answers made "B with the upload" unreachable.
It is now a question of its own,
laid on whichever answer to question 1 is chosen.

#### How it works

On a readable `GH009` refusal the service runs `git lfs push --all <remote>` in the repository with its own bound,
then answers as question 1 said.
`--all` pushes every object referenced by any commit reachable from every local ref when no ref is given,
and `--dry-run` prints what would be pushed without pushing it.
With the client's documented default of a hundred objects a batch,
`2180` objects are at least twenty-two requests,
and the wrapper's own plan names `500` objects a run.

#### What it stores or changes for good

A child process with its own bound in the service's push path,
its words in the record,
a control against a fixture LFS server,
and the `SPEC.md` passage for the new step.
For good:
on every refusal,
the repository's whole LFS store is offered to the server's LFS endpoint again,
including objects of refs the refused push does not carry.

#### What a person reads

Proposed and not in the tree,
and built without the sample figure the earlier draft invented:

```text
monochromatic-git-policy-cli: the server could not check the integrity of the Git LFS objects this push references, so the commit service offered this repository's LFS objects again before trying the push again. What the upload said is below.
```

#### What it gives up

Nothing this repository's record shows is missing,
and it adds a statement that can read as "the cause was looked at" when it was not:
the objects the refused pushes would have carried were already uploaded by the step every push runs,
and none of the five rechecked pushes carried an LFS object at all.

#### The case of 2026-11-27T17:43:56

That push carried six commits and thirty-five changed files,
none of them under an LFS pattern,
so the upload would have had nothing to send for it,
and the record would have had to say so.

### The case of 2026-11-27T17:43:56, in each option

The commit `0f69dbfe93` was pushed to `main` at 17:43:56 and refused with the readable
`GH009` words and `pre-receive hook declined` after `3.513` seconds.
The refusal cleared at some moment between 17:43:56 and 17:47:20,
when one `git push origin main` with nothing changed landed it,
`204` seconds later.

- A:
  the record says what happened at once,
  and the commit waits for a person.
  It waited `204` seconds and a session's command.
- E:
  one try at about `14` seconds.
  It would have landed the commit if the refusal had cleared by then,
  which nothing records;
  after it,
  the same record A writes.
- B:
  four tries,
  the last ending about `164` seconds.
  It would have landed the commit if the refusal had cleared inside the interval that ends there,
  which the record does not exclude and does not confirm.
- C:
  tries that include all of B's,
  and the next at about `324` seconds.
  With nobody pushing by hand it would have kept trying past the moment the person landed the commit.
- The add-on:
  as whichever of the four is chosen,
  with an upload of the whole store before the first try,
  which had nothing of this push's to send.

### The bare `(failed)` refusal, in each option

The record of one of the three of 2026-11-26,
quoted under "The second shape of refusal,
the bare `(failed)`",
is a push of a round branch whose reason is `failed` and whose output names no code.

- A changes nothing here:
  that shape is already retried with no count,
  and A is about the readable shape.
- E and B leave it as it is under question 1's answer,
  and the last-try rule reaches only a plan born of a readable refusal.
  A plan whose every try comes back bare still never fires a stop,
  which is why question 2 exists.
- C reaches no further here either,
  since it is matched on GitHub's words and this shape carries none.
  The shape already has C's schedule,
  and C gives the readable shape the same one.

## Ranking

The order is C > B > E > A,
with no place for the upload add-on,
which is asked separately and ranked within its own question.

The criterion is what each answer delivers for this workload:
a commit published without a person,
then what a person is told when it is not published,
then what the host is asked to do.
Effort to build is stated per option and is not in the order.
The workload is the one this repository recorded:
refusals that arrive in bursts,
every recorded one of which cleared,
pushes that take seconds on this host but have taken minutes under load,
and branches that can stay quiet for hours with nobody watching.

C over B,
by what each delivers.
C covers every moment of the clearance window and B covers only its first `164` seconds,
and the one timed clearance has an upper bound of `204` seconds,
so the record leaves open whether B would have published it and C's later tries would.
C gives up the end and the record:
nobody is told,
and a branch that stays refused is pushed every ten minutes.
That is the reason to prefer B if a person's being told matters more than a window no measurement closes,
and this page prefers C because every refusal the record holds cleared,
and no refusal that stayed exists to be told about.

B over E,
by what each delivers.
Both end with the same record and the same two ways out,
and B's last try comes `164` seconds after the refusal against E's `14`,
so B covers a window ten times longer at the price of three more pushes,
each of which took `3.513` seconds in the one case this repository timed.
E is the same promise with less of it,
for about a quarter of the pushes.

E over A,
by what each delivers.
E can publish with nobody watching inside the first pause,
and A cannot publish without a person at all.
A tells the person at once and asks the host for nothing,
which is the right answer only if no retry ever lands,
and the record holds no refusal that stayed,
and no refused commit landed by a retry.

The add-on,
against the same answer without it,
by what each delivers.
It is laid on top of any of the four,
so the comparison is with that answer alone.
It adds an upload that cannot act on a push's own objects,
because they were uploaded before the push was tried,
and it can only add a statement that the cause was looked at.
Neither of its two claimed deliveries survives that:
the mend is for a cause the documented page names and the measured pushes did not have,
and the missing-object finding cannot arise for an object the existing upload already sent.

What would invert the top pair is one measurement:
a refusal that is still refused after ten minutes of trying,
or a clearance timed after `164` seconds and before the next try.
Neither is in any record here,
and the tabulation by target ref named under "The second shape of refusal,
the bare `(failed)`" would also show whether the readable shape is a fact about `main` rather than about `GH009`.

## What each option costs to build

- A:
  one string in `../../package/git-policy/cli/src/native/push/push_retry_failure.rs`,
  the tests that hold it,
  and the `SPEC.md` and `README.md` passages that quote it.
- E and B:
  a cause in `final_failure` and its constant,
  a count beside `PROTECTED_BRANCH_TRIES`,
  `out_of_tries` generalised to a second cause with the last-try rule,
  the notice the code chooses at `../../package/git-policy/cli/src/native/landing/service_work_planned_retry.rs:107`,
  the drain's question at
  `../../package/git-policy/cli/src/native/landing/service_work_drains_awaiting_the_due_push_retries.rs:170`,
  `out_of_tries_words` and a second set of words beside it,
  and the controls:
  `a_protected_branch_refusal_is_given_a_fixed_number_of_tries` at
  `../../package/git-policy/cli/src/native/push/push_retry_failure_tests.rs:430`,
  a code-less fifth try behind four coded ones,
  and `a_push_a_server_hook_declines_is_not_tried_again` at
  `../../package/git-policy/cli/src/native/landing/service_push_retry_tests.rs:1724`,
  which pins that a hook decline is not tried again and which a readable `GH009` refusal now contradicts.
  With B or E,
  the record that `doc/handover/cli-git-rust-implementation.md:4876` to `:4879` tells sessions to make by hand
  is no longer always needed and the handover entry says what it is for.
- C:
  several lines of `final_failure` to stop reading GitHub's words as a decline,
  the same control at `../../package/git-policy/cli/src/native/landing/service_push_retry_tests.rs:1724`,
  the retry notice's cause at `../../package/git-policy/cli/src/native/landing/service_work_planned_retry.rs:114`,
  and one `SPEC.md` passage.
- The add-on:
  a child process with its own bound in the service's push path,
  its words,
  a control against a fixture LFS server,
  and the `SPEC.md` passage for the new step.

## Questions for the owner

### Question 1. What should the commit service do when GitHub refuses a push with GH009?

GitHub sometimes answers a push with
`remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.`
and `pre-receive hook declined`.
The wrapper reads a `hook declined` reason as a decline the service must not retry,
by the owner's decision of 2026-11-03,
so it stops pushing that branch until a commit or another command moves the tip.
Every refusal whose end this repository records cleared:
fourteen readable ones from the boot of 2026-11-26 onward,
one of them timed at no more than `204` seconds by the push that landed it,
and two earlier ones of 2026-10-15 and 2026-11-09,
of which [the LFS note][] records the first's landing by a plain push and the
protected-branch note records only the second's refusal.
None of those landings was a retry,
so whether a retry would land one is not measured here.

The four answers,
each with how it works,
what it changes for good,
what it gives up,
and a case from this record:

1.  Stay final,
    and rewrite the record (option A).
    How it works:
    nothing in the classifier or the plan changes;
    the record says the server could not check the push's LFS objects,
    that those objects were uploaded before the push,
    and that a push by hand has cleared every recorded refusal.
    For good:
    no new machinery,
    and a record that claims only what is measured.
    Gives up:
    publication without a person.
    On 2026-11-27T17:43:56 the commit landed `204` seconds later,
    by a session's hand push.
    Today's handover already tells sessions to make that push.
2.  One more try after the first pause,
    then final (option E).
    How it works:
    the first pause is ten seconds by default,
    and a refused second try ends the plan.
    For good:
    one extra push,
    about `14` seconds of coverage,
    and a stop record.
    Gives up:
    every clearance after `14` seconds,
    which is all of the recorded ones that were timed.
3.  The shape `GH006` gets:
    five tries over about two and a half minutes,
    then final (option B).
    How it works:
    a counted cause and a last-try rule that stops whatever words the last try came back with.
    For good:
    about `164` seconds of coverage and a stop record naming the count and the span.
    Gives up:
    a clearance after `164` seconds,
    and it gives up the `GH006` figure's justification,
    since the one timed `GH009` clearance has an upper bound of `204` seconds.
4.  The schedule every unclassified refusal gets:
    keep trying with pauses up to ten minutes
    (option C).
    How it works:
    a readable `GH009` refusal stops being read as a decline,
    matched on GitHub's words,
    and takes the uncounted plan,
    whose record names the cause.
    For good:
    coverage of every clearance,
    and one schedule for this refusal and the bare shape.
    Gives up:
    any record of a stop,
    and it asks the host for a push every ten minutes while the branch stays refused.

The ranking is C > B > E > A,
for the reasons under "Ranking":
C covers every clearance and tells nobody,
B covers `164` seconds and tells,
E covers `14` seconds and tells,
A tells at once and publishes nothing.
If being told matters more than the window no measurement closes,
B > C is the order,
and the page says so there.

This is a preference and a size,
and the permission is not in question:
`SPEC.md:10227` to `SPEC.md:10242` already allows stopping with a clear message or retrying
where the cause can clear by itself.
A wrong answer changes what a person's push does,
more pushes or none,
and nothing else.

### Question 2. Should a plan born of a bare `(failed)` refusal be bounded too?

A push can also be refused with the reason `failed` and no `remote:` line,
as three pushes of 2026-11-26 were.
That output names no code and no hook,
so nothing the service receives says which cause answered,
and the wrapper retries it with no count until the push lands or something moves the tip,
which the owner's decision of 2026-11-11 left as it was when `GH006` was made the one counted cause.
In the measured boot,
`49` records were of this shape,
and `46` of them were followed by a later landed push of the branch,
which is not shown to be the retry itself.

The answers:

1.  Give it whatever count question 1 gives the readable shape,
    and the same last-try rule.
    How it works:
    the plan's stop would ask the try number alone for this shape,
    since there is no code to match.
    For good:
    one rule,
    and no plan that runs without an end.
    Gives up:
    the uncounted retry the owner left in place on 2026-11-11,
    and it needs words that claim no cause,
    because the server named none.
2.  Leave it as it is,
    uncounted,
    whatever question 1 answers.
    How it works:
    no change at all.
    For good:
    it keeps the one datum this shape has,
    which is that `46` of `49` branch pushes went on to publish.
    Gives up:
    a bound on the readable shape that a bare last try springs,
    unless the last-try rule of question 1 holds for plans born of a readable refusal,
    which this page writes as part of B and E.
3.  Make the readable shape uncounted instead,
    which is question 1's fourth answer.
    How it works:
    the readable shape takes the uncounted plan and the bare shape is left as it is.
    For good:
    one rule for both shapes,
    from the other side.
    Gives up:
    what question 1's fourth answer gives up.

Ranking:
1 > 2 > 3,
by what each delivers.
One rule delivers a bound that a plan cannot escape;
leaving the bare shape alone delivers the schedule it already keeps;
unbounding the readable shape gives up the stop altogether.
If question 1 is answered with a bound,
answer 1 is the one that keeps it a bound.
A wrong answer here changes what the service does for pushes whose output says almost nothing,
and it is not words only.

### Question 3. What should the stop record name besides the server's words?

Asked only if question 1 is not its fourth answer,
because that answer writes no stop record.
The record is a person's only account of why their branch is not published.

The answers:

1.  The server's words,
    and that a push by hand has cleared every refusal this repository recorded.
    How it works:
    one sentence above GitHub's own lines.
    For good:
    it names an action with a record of every such refusal it holds the end of clearing,
    and none that stayed.
    Gives up:
    GitHub's own remedy,
    which this page cannot tie to this code.
2.  The server's words only,
    and nothing about what might clear it.
    How it works:
    the decline's present words with "fix what the message names" removed,
    which is what A does.
    Gives up:
    the one action the record supports,
    so a person who was not watching learns what happened and not what to do.
3.  Also GitHub's page's steps,
    `git lfs install` and `git lfs push --all origin`.
    How it works:
    a second sentence naming them as GitHub's suggestion.
    Gives up:
    nothing true,
    but it adds a lead that nothing measured supports:
    the page names no error code,
    the objects it is about were uploaded before every recorded push,
    and none of the five rechecked pushes carried an LFS object.
    A person following it would run an upload with nothing to send.

Ranking:
1 > 2 > 3.
The first names the action the record shows working and claims nothing else;
the second says only what the server said,
which leaves the person without an action;
the third adds a step whose documented cause no measured push had.
This is words only,
but it carries a fact the owner cannot settle by preference:
whether GitHub's page is about this code at all,
which no page read here establishes.

### Question 4. Should the service offer the repository's LFS objects again on a refusal?

Every push the service makes already runs the Git LFS upload first when the repository has one,
and that upload sends the objects the pushed commits point to.
This question asks whether,
on a readable `GH009` refusal,
the service should also run `git lfs push --all <remote>`,
which sends every object any local ref reaches,
before trying the push again.

The answers:

1.  No.
    How it works:
    nothing is added.
    For good:
    every recorded push's own objects were already sent,
    and none of the five rechecked pushes carried an LFS object at all,
    so there is nothing this step could have mended.
    Gives up:
    a repository whose store is missing an object the push does not reference would not be told,
    which the existing upload would also not tell it.
2.  Once,
    before the first try.
    How it works:
    one bounded `git lfs push --all <remote>` per refusal.
    For good:
    it offers the whole store,
    at least twenty-two requests at the client's documented batch of a hundred objects.
    Gives up:
    the same nothing,
    and it adds a record line that can read as "the cause was looked at".
3.  Before every try.
    How it works:
    as 2,
    multiplied by the tries question 1 allows.
    For good:
    the same,
    more often.
    Gives up:
    the same,
    with the requests multiplied by as many as five,
    and on a loaded host the upload is on the path of every try.

Ranking:
1 > 2 > 3.
The first asks the host for nothing and claims nothing;
the second asks for a step whose documented effect no measurement here shows;
the third multiplies it.
This is a preference,
and part of its cost is measurable with `git lfs push --dry-run` in a scratch clone,
which this round did not run.
A wrong answer adds load and a misleading sentence;
it changes no one's command.

## Work that is not the owner's

These are the page's own to correct,
or a defect to fix,
and none of them is asked above.

- The last-try rule of B and E needs its control:
  `out_of_tries` fed a fifth try holding `(failed)` after four holding the code,
  which today answers false and would leave the plan unbounded.
- [the LFS note][] should mark its journal figures as one-time readings of a boot that is no longer retained,
  and say that its "no refused push referenced a Git LFS object" rests on changed paths for
  thirteen pushes and on blob content for five,
  and which five.
- The note's count should be made to read as it now stands:
  one sighting of 2026-10-15,
  three of 2026-11-26,
  and one of 2026-11-27,
  and the issue's own comment records the last of them.
  Accepting them is not a decision,
  and this page takes it out of the owner's list.
- The two shapes should be tabulated by target ref and by whether the ref was new on origin,
  from the next refusals,
  since the journal that held the sixty-two records is gone.
- Option D's earlier sample,
  which said the upload had found "2180 objects,
  nothing the server lacked",
  was not taken from any invocation of `git lfs push`.
  It is removed rather than repeated,
  because a string that stands for a program's output is copied from a capture or built the way the program builds it,
  and nothing here has run that program.
- The handover entry for this page says the ranking is `B > E > C > A > D` and lists five questions.
  Both are now wrong,
  and the coordinating session carries the replacement in this round's report.

## What a person can check

The script `check-citations.ts`,
kept beside this round's report in its scratch folder,
finds every quotation this page takes from a record of this repository in that record,
with whitespace collapsed and comment markers stripped,
and every `path:line` this page cites,
in the file it names.
It answered `0` missing in the run this revision's report names,
and its per-quotation output is in the same report.

[the LFS note]: ../troubleshooting/github-lfs-integrity-rejection.md
