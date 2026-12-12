# Questions the owner is owed for the issues the routing of 2026-12-02 found waiting on a decision

**Unapproved and non-final.**
This is a draft written by an agent (a Claude Code subagent on Sonnet,
started by the coordinating session
because the Pi writer pool was refusing runs),
for the coordinating session to put to the owner.
It decides nothing.
Only the owner declares anything final or approved.
A second pass by an agent of the same vendor as its author is not an independent review.

Written from 2026-12-02T09:18:02-05:00 on,
reading the main checkout of the repository
(`HEAD` was `46bf7c69a4` when the reading began,
`912eb63f5a` at 2026-12-02T09:31:07-05:00 and `c0191d8a0f` at 2026-12-02T09:50:40-05:00,
because other sessions commit meanwhile).
Nothing in the repository was changed.
Every quotation in a block quote was checked against its file or issue text by a script before this draft was handed over.

## Counts

Of the 18 issues in the list,
13 need a question,
3 are already answered by a record,
and 2 have no decision owed now.
Counted by reading each section's verdict line (`rg '^### Verdict' <this file>`),
not by the routing tables.

Need a question (13),
in the list's order:
6289,
6286 (two separable questions),
6403,
6425 (one part;
the other part is answered),
6386 (a direction and three details),
6377,
6407,
6406,
574 (three separable parts),
492 (three separable parts),
6360 (a question on how eleven choices are answered,
a second on the port's pause,
and the eleven choices),
6359, 6790.

Already answered by a record (3),
with the record and its lines:

- 6313:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  lines 4132 to 4165,
  the owner's answer of 2026-11-30T17:35:58-05:00 ("An ordinary policy (Recommended)") and the points it settles.
- 6375:
  `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
  lines 333 to 347,
  the owner's answer "Remove around it (Recommended)";
  `package/git-policy/cli/SPEC.md` (the passage naming the decision,
  around line 4232) says the removal does it.
- 6440:
  `doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md`,
  lines 31 to 36 (cargo-shadow removes the build folders of old toolchains by size and last-modified time),
  and `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
  lines 53 to 57 (its limits approved).
  What is left (review by another vendor,
  merge,
  release,
  and the switch-on of the cleanup service,
  which waits on a question already pending) is not a new owner decision;
  the hold on it is the one decision of "Decisions asked more than once".

No decision is owed now (2):
6276,
whose premise is out of date (the guardrail hook is registered today and an audit of 2026-10-17 already lists it;
one end-to-end check remains),
and 6681,
which waits on a build and a measurement.

One decision asked in four issues (6377,
6386,
6425,
6440):
whether the owner's hold of 2026-11-18 still binds;
drafted once in "Decisions asked more than once".

## Where this survey's reading differs from the routing tables of 2026-12-02

These are facts found in the repository that the tables did not carry;
each is sourced in its section.

- 6313:
  the planning page's two questions were decided on 2026-11-30;
  the table read them as open.
- 6375:
  the owner answered on 2026-11-12 and `main` removes around a foreign volume;
  the table read the refusals of the migration's `--remove-old` and `--rollback` as the worktree removal.
- 6440:
  the table linked the branch to the thirteen questions of the cleanup by age;
  I found no text that does.
- 6276:
  the guardrail hook is registered in this checkout's untracked project settings (an audit of 2026-10-17 already lists it) and copied into 56 of 58 worktrees;
  the issue and the table read other settings files,
  and the cited incident probably ran before the guardrail's bundle held the real-Git rule
  (the first committed bundle that holds it is about 24 minutes after the incident).
- 6425:
  the owner's "Remove after a bound" decides the direction of the second retention question.
- 6377:
  the table dated home-drive stalls of 29,005 ms to 2026-11-30;
  the handover section that holds them reads old-drive numbers.
- 6386:
  two of the branch's questions are in the questions file;
  the third is only in an issue comment.

## How to read a section

Each issue of the list has one section,
in the list's order.
A section that needs the owner holds the question as the owner would read it,
the facts it rests on with their sources,
two to four options best first with the first one marked "(Recommended)",
the ranking with a reason for every adjacent pair,
and what could not be sourced.
A section that a record already answers names the record,
quotes the lines,
and drafts no question.
The routing tables of 2026-12-02 are other agents' readings:
no fact in this draft rests on them without its own source.
A probe or a count of this draft's own is marked as such where it is made.

## Issue 6313: refuse a worktree outside the place, in the Git wrapper

### Verdict: a record already answers it

The issue lists four open points for the design:
where the per-repository place setting lives and what a repository without it gets,
which add forms the refusal covers,
what the refusal says,
and what `doctor` reports about worktrees already outside the place.
The owner answered the first,
second and fourth,
with the shape of the whole rule,
on 2026-11-30.
The routing table of 2026-12-02 read the planning page as still holding two open questions;
the page itself now says they were decided.

The record that decides,
and what it decides:

> At 2026-11-30T17:35:58-05:00 the owner chose "An ordinary policy (Recommended)":
> the settings file lists `"worktree-place": ["error", {"place": ".claude/worktrees"}]` under `policies`,
> with a severity,
> `--no-enforce-worktree-place` directly after `add`,
> and a JSON finding with exit status 1.

> Source:
> `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4141-4145`

The same section lists the points the answer covers:
a repository that does not turn the rule on is refused nothing,
the rule covers every `git worktree add` through the wrapper whatever its form,
the setting is read from the settings file of the worktree where the add runs,
and `doctor` reports a registered worktree outside the place in a section of its own without changing its exit status.
The planning page repeats the decision at its end:

> Nothing is built until the project says the ZFS clone route has landed.

> Source:
> `doc/planning/cli-git-worktree-place-a-refusal-and-the-setting-it-reads.md:2158`

The one thing still waiting is not a decision to ask now:
the record says the owner will say when the ZFS clone route has landed,
which the issue itself names as its condition.
The implementation plan says what stands today:

> the checks of steps 20 and 21 are merged and no command reaches them

> Source:
> `doc/planning/cli-git-zfs-worktree-implementation-plan.md:39`

What could not be sourced:
no record fixes the refusal's exact words.
The issue asks for the words to follow `AGENTS.md` rule `DGT`
(the destination it refused,
the place it expects,
and how to proceed),
and the planning page has a section "The refusal's words" that proposes them.
I found no owner decision on those words and I drafted no question for them,
because a rule already governs their content.

## Issue 6289: a commit whose admission record cannot be written

### Verdict: needs a question, one decision

### The question as the owner would read it

The commit service writes a small record for every commit request before it lands the commit,
in a folder under the wrapper's state folder in the home folder.
That record settles a race between landing the commit and a client who withdraws it.
On 2026-11-12 the home folder's disk was full while the repository's own disk had 559G free,
the record could not be written,
and the service refused a commit of three documentation files;
the same command run about two minutes later landed.
Since 2026-11-30 the service's journal line names the operating system's answer.
What is undecided is whether a request whose record cannot be written should be landed anyway or keep being refused.

### Facts and their sources

The issue states the open direction in its own words:

> decide whether a request whose admission record cannot be written should be landed anyway
> (the record exists to settle a race with a withdrawal,
> and a request nobody withdrew has no race to lose).

> Source:
> issue 6289

The first direction of the issue,
naming the error,
is merged (commit `b41dfd629e`,
2026-11-30T13:51:28-05:00,
an ancestor of `main`).
The code states today's answer to the second:

> a request that cannot be admitted is answered with a failure,
> never dropped silently and never landed on a decision that was not made.

> Source:
> `package/git-policy/cli/src/native/service/service_busy.rs:72-74`

The specification says the same:

> a request that cannot be admitted is answered with a failure and not landed.

> Source:
> `package/git-policy/cli/SPEC.md:14265`

The owner's rule that pulls the other way is quoted in two records,
not stated in either as a dated answer:

> which is the owner's rule "Commits should never fail".

> Source:
> `doc/troubleshooting/git-policy-cli-a-slow-side-reference-write-failed-a-held-commit.md:92`

I searched `doc/decision/` and `doc/handover/questions-for-the-owner.md` for the issue's words and for the record's words and found no decision on landing anyway.
The person's own sentence for this ending still names no cause:

> The commit service could not finish this commit,
> so it was not made.

> Source:
> `package/git-policy/cli/src/native/landing/service_messages.rs:361`

That sentence is a separate small decision (whether the person's text should carry the cause) that the issue did not ask and no record decides;
it is not part of the options of this section.

### Options

#### Option 1: keep refusing, as the specification says (Recommended)

How it works:
nothing changes.
The landing thread tries to make the record;
if the write fails,
the request is answered with a failure and nothing lands;
the journal line carries the operating system's text and error kind.
What it stores or changes for good:
nothing new.
What it gives up:
a commit still fails for want of blocks on a disk the repository does not live on.
Example:
with the home folder's disk at 100% and the repository's disk at 559G free,
`git commit` of three documentation files prints "The commit service could not finish this commit,
so it was not made.",
and the journal names the record's path,
the error and its kind,
so the person knows to free space under the state folder.

#### Option 2: retry the record's write inside the service for a bounded time, then refuse (this survey's addition)

How it works:
when the write of the record fails,
the landing thread tries again for a bounded time before it refuses,
which keeps the rule that nothing lands without a record.
What it stores or changes for good:
one new bound in the service,
which `AGENTS.md` rule `LQM` says must cite a measurement or an owner decision beside it;
I did not measure one and name no number.
What it gives up:
a commit waits that long when the disk stays full,
and it still fails when the disk stays full.
Example:
the 2026-11-12 incident freed enough blocks within about two minutes (the same command landed then);
a bound shorter than that would have helped only if blocks were freed inside it,
and the issue records no measurement of how long the disk stayed full.
This option is not in the issue;
no record names it.

#### Option 3: land the request anyway when only the record's write failed

How it works:
the landing thread skips the record and lands the commit,
so the commit is made and the journal line says the record was missing.
What it stores or changes for good:
the specification's rule that a request that cannot be admitted is not landed would be rewritten,
and the code's own statement that nothing lands on a decision that was not made would go.
What it gives up:
the record is what makes admission and cancellation one decision per request
(the specification says "Admission and cancellation are one decision per request"),
so a withdrawal that arrives in the same moment can no longer be settled by it.
Example:
with the home folder's disk full,
`git commit` lands as `067029ad7e` did on the second try,
and in the same moment no record exists for a client that withdraws.
I could not source what the service does with a withdrawal that arrives while a landed request has no record.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it keeps the one invariant the specification states for admission and withdrawal
(no observer reports a cancellation that is later undone),
and its failure is a refusal that loses nothing:
the index and the worktree stay as they were and the same command landed two minutes later in the recorded incident.
Option 2 over Option 3 because it lowers the number of refusals without giving up that invariant,
while Option 3 removes the failure entirely but changes what a withdrawal can mean,
and I could not source how.
Option 2 ranks after Option 1 only because it needs a measured bound that does not exist yet and that rule `LQM` requires.
If the owner weighs "Commits should never fail" more than the withdrawal invariant,
the order is Option 3 first.

### What I could not source

- Whether the batch's own journal write would also fail when the record's write fails
  (the specification says the batch is entered in the journal,
  and the issue says the journal sits under the state folder),
  which decides whether Option 3 could land anything at all on a full disk.
- Whether the owner's "Commits should never fail" is a dated answer;
  the two records that quote it give no date.

## Issue 6286: proving the reload remedy has a control

### Verdict: needs a question, in two separable parts

### The question as the owner would read it

The wrapper no longer asks the shared user service manager to reload (the harm that ended the desktop session on 2026-11-12).
The issue also required a proof with a control arm that shows the test fixture can catch the harm.
That proof's control arm cannot pass today,
because it needs a release that still asks for the reload and no release this host holds is from before the remedy.
A proposal ranks four ways to repair the proof,
and says it needs the owner's pick.
The same decision is already pending in `doc/handover/questions-for-the-owner.md`.

### Facts and their sources

The remedy is in the code,
with a guard that refuses it coming back:

> `Reload` is deliberately absent:

> Source:
> `package/git-policy/cli/src/native/service/systemd_dbus.rs:23`

The proof's two refusals,
and what the proposal says is open:

> the release from main asked for no reload,
> so this fixture would prove nothing about it

> Source:
> `package/git-policy/cli/bin/service-manager-proof.ts:430`

> the owner picks one option or rejects all of them,
> and no code,
> task or test is changed for this document.

> Source:
> `doc/planning/git-wrapper-reload-proofs-control-arm-without-a-pre-remedy-release.md:7-9`

The same page ranks the three ways for the arm in the order C,
A,
B,
and for the earlier text D before A.
The question is pending in the questions file:

> What proves the reload remedy,
> now that no release this host holds comes from before it,
> is its own proposal:

> Source:
> `doc/handover/questions-for-the-owner.md:2647-2649`

### First question: how the proof's control arm gets its harm

#### Option 1: retire the second machine and plant one reload in the arm that remains (Recommended)

How it works:
`test:service-manager` runs one machine,
the migration of the branch's release over a machine the installed release provisioned.
After the desktop stand-in is up,
the proof itself asks the manager for one manager-wide reload,
requires that the stand-in and its target end,
starts them again,
and then measures the steps as it does now with the reload count taken after the planted one.
What it changes for good:
the task's description,
the README section and the proof's docblock,
and `--harm-seed-wrapper` is dropped.
What it gives up:
a real release no longer reproduces the harm on each run;
a reader must not take the planted step for something the wrapper did.
Example:
a run prints a step for the fixture's own reload that ends the stand-in,
then reports "0 time(s) during this arm's steps" for the release under test.

#### Option 2: keep two pre-remedy releases for the arm

How it works:
the arm runs a build of a release from before the remedy (the page names `0.6.1-alpha.13` to seed the machine and a later pre-remedy release for the arm,
and shows `0.6.1-alpha.19` as the example it would fetch from the published release assets),
so code that actually caused the incident asks for the reload on every run.
What it changes for good:
two release binaries beside the two the checkout's `.cache` already holds,
and a network fetch or a copy by hand on every host that runs the task.
What it gives up:
it freezes 2026-11-13's code,
stops running if the assets are ever removed,
keeps two machines of about 1,500 units each,
and the page says whether those builds' commit path works in this host's gate image is unmeasured.
Example:
the arm's release asks the manager to read every unit,
the stand-in ends,
and the proof passes only because real code did it.

#### Option 3: a stand-in program asks for the reload

How it works:
the `main` arm runs a small program of the proof's own that makes the scenario's commits with real Git and calls the manager's `Reload` at the point the old code did.
What it gives up:
a second implementation of what the test measures,
nothing about any release,
and the arm's second job is lost.
Example:
the stand-in's call to `org.freedesktop.systemd1.Manager.Reload` ends the desktop stand-in and the proof passes with no wrapper release involved.

#### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it re-measures on every run,
on the machine that measures the remedy,
that the fixture still ends a desktop when the manager reloads,
and it cannot stop running because an asset disappeared.
Option 2 over Option 3 because only Option 2 lets the original code be the party that fails,
which is the issue's own wording ("a positive failure control for the original behavior");
Option 3 proves the fixture only.
Option 1 over Option 2 despite that wording,
because Option 2's extra evidence is a fact already recorded
(the 2026-11-12 reproduction) that cannot recur with any release in use,
and it depends on builds the page says are unmeasured in this host's gate image.
This ranking agrees with the page's order;
the reasons are re-derived from the page's own facts.

### Second question: whether the arms also meet an earlier release's unit text

This is separable from the first:
the page says whichever arm is picked still meets only the text its own release writes.

#### Option 1: the fixture writes a recorded earlier unit text before the first step (Recommended)

How it works:
before the arm's first step,
the fixture writes the two unit files in the form a pre-remedy release wrote,
a captured form (the `0.6.1-alpha.14` or the `0.6.1-alpha.13` form recorded in `doc/planning/git-wrapper-reload-remedy.md`),
replacing the seeding by one commit through a release.
What it changes for good:
one fixture step with a comment saying it is a copy of a recorded form.
What it gives up:
it is a copy,
not a release's output,
and says nothing about the first commit after an install.
Example:
the branch's build meets a unit text it did not write and must drop that instance and start it again with no reload.

#### Option 2: get the earlier text from a pre-remedy release (only with Option 2 of the first question)

How it works:
the pre-remedy seed release writes the text itself.
What it gives up:
it needs the same two release binaries as that option.
Example:
the seed build provisions the machine,
then the branch's build migrates from what the seed wrote.

#### Option 3: leave the gap

How it works:
nothing is added;
the arms meet only the text their own release writes.
What it gives up:
the migration from an earlier template is not exercised by this proof.
Example:
a branch build that mishandled the `0.6.1-alpha.13` text would pass this proof.

#### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it covers the gap with a fixed historical text and works with any answer to the first question.
Option 2 over Option 3 because it also covers the gap,
but only if the first question picks the two-release option,
so it is not available otherwise.
These two parts must not share one option set:
either answer to the first leaves the second open.

### What I could not source

- Whether any run has shown that the pre-remedy builds work in this host's gate image (the page says unmeasured).
- The state of issue 6587,
  from which the proposal came;
  I did not read it.

## Issue 6276: Claude Code sessions and real Git

### Verdict: no decision is owed; the issue's premise is out of date

The issue says no hook stops a Claude Code session from running real Git around the wrapper,
and offers three ways:
fold the rule into one hook,
register the guardrail as a second hook,
or leave Claude Code uncovered.
The second way is in force today,
and an audit of 2026-10-17 shows it registered then.
No question is drafted:
a choice among three ways that the repository has already taken is not a question.
What remains is one check,
not a decision.

### Facts and their sources

The issue's premise:

> Register the existing `guardrail` bundle as a second hook in `~/.claude/settings.json`.
> It needs no code,
> adds a second process on every Bash call,
> and a guard bug could block a session until the entry is removed.

> Source:
> issue 6276

An audit of 2026-10-17,
before the issue,
lists this checkout's hooks:

> `.claude/settings.local.json` configures four hook events
> carrying five commands.

> Source:
> `doc/audit/dsh-setup-gaps-2026-10-17.md:847-848`

> `PreToolUse` with no matcher runs `ccgr`,

> Source:
> `doc/audit/dsh-setup-gaps-2026-10-17.md:867`

The handover the issue was made from read two other settings files:

> `~/.claude/settings.json` holds no entry naming the guardrail,
> and the repository's own `.claude/settings.json` is empty,
> which fits that session not running the bundle.
> Other ways a Claude Code session could load it were not examined.

> Source:
> `doc/handover/pi-agents-blocked-from-real-git.md:54-57`

The incident the issue cites (a commit through `/usr/bin/git` at 2026-11-08T17:53:25-05:00) probably ran before the guardrail's bundle held the real-Git rule;
this is from Git history read with `git log` (my reads,
2026-12-02),
not from the bundle that stood on disk that evening,
which I could not read:
the rule entered the shared analyzer in `b9013f8eb3` at 2026-11-08T17:02:33-05:00,
and the first committed guardrail bundle that carries its denial text is `051bf2f72d`,
committed at 2026-11-08T18:17:02-05:00,
about 24 minutes after the commit the issue cites.
The bundle was rebuilt again on 2026-11-09,
2026-11-10 and 2026-11-24.

What stands today (my reads of 2026-12-02;
the commands are named so they can be repeated):

- `jq '.hooks.PreToolUse[]? | [.hooks[]?.command]' ~/.claude/settings.json` prints one entry,
  matcher `Bash`,
  the `bash-output-filter` bundle.
- The same read of this checkout's `.claude/settings.local.json` (an ignored,
  untracked file;
  `git check-ignore --verbose` names `.gitignore` line 192,
  `/.claude/`;
  last changed 2026-11-18 10:36 by `stat`)
  prints one entry with no matcher whose commands are `node_modules/.bin/ccgr` and `node_modules/.bin/cccd`.
  `ccgr` is the guardrail's bin (`package/claude-code-plugin/guardrail/package.json`,
  `"ccgr": "./bundle/node/index.mjs"`).
  The registered command is that shell shim,
  run with the session's own environment.
- 56 of the 58 folders under `.claude/worktrees/` hold a copy of that file with the same two commands
  (`ls .claude/worktrees/*/.claude/settings.local.json | wc --lines`,
  and a `jq` read of three of them);
  the two without it are named like Pi rounds.
- During this survey a Bash call of mine was denied before it ran,
  with the sentence "Blocked:
  this deletion command names its target in a way this repository forbids."
  That sentence is in `package/agent-harness-shared/shell-command-analyzer/src/literal-rm-path-refusal.ts` and in the guardrail's README (item 5),
  so a hook that carries the guardrail's rules was active in this session.
- I fed the guardrail bundle,
  as text on its standard input,
  with a private `HOME`,
  the payload of `/usr/bin/git commit --message x` (it runs no Git):
  it answered `permissionDecision` `deny` with a reason that begins "Blocked:
  this command runs a mutating Git subcommand without the Git wrapper this repository installs on PATH."
  I fed it `git status` and it answered `{}`.
- The `bash-output-filter` handler has no deny path (`rg -i 'permissionDecision|deny' package/claude-code-plugin/source/src/handler/bash-output-filter/index.ts` finds nothing).
- Timing,
  my probe:
  five interleaved rounds of three arms,
  payload `git status`,
  private `HOME`,
  the bundle run directly with `node`
  (not through the shim,
  so a shell start is not in these numbers).
  An empty `node -e ''` took 15 to 17 ms,
  the `bash-output-filter` bundle 28 to 32 ms,
  the guardrail bundle 36 to 38 ms.
  As ratios to the empty arm of the same round,
  the guardrail took 2.2 to 2.4 times and the filter 1.7 to 2.0 times.
  The issue says the cost "has not been measured";
  this is a measurement of the bundles,
  not of the registered shim in a live session.

The owner's decision of 2026-11-24 on the literal deletion path treats the Claude Code hook as the carrier of such rules:

> A REPL script's nested `Bash` and `Write` calls each reach PreToolUse hooks with their ordinary names and inputs,
> and a hook's deny holds inside the script;

> Source:
> `doc/decision/literal-rm-guard-in-claude-code-and-pi.md:35-36`

### What remains, and is not a decision

One end-to-end check that this survey did not run (it was told to run no real Git by an absolute path):
in a Claude Code session of this checkout,
a `/usr/bin/git commit` in a throwaway repository is refused.
The coordinating session can run it and then close the issue with the dates of this section.
I could not source who registered the guardrail,
and the file is untracked,
so no commit says.
If the owner still wants a different placement (the account's `~/.claude/settings.json`,
or folding the rule into `bash-output-filter`),
that is a new request;
the two ways and their costs are the issue's own,
and the timing of this section is the only measurement.

## Issue 6403: the stat data proof reads files with no time bound

### Verdict: needs a question, one decision

### The question as the owner would read it

When the commit service lands a commit it reads the worktree's files in its own process,
while it holds the repository's index lock,
to record their stat data.
The read is limited in bytes and not in time.
If a mount under the worktree stalls (a hung network or fuse mount),
the landing thread of that worktree waits as long as the read does,
up to the client's twenty-minute ceiling,
and that worktree's other commits queue behind it.
No run has met this;
the issue says it was found by reading the code.
The issue asks the owner to choose how the limit is handled.

### Facts and their sources

> The read is bounded in bytes (`CONTENT_LIMIT`,
> 32 MiB for one landing,
> every read charged) but not in time.

> Source:
> issue 6403

> Bounded by the 20 minute client ceiling,
> no data is lost,
> and no commit is reported as made when it is not.

> Source:
> issue 6403

> By reading the code and by the reviewer's reasoning;
> no stalled mount was exercised.

> Source:
> issue 6403

The code agrees (read at the current head):

> The read never waits and never passes a bound:

> Source:
> `package/git-policy/cli/src/native/index/index_reset_worktree_stat.rs:69`

The twenty-minute ceiling has a measurement beside it:

> Twenty minutes is 3.9 times the longest answer wait and 1.6 times the longest whole commit.

> Source:
> `package/git-policy/cli/src/native/service/wait_ceilings.rs:33`

A precedent for a thread with a deadline that is abandoned on a stall already exists in the specification,
for the linter check:

> A panic,
> or 60 seconds in which the linter thread shows no sign of work,
> ends that candidate's check,
> never the command

> Source:
> `package/git-policy/cli/SPEC.md:350-353`

The proof does not read every file:
a path whose entry the staging index can vouch for reads no file at all.

> A path whose entry the index the commit was staged through can vouch for records that index's stat data,
> and the landing opens,
> reads and hashes no file for it.

> Source:
> `package/git-policy/cli/SPEC.md:21703-21705`

A session took on 2026-12-01 (not an owner answer;
the owner's veto open) that this carrying replaces the proof where a staging index exists:

> Today's proof stays wherever no staging index exists.

> Source:
> `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4736`

So the exposure is the paths with no vouching staging index;
I did not measure how many landings those are.

A stalled filesystem server is not unknown on this machine,
though not under a worktree:

> A FUSE mount in the shared table whose server stopped once left another agent's `find` under `${HOME}/temp/agent`,

> Source:
> `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:119`

I searched `doc/decision/`,
`doc/handover/questions-for-the-owner.md` and the specification for "abandoned thread",
"per-landing worker",
"proof out of the lock" and "stalled mount" and found no decision on this.
`AGENTS.md` rule `SZ1` (a state nobody has met that loses nothing gets one stated sentence,
never a round) is the project's own sizing rule,
and it bears on the ranking.

### Options

#### Option 1: record the limit in the specification (Recommended)

How it works:
one passage of `package/git-policy/cli/SPEC.md`,
beside the one that lists the stat data proof's conditions,
says the read is bounded by `CONTENT_LIMIT` in bytes and by the client's `ANSWER_CEILING` in time,
and that a stalled mount holds that worktree's landing until then.
What it changes for good:
a sentence;
no code.
What it gives up:
the stall remains possible and lasts up to twenty minutes.
Example:
a worktree holds `vendor/cache/blob.bin` on a fuse mount whose server has stopped;
a commit there waits,
the client withdraws at twenty minutes,
the landing inside the read reports `WithdrawalUnconfirmed` with the step,
and a second commit in that worktree waited behind it.

#### Option 2: move the proof out of the lock window

How it works:
the files are read before the index lock is taken (or after it is released),
so a stalled read holds no lock.
What it changes for good:
the landing's order of steps and its recovery paths;
the issue says this "costs a wide change through the landing's recovery paths and work repeated on every rebuild".
What it gives up:
a wide change in the commit path,
with the risk that goes with it.
Example:
the same stalled file;
the landing takes the lock only after the read ended or was left out,
so other commits of the worktree are not held by it.

#### Option 3: run the proof on a worker thread with a deadline

How it works:
the proof runs on a worker;
the landing waits until a deadline and,
if the worker has not answered,
keeps the zero stat data for the unread paths
(the code already does this for an interrupted read:
"the path then keeps the zero stat data,
and the next command that needs it hashes the file through Git").
What it changes for good:
a new deadline value,
which `AGENTS.md` rule `LQM` says needs a measurement or an owner decision beside it (none exists),
and the proof's judge and cached attributes move to the worker.
What it gives up:
the issue's own measurement is "0.047 ms to start and join and 1.239 ms with one round trip for each of 200 paths,
against the proof's own 2.9 to 3.1 ms",
paid on every landing;
and each stall abandons a thread and a file handle.
Example:
the same stalled file;
the landing ends at the deadline and the next command that needs that path hashes it through Git.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because no run has met the state,
the loss is a bounded wait with no data lost,
and it leaves the commit path as it is;
the project's sizing rule `SZ1` gives such a state one stated sentence.
Option 2 over Option 3 because it removes the exposure without an abandoned thread and without a cost on every landing,
at the price of a wide change in the commit path that the issue says is not small.
Option 3 last because it taxes every landing for a hang nobody has met and leaks a thread when it fires.
If the owner wants the hang gone whatever it costs,
Option 2 is first.

### What I could not source

- How much time the wide change of Option 2 would save or cost on an ordinary landing;
  the issue does not say and I measured nothing.
- Whether any worktree of this machine holds a mount that can stall.

## Issue 6425: held driver branches and two retention questions

### Verdict: needs a question, one part; the other part a record already answers

### The question as the owner would read it

The Pi driver removes a worktree it made at a run's name after the run ends.
A worktree with no proof of who made it is removed after a bound;
the held branch counts the bound from first sighting and sets it to 24 hours.
The issue puts two questions to the owner:
how long the bound is,
and whether such a worktree falls back to age or is kept until someone checks.
The owner has already chosen the direction of the second;
the length of the first is still no one's decision.

### What a record already answers

The second question,
falling back to age or being kept,
is decided in direction:

> A worktree at a run's name with no proof of who made it:
> **"Remove after a bound"** (against the session's recommendation).

> Source:
> `doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:48-49`

The issue says the same in its own words:

> The owner earlier chose "Remove after a bound".

> Source:
> issue 6425

The wrapper record that adopted the reading for removal at a run's end,
open to the owner's veto:

> the proof of who made it is checked where one exists,
> and today's rules hold where none does (in line with "Remove after a bound").

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:374-375`

I did not find the text of the question the owner was shown for that answer,
so the reading that "Remove after a bound" means a worktree with no proof falls back to age is mine,
from the label,
and the owner may correct it.

### The open part

The length of the bound has no decision.
The issue puts it as:

> how long a worktree with no proof of its maker is kept (now 24 hours from first sighting;
> shorter frees the run name sooner and can delete live work sooner)

> Source:
> issue 6425

On `main`,
nothing of this exists:
`package/pi-shared/subagent-driver/src/finished-worktrees.ts` removes a finished worktree on proof of its branch,
its uncommitted bytes and the processes inside it,
and holds no age (I read its module doc and searched it for an age;
the held branch `db8a6d84f9` carries the 24 hours).

### Options

#### Option 1: 24 hours from first sighting, as the held branch has it (Recommended)

How it works:
the driver records when it first sees a worktree at a run's name with no proof of its maker,
and removes it when 24 hours have passed since then.
What it changes for good:
a limit in the driver,
which `AGENTS.md` rule `LQM` says needs an owner decision cited beside it;
this answer would be that citation.
What it gives up:
a run name stays taken for a day when a start failed without a proof.
Example:
a worktree `.claude/worktrees/pi-foo` is found with no proof of its maker at 09:00 on Tuesday;
it is removed at 09:00 on Wednesday,
and a start of `pi-foo` before then finds the name taken.

#### Option 2: a longer bound (this survey's addition; no record or issue names one)

How it works:
the same,
with a bound the owner names that is longer than a day.
What it gives up:
a run name stays taken longer;
it deletes live work later than Option 1,
so less of it.
Example:
with a three day bound,
the worktree of Option 1's example is still there on Wednesday.

#### Option 3: a shorter bound

How it works:
the same,
with a bound the owner names that is shorter than a day.
What it gives up:
it can delete live work sooner,
which the issue says in its own words.
Example:
with a six hour bound,
the worktree of Option 1's example is removed at 15:00 on Tuesday,
and a run still working in it,
with no proof,
loses it.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it is the one value a branch was built and reviewed with,
and the issue gives no measurement that argues for another.
Option 2 over Option 3 because the harm of a bound that is too short is lost live work,
which cannot be mended,
and the harm of one too long is a name that stays taken,
which a person can free by hand.
The issue records no run where either harm happened,
so the ranking rests on what each harm costs,
not on a measurement.

### The other things the issue holds, and what this survey did not ask

- The six held driver branches each conflict with `main` (the issue's comment says none of its tips is an ancestor of `main`),
  which is a review and rebuild matter,
  not an owner question.
- The label `blockedBy:zfs-route` is the hold of 2026-11-18,
  asked once for four issues in the section "Decisions asked more than once".
- The branches' own reviews and the "main too" defects are unchecked,
  as the issue says (none has been rechecked here).

## Issue 6386: the commit service the wrapper starts itself

### Verdict: needs a question, a direction and three details

### The question as the owner would read it

On 2026-11-12 the owner said "Remove systemd as a hard dependency."
`main` still has a commit service that only the operating system starts,
by socket activation;
a held branch,
116 commits long,
makes the wrapper start the service itself and survive a missing service manager.
That branch is now far behind `main`,
and the owner has not answered three questions about it.
First the direction,
which decides whether the details matter.

### Facts and their sources

> The wrapper never starts the service itself,

> Source:
> `package/git-policy/cli/SPEC.md:19941`

The owner's direction,
as the record gives it:

> Remove systemd as a hard dependency.
> Bazel doesn't need it.

> Source:
> `doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:21-22`

The reviews recorded in the issue's comments (author reports from reviews the repository does not hold,
not rerun) say what the branch fixed:

> a silent
> service is ended and replaced (a commit behind one 2,373 ms and lands,
> against `main`'s 10,164 ms and a failure)

> Source:
> issue 6386

The branch's distance,
measured by this survey with `git rev-list --count`:
116 commits ahead of `origin/main` and 14,469 behind it at 2026-12-02 (tip `7683cdd75f`).
Whether it still compiles against `main` I did not establish,
and the issue says its dry merge conflicts.

Two of the three questions are in the questions file:

> The commit service started by the wrapper itself (tip `77f5d525e3`):

> Source:
> `doc/handover/questions-for-the-owner.md:4518`

The third is only in the issue's comment,
and the fourth bullet is a sentence to mend,
not a question:

> Is one second (`MANAGER_START_EXTRA`) the right wait for a scope that reports no process number?

> Source:
> issue 6386

### First question: what happens to the held branch

#### Option 1: review the branch's tip as it stands, then bring it to `main` (Recommended)

How it works:
a reviewer from another vendor reads the tip's 116 commits;
findings and the three details of the second question are answered;
the branch is merged with `main`.
What it changes for good:
if merged,
the specification's statement that the wrapper never starts the service itself is rewritten and the wrapper gains a path that lands a commit with no service manager.
What it gives up:
a conflicting merge with 14,469 commits of `main`,
and the review judges code that may not build against `main`.
Example:
with the service manager absent,
a commit that today ends with the wrapper unable to land lands,
because the wrapper starts the service itself.

#### Option 2: build the work again on `main`, using the branch's records as the specification

How it works:
a new round implements the same behaviour on `main` and reproduces the branch's controls.
What it gives up:
the branch's 116 commits and what they were reviewed to fix would have to be reproduced,
not carried.
Example:
the branch's "silent service" case is written as a control on `main` first and made to pass.

#### Option 3: drop the branch and keep socket activation as `main` has it

How it works:
the branch is deleted,
and the owner's direction of 2026-11-12 is set aside,
or reduced to using the service manager only as an enhancement,
as it stands.
What it gives up:
a commit still cannot land with no service manager,
which the owner's direction asked for.
Example:
with the service manager absent,
a commit fails with the wrapper's refusal as it does today.

#### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because the branch's fixes were found by real runs of it and each came with a control (the issue's comment lists them),
so carrying them forward delivers the owner's direction with the evidence already attached.
Option 2 over Option 3 because it still delivers the direction and keeps the findings as controls,
while Option 3 gives up what the owner asked for.
Option 1 over Option 2 only while the branch can be brought to `main`;
if its review finds it does not build,
Option 2 is the better order.

### Second question: the five details, if the work goes on (each its own, with two options)

The details bear on behaviour a review would judge,
so they come after the first.
The questions file holds the first three (its first entry holds two questions),
and the issue's second comment holds the last two.
I give no number because the issue and the questions file give none.

#### Detail 1: does a scope's service that answers after `START_WAIT` get a grace period (tip `77f5d525e3`)

Options:
no grace period (a service that answers after `START_WAIT` is not waited for any further);
a grace period (it is waited for a further,
stated time).
Ranking:
no grace period over one,
because a grace period would be a new limit that rule `LQM` says needs a measurement or an owner decision,
and none exists.

#### Detail 2: is the claim file, which is now transient, given another name (tip `77f5d525e3`)

Options:
keep its name;
give it another name.
Ranking:
keep its name over a rename,
because nothing in the issue or the questions file says what a new name would fix.

#### Detail 3: a service that is alive but stopped reads as recovering and the command ends after up to two minutes; is a shorter bound wanted with the same words (tip `b896c60d97`)

Options:
keep the two minutes;
a shorter bound,
whose value would need a measurement under rule `LQM`.
Ranking:
keep over shorter,
for the same reason as Detail 1.

#### Detail 4: does the zero-byte `<address>.taking-over` claim file go with the sweep of a worktree that is gone (tip `55f236a0a8`)

> Does the zero-byte `<address>.taking-over` claim file go with the sweep of a worktree that is gone?

> Source:
> issue 6386

Options:
it goes with the sweep (no file is left for a worktree that is gone);
it stays (the sweep deletes nothing it did not make).
Ranking:
it goes with the sweep over staying,
because a zero-byte file left for a worktree that no longer exists has no reader;
this is my reading of the question's own words,
and no record holds an answer.

#### Detail 5: is one second the right wait for a scope that reports no process number

> Is one second (`MANAGER_START_EXTRA`) the right wait for a scope that reports no process number?

> Source:
> issue 6386

Options:
keep one second;
change it with a measurement.
The issue's comment says it is a shipped bound and that the project's rule asks for a workload measurement or an owner decision cited beside such a value,
and that the author's report names neither.
Ranking:
change it with a measurement over keeping it unmeasured,
because the rule asks for one of the two and neither exists.

The issue's fourth bullet (`invocation/management_service_settle_earlier_batches.rs` still advises `systemctl --user stop` for unit names this branch never writes) is a sentence to mend,
not a question.

### What I could not source

- Whether the branch's code still compiles against `main`.
- The dated owner answer to "Remove systemd as a hard dependency."
  beyond the record's heading,
  which says 2026-11-12 about 10:40.
- Whether these three details would still be asked after a rebuild (Option 2).

## Issue 6375: a foreign nested subvolume inside a worktree the wrapper removes

### Verdict: a record already answers it, and `main` already does what the answer says

The routing table of 2026-12-02 read the wrapper as refusing and naming a foreign nested subvolume and the question as unanswered.
Both readings are out of date or misread.
The refusals it cited (`package/git-policy/cli/README.md`,
where both deletions of the migration refuse when a directory below the tree is a nested subvolume or a mount point)
belong to the migration's `--remove-old` and `--rollback`,
not to a worktree's removal.

The record that decides,
with the date and the owner's pick:

> The owner:
> "Remove around it (Recommended)".

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:338-339`

What it means,
in the same record:

> everything else in the worktree is removed and Git forgets the worktree;
> the foreign subvolume or mount is left where it stands,
> with the folders that lead to it,
> and the wrapper says so.

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:341-344`

The specification says the removal does exactly this and names the decision:

> This is the project's decision of 2026-11-12 ("Remove around it"),
> and it holds on both routes alike:

> Source:
> `package/git-policy/cli/SPEC.md:4232-4233`

The control the issue asked for ("with a control for a foreign nested subvolume") exists:

> the project's decision of 2026-11-12 ("Remove around it") is that the rest goes and the volume stays.

> Source:
> `package/git-policy/cli/src/native/worktree/worktree_remove_tests.rs:230`

That control's test is `btrfs_a_worktree_holding_a_nested_subvolume_is_removed_around_it` in the same file.
The issue's own words for done:

> The owner's answer is recorded in `doc/decision/` and the removal does that,
> with a control for a foreign nested subvolume.

> Source:
> issue 6375

I did not run the test (no build was permitted),
so "the control passes" is not claimed;
its existence and the specification's statement are.
What the owner may still want to know,
not as a question:
the ZFS route changes what a nested volume is
(the issue says "the answer may be settled there");
I did not read how the ZFS removal treats a foreign child dataset.
No question is drafted.

## Issue 6377: how many agents the new drive carries

### Verdict: needs a question, one decision (the one line the issue waits for)

### The question as the owner would read it

On 2026-11-17 the owner said the agent cap of 20 was set for the old,
slow drive and that the new drive's cap is to be found by bisecting from 20.
The search has not run:
the handover says it waits for the wrapper's ZFS route "by the owner's word of 2026-11-18".
Since then the owner has set up to 64 rounds at once (2026-11-23),
and the project's reading of the hold has changed (veto open).
No ceiling exists;
each provider pool's own limit bounds its runs.
Should the search start now,
wait for the ZFS route,
or be set aside?

### Facts and their sources

> The search itself waits for the wrapper's ZFS route,
> by the owner's word of 2026-11-18.

> Source:
> `doc/handover/agents-at-once-on-this-machine.md:21-22`

> I didn't tell you to outright remove the cap.
> You're meant to bisect for it.

> Source:
> `doc/handover/agents-at-once-on-this-machine.md:33-34`

> Up to 64 Pi rounds may run on this machine at once,
> counted across sessions,
> each with its own worktree.

> Source:
> `doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md:73-75`

The same record says what bounds the 64:

> Each provider pool's own limit still bounds the rounds on it

> Source:
> `doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md:76`

The record that reads the hold as no longer binding (the session's reading,
with the owner's veto open,
"Undone by saying so"):

> so the hold no longer binds them,
> and the 64 is the limit for rounds of every kind.

> Source:
> `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:251-252`

The issue's own words on what is lost by not knowing:

> The desktop-freeze account of 2026-11-22 (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`) says memory,
> not the drive,
> froze the desktop,
> and set no limit on runs.

> Source:
> issue 6377

### Options

#### Option 1: start the search now, from 20, one hour per level (Recommended)

How it works:
the handover's method:
run real queued work at level 20 for an hour with the write-and-sync probe,
double until a level fails,
then halve the gap;
each level gets a heading under "Readings on the new drive" in `doc/handover/agents-at-once-on-this-machine.md`.
What it changes for good:
that handover gains the ceiling and its readings;
the cap rule of `AGENTS.md` (`MXA`) then has a number.
What it gives up:
hours of the machine at levels that may fail;
the handover's older readings,
taken on the old drives at 16 to 19 agents,
include a home-drive write of 29,005 ms,
and the handover says none of those numbers holds on the new drive.
Example:
level 20 held for an hour;
level 40 starts;
if the probe fails there,
level 30 is tried,
and so on until the gap is closed.

#### Option 2: keep waiting for the wrapper's ZFS route

How it works:
nothing starts until the route serves worktrees on this machine.
What it gives up:
no number meanwhile;
each pool's limit and the 64 are the only bounds.
Example:
a session counting agents has no ceiling to compare with,
and starts up to the pools' limits.

#### Option 3: set the search aside and keep the pools' limits and the 64 as the bounds (this survey's addition)

How it works:
the handover's "The cap now" says no run waits for a disk cap;
the owner's 64 and each pool's measured limit remain the bounds,
and memory is watched as rounds are added.
What it changes for good:
the handover would say the search is retired.
What it gives up:
the evidence that 20 or any higher level is safe for the drive;
the owner's own instruction of 2026-11-17 to bisect would be withdrawn.
Example:
a session starts the 21st agent with no new evidence about the drive.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it is the owner's own instruction of 2026-11-17 ("You're meant to bisect for it") and is the only option that produces the number the cap rule needs;
the hold that delayed it is read as lifted in the record of 2026-11-29 on the hold,
with the owner's veto open.
Option 2 over Option 3 because Option 2 keeps the instruction and only the order of work,
while Option 3 withdraws it.
Option 1 over Option 2 only if the owner confirms the hold no longer binds
(the question "Decisions asked more than once" asks it for four issues together).

### What I could not source

- Whether a level above 20 would fail;
  no level above 20 has been run (the handover's new-drive readings are two level-20 attempts,
  started 2026-11-17T18:54:13-05:00 and 2026-11-18T21:18:17-05:00,
  and a record of rounds resumed on 2026-11-30).
- The hour per level and the probe's fail rule are the handover's;
  I did not re-read their text.

## Issue 6407: delete the copy-in-service branch, or leave it

### Verdict: needs a question, one decision

### The question as the owner would read it

The branch `worktree-agent-ab3dd6294f9d91284` (tip `fe2081f2a1`) holds 19 commits not in `main`:
the design that moved the copy of a new worktree's ignored files into the commit service,
which was never merged.
Two answers of yours seem to disagree about it,
and neither says it replaces the other:
on 2026-11-10 you chose "Triage,
then delete (Recommended)",
and the triage is done;
on 2026-11-15 you ticked as confirmed,
among four older picks,
"Port three fixes,
leave the branch".
Which governs?

### Facts and their sources

The issue's account of the earlier answer (the repository holds no record of the option's text;
this is the issue's own report):

> On 2026-11-10,
> through the question tool,
> the owner chose "Triage,
> then delete (Recommended)",
> whose option text is
> "An agent checks each finding against today's main,
> fixes what still holds,
> records the rest,
> and the branch goes once that is done."

> Source:
> issue 6407

The later record:

> Four older picks,
> each ticked as confirmed:
> **"Port three fixes,
> leave the branch"** (copy-in-service),

> Source:
> `doc/decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md:68-71`

The pick it confirms was the coordinator's,
recorded earlier with the owner's veto open:

> The coordinator picked option B,
> with the veto open:
> port three narrow fixes into `main` and leave the branch as it is,
> neither merged nor deleted.

> Source:
> `doc/handover/questions-for-the-owner.md:3664-3667`

That entry sits under a section headed "Open:
decisions a read-only audit of all recorded work found,
recorded 2026-11-08T16:05:49-05:00",
so it is dated before both answers.
The triage that the 2026-11-10 answer asked for is on `main` and ends:

> The branch can be deleted once this lands:
> nothing in it is now the only record of a finding or of a fix,
> and the two items that survive have homes here.

> Source:
> `doc/planning/cli-git-copy-route-findings-on-main.md:1813-1815`

The branch exists,
locally and on `origin` (`git branch --list` and `git branch --remotes --list`,
2026-12-02),
19 commits ahead of `origin/main`.
A handover round that read the same conflict reached the same reading (`doc/handover/briefs-written-by-rounds-2026-11-30/handover-open-issues-of-the-git-wrapper-from-6404-to-6436-are-triaged-and-a-brief-is-written-for-each-that-is-ready/triage.md`):
a deletion "rests on the earlier answer governing,
which the record does not say".
The issue's own claim that the triage's one defect that still held is addressed by `c12a18f9fd` was "read,
not rerun" by the issue's author,
and by this survey as well.

### Options

#### Option 1: save the branch's tip under a tag, then delete the branch (Recommended; this survey's addition, no record names it)

How it works:
rerun the ten replacement controls first (`a_worktree_copy_killed_at_each_*` in `binary/binary_fault_trace_tests.rs`);
push a tag at `fe2081f2a1`;
delete the branch locally and on `origin`;
remove the stale entry in `doc/handover/questions-for-the-owner.md`.
What it changes for good:
the branch name is gone,
as the 2026-11-10 answer said ("the branch goes");
the 19 commits stay reachable by the tag,
which the 2026-11-15 "leave the branch" protects.
What it gives up:
a tag in the public repository's tag list and the commits' objects kept in its store;
neither answer named a tag.
Example:
after the deletion `git branch --remotes --list 'origin/worktree-agent-ab3dd6294f9d91284'` answers nothing,
and `git show fe2081f2a1` still works.

#### Option 2: the 2026-11-10 answer governs as worded; delete the branch with no tag

How it works:
the same,
without the tag.
What it changes for good:
the branch's 19 commits are unreachable from any branch on the public remote (a deletion on a public remote is not undone by this repository);
the triage says nothing on it is the only record of a finding or a fix.
What it gives up:
any code on the branch that nobody read.
Example:
`git show fe2081f2a1` fails once the objects are collected.

#### Option 3: the 2026-11-15 tick governs; leave the branch, and close the issue as not to be done

How it works:
nothing is deleted;
the issue is closed with a note that the owner's later answer was "leave the branch",
and the stale line is mended to say the branch is neither merged nor deleted by decision.
What it gives up:
a branch nothing reads stays on the remote.
Example:
the branch stays listed;
nothing else changes.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it gives everything Option 2 gives (the branch name freed,
the triage's conclusion honoured) and keeps what the 2026-11-15 line protects (the commits stay reachable),
whichever answer governs.
Option 2 over Option 3 because the 2026-11-10 answer is specific to this branch and describes the work done since (the triage,
whose own conclusion is that the branch is no one's only record),
while the 2026-11-15 line is one of four older picks ticked together and names no triage.
The order of the two answers (the 2026-11-15 tick is the later of the two dated acts) could make Option 3 the owner's intent,
which only the owner can say.
If the owner does not want a tag in the repository,
Option 2 is first.

### What I could not source

- The text of the question the owner was shown on 2026-11-15 for the tick;
  the ticked label is all the record holds.
- Whether the tick of 2026-11-15 was meant to replace the answer of 2026-11-10.

## Issue 6406: a push the LFS step refuses because `git-lfs` is missing

### Verdict: needs a question, one decision

### The question as the owner would read it

When a repository uses Git LFS and `git-lfs` is not on the commit service's `PATH`,
the push is refused,
and the service retries it every ten minutes for as long as the program stays missing.
The issue found this by reading the code (nobody has run it).
Two rules in the specification both fit:
causes the person must clear stop the retry until the next commit;
an unknown host key does not stop it (you answered "Keep retrying" on 2026-11-20).
A missing `git-lfs` is both a cause only the person can clear and one that clears without a new commit.
Which shape governs?

### Facts and their sources

> The person must act for a conflict,
> for a login the service does not have,

> Source:
> `package/git-policy/cli/SPEC.md:12052-12053`

> A host key this machine does not know is no stop:
> the service keeps its usual retry schedule for it,

> Source:
> `package/git-policy/cli/SPEC.md:12072-12073`

The same passage records the pattern for a refusal that outlasts its tries:

> for a protected-branch refusal whose last try the server refused as well,

> Source:
> `package/git-policy/cli/SPEC.md:12055`

The issue says what the missing-program case does today:

> the verdict is "retry",
> the plan doubles up to its longest pause (600 seconds),
> and the service tries again every ten minutes for as long as the program stays missing.

> Source:
> issue 6406

and what is lost:

> The branch is never pushed,
> and the notice is rewritten every ten minutes while it says the service keeps trying,
> which is true and useless.

> Source:
> issue 6406

I searched `doc/decision/` and the questions file for "missing git-lfs",
"missing program" and "Keep retrying" and found the host key decisions only (`doc/decision/cli-git-typed-network-command-next-step-at-a-new-host-key.md` and the specification),
none for this cause.
The state was found by reading,
not by a run (`doc/planning/cli-git-push-route-findings-on-main.md`,
finding 8,
per the issue).

### Options

#### Option 1: keep retrying, as for an unknown host key, and say the push goes by itself once the program is installed (Recommended)

How it works:
no final class;
the service keeps its usual schedule,
and the notice says what is missing and that the push will go by itself once the program is found.
What it changes for good:
the words of the missing-program notice;
one sentence of the specification.
What it gives up:
a retry every ten minutes for as long as the program is missing.
Example:
a person installs `git-lfs` at 14:03;
the next try at 14:10 pushes the branch with no new commit.

#### Option 2: retry for the plan's usual number of tries, then stop and say how many were made and how long they covered

How it works:
the pattern the specification already holds for a protected-branch refusal that outlasts its tries;
after the last,
the record names the program and the ways forward and waits for the person's next commit.
What it changes for good:
a class beside the three of `final_failure` and a test of the number of attempts.
What it gives up:
after the stop,
installing the program does not push until another commit.
Example:
after the last try the notice says it gave up after the plan's tries;
installing `git-lfs` afterwards pushes nothing until the person commits again.

#### Option 3: a final class at the first refusal, as a login has

How it works:
the first failure stops the plan until the person's next commit,
with the words that name the program and the ways forward (the issue's own proposal).
What it gives up:
the same wait for a new commit after the cause is cleared,
from the first failure on.
Example:
the first push is refused at 14:00,
the notice says so once,
and installing `git-lfs` at 14:03 pushes nothing until the next commit.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it is the nearest owner answer ("Keep retrying" for a cause the person clears without a commit),
and it is the only option where clearing the cause pushes the branch with no further action.
Option 2 over Option 3 because it ends the unending retry the issue complains about while spending the plan's own tries first,
which the specification already does for one refusal.
Option 3 last because it makes every missing program wait for a new commit even when the program is installed a minute later.
The issue's own draft proposed Option 3 and says the host key answer argues for the other.

### What I could not source

- The plan's usual number of tries (Option 2);
  I did not read it.
- That a missing `git-lfs` reaches `final_failure` and gets `None` today:
  I re-read that `FinalFailure` has three variants (`push/push_retry_failure.rs`,
  lines 43 to 49),
  but I did not trace the missing-program text through `final_failure`;
  the issue's author did on 2026-11-23.

## Issue 574: reject non-descriptive short-form names deterministically

### Verdict: needs a question, in three separable parts

### The question as the owner would read it

On 2026-09-26 an agent named branches and worktrees `feat/ccc-push`,
`feat/ccc-locks` and `ccc-e2e-slice2`,
where `ccc` was a private abbreviation nobody could expand;
you flagged them and they were renamed.
You put the rate at 0.1% of sessions or fewer,
said a rule in `AGENTS.md` would cost more in tokens than it saves,
and said a deterministic check is better.
On 2026-11-23 you deferred this until wrapper release `0.6.1-alpha.11`,
which has shipped,
and the next step was research and a question to you.
Three things are undecided,
and they do not depend on each other:
where the check runs,
which names count as understood,
and whether a violation stops the command or warns.

### Facts and their sources

> The general failure,
> naming anything with a short form that is not generally understood,
> is rare:
> the owner estimates it at 0.1% of sessions or fewer.
> At that rate an `AGENTS.md` rule costs more in tokens than it saves,
> so no rule was added.
> The owner believes a deterministic check is better for this failure mode.

> Source:
> issue 574

> Deferred by the owner until the Git wrapper's release 0.6.1-alpha.11 ships:
> "Defer until alpha.11 (Recommended)".
> That release has shipped (the latest is 0.6.1-alpha.44).
> Next step:
> research options for this issue with concrete examples,
> then ask the owner.

> Source:
> issue 574

What the wrapper reads today:
none of its ten policies reads a branch or worktree name for its meaning.
The policy registry lists them (`package/git-policy/cli/src/native/policy/policy_registry.rs`),
and `rg -n -i 'descriptive|allowlist' package/git-policy/cli/src` finds only the tool-cache allowlist of `invocation/effective_target.rs`,
which classifies a worktree target and never a name (my re-run of the issue's own search,
2026-12-02).
The planning record that read the issue on 2026-11-10 agrees:

> `command/rule_branch_worktree.rs` decides where a branch may be created,
> never what it is called.

> Source:
> `doc/planning/git-wrapper-open-issues-round-4.md:141-142`

I searched `doc/decision/` and `doc/handover/questions-for-the-owner.md` for "non-descriptive",
"short-form",
"name checker" and "descriptive name" and found no decision.
The illustrations in this section are made for this draft and are not measurements.

### First part: where the check runs

#### Option 1: a shared name checker used by the wrapper and by a Claude Code hook (Recommended)

How it works:
one checker (a small function over name segments),
called by a wrapper policy on `branch`,
`checkout -b`,
`switch -c`,
`worktree add` and `worktree move`,
and by a `PreToolUse` hook on Bash commands that create branches or worktrees;
other naming surfaces (scratch folder names) can adopt it later (the issue's own third mechanism).
What it changes for good:
one checker's code and its allowlist,
two callers.
What it gives up:
both callers to maintain,
and the hook only covers the sessions that load it (see the section for issue 6276).
Example:
`git switch -c ccc-e2e-slice2` through the wrapper is checked by the policy;
`git worktree add ../ccc-x` typed in a Claude Code Bash call is checked by the hook first.

#### Option 2: a wrapper policy alone

How it works:
the check is a wrapper policy that covers every caller of Git that goes through the wrapper,
including Pi agents.
What it gives up:
names made without Git (a scratch folder,
`mkdir`) are not covered,
and neither is Git run around the wrapper.
Example:
`git switch -c ccc-e2e-slice2` is refused or warned at once;
`mkdir ccc-scratch` is not touched.

#### Option 3: a Claude Code hook alone

How it works:
only Bash commands in Claude Code sessions are checked.
What it gives up:
Pi agents and any other caller of Git are not covered,
though they made the kind of name the issue is about.
Example:
`git switch -c ccc-e2e-slice2` in a Pi agent is not checked.

#### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it is the only one that covers both the Git callers and the commands that make a name without Git,
and the issue names it as the way other naming surfaces (worktree paths,
scratch directories) can adopt the check later.
Option 2 over Option 3 because the wrapper is the one surface every agent of this repository's own tools passes through,
while a hook covers one harness.
I could not source how many sessions create names outside Git.

### Second part: which names count as understood

#### Option 1: dictionary words, this repository's own vocabulary and an explicit allowlist (Recommended)

How it works:
a name segment passes when it is a dictionary word,
a package name,
a directory name or an existing branch segment,
or is on the allowlist (`fix`,
`feat`,
`e2e`,
`ci` and version-like tokens,
which the issue says must pass).
What it changes for good:
a dictionary to ship or find (none is named in the issue),
and the allowlist.
What it gives up:
a false positive for any segment outside all three,
and a dictionary to maintain.
Example (illustration):
`feat/cli-git-concurrent-commits-single-flight-auto-push` passes (`cli`,
`git`,
`commits` and `auto` are dictionary or repository words,
`push` too);
`ccc-e2e-slice2` is flagged at `ccc` and `slice2` passes as a word and a number.

#### Option 2: repository vocabulary and the allowlist only, with no dictionary (this survey's addition)

How it works:
the same without the dictionary.
What it gives up:
any ordinary English word that this repository's names do not contain is flagged.
Example (illustration):
a branch `fix/rename-leftover-files` is flagged at `leftover` unless it appears in the repository's names.

#### Ranking

Option 1 > Option 2.
Option 1 first because it flags the unknown abbreviation without flagging ordinary words,
which is the failure the owner described.
Option 2 last because it would flag ordinary words,
and a check that stops ordinary names costs more than a 0.1% failure saves,
by the owner's own argument about rules.
Neither option can be ranked by a measured false-positive rate:
I measured none.

### Third part: block or warn

#### Option 1: refuse with exit status 2 and the wrapper's usual opt-out (Recommended)

How it works:
the same pattern as the wrapper's other refusals:
the command is refused,
names the segment,
and says how to proceed.
What it gives up:
a person meets a refusal whenever a name is flagged,
including a wrong flag.
Example:
`git switch -c ccc-e2e-slice2` exits 2 and names `ccc`.

#### Option 2: warn and go on

How it works:
the command runs;
a line names the segment.
What it gives up:
the owner's wish for a deterministic stop;
an agent can ignore the line.
Example:
`git switch -c ccc-e2e-slice2` runs and prints a warning naming `ccc`.

#### Ranking

Option 1 > Option 2.
Option 1 first because you asked for a deterministic check,
and a line an agent may skip does not deliver that.
Option 2 last because it delivers a reminder,
not a check.
These three parts must not share one option set:
any answer to one leaves the other two open.

### What I could not source

- The false-positive rate of any token test over this repository's real branch names;
  I measured none.
- Whether a Pi equivalent of the hook exists or is wanted;
  the triage comment of 2026-10-20 mentions "a pi equivalent" and I did not read it further.

## Issue 492: a post-push policy stage so the Worker URL check runs unattended

### Verdict: needs a question, in three separable parts

### The question as the owner would read it

The check that every image URL in the repository's Markdown answers `200` exists now as a task,
`check:markdown-urls`,
but nothing runs it on its own.
The issue proposes a new stage of the wrapper that runs after a push has landed and runs that check.
It leaves three design points open.
The issue's own triage comment of 2026-10-21 lists defaults to adopt once a consumer exists,
and a consumer now exists.

### Facts and their sources

> Defaults to adopt when it does:
> warning-only findings (the push already happened),
> skip for dry runs and pushes that touch no Markdown,
> bounded network timeouts,
> silent skip offline,
> and an opt-out environment variable.

> Source:
> issue 492

The consumer:

> mise run //package/config/lfs-r2-worker:check:markdown-urls

> Source:
> `package/config/lfs-r2-worker/README.md:183`

Nothing runs it automatically:
`rg -n 'markdown-urls' .github/` finds no workflow (my re-run,
2026-12-02).
The design record keeps the stage open:

> Post-push verification is a mise check task now;
> a post-push policy stage is tracked in issue #492.

> Source:
> `doc/planning/lfs-readme-image-rendering.md:272-273`

The wrapper's trigger set is closed:

> type PolicyTrigger = 'pre-forward' | 'post-commit' | 'manual-push' | 'direct-check' | 'direct-fix';

> Source:
> `package/git-policy/cli/src/native/policy/policy_trigger.rs:15`

The only recorded run of the check is green,
with a positive control:

> A positive control with a byte mismatch,
> a `.txt` suffix,
> and a missing object failed all three,
> so the check can fail.

> Source:
> `doc/planning/lfs-readme-image-rendering.md:347-350`

No decision record speaks of a post-push stage (I searched `doc/decision/` and the questions file for "post-push" and found none).
The illustrations in this section are made for this draft.

### First part: does the wrapper get a post-push stage at all

#### Option 1: keep the check a task a person or an agent runs after a push (Recommended)

How it works:
nothing is built;
the runbook (`doc/runbook/lfs-r2-worker.md`) already names the command.
What it changes for good:
nothing.
What it gives up:
a README whose image 404s is found only when someone runs the task.
Example:
a push of a README with an image whose object upload failed lands;
nobody sees a 404 until the check is run.

#### Option 2: add the post-push stage to the wrapper and register the check on it

How it works:
a sixth trigger,
run after the remote acknowledges a push,
with plugin policies that cannot change the commit or the push outcome (the issue's own proposal).
What it changes for good:
the closed trigger set,
the auto-push path,
the README of the wrapper,
and a network client inside the wrapper.
What it gives up:
a wrapper that makes HTTP requests after a push,
with the timeouts,
offline and opt-out behaviours of the third part.
Example:
after `git push` of a README with a broken Worker URL,
the wrapper prints a finding that names the URL and the status.

#### Ranking

Option 1 > Option 2.
Option 1 first because the state the issue protects against is one sentence a person can check by running a task (no run has ever failed it;
the only recorded runs are green),
and the issue says nothing is lost but a misleading line until someone runs the check.
Option 2 last because it makes the wrapper a network client for a check no run has failed.
If the owner wants the check to run unattended,
Option 2 is the only option here that does it.

### Second part: if the stage is built, error or warning

#### Option 1: warning only (Recommended)

How it works:
a finding after a landed push is printed and the exit status stays 0.
What it gives up:
a broken URL does not fail the push command.
Example:
the broken URL prints one line and `git push` exits 0.

#### Option 2: error level, exit status 2

How it works:
a finding after a landed push makes the command exit 2 although the push is done.
What it gives up:
a command that reports failure for a push that succeeded.
Example:
`git push` exits 2 after the branch is on the remote.

#### Ranking

Option 1 > Option 2,
because the push has already happened and a failure status would tell an automated caller to repeat or undo something that is done.

### Third part: network behaviour and skips

#### Option 1: adopt the triage comment's defaults (Recommended)

How it works:
skip for dry runs and for pushes that touch no Markdown;
bounded network timeouts;
silent skip when offline;
an opt-out environment variable.
What it gives up:
a timeout value and an opt-out name that must be chosen and measured (`AGENTS.md` rule `LQM`);
none is in the issue.
Example:
a push that touches no Markdown runs no request;
offline,
the stage prints nothing.

#### Option 2: run on every push, report an offline run

How it works:
no skip rules;
an offline run prints a line saying it could not check.
What it gives up:
a request and a line on pushes that cannot have changed any Worker URL.
Example:
a push that touches only Rust files still starts the check and prints a line when offline.

#### Ranking

Option 1 > Option 2,
because it spends a request only where a Markdown file changed and stays silent where a person is offline.
These three parts must not share one option set:
the second and third matter only if the first is Option 2.

### What I could not source

- The timeout value,
  the opt-out variable's name,
  and the network behaviour of the wrapper under the firewall (OpenSnitch);
  none is recorded.

## Issue 6440: cargo-shadow removes the build folders of old toolchains by size and age

### Verdict: a record already answers the decision; what is left is review and the hold

The issue is held for a branch (`feat/cargo-shadow-cli-removes-by-itself-the-build-folders-of-old-toolchains-by-size-and-last-modified-time`,
tip `b4984b5749`,
6 commits ahead of `origin/main` and 14,575 behind at 2026-12-02,
by `git rev-list --count`).
The routing table's reading was that the owner's cleanup questions (the thirteen questions of the cleanup's removal by age) decide whether this removal stays at all.
I found no text that ties them:
the by-age page (`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`) does not name this branch,
its tip,
its title or its size trigger (I searched the page for the branch's title words and for `296`,
and found only toolchain folders as sample data).
The owner's decisions on the branch's own mechanism stand and have not been withdrawn:

> So each tool removes,
> by itself,
> what it itself made,
> chosen by size and last-modified time:
> mpm-shadow the old versions it installed,
> cargo-shadow the build folders of old toolchains.

> Source:
> `doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:31-36`

> cargo-shadow's cleanup limits (296 GiB free,
> six hours,
> thirty minutes,
> pinned toolchains included when old):
> **"Approve as proposed (Recommended)"**.

> Source:
> `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:53-57`

The owner's answer of 2026-11-28 suspended a different thing,
the 24-hour `systemd-tmpfiles` rule on the build folder:

> I take the rule's line out of ~/.config/user-tmpfiles.d/cargo-build.conf (a copy is kept),
> so the 18:31 sweep deletes nothing under ~/.cargo/build.

> Source:
> `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:2535-2536`

and asked for a proposal inside the cleanup tool to remove a build unit whole by age,
which the pending thirteen questions concern
(`doc/handover/questions-for-the-owner.md`,
section "The thirteen questions of the cleanup's removal by age").
What remains is not an owner decision:
a review of the branch's tip by a reviewer from another vendor than its author
(the issue says "nothing records a review of the tip"),
a merge with `main` against six conflicting paths (the issue's own count at the time),
a release of cargo-shadow,
and `toolchain:update` carrying it.
The label `blockedBy:zfs-route` is the hold asked once in "Decisions asked more than once".

One more thing stands between the merged branch and an effect on the build folder,
and it is already pending in the questions file:
the cleanup service is switched off,
and the owner's condition for switching it on is not met.

> The service is disabled.
> The owner's condition for switching it on is in
> `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
> a release whose dry run lists neither of the two trees that record names,
> with neither that dry run nor its read naming another removal that should not happen.

> Source:
> `doc/handover/questions-for-the-owner.md:1781-1785`

The by-age page says what switching it on runs:

> the service is off now,
> and switching it on runs the mechanisms the tool ships,

> Source:
> `doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md:422-423`

So review,
merge and release of this branch are not the whole of what is left:
the mechanism takes effect through the service,
and the service waits on question two of the pending thirteen (whether the tree pass keeps the rule that removes a whole tree under an unpinned nightly) and on that condition.
This survey draws no further question from it,
because the questions file already holds it.

What I searched before counting this issue as answered:
the 115 files of `doc/decision/` that changed since 2026-11-16 (`git log --since=2026-11-16 --name-only -- doc/decision`),
for "cargo-shadow" near "toolchain",
"pinned",
"296" or "by size".
Only the two records of 2026-11-13 and 2026-11-15 match;
nothing narrows or withdraws them.
The record of 2026-12-01 about `prune --toolchain` (`5acac42784`) is about `mpm-shadow`,
another tool.

What I could not source:
whether the branch's size trigger interacts with the by-age units pass the thirteen questions describe
(`SizeCap` and `OlderCompilerSweep` already run in one loop,
`package/cargo-shadow/cli/src/lean_run_steps.rs`,
per the page at its question 3);
I did not read the branch.
If the owner wants the branch's mechanism reconsidered against the by-age page,
that is a new question this survey could not source.
No question is drafted.

## Issue 6360: port the Git wrapper package's TypeScript files to Rust

### Verdict: needs a question, with eleven separable choices inside it

### The question as the owner would read it

A plan to port the TypeScript left in `package/git-policy/cli` to Rust (`doc/planning/git-policy-cli-typescript-to-rust.md`) is "proposal only" and holds eleven choices that it says only the owner can make.
The issue says an old task description claimed the owner took the plan's recommended option for all eleven,
and that the answer is written nowhere.
The port is also held until the source layout move,
by your answer "After the layout move (Recommended)".
First:
may the plan's first-ranked option stand for all eleven,
so that the port can start,
or do you want to go through them?

### Facts and their sources

> The old task description says the owner took the plan's recommended option for all eleven choices;
> that answer is not written in the plan file or in `doc/decision/`,
> so I could not confirm it.

> Source:
> issue 6360

I searched `doc/decision/`,
`doc/handover/` and the plan for "all eleven",
"eleven choices" and the plan's file name and found nothing for this plan (the match for "eleven choices" in `doc/decision/` is another design's).
The plan's own state:

> Status:
> proposal only.
> No port code is written,
> no TypeScript file is deleted,
> no mise task is changed.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:3-7`

> Each choice is a decision only the owner can make;
> the ranking is mine.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:3879-3880`

The pause and its condition:

> Two things are not choices and are answered apart:
> whether the pause on the port is lifted
> (accepting this plan does not lift it),
> and the name and place of any crate the plan adds.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:3881-3884`

> The TypeScript port of the wrapper package,
> after the layout move (owner:
> "After the layout move (Recommended)").

> Source:
> `doc/decision/cli-git-rust-rewrite.md:43-45`

The layout move is issue 6261,
still open at 2026-12-02 (`gh issue view 6261`).
Its comment of 2026-11-23 says:

> The TypeScript port of the package is ordered after this move.

> Source:
> issue 6261

Whether the move is finished I did not establish.
The count of TypeScript files in the package,
by `git ls-files package/git-policy/cli | grep --count --extended-regexp '\.(ts|mts|cts)$'` on 2026-12-02:
427
(the plan measured 145 on 2026-11-07,
and the issue counted 230 on 2026-11-23);
the work to delete grows while the port waits.

### First question: how the eleven are answered

#### Option 1: the plan's first-ranked option for each of the eleven, written into the plan's status (Recommended)

How it works:
your yes is recorded in the plan (and a decision record) as the first-ranked option of each choice,
the plan's status changes,
and the port can start in the plan's order once the pause is lifted.
What it changes for good:
the plan's eleven choices become decisions;
the port's shape is fixed (the list of the eleven choices).
What it gives up:
each choice is accepted on the plan author's reasons,
which this survey did not re-derive.
Example:
the shared mutation engine becomes a Rust crate in `package/mutation-test/cli-cargo-mutants` (choice 1,
first ranked),
and the port's first mutation step can be briefed.

#### Option 2: answer the eleven one by one, from the list of the eleven choices

How it works:
each choice is put as its own question with its options.
What it gives up:
eleven answers before the port can start.
Example:
you take choice 1's first option and choice 6's second,
and the others follow your picks.

#### Option 3: keep the plan a proposal and the port held

How it works:
nothing changes.
What it gives up:
nothing is ported while the count of TypeScript files in the package grows.
Example:
the port is still unstarted when the next count is taken.

#### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it is the only one that lets the port start with the decisions its plan says it needs,
in one answer;
the old task description already said you took this.
Option 2 over Option 3 because it also lets the port start,
with more of your say,
while Option 3 delivers no port.
Option 1 over Option 2 only if you accept the plan's reasons,
which it states for each choice in the list of the eleven choices.

### Second question: is the pause on the port lifted (separable)

#### Option 1: lifted when issue 6261 closes (Recommended)

How it works:
the pause stays until the layout move's issue is closed,
and then the port starts in the plan's order.
What it gives up:
the port waits for the move's last acceptance lines.
Example:
the port starts the day 6261 closes.

#### Option 2: lifted now, on the reading that the layout move has landed

How it works:
a port round starts on the plan's first step.
What it gives up:
the readings differ on whether the move is finished (the issue says steps 2 to 6 were not being worked on 2026-11-23;
I did not verify the later state).
Example:
the first mutation step of the port is briefed today.

#### Option 3: not lifted

How it works:
nothing starts.
What it gives up:
the port,
as with holding the plan.
Example:
the count of TypeScript files keeps growing.

#### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because it keeps your condition ("after the layout move") exact,
with a testable end.
Option 2 over Option 3 because it lets the port begin on a reading of the condition that I could not verify,
while Option 3 contradicts the plan's own order.
This question is separable from the first:
the plan says accepting its choices does not lift the pause.

### The eleven choices, as the plan states them

Each has its options as the plan names them and the plan's own ranking with its reasons for every adjacent pair,
quoted whole.
This survey quoted the plan and did not re-rank;
the plan's measured counts and examples are in its own text under each choice.

#### Choice 1: The shared mutation engine

Options as the plan names them:
- Option A,
  a Rust crate in the existing shared package folder.
- Option D,
  the engine pieces inside `cli.mutation`.
- Option B,
  keep the TypeScript engine and call it from Rust.
- Option C,
  leave the layer and the controls in TypeScript until the engine's language is decided.

> Ranking:
> A > D > B > C,
> because A puts the engine where the owner said product-neutral tooling lives while D would leave a copy to extract later;
> D > B because D removes TypeScript and Node from this package's mutation path now,
> while B adds new TypeScript entries and still copies most of the symbols;
> and B > C because B still ports and deletes this package's own 30 files,
> while C ports nothing of them.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4004-4011`

#### Choice 2: Sidecar shape

Options as the plan names them:
- Option A,
  one sidecar per kind (`cli.container-tests`,
  `cli.mutation`,
  `cli.e2e`,
  `cli.bench`).
- Option B,
  one `cli.verification` sidecar with every program.
- Option C,
  targets inside the published crate.

> Ranking:
> A > B > C,
> because A keeps each concern in its own package with its own lint and test tasks and follows the `cli.fuzz` precedent,
> while B trades that for one lock file;
> and B > C because C is blocked by the binstall rule for programs and by recursion for container-starting tests.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4049-4053`

#### Choice 3: Where the shared command runner lives

Options as the plan names them:
- Option A,
  the owner's library `starting-and-watching-programs` (one of the four libraries of the answer "Four libraries (Recommended)").
- Option B,
  the lowest sidecar's library (`cli.container-tests`),
  with the others depending on it.
- Option C,
  a small runner in each sidecar.

> Ranking:
> A > B > C,
> because A is the owner's own home for this job while B only serves until A exists;
> and B > C because C copies the cleanup contract that every copy must get right.
> Until A exists,
> B is used.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4088-4093`

#### Choice 4: Hook and editor programs

Options as the plan names them:
- Option A,
  separate helper executables in `cli.e2e`.
- Option B,
  one standalone helper executable with a mode word for each role.
- Option C,
  keep the Node scripts the harness writes to disk.
- Excluded by the plan:
  registering the scenario runner itself as the hook,
  which the plan says is "the self-invocation the owner banned".

> Ranking:
> A > B > C,
> because A gives each role a plain name and one job while B needs a mode word and a name that fits three jobs;
> and B > C because B ends Node in the end-to-end image and leaves no embedded scripts.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4128-4132`

#### Choice 5: How the harness learns the wrapper's names

Options as the plan names them:
- Option A,
  link the wrapper library.
- Option C,
  copy the constants and test that they equal the library's.
- Option B,
  read the Rust source text as the TypeScript does.

> Ranking:
> A > C > B,
> because A makes disagreement impossible while C only detects it;
> and C > B because C compares values while B parses declarations.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4168-4171`

#### Choice 6: The seeded generator

Options as the plan names them:
- Option A,
  keep Mulberry32 with FNV-1a seed derivation exactly.
- Option B,
  a published generator.

> Ranking:
> A > B,
> because A keeps the replay and the common decisions while B gives them up for a dependency.
> After the TypeScript is deleted,
> B stays open as a later change.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4190-4194`

#### Choice 7: The fuzz sidecar's TypeScript

Options as the plan names them:
- Option A,
  port the fuzz sidecar's 10 TypeScript files in the same program.
- Option C,
  leave the four modules (675 lines) in `cli/bin` until the fuzz sidecar ports.
- Option B,
  give the fuzz sidecar its own copies of the four modules.

> Ranking:
> A > C > B,
> because A finishes both packages while C leaves a bounded residue;
> and C > B because C keeps one copy while B creates two to port.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4235-4238`

#### Choice 8: Fuzzing the ported readers

Options as the plan names them:
- Option A,
  fuzz targets for the readers in the existing `package/git-policy/cli.fuzz`.
- Option B,
  property tests with generated malformed inputs under nextest in each sidecar.
- Option C,
  none,
  on the reading that the requirement covers the wrapper only.

> Ranking:
> A > B > C,
> because A buys coverage-guided evidence on the same terms the repository holds its other parsers to while B buys only generated cases;
> and B > C because B at least shows malformed input is rejected without a panic or a hang.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4274-4278`

#### Choice 9: The seed corpus

Options as the plan names them:
- Option A,
  a committed corpus of seeds chosen before the first scenario is deleted,
  with the TypeScript reports for the whole corpus captured then.
- Option B,
  seed 1 only (the one recorded run).
- Option C,
  a fresh random seed for each comparison.

> Ranking:
> A > B > C,
> because A fixes the oracle and widens coverage beyond one seed;
> and B > C because B at least has a recorded result to compare against.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4304-4307`

#### Choice 10: Flag parsing

Options as the plan names them:
- Option A,
  `clap`.
- Option B,
  the wrapper's hand-written parser.

> Ranking:
> A > B,
> because A gives the decided exit code and usage text for free while B repeats that work in every program.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4325-4328`

#### Choice 11: Task names that go away

Options as the plan names them:
- Option A,
  retarget `lint:types` and `test:unit`.
- Option B,
  retire all six names.

> Ranking:
> A > B,
> because A keeps every caller working under the precedent `cli.fuzz` set while B breaks callers for a cleaner name.

> Source:
> `doc/planning/git-policy-cli-typescript-to-rust.md:4354-4357`

Choice 9's first option needs a number of seeds that the plan leaves to the owner;
I did not source one.
Choice 3's first option depends on a library that does not exist until the layout move lifts it (the plan says so).

### What I could not source

- The reasons for each ranking beyond the plan's own text;
  I re-derived none.
- Whether `clap` is a catalog entry today (the plan says so) and whether any published generator yields Mulberry32's sequence (the plan says it did not check).
- The state of the layout move.

## Issue 6359: resume the wrapper's mutation-testing campaigns

### Verdict: needs a question, a confirmation of a pause

### The question as the owner would read it

On 2026-11-04 you paused mutation runs for the wrapper after asking "We're not close to doing mutation runs though,
right?".
The issue lists four campaigns held by that pause (the auto-push timeouts at a larger limit,
the signals and automatic-maintenance scope,
the convergence slice's rerun,
the post-cutover campaigns of the non-core modules).
The condition you set for lifting the pause is recorded as the commit protocol being built and the lint cleanup landing;
a session wrote on 2026-11-16 that the condition was not met.
Is the pause still on,
or lifted,
and if lifted,
for what?

### Facts and their sources

The pause is a live instruction of the repository:

> Windows and macOS are out of scope for now,
> and mutation campaigns are paused:
> run none.

> Source:
> `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md:505-507`

The owner's answer and its condition are in the old handover,
in Git history (the repository's `doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` moved the answer but cut the sentence that holds the condition):

> no mutation runs until the commit protocol is built and the lint cleanup (task 88) lands,
> then one fresh campaign on the new code,
> starting with `native:mutation:planted`.

> Source:
> `doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:46725-46727` at `c84e2f1dbf`

The statement that the condition was unmet is a session's,
adopted without asking and open to the owner's veto:

> The wrapper's mutation pause stays:
> the condition the owner set for lifting it (the commit protocol comparison) is not met.

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:401-402`

Mutation runs hold no merge or publish (the merge bar,
restated on 2026-11-25):

> a branch merges into `main` when its round has ended and its report is read,
> and no gate,
> pass,
> review or mutation run holds a merge;

> Source:
> `doc/handover/cli-git-rust-implementation.md:66-69`

I found no record that lifts the pause or that says the condition is now met.
What the pause costs is knowledge only:
the survivors of the four campaigns are unknown.

### Options

#### Option 1: keep the pause (Recommended)

How it works:
nothing starts;
the rule of the briefs stays.
What it gives up:
the survivors of the four campaigns stay unknown.
Example:
the signals scope's campaign is not rerun.

#### Option 2: lift it for the one fresh campaign on the new code that your own wording describes, starting with `native:mutation:planted`

How it works:
one campaign is run,
and the pause stands for the rest.
What it changes for good:
the rules file's "mutation campaigns are paused:
run none" would change to name the exception.
What it gives up:
the pause for the rest,
and the machine time a campaign takes (not measured here).
Example:
the planted-control campaign runs and reports survivors.

#### Option 3: lift it entirely and run the four campaigns the issue lists

How it works:
each listed campaign is rerun on the then-current release,
survivors named with a test that kills each or a stated reason.
What it gives up:
it goes past your own sentence ("one fresh campaign").
Example:
the four campaigns run in turn.

### Ranking

Option 1 > Option 2 > Option 3.
Option 1 first because the only dated statement about the condition says it is unmet,
nothing records otherwise,
and the pause costs only knowledge;
Option 2 over Option 3 because it is exactly what your answer described for after the condition is met,
while Option 3 widens it.
If you tell me the commit protocol is built and the lint cleanup has landed,
the order is Option 2 > Option 1 > Option 3.

### What I could not source

- Whether the commit protocol is built and task 88 has landed;
  the specification has a "Commit protocol" section,
  which does not say.
- The date of the answer beyond the old handover's block ("answered before 08:22:29-05:00",
  on 2026-11-04 by the issue).

## Issue 6681: an offline pnpm install of a registry dependency fails in a ZFS clone

Codex checked the published route at 2026-12-12T13:40:43+00:00.
The [guest record][offline-clone] covers successful offline repair,
a missing full mirror and recovery.
The [design](cli-git-zfs-worktree-design-proposal.md) retains the shared home store.
The verdict about an unreachable route describes the original assessment.

[offline-clone]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

### Verdict: no decision is owed now; it waits on a build and then a measurement

The issue asks for a passage in the design,
a change to the repair "if it cannot work as designed",
and a guest arm that shows a registry-backed install repaired in a clone.
The design's section "Dependency repair and watchers" states the store's place and that the repair stays:

> Keep the pnpm store in home at `${HOME}/.local/share/pnpm/store`.

> Source:
> `doc/planning/cli-git-zfs-worktree-design-proposal.md:2438`

and admits what its measurement lacked:

> The measured treatment was a stand-in,
> not the migrated
> checkout or built clone route

> Source:
> `doc/planning/cli-git-zfs-worktree-design-proposal.md:2452-2454`

It does not say what the repair does for a registry dependency whose store pnpm cannot hard link from,
which is the issue's finding.
What is open is a measurement that cannot be taken:

> the checks of steps 20 and 21 are merged and no command reaches them

> Source:
> `doc/planning/cli-git-zfs-worktree-implementation-plan.md:39`

The issue's own account of what was measured and what was not:

> So a clone whose `node_modules` came from a checkout whose store was the home's would run the shipped repair's offline install and get that refusal.

> Source:
> issue 6681

so the failure is a finding in a guest,
and the repair's own failure was never met in a clone because no command reaches the route.
Whether the repair must change (for example,
a store each clone can hard link from) is the answer of that measurement,
and I found no record of an owner preference for one store layout over another beyond the design's own text,
and the implementation plan that puts the accepted design in build order says it was accepted by the owner on 2026-11-19T17:45:53-05:00;
the pnpm store location is one of that design's decisions that the measurement may overturn.
I drafted no question:
a question here would have to name options for the store's place,
and each option's behaviour in a clone is exactly what the measurement is for.
If the measurement shows the home store cannot serve a clone,
the choice of another store place will need the owner,
and it will come with the numbers.
It shares one condition with issue 6313:
the owner's word that the ZFS clone route has landed (see "Decisions asked more than once").

## Issue 6790: a forced checkout in a fresh clone is refused, which stops makepkg

### Verdict: needs a question, one decision

### The question as the owner would read it

On 2026-11-30 `makepkg`,
run from an agent session whose `PATH` starts with the wrapper's folder,
cloned its source and forced a checkout of a commit in that fresh clone.
The wrapper refused the forced checkout (`linked-worktree-only/linked-worktree-required`,
"rejected in the main git worktree"),
and `makepkg` ended.
The refusal exists so a person's edits are not discarded;
a clone made seconds earlier holds none.
The workaround is to run `makepkg` with the system's own `PATH`.
Should the wrapper let a forced checkout through when the tree has nothing to lose,
or keep refusing and say so?

### Facts and their sources

The refusal today,
built before any status read:

> The main worktree and a place without a worktree reject at once;

> Source:
> `package/git-policy/cli/src/native/command/rule_linked_worktree.rs:600`

and its text speaks of edits:

> it overwrites files with other content,
> so your edits to them are gone

> Source:
> `package/git-policy/cli/src/native/command/rule_linked_worktree_messages.rs:122`

The advice a person gets is a flag that a tool like `makepkg` cannot add to its own Git calls:

> If you have decided to discard the work on purpose,
> save a copy first (git diff > backup.patch) and pass --no-enforce-worktree directly after the subcommand,

> Source:
> `package/git-policy/cli/src/native/command/rule_linked_worktree_messages.rs:35`

The rule it comes from:

> a command that could destroy a person's data is refused,
> and the person runs it anyway with the guard's `--no-enforce-*` option

> Source:
> `doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:27-28`

The nearest owner precedent decided to read the tree and then decide,
for aborts only:

> In the main worktree too,
> `git merge --abort` and the rebase,
> cherry-pick,
> revert and am aborts run when they discard nothing,
> and are refused,
> naming the files,
> when they would discard work.

> Source:
> `doc/decision/cli-git-wrapper-owner-answers-2026-11-13.md:155-161`

I searched `doc/decision/` for "forced checkout",
"checkout --force" and "makepkg" and found no decision on a forced checkout in a clean main worktree.
The workaround is recorded in `doc/troubleshooting/opensnitch-ebpf-module-clang-23-needs-llvm-22.md`.

### Options

#### Option 1: allow the forced checkout when the tree is clean, with one status read first (Recommended)

How it works:
the rule reads the tree's status before refusing;
a clean tree lets the command through;
a dirty one is refused as today,
with a note.
What it changes for good:
the rule for `git checkout` with paths,
`--force`,
`--patch`,
`--ours` or `--theirs` in a main worktree,
and its controls for a clean and a dirty tree;
the refusal for abort commands already follows this shape.
What it gives up:
one status read before every such command in a main worktree,
and a clean-looking tree that holds ignored files nothing tracked (the 2026-11-13 answer refused a discarding command with an ignored file in its way,
with an opt-out;
this option must say what a clean tree means for ignored files,
which the issue and the records do not).
Example:
`makepkg` clones into `src/` and forces a checkout of the pinned commit;
the tree is clean;
the command runs and `makepkg` goes on.

#### Option 2: keep refusing and say so where a person meets it

How it works:
one sentence in the README's refusal section and one in the refusal's text name this case and the workaround (the system's own `PATH`).
What it changes for good:
two sentences.
What it gives up:
every tool that prepares a working copy this way still fails when started from a session whose `PATH` holds the wrapper.
Example:
`makepkg` still ends at "Creating working copy",
and the refusal now says the workaround.

### Ranking

Option 1 > Option 2.
Option 1 first because it delivers the build tool and keeps the refusal for a tree that holds work,
which is the rule's stated purpose,
and it follows your answer of 2026-11-13 that the main worktree reads the tree before it decides for aborts.
Option 2 last because it leaves a class of tools failing behind the wrapper and records only the way around it.
Option 1 depends on a point I could not source:
what "clean" means for ignored files,
since the 2026-11-13 answer protects an ignored file that exists nowhere else.

### What I could not source

- The exact Git command line `makepkg` ran (the issue says it was not captured).
- Whether other build tools fail the same way (the issue says not tried).
- What "nothing to lose" means for ignored files in a fresh clone.

## Decisions asked more than once

### One decision asked in four issues: does the hold of 2026-11-18 still bind?

Issues 6377,
6386,
6425 and 6440 each carry the label `blockedBy:zfs-route`,
and each says it is held under the owner's order of 2026-11-18.
The sentence is the same:

> We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper.

> Source:
> `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:176-177`

The session recorded on 2026-11-29 that the hold no longer binds work outside the ZFS route,
with your veto open:

> The reading:
> an owner who asks for more work at once and orders rounds outside the ZFS route is not holding such rounds back,
> so the hold no longer binds them,

> Source:
> `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:249-251`

That is a session's reading,
not an answer,
and `AGENTS.md` rule `DRR` says only an explicit acceptance unlocks work that depends on a record.
The issues' labels were not changed.
Ask it once,
for all four.

#### Option 1: confirm the reading; the hold no longer binds work outside the ZFS route, and the four labels come off (Recommended)

How it works:
your yes is recorded in the decision record,
and the review rounds of the held driver branches (6425),
the commit service branch (6386) and the cargo-shadow branch (6440),
and the agent-ceiling search (6377 if you also answer its own question),
may start under the 64-round bound.
What it gives up:
the cost the record says remains:

> an add still copies a worktree's ignored files one entry at a time until the ZFS route serves worktrees,
> which is why starts go out in one list and a further list waits until no `git worktree add` is in flight.

> Source:
> `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:254-255`

Example:
the review of the cargo-shadow branch's tip starts in a worktree now.

#### Option 2: the hold stands for rounds that make heavy worktree use, until the route serves worktrees

What it gives up:
those four issues wait until the route lands.
Example:
the review of the cargo-shadow branch's tip waits.

#### Option 3: the hold is lifted for the three branch issues and stands for the agent-ceiling search only

How it works:
the search for the disk's ceiling,
which loads the disk by design,
waits;
branch reviews do not.
What it gives up:
the ceiling search waits for the route.
Example:
reviews of 6425,
6386 and 6440 start;
the bisect of 6377 waits.

#### Ranking

Option 1 > Option 3 > Option 2.
Option 1 first because your later words and orders (64 rounds at once on 2026-11-23,
rounds outside the route ordered on 2026-11-29) are the evidence the record reads,
and it unblocks four issues with one answer.
Option 3 over Option 2 because a search whose whole purpose is to load the disk is the one piece whose reason for waiting (the add's per-entry copying) still bites,
while the reviews are the ordinary rounds you ordered.
Option 2 last because it contradicts the 64-round answer for a reason the record says remains only for the copying.

### One condition asked in two issues: the owner's word that the ZFS clone route has landed

Issue 6313 (record:
"Nothing is built until the owner says the ZFS clone route has landed") and issue 6681 (waits on the route being reachable by a command) both wait on the route itself.
It is the route's own work,
not a decision,
and the owner's word is one statement when the route lands.
Neither is a question now.

### Other relations between decisions

- Issue 6286's question (the proof's control arm) is already pending in `doc/handover/questions-for-the-owner.md`;
  asking it here asks it twice.
  So are two of the three details of issue 6386.
- Issue 574's third part (block or warn) and issue 492's second part (error or warning) ask the same kind of thing for two different surfaces;
  they are separable decisions and I did not merge them,
  but one stated principle could answer both.
- Issue 574's first part (where the check runs) leans on the guardrail hook that the section for issue 6276 found registered:
  that is the hook a name check would join.
- Issues 6359 and 6360 are two owner holds (the mutation pause and the port's pause) with separate conditions.
