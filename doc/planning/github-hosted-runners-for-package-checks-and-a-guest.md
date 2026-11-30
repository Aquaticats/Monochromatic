# GitHub's hosted runners for the package checks, and a guest trial

Status:
a proposal for the repository owner,
unapproved and non-final.
Nothing here is adopted by this file:
no workflow file is added,
no required check changes,
and no review from a vendor other than its writers' has read it.
Two answers below are recorded as taken with the owner's veto open,
and each says so where it stands.

Written by Pi runs on 2026-11-28.
This revision was made in the worktree
`.claude/worktrees/pi-github-hosted-runners-the-gate-question-states-its-aim-what-the-hosted-runs-returned-and-what-a-workflow-on-main-must-pass`,
on the branch of the same name,
from `main` at `55d7e7cbb3`,
whose commit time is 2026-11-29T19:11:53-05:00,
with `origin/main` merged into it three times while it was written;
the last merge before its final checks is named in the report of the round that made it.

Gate reads of this proposal:
four,
all same-vendor second passes by the vendor of its writers,
none an independent review.

- the first,
  on 2026-11-28,
  returned five High,
  nine Medium and seven Low findings;
- the second,
  later the same day,
  four High,
  ten Medium and nine Low;
- the third,
  also on 2026-11-28,
  two High,
  ten Medium and ten Low,
  and found the file not ready to put to the owner;
- the fourth,
  on 2026-11-29,
  at `552db05fab`,
  one High,
  eleven Medium and ten Low,
  and found one question able to unblock work now.

Those counts are the reads' own.
The first three are kept outside the repository and expire a day after their last change.
What the fourth found is carried in this file,
in the reader's own words,
under "What the fourth gate read found",
so that it outlives the folder it came in.

Every figure states how it was measured and when,
or which record it is read from.
A claim that rests on reading code,
a record or a vendor page says so in the sentence that makes it;
one that is an inference says whose it is.

A figure read from GitHub is a one-time reading:
this revision reads GitHub with read-only commands,
names the command and the time,
and says that the figure moves when the repository moves.
A figure measured on this machine is dated to the gate log or the command that printed it.
The arithmetic behind the admission figures is committed beside this file,
with the arrival times it reads,
so that every figure it prints can be rerun after a round's scratch expires:
see `github-hosted-runners-for-package-checks-and-a-guest-evidence/` at the end of this file.

## What changed since the fourth read, and what it does to each option

The fourth read was made at `552db05fab`,
2026-11-29T06:57:35-05:00.
Between that commit and this revision's base,
`main` took the merges below.
Each is checked against `main` as this worktree has it,
by `git log --first-parent --format='%h %cI %s' 552db05fab..55d7e7cbb3`
and by reading the files each one touched.
Everything a push starts is unchanged:
every `push` trigger in every workflow under `.github/workflows/` is still filtered to `main`,
and no new workflow file stands there.

### The advisory job now installs both tools, so "until the installs" is dead

`22d197b24f`,
2026-11-29T06:55:56-05:00:
the advisory job installs `monochromatic-lint` and `cargo nextest`,
from rows `toolchain.lock.json` already held.
The workflow's tool step now names all five in one line:
`tools: file-enforcer mpm-shadow cargo-shadow monochromatic-lint nextest`
(`.github/workflows/advisory-core.yml:98`).

What that does to the options:

- every statement anywhere in this file that a run is red "until `cargo nextest` and `monochromatic-lint` are installed"
  is false as of that merge,
  and no option of any question rests on it any more;
- decision 1's cost and coverage figures stay as they are,
  but a yes now buys a red the repository's own state causes,
  not a missing program;
- decision 5's ranking loses its expiry:
  a flood of red runs no longer ends when two installs land.

### The two red causes the page named are gone from `main`

`634e50c089`,
2026-11-29T06:56:21-05:00:
five `markdown/semantic-line-breaks` errors in `package/mcp/mvm/README.md` and `package/mvm/cli/README.md`
were fixed after run `46258168787`.
Read by running the repository's linter on both files at this revision,
which reports no finding of error severity.

`2b491736c6`,
2026-11-29T07:27:19-05:00:
the container start-sites ledger lists the two files it lacked,
`package/cargo-shadow/cli/src/lean_podman_real_tests.rs` and `package/git-policy/cli/bin/native-fuzz-base-image.ts`,
so `//package/container-limit/core:test:unit` is green again (issue 6721 closed by that merge).

What that does to the options:
nothing about which option is right,
and everything about the state a yes lands in.
Those merge's reds are gone,
and what keeps the profile red now is named in "What still keeps the profile red":
three reds of the repository's own state,
none of them a missing tool and none of them this file's to fix.

### Both fast subsets now report every task, and the first nextest suite passed on a runner

`ff7a6f6df7`,
2026-11-29T20:08:02-05:00:
both fast-subset steps of `.github/workflows/advisory-core.yml` now run every task in one loop,
name each failure in the log and the step summary,
and exit 1 once all have run.
Its record is `doc/troubleshooting/github-actions-implicit-bash-stops-at-the-first-failure.md`.

Run `46328522201`,
dispatched 2026-11-30T00:22:37Z at head `35f5f3fec5`,
is the first dispatch with that step,
and it changes what the profile has been shown to do:

- all six tasks started;
- `forbidden-strings/cli:test` passed,
  its line is `393 tests run: 393 passed (1 slow), 0 skipped`,
  in `88.915s`,
  which is the first of the two `nextest` suites a runner has been shown to pass;
- `container-limit/core` failed on the ledger,
  for `package/firewall/ivpn-ipv6-rule-repair/mise.toml`;
- `linter/monochromatic-lint:test` failed on `run_directive_tests::semantic_findings_follow_the_same_directive_rules`.

Its `pnpr config drift` step also failed,
on a config one published package behind the workspace,
and that is the repository's state rather than that change's.

What that does to the options:

- the coverage question of decision 1b is answered by it:
  every task reports,
  so a red lists its failing packages instead of hiding them;
- the page's statements that a run stops at its first failure are now dated to the runs before this merge.

### A new workflow file is now linted where it is written

`ba801071d4`,
2026-11-29T06:43:37-05:00,
and `1a4f31909e`,
2026-11-29T06:10:10-05:00:
the release's smoke step became one tested TypeScript program rather than a shell step with a third pipe,
and the advisory static step now lints a changed workflow or composite-action file too
(`.github/workflows/advisory-core.yml:214`).

Measured for this revision:
the repository's linter,
`monochromatic-lint 0.5.2-alpha.31`,
run over the trial workflow file this file quotes whole,
reports nineteen findings of error severity,
and every one of them is a `shell/` rule,
from `.github/workflows/monochromatic-lint.config.jsonc`.

What that does to the options:

- decision 2's options 1 and 2,
  and decision 3's option 2,
  each add a workflow file to `main`,
  and such a file is held to the shell rules;
- the file the trial ran would fail them,
  so a yes now carries a choice between moving each step's logic into a program and asking the owner for a ratchet block.

### A guest run refuses to start without a named backend

`a4cffe6940`,
2026-11-28T22:22:25-05:00,
and `14185915d0`,
2026-11-29T05:59:05-05:00:
on the owner's answer,
the wrapper's guest drivers and `mvm` itself refuse a command that names no backend,
and no guest task names one for it.
The CLI's own message says there is no default
(`package/mvm/cli/src/cli.ts:150`).

What that does to the options:
the sentence this file used to carry,
that an arm's guest is an OVHcloud machine "unless a caller says otherwise",
described a default that no longer exists.
Every option of decision 3 now states the backend it means,
and decision 3's option 1 is not a default that happens to hold but a rule a round obeys.

### The guest arms have run on rented machines, and more of them

`deb135bf18`,
2026-11-28T23:42:20-05:00:
one rented `b3-8-flex` guest,
prepared by the recipe,
built and ran the arms the evening's merges owed.
The forced removal's eleven arms are green,
the step 21 arms are green,
the slot-state arm is green while its step ends 1,
three of the removal lineage proof's five library arms are green,
the destruction arm is red at its fifth scene (issue 6679),
and the refusal arm is red at its second scene.
The record is a section of `package/git-policy/cli/e2e/README.md`,
with the tree,
the machine's four facts,
each step's wall time and every marker line.

`2164f6ce21`,
2026-11-29T03:00:52-05:00:
the route with the fewest minutes for a guest round,
measured on rented machines.
Its own gate read withdrew the recommendation that `b3-16-flex` is that route:
it is the route for one round alone,
and a full quota of `b3-8-flex` machines finishes more rounds a minute.

What that does to the options:
decision 3's option 1 rests on far more than "one arm of one driver",
and its cost line was understated in the other direction:
a guest round is a machine held for the whole recipe,
whose measured steps of that one run run to about an hour and it was billed for all of it,
not for the twenty minutes the earlier revision gave.

### The two merges of 2026-11-29 that bear on what the gate returns

`510a50cfbd`,
2026-11-29T18:40:02-05:00:
the gate's base image now fetches the pinned npm data through a program of the repository's own,
which races a name's addresses as RFC 8305 asks,
because a `urllib` download spent its whole 60-second bound on an address that answered nothing
and ended the base image's build at 2026-11-29T17:18:55-05:00
(`doc/troubleshooting/python-urllib-walks-a-names-addresses-one-bound-at-a-time.md`).

What that does to the options:
the derived base image's build,
which a fresh runner runs with network on its first gate,
is no longer the Containerfile the trial's 19-second `pacman` figure was measured on;
it downloads through a program with a control,
and it fails loudly instead of hanging.

`cdda34f89f`,
2026-11-29T18:42:57-05:00:
the forced act's pin control mounts the restricted procfs the gate's container allows,
where it asked for a full procfs and the kernel refused
(`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).

What that does to the options:
the gate's one red on `9d32bf07f7`,
12,982 of 12,983 tests,
was that test and is fixed;
the gate on `cdda34f89f` is green at 12,983 tests,
and that is the local reference decision 2's options 1 and 2 are priced against.

### The newest gate on this machine is green, and it runs the test the runner failed

Measured from the gate log of the run on `cdda34f89f` on this machine,
a run artefact under the account's `temp` folder which expires a day after its last change,
created 2026-11-29T18:42:59-05:00 and last written 19:04:55-05:00:

```text
    Starting 12983 tests across 4 binaries (53 tests skipped)
     Summary [ 962.428s] 12983 tests run: 12983 passed (7 slow), 53 skipped
Clippy passed beside the test run.
gate-exit-status=0
```

and its log holds

```text
        PASS [   0.556s] ( 3841/12983) monochromatic-git-policy-cli landing::service_object_questions_left_to_git::tests::a_request_too_large_for_one_command_line_reaches_git
```

which is the test both hosted runs that reached the suite failed,
one at 120.2 and one at 120.3 seconds against the wrapper's own 120-second bound.

What that does to the options:
decision 2's option 2 rests on a local re-run keeping a red explainable,
and the re-run now has a green at the commit a batch would gate,
in 962.4 seconds of suite and 21 minutes 56 seconds from the log's first line to its last.

### The bump push is routine, and there were twenty-five of them

`git log origin/main --since='2026-11-28T12:00:00Z' --format='%h %cI %an %s'`,
filtered to `github-actions[bot]` and to subjects of the form `chore(<package>): release `,
prints twenty-five release bump commits,
the earliest `4618b3ae1d` at 2026-11-28T12:15:25Z and the newest `f7c23421e9` at 2026-11-30T00:07:25Z,
which is 35.9 hours and about seventeen bumps a day at that rate.
Two were the page's earlier examples;
twenty-three are later.

What that does to the options:
decision 4's option 2 would refuse a push that happens about seventeen times a day,
not an occasional one.

### What did not move

Read at this revision and unchanged from what the page states:

- `main`'s protection:
  `required_signatures.enabled: true`,
  `enforce_admins.enabled: false`,
  `required_status_checks.strict: true`,
  and both `contexts` and `checks` empty
  (`gh api repos/Aquaticats/Monochromatic/branches/main/protection`,
  read 2026-11-29T20:02:33-05:00);
- every `push` trigger filtered to `main`,
  and the twenty-two workflow files under `.github/workflows/`,
  every `push` trigger among them filtered to `main`;
- the container gate's own bounds:
  `gateContainerCpus = 4`,
  `gateBuildMemory = '8g'`,
  `gateClippyMemory = '8g'`,
  `gateSuiteMemory = '4g'` and `processesPerTestThread = 256`
  (`package/git-policy/cli/bin/native-gate-container-limits.ts`);
- the gate's unit caps,
  `unitCpuQuota: '1000%'` and `unitMemoryMax: '20G'`
  (`package/git-policy/cli/bin/native-gate-caps.ts:66`,
  and `package/git-policy/cli/bin/native-gate-caps.ts:71`);
- the five questions' subjects,
  which no merge has decided.

## What the fourth gate read found

Read at `552db05fab`,
one High,
eleven Medium and ten Low findings,
from a reader of this project's coordinating session's vendor,
so a second pass and not an independent review.
Its verdict:
the questions were not ready to put to the owner as written,
and only the passages its H1,
M11,
M4 and M5 name had to change before decision 2 could be asked.
Each finding is carried here with what this revision did about it,
and each is marked **held**,
**not held**,
or **held,
left open**.

### H1. The page said two things about what the advisory profile needs

The read found the question-1 summary and one ranking reason still saying that every advisory run ends red
"until `cargo nextest` and `monochromatic-lint` are installed",
where the same page's own evidence section said "none is a missing tool".
It named line 98 of the summary,
lines 411 and 420 on the two installs,
lines 440 to 452,
question 1 option 2,
question 1 option 4's example,
and question 5 option 3's flood and ranking reason.

**Held.**
This revision deletes every "until the installs" statement and replaces each with the measured state:
both programs are installed by the workflow's own tool step,
the drift steps pass on a runner,
and a red now comes from the unit step or the static step.
What it leaves open is named where it stands:
whether the two `nextest` suites pass on a runner is unmeasured.

### M1. Of the "three things" keeping the profile red, one was fixed, and the static step is a per-push result

The read found the five `markdown/semantic-line-breaks` errors listed as live,
though `634e50c089` fixed them inside the commit the read was made at,
and found that the static step lints whichever files a push range changed,
so its outcome belongs to the range and not to the profile.
It measured that 366 of the sample's 399 push ranges change such a file.

**Held.**
The section now says the errors are fixed,
cites `634e50c089`,
and says the static step's outcome is a property of the push range,
not of the profile.
Measured again by this revision,
the same count:
366 of 399 push ranges change a file the step lints,
by `git diff --name-only <before> <after> -- '*.md' '*.mdx' '*.rs' '.github/workflows/*.yml' ...`,
the step's own pathspecs read from `.github/workflows/advisory-core.yml:214`.

### M2. The new runs measured more than the page said

The read found that neither of the page's two 2026-11-29 subsections stated its run's conclusion,
that the five drift steps passed in both,
that three fast unit tasks passed on the runner in both runs,
and that the runs' own seconds were in the logs and not in the page.

**Held.**
Both runs concluded `failure`;
each failure is named with its step.
The page now states the drift steps' outcomes and the tasks that passed,
gives the unit step's seconds (22 and 23) and the two long builds' (123 and 236 seconds in the first,
128 and 247 in the second,
read from the logs),
and says where a red now comes from.
The three fast unit tasks this page had measured red on this host are stated as the host's record only.

### M3. Question 1's 4-over-3 reason rested on a job length that was already outdated

The read found the ranking's gap closing at the lengths the newest runs measured,
that the page's model checks the cap when a push arrives,
and that its own committed script says so,
and that a finished red run's verdict covers only the unit tasks before the first red one.

**Held.**
This revision reruns the committed script at seven lengths and reports the table.
At 476 seconds option 4 starts 160 runs against option 3's 156;
at 502,
154 against 156;
at 510 and above,
the same number.
Options 3 and 4 are therefore ranked as a tie in delivered checks at every length now measured,
and option 4 is said to deliver strictly more only while a job is shorter than about 514 seconds.
What a finished run covers is stated beside the coverage figure:
until 2026-11-29 a red run's verdict stopped at its first failing unit task,
and since the merge `ff7a6f6df7` the step runs every task and names each failure,
so a red run's verdict now covers all six.

### M4. Question 2's recommended option rested on a delivery no run had shown

The read found that every hosted run of the suite was red,
so option 2 meant a second gate per batch,
and no gate work left the machine while the repeating failure stood;
that the page called a 12,517-test gate "the newest on this machine" when three newer ones existed;
and that the hosted runs' 26 and 27 minutes were the `Run the gate` step,
not the job.

**Held.**
Option 2 now says what it costs per batch while no hosted run is green:
a hosted run of about half an hour and then the local gate,
on every batch.
The local reference figures are the newest gates on this machine,
read from their logs,
and the repeating failure is framed by the same test passing in 0.550,
0.556,
0.609,
0.616 and 0.618 seconds,
in the five newest local gates.
The job times are given as job times,
and the step's seconds as the step's.

### M5. A yes to a new workflow file binds the repository's own lint and ledger

The read found that `.github/workflows/monochromatic-lint.config.jsonc` holds every file without a ratchet block to
two-line steps with no banned construct,
that the trial file's steps are far longer,
and that the container ledger test requires every tracked file naming a container program to be listed.

**Held,
and measured instead of read.**
Run over the trial workflow file this file quotes,
`monochromatic-lint 0.5.2-alpha.31` reports twenty findings of error severity,
all `shell/` rules,
and none of warning severity.
The ledger requirement is read from `package/container-limit/core/src/container-start-sites.unit.test.ts`,
whose list names the two hosted-runner workflows it holds and whose test fails on any unlisted file that names
`podman` or `docker` as a program.
Both are stated as costs of decision 2's options 1 and 2 and of decision 3's option 2,
and what a yes then needs is named there.

### M6. Question 3's evidence had moved, and its answer follows from recorded words

The read found "one arm of one driver" no longer the evidence,
that the sentence about `MVM_BACKEND` described a default that no longer exists,
and that the owner's words on guests and on OVHcloud money point at option 1.

**Held.**
The evidence sentences are rewritten from `deb135bf18` and `2164f6ce21`,
the backend sentence is rewritten from `a4cffe6940` and `14185915d0`,
and option 1 is recorded as taken with the owner's veto open,
with the owner's words quoted and their limits stated.

### M7. Question 4 left out the owner's standing words on merges

The read found the merge-bar record quoted at decision 2 and not at decision 4,
where a required check is a condition of landing,
and the bump understated as a twice-a-day event.

**Held.**
Both sentences of the merge-bar record are quoted at decision 4 with their limits,
and the bump count is twenty-five since 2026-11-28T12:00Z,
measured by `git log` at this revision.
Option 1 is recorded as taken with the veto open,
on those words.

### M8. Question 5's premise figures had moved, and its ranking depended on question 1

The read found `forbidden-strings` green in its newest 300 runs,
`git-policy-cli-fuzz` recovering,
two fuzz workflows with no run since 2026-11-26,
and option 3's ranking reason holding only under one answer to question 1.

**Held.**
Every tally in this file now carries the command and the time of its reading,
`forbidden-strings` is stated green in its newest 300 runs,
and the premise that "the shipped workflows are mostly red or cancelled" is gone:
the question rests on the structural fact that nothing on this project's loop reads a push's CI result.
Option 3's ranking reason now names the answer to question 1 it needs.

### M9. Question 1 bundled separable decisions

The read found the four options crossing "what to count" with "which numbers",
so that no option offered executions with other numbers,
and the only recorded wish ("sliding-window rate limits") served by an option that removes the window.

**Held.**
Question 1 is split into two questions asked in order:
what a cap,
if any,
should count,
and what its numbers are.
The recorded wish is quoted beside both,
and the difference between a sliding-window rate limit and a concurrency bound is stated in words,
without claiming the second answers the first.

### M10. The summaries of the five questions did not stand alone

The read found the numbered summaries using terms defined only later,
while the owner is asked from those texts.

**Held.**
Each question below is written whole in its own section,
with the terms it needs defined in the paragraph that asks it,
and the head says in one sentence what each asks and where the question stands in the order.

### M11. The aim was inferred and never put to the owner

The read found the aim stated as inferred,
never asked,
refutable only by choosing the least-moving option five times,
and found the owner's recorded criteria unquoted:
"Don't we already have gh?",
the cap answer that names the gate among work that swaps,
the fewest-minutes rule,
and the interview note about missing checks.

**Held.**
The aim is now stated with the owner's own words beside it,
including the owner's words about the agent-work slice's memory ceiling,
and this revision says what each one does and does not decide.
A reader who rejects the aim has one answer that rejects it whole:
decision 2's option 3.
The other recorded criteria are quoted with their contexts where they bear.

### L1. Two converted figures were off by a fraction of a MiB

**Held.**
Recomputed:
5,610,471,424 bytes is 5,350.6 MiB and 1,145,188,352 bytes is 1,092.1 MiB.

### L2. Two job-time labels named a step or a daily rate

**Held.**
The gate's own step is labelled a step,
and the per-day rate is labelled a rate.

### L3. The quotation of `ide-release.yml` was not verbatim

**Held.**
The block is now quoted from line 215 exactly,
marked as excerpted,
and says so.

### L4. The trial's sample count was given two ways

**Held.**
One sentence reconciles it:
the file held 3,081 lines,
the post-gate step grouped 741 Clippy and 2,340 suite records,
and the reader's own last line counts 3,079 samples,
so two lines of the file are not samples.

### L5. The nextest archive is not digest-pinned

**Held.**
The page now says the `nextest` binary is fetched at its locked version from `github.com` with no recorded digest,
and that the comparison with the installed-by-archive tools covers the linter and not `nextest`.

### L6. The quoted install log dropped two lines without marking it

**Held.**
The block now carries an ellipsis line where the two lines were dropped.

### L7. A cross-reference named a heading that does not exist

**Held.**
It names "The session's trial of one guest arm".

### L8. The two 2026-11-29 subsections had no author, round or base commit

**Held.**
Their provenance is in the heading of the subsection that carries them.

### L9. One settings figure had drifted

**Held.**
The forks count is now a dated one-time reading:
five at 2026-11-29T20:02:33-05:00,
by `gh api repos/Aquaticats/Monochromatic --jq .forks_count`.

### L10. The 401-second run is a different workflow, and its log has expired

**Held.**
The page says so,
and the 401-second column is labelled as an earlier workflow's length.

## The order the questions are answered in

**Asked now:
decision 2,
where the wrapper's container gate runs.**
It is the one question whose answer starts work that is not this file:
a workflow file on `main`,
dispatched once per batch.
Everything it needs is measured or read,
and no answer to any other question changes it.

**Taken,
with the owner's veto open,
from words already recorded:
decision 3 and decision 4.**

- Decision 3,
  whether the guest arms gain a hosted second path:
  the owner's rule of 2026-11-28 puts every guest on OVHcloud,
  and the arms have since run there,
  most of them green.
  This file takes option 1,
  adds no hosted arm path,
  and says what would reopen it.
- Decision 4,
  whether any check becomes required:
  the owner's standing rule is that no gate,
  pass or review is a condition of a merge,
  and a required check is exactly such a condition.
  This file takes option 1,
  requires nothing,
  and says what a yes to option 2 would amend.

The owner's veto on either is one word,
and each section says what the veto reverts.

**A session routine,
adopted with the veto open,
and one account setting that waits:
decision 5.**
The session already reads the runs of the checks it dispatches at its batch check;
this file records that it names a red there,
which is option 2.
Option 3 is the owner's own Actions notification setting,
which this repository cannot read or set,
and it waits.

**Waits for one green dispatch:
decision 1,
and within it 1a and 1b.**
Options 1 and 2 of question 1a deliver the same number of finished runs at every job length now measured,
and what would separate them at a longer one is the length of a green run,
which no dispatch has produced.
Three reds of the repository's own state are what stand in the way,
and they are work below and not a question.

**Work,
not questions.**
These are the repository's to fix,
and none of them needs the owner:

- `package/firewall/ivpn-ipv6-rule-repair/mise.toml` names `podman` and is missing from the container start-sites
  ledger in `package/container-limit/core`,
  so `//package/container-limit/core:test:unit` is red;
  run here at 2026-11-30T01:38:58-05:00,
  it fails on that file and no other;
- `package/config/pnpr/config.yaml` is one published package behind the workspace,
  so the `pnpr config drift` step is red on `main`;
- one test of the linter's own suite,
  `run_directive_tests::semantic_findings_follow_the_same_directive_rules`,
  failed on the runner at `35f5f3fec5`,
  and whether it is still red needs a run of that suite;
- a new workflow file of the trial's shape fails the repository's shell rules,
  so a yes to decision 2 or to decision 3's option 2 needs the steps moved into programs;
- one dispatch on `main` would show what the profile does now that every task reports its own result,
  which is the state the merge `ff7a6f6df7` put it in.

## The aim, and the owner's words about it

The aim this proposal is written against is **inferred**:
this revision's reading of the owner's records,
not a decision of the owner's.
It is that the work worth moving off this machine is work that competes for its memory.
The machine ran out of memory on the night of 2026-11-27,
with nineteen rounds and ten guests alive ([the owner's answers of 2026-11-28][owner answers],
"The rounds that were running,
and what bounds a later batch";
[the troubleshooting record][oomd record]).

What that memory is spent by has changed since the night.
The owner's rule of 2026-11-28 puts every guest on OVHcloud from 2026-11-28T08:00-05:00,
so no guest of a round holds this machine's memory any more:
"from 2026-11-28T08:00-05:00 no guest work runs on this machine:
no round makes a local guest or starts a command in one,
and no brief names one" ([the OVHcloud record][ovh record],
"All guest work runs on OVHcloud,
2026-11-28").
So the largest block this proposal can still move is the container gate's:
about 6.6 GiB of container memory and four CPUs per batch,
inside a unit capped at ten CPUs and 20 GiB.

Four recorded sayings bear on that aim,
and this revision states each with what it does and does not decide.

**"I paid for the whole machine,
I'm going to use the whole machine".**
Recorded 2026-11-25 in [the freezing desktop's record][oomd record],
"Swap capacity was never short;
the writeback to disk was capped":
"It carried `MemoryHigh=30G` for about fifteen minutes;
the owner removed it",
with those words.
The slice's own unit file keeps them beside the change,
and the slice has no memory ceiling now:
`systemctl --user show agent-work.slice --property=MemoryHigh --property=MemoryMax` answers `infinity` for both,
read 2026-11-29T19:51:00-05:00.

What it does:
it was said of a ceiling on agent work,
not of the gate,
and it decides nothing here.
What it does not do:
it does not say memory should be spared,
and it is the strongest recorded reason to doubt an aim
that any context sentence in this file is worth a yes.
The gate is work that runs in that slice,
so a reading that the machine's memory is all to be used counts against moving
the gate for memory's sake and leaves the case stated below.

**"Don't we already have gh?"**
Asked which of a Hetzner guest trial and a remote gate proposal to act on,
the owner chose neither and wrote that
([the owner's answers of 2026-11-28][owner answers],
"Whether the machine and the repository are set up right").
The record's next line,
"GitHub's hosted runners,
which the repository already has,
come first",
is the coordinating session's reading and is marked unapproved there,
so it is not the owner's sentence.
What it does:
it is the question this whole file answers,
and it decides no option.

**The cap answer that names the gate.**
The owner chose "Three quarters,
six guests",
whose own text gives up "host builds,
the gate (its unit may take 20 GiB) and the desktop share 15.4 GiB,
so they swap instead",
and gives six guest rounds at once,
and whose follow-up text says "host work swaps and the gate waits longer for its 8 GB"
([the same record][owner answers],
"The unit's cap").
What it does:
it is the plainest recorded statement that the gate competes for this machine's memory,
and it supports the aim more directly than the night's out-of-memory.
What it does not do:
it is about the guests' unit's cap,
and it decides none of the five questions.

**"Wherever results in fewest total minutes overall to build and release features.
Budget on OVH Cloud is no constraint."**
Typed 2026-11-28 about where a guest round's test binaries are built,
and repeated on 2026-11-29 as the rule for choosing a region
([the same record][owner answers];
[the 2026-11-29 record][owner answers 29]).
The record marks the session's reading of it,
that time decides and rented money does not weigh against it,
as open to the owner's correction.
What it does:
it is a criterion of minutes,
and on it the case for moving the gate is different from the case on memory.
Measured against the figures below,
a hosted gate costs a batch about half an hour of queue before the same verdict arrives,
and a red day costs that half hour and then the local gate.
What it does not do:
it was said of guests and regions,
and this file does not stretch it to every question.

The case this file does make for moving the gate is therefore three things,
and the owner may reject all three at once:

- the gate is the largest single block of this machine's CPU and memory a routine task asks for,
  ten CPUs and 20 GiB of unit cap per batch;
- it waits behind whatever else the machine is doing,
  and its length here spans 18.7 to 38.6 minutes over sixteen logs;
- a hosted run of it has a verdict line and both containers' peaks,
  which is a record this machine's unit does not keep.

The way to reject the aim is decision 2's option 3,
which keeps the gate here and adds nothing.
Choosing it answers this file:
no other question here needs an answer if the gate stays,
because decision 3's option 1 is already in force and decision 4's option 1 is the owner's standing rule.

## Words this file uses

Each is defined once here rather than at each use.

- the **advisory window**:
  the 2-per-minute,
  4-per-hour and 8-per-day budget in `advisory-core.yml`'s gate job,
  which decides whether a push's advisory run starts at all;
- the **profile**:
  what `advisory-core.yml`'s `core` job runs:
  five drift gates,
  a static check of the changed files,
  five builds and six unit tasks;
- a **drift gate**:
  a check that a generated file matches what generates it;
- the **static step**:
  the `Static changed paths` step,
  which lints the `*.md`,
  `*.mdx`,
  `*.rs`,
  workflow and action files that a push range changed;
- the **unit step**:
  the `Unit fast subset` step,
  which runs six `test:unit` tasks in one shell,
  and since 2026-11-29 runs every one of them and exits 1 after them;
- an **advisory verdict**:
  the result of an advisory run,
  which nothing requires and no merge waits for;
- the **batch gate**:
  one run of the wrapper's container gate on `main` per batch of merges;
- the **batch check**:
  the reading the coordinating session runs over `main` after a batch of merges;
- a **hosted run**:
  one run of a workflow on a GitHub-hosted runner,
  as opposed to this machine;
- a **red**:
  a failed run or a failed check;
- an **arm**:
  one `e2e:` task of the wrapper that boots a guest and drives a ZFS pool inside it;
- a **recipe**:
  the guest steps an arm runs inside its guest,
  from the guest's creation to its destruction;
- **mvm**:
  this machine's guest tool,
  which creates,
  prepares and destroys a guest on one of its backends.

The sections between here and there carry the evidence:
what a push does today (measured),
what the advisory profile does on a runner (measured,
with the trials named),
what a hosted runner is and is not (read from GitHub's pages and this repository's settings),
what the checks need (measured),
what the container gate needs (read from its source,
measured on this host),
what a guest arm asks for (read from its bounds,
and measured on rented machines),
and the unknowns a hosted gate would carry.

## What a push does today, measured

All of this section is one reading,
made 2026-11-28,
and the figures move with the repository.
It was read with `gh run list --workflow advisory-core.yml --limit 400` at 2026-11-28T07:51-05:00,
with the same workflow's runs read through the REST API for their actors at 2026-11-28T08:04-05:00,
and with one job-list read per run of the newest hundred:

- 400 runs,
  every one a `push` to `main`,
  every one concluding `success`,
  every one triggered by the account `Aquaticat`,
  spanning `2026-11-27T11:30:18Z` to `2026-11-28T12:50:27Z`:
  25.34 hours,
  which is 379 pushes a day.
- The gaps between them:
  median 122 seconds,
  mean 229 seconds,
  ninetieth percentile 508 seconds,
  longest 9,038 seconds (2 hours 31 minutes).
  351 of the 399 gaps are shorter than the 476 seconds the newest executed job measured when this was read (88 percent),
  372 shorter than 557 seconds (93 percent),
  and 394 shorter than 21 minutes (99 percent).
- The rate is uneven:
  the hourly counts of the same 400 runs run from 0 to 37,
  with 15 the middle hour.
- 432 first-parent commits landed on `main` in the same window (median gap 109 seconds,
  mean 211 seconds),
  so a push carries about one commit on average and sometimes a merge's whole branch.
- 111 of the 399 push ranges (27.8 percent) change something under `package/git-policy/cli`,
  which is about 105 pushes a day that would start a path-filtered wrapper workflow.

Every one of the newest hundred runs' job lists read `advisory window=success;advisory core=skipped`:
the gate job ran,
the checks did not.
The same was true of the newest three push runs at 2026-11-29T19:53-05:00,
read with `gh run list --workflow advisory-core.yml --limit 6 --json databaseId,event`
and one `gh api repos/Aquaticats/Monochromatic/actions/runs/<id>/jobs` per run,
so the installs that merged on 2026-11-29 have not been exercised by `main`'s own pushes.
That is the closed door,
and it is measured rather than argued.

The reason is in the workflow,
read whole.
The gate job counts the newest 100 runs of the workflow and refuses when any window is full
(`.github/workflows/advisory-core.yml`,
the `Count recent admitted runs` step):

```text
# .github/workflows/advisory-core.yml:46, as written
          runs=$(gh run list --repo "$GITHUB_REPOSITORY" --workflow advisory-core.yml --limit 100 --json databaseId,createdAt --jq '.' 2>/dev/null || echo '[]')

# the same file, :61 and :63, as written
            echo "- budgets: 2 per minute, 4 per hour, 8 per day"
          if [ "$minute" -ge 2 ] || [ "$hour" -ge 4 ] || [ "$day" -ge 8 ]; then
```

It reads `databaseId` and `createdAt` only,
so a run whose `core` job was skipped counts against the windows that skipped it.
At 379 pushes a day the day window of 8 is full within the first two hours of every day and never empties.
Arithmetic on the same 400 arrival times,
with today's rule,
admits 4 runs in the 25.34 hours,
all of them before the day window filled;
the other 396 pushes are refused by the count.
The step drops the current run by `databaseId` before counting,
which is why the rule admits 4;
the committed script counts the arriving push as well and admits 3,
and both numbers are in its header.
Neither is what the record shows:
the `core` job is `skipped` on every one of the newest hundred runs,
so in the measured stretch the count admitted nothing,
and the arithmetic starts from the empty history only the first hours of a day have.

Two event paths skip the count altogether,
and the same step says so:
a `workflow_dispatch` is admitted with `allowed=true`,
and a `pull_request` is admitted with "push budget not consumed".
So the door is closed on pushes only,
and every open pull request runs the checks regardless of the window.
The first gate read counted five outside pull requests in 47 seconds on 2026-11-01;
that count was not re-measured here.

The concurrency group is the other half.
The workflow's own group is `advisory-core-${{ github.ref }}` with `cancel-in-progress: false` (`.github/workflows/advisory-core.yml:12` and `.github/workflows/advisory-core.yml:13`),
and GitHub's page on concurrency says that "there can be at most one running job or workflow in a concurrency group at any time",
that a newly queued one is `pending`,
and that under the default `queue: single` "any existing pending job or workflow in the same concurrency group will be canceled and the new queued job or workflow will take its place" ([the concurrency page][concurrency page],
read 2026-11-28).
The commit that wrote the gate says what it meant:
"Keep cancel-in-progress false so the rate gate,
not concurrency,
decides admission;
pending runs still coalesce" (`e4a40ea3c1`,
message read whole).

`advisory-core.yml` is not the only workflow here that runs on a push to `main` with `cancel-in-progress: false`:
`scorecard.yml` runs on `push` to `main` as well,
keeps `cancel-in-progress: false` on the job-level group `scorecard-rate-limit`,
and counts analysis checks that actually ran rather than arrivals.
It is the live precedent for counting executions,
and the count it does is a GraphQL query per 100 runs,
with a cursor and a 32-page bound (`.github/workflows/scorecard.yml`,
the `rate-limit` job).

## What the advisory profile does on a runner, measured

Five `workflow_dispatch` runs of the workflow have executed its `core` job,
and every one of them is red.
The three older ones are red for the profile's state as it was then,
and the two of 2026-11-29 for the state `main` has now.

- run `45531170934`,
  2026-11-25T02:11:46Z to 02:19:42Z,
  476 seconds,
  `failure`;
- run `45529509832`,
  2026-11-25T01:57:50Z to 02:07:07Z,
  557 seconds,
  `failure`;
- run `40864046534`,
  2026-10-29T11:16:08Z to 11:22:49Z,
  401 seconds,
  `failure`.
  This one ran an earlier workflow:
  its steps are `Rust catalog drift` and `Rust lockfile trust verification`,
  not today's five drift steps and tool install,
  and its unit step failed after 6 seconds where today's takes 22 and 23.
  Its log has expired (`gh run view 40864046534 --log` answers HTTP 410,
  tried 2026-11-29),
  so its step list is read from its run record alone.
  It is the only source of the 401-second column of the arithmetic,
  and that column therefore prices a different profile.
- run `46257259129`,
  2026-11-29T11:26:35Z,
  `failure`;
- run `46258168787`,
  2026-11-29T11:37:32Z,
  `failure`.

So the job ran,
in the older three,
in 6 minutes 41 seconds to 9 minutes 17 seconds,
and in the two of 2026-11-29 in 8 minutes 10 seconds and 8 minutes 30 seconds
(11:26:46Z to 11:34:56Z,
and 11:37:40Z to 11:46:10Z,
read from the step records).
Every one of those is a red run that stopped early,
not a green run's length.
The `Summary` and `Enforce advisory result` steps then fail the run for any failed step.

The unit step stopped at its first failing task until 2026-11-29,
so a red run's verdict covered only the tasks before the one that failed,
and the five behind a red one were not reported at all.
The merge `ff7a6f6df7`,
2026-11-29T20:08:02-05:00,
changes that:
both fast-subset steps now run every task in one loop,
name each failure in the step summary,
and exit 1 once all have run
(`.github/workflows/advisory-core.yml:255`,
and the record of why GitHub's implicit `bash -e` stopped at the first
failure is `doc/troubleshooting/github-actions-implicit-bash-stops-at-the-first-failure.md`).

What that changes here:
the cause that hid the two `nextest` suites is gone,
and the run that shows it is dispatch `46328522201`,
2026-11-30T00:22:37Z,
at head `35f5f3fec5`,
whose `Unit fast subset` step started all six tasks:

- `logger/core`,
  `upstream-fork/p-map` and `toml-edit/core` passed,
  in 7,
  4 and 8 seconds;
- `container-limit/core` failed after 8 seconds,
  on the ledger,
  because `package/firewall/ivpn-ipv6-rule-repair/mise.toml` names `podman` and the ledger does not list it;
- `forbidden-strings/cli:test` passed,
  `Summary [ 88.915s] 393 tests run: 393 passed (1 slow), 0 skipped`,
  which is the first `nextest` suite a runner has been shown to pass;
- `linter/monochromatic-lint:test` failed on one test of its own,
  `run_directive_tests::semantic_findings_follow_the_same_directive_rules`.

Its step's last line is `2 of the fast subset's tasks failed: //package/container-limit/core:test:unit
//package/linter/monochromatic-lint:test`,
and its five drift steps concluded `success` in the step records.
One thing in that run is not that change's:
`pnpr config drift` failed,
`PnprConfigDriftError: pnpr config drift: package/config/pnpr/config.yaml is not what the generator renders from the
current workspace`,
with `Packages the file lacks (1): @monochromatic-dev/firewall-ivpn-ipv6-rule-repair`.
That is measured on `main` at this revision too,
by running the same task here at 2026-11-30T01:39-05:00:
it exits 1 with `Packages the file lacks (1): @monochromatic-dev/firewall-ivpn-ipv6-rule-repair`
and `expected "# Published package count: 180", found "# Published package count: 179"`
(`package/config/pnpr/config.yaml:3`).

The runs of 2026-11-25 and 2026-11-29 in this file are stated as they ran,
with the step they had;
what a run costs and what it reports from 2026-11-29T20:08-05:00 on is the shape above.

### What the 2026-11-29 runs measured

Both runs installed every tool the profile needs,
and neither stopped on a missing program:

- run `46257259129`,
  2026-11-29T11:26:35Z,
  concluded `failure`.
  Its `Install the repository tools` step took 4 seconds and installed all five tools:
  it is one line
  (`tools: file-enforcer mpm-shadow cargo-shadow monochromatic-lint nextest`).
  Its five drift steps,
  `Committed file drift`,
  `Toolchain lock drift`,
  `Local file drift`,
  `pnpr config drift` and `Rust lockfile frozen install`,
  all concluded `success`.
  Its `Build fast subset` step passed in 360 seconds,
  all five builds including `//package/linter/monochromatic-lint:build`,
  and the two long ones are `forbidden-strings/cli` at 123 seconds and the linter's at 236.
  Its `Static changed paths` step found no changed static file and ran in 1 second,
  because that commit changed none,
  so it says nothing about the linter on a changed file.
  Its `Unit fast subset` step failed in 22 seconds,
  at its fourth task,
  `//package/container-limit/core:test:unit`,
  on the container start-sites ledger:
  two tracked files name a container program and the ledger did not list them.
- run `46258168787`,
  2026-11-29T11:37:32Z,
  concluded `failure`,
  on `UNIT` and on `STATIC` (the `Enforce advisory result` step prints both).
  Its install step took 4 seconds again.
  Its builds took 377 seconds,
  with the same two long ones at 128 and 247 seconds,
  and its unit step 23 seconds,
  failing at the same fourth task.
  Its static step ran the linter,
  which the 2026-11-25 run could not:
  the log holds the linter's own JSON findings
  (`"code":"markdown/semantic-line-breaks"`) instead of `task-run: line 1: monochromatic-lint: command not found`.
  It failed on five errors in two README files,
  with 700 warnings beside them in the files the merge had brought from `main`.
  Two details matter for reading any later static step:
  it ran the step as `advisory-core.yml` had it at that commit,
  and its own command line names three pathspecs,
  `'*.md' '*.mdx' '*.rs'`;
  the linter it ran is `0.5.2-alpha.31`,
  the version the lock names.

The unit step's own order is the six tasks of `.github/workflows/advisory-core.yml`:
`logger/core`,
`upstream-fork/p-map`,
`toml-edit/core`,
`container-limit/core`,
`forbidden-strings/cli` and `linter/monochromatic-lint`.
The first three passed in both runs,
the fourth failed in both,
and the last two never started,
so whether those two suites pass on a runner is still unmeasured.
The install is shown to work;
the suites behind it are not.

### What still keeps the profile red, at this revision

Five things,
and none is a missing tool.
Two were live when the fourth gate read was made and are fixed on `main` now.

- The container start-sites ledger is fixed:
  `2b491736c6`,
  2026-11-29T07:27:19-05:00,
  lists both files the ledger had missed:
  `package/cargo-shadow/cli/src/lean_podman_real_tests.rs`,
  and `package/git-policy/cli/bin/native-fuzz-base-image.ts`
  (in `package/container-limit/core/src/container-start-sites.unit.test.ts:239`,
  and `package/container-limit/core/src/container-start-sites.unit.test.ts:285`),
  and closes issue 6721.
- The five `markdown/semantic-line-breaks` errors are fixed by `634e50c089`,
  2026-11-29T06:56:21-05:00.
  Read at this revision,
  the repository's linter reports no finding of error severity in
  `package/mcp/mvm/README.md` or `package/mvm/cli/README.md`.
- Three reds are left,
  and every one of them is the repository's own state at this revision:
  the container ledger does not list `package/firewall/ivpn-ipv6-rule-repair/mise.toml`,
  which names `podman`,
  and running `//package/container-limit/core:test:unit` here at 2026-11-30T01:38:58-05:00 fails on exactly that file
  and no other;
  `package/config/pnpr/config.yaml` lacks `@monochromatic-dev/firewall-ivpn-ipv6-rule-repair`,
  one of the workspace's 180 published packages,
  where the file's own line says 179;
  and one test of the linter's own suite,
  `run_directive_tests::semantic_findings_follow_the_same_directive_rules`,
  failed in the run at `35f5f3fec5`.
  The last of the three was not reproduced here,
  and only a run of that suite says whether it is still red.
- The `Static changed paths` step's outcome belongs to the push range,
  not to the profile:
  366 of the sample's 399 push ranges change at least one file the step lints
  (measured by `git diff --name-only <before> <after> --` with the step's seven pathspecs,
  over the same 400 arrivals),
  so a push that changes a Markdown,
  Rust,
  workflow or action file can turn a run red on that file's own lint debt.
  The step on `main` lints seven pathspecs,
  not three:
  `.github/workflows/*.yml`,
  `.github/workflows/*.yaml`,
  `.github/actions/**/action.yml` and `.github/actions/**/action.yaml` are added since `1a4f31909e` (`ba801071d4`),
  and the two dispatches of 2026-11-29 ran the three-pathspec step
  (run `46258168787`'s log prints its own command line).
- `main`'s own pushes never reach the profile:
  the newest three push runs at 2026-11-29T19:53-05:00 still read `advisory core=skipped`,
  so nothing on `main` exercises the installs or the profile.

A green run is therefore possible and unshown:
everything that made the two dispatches red is fixed on `main`,
and the two `nextest` suites are the unmeasured remainder.

### What the two installs are, and what the second one is not

`monochromatic-lint` comes from the archive row of `cargo:monochromatic-lint` in `toolchain.lock.json`,
checked against the SHA-256 recorded beside its URL,
the way `mpm-shadow` and `git-policy-cli` are installed.

`nextest` has no archive in its own row:
that row holds a version and nothing else,
`{"request":"cargo:cargo-nextest@latest","version":"0.9.152","route":"cargo-binstall","bins":["cargo-nextest"],"env":{},"options":{},"artifacts":{}}`.
So the step installs the locked `cargo-binstall` from that row's archive and SHA-256
and runs it as
`cargo binstall --no-confirm --disable-strategies compile,quick-install --version 0.9.152 --root <cabinet> cargo-nextest`.
The two disabled strategies keep a missing archive a failure of the step instead of a compile inside the job.
What it does not get is a digest:
the binary is fetched from `github.com` at the locked version with nothing recorded to check it against,
and the install log says so in its own line,
`cargo-binstall:  WARN The package cargo-nextest v0.9.152 (x86_64-unknown-linux-gnu, released 2026-11-13) has been downloaded from github.com`.
Giving that row an archive is a toolchain decision,
not this file's.

The two runs' install step printed,
in the first of them:

```text
/home/runner/work/_temp/tool-eAwg2k/monochromatic-lint.tar.gz: OK
monochromatic-lint 0.5.2-alpha.31
/home/runner/work/_temp/tool-YPefuA/cargo-binstall.tar.gz: OK
cargo-binstall:  INFO resolve: Resolving package: 'cargo-nextest@=0.9.152'
cargo-binstall:  WARN The package cargo-nextest v0.9.152 (x86_64-unknown-linux-gnu, released 2026-11-13) has been downloaded from github.com
cargo-binstall:  INFO This will install the following binaries:
cargo-binstall:  INFO Installing binaries...
...
cargo-binstall:  INFO Done in 915.78815ms
cargo-nextest 0.9.152 (26ebeda79 2026-11-13)
```

with the ellipsis standing where two lines about the binary's own destination are left out.

### What the 2026-11-25 run stopped on, and why that no longer decides anything

The 2026-11-25 dispatch `45531170934` stopped at its fifth task,
on the line `error: no such command: `nextest``,
and its static step could not run the linter at all
(`task-run: line 1: monochromatic-lint: command not found`,
[keeping the repository linter at zero][linter record],
"The CI step cannot run").
Both programs are installed now,
so that log prices neither the profile nor a red's cause.
Its other three reds were the state of that commit:
the committed-file drift found four `Cargo.toml` files the catalog renders differently,
the pnpr config drift five packages missing from `config.yaml`,
and the Rust lockfile gate three stale `Cargo.lock` files.
All five drift steps pass in both 2026-11-29 runs,
so those three are gone too.

The three package unit tasks this proposal's earlier round measured red on this host on 2026-11-28
(`logger/core`,
`toml-edit/core` and `container-limit/core`) are the host's record and not a runner's:
three of the four tasks the runner completed passed there in both 2026-11-29 runs,
and the fourth failed on the ledger,
which is fixed on `main`.
Whether the host's reds were fixed since,
or differ by machine,
was not measured here.

A run now costs 8 minutes 10 seconds to 8 minutes 30 seconds of wall clock for the core job.
The installs take 4 seconds of it in both,
and the builds 6 minutes to 6 minutes 17 seconds.
GitHub bills none of it:
the repository is public,
and the timing endpoint reports 0 milliseconds for every job of both runs
(`gh api repos/Aquaticats/Monochromatic/actions/runs/<id>/timing`,
read 2026-11-29).
The figure that matters for a decision is therefore the wall clock a queue waits through,
not a spend.

## What a hosted runner is, and is not

Read from GitHub's pages on 2026-11-28,
and from this repository's own settings.

### The machine a job gets

- "Use of the standard GitHub-hosted runners is free and unlimited on public repositories",
  and the row for Linux,
  x64 gives 4 processors,
  16 GB of memory and 14 GB of SSD for `ubuntu-latest`,
  `ubuntu-24.04`,
  `ubuntu-22.04` and `ubuntu-26.04` ([the hosted runners reference][runners reference],
  "Standard GitHub-hosted runners for public repositories").
- "Standard GitHub-hosted runner | Free | 20 | 5 | Not applicable",
  in the row for job concurrency ([the limits page][limits page],
  "Job concurrency limits for GitHub-hosted runners"):
  twenty concurrent jobs for this repository's plan,
  which is the owner organisation's free plan,
  read with `gh api`.
- "Each job in a workflow can run for up to 6 hours of execution time",
  the same page.
- "The software tools included in our GitHub-owned images are updated weekly" ([the concepts page][concepts page],
  "Preinstalled software for GitHub-owned images"),
  and "The `-latest` runner images are the latest stable images that GitHub provides,
  and might not be the most recent version of the operating system available from the operating system vendor" (the runners reference).
- A Linux job may land on AWS or Azure:
  "These jobs can run on either Amazon Web Services (AWS) or Microsoft Azure" and "Jobs are automatically scheduled across available cloud providers" (the concepts page,
  "Cloud hosts used by GitHub-hosted runners"),
  which is why the trial runs landed in four regions on three processor models.
- The 45-minute sentence is about GitHub Actions services being unavailable:
  "if the workflow run has been successfully queued,
  but has not been processed by a GitHub-hosted runner within 45 minutes,
  then the queued workflow run is discarded" (the concepts page,
  "Workflow continuity").
  Whether it also drops a run waiting for a free slot under load is not stated on that page,
  and nothing here rests on it.
- A larger runner is not free here:
  "Larger runners are available for organizations and enterprises on GitHub Team and GitHub Enterprise Cloud plans" (the runners reference),
  and this owner is on the free plan.

### Nested guests, in GitHub's own words

- "GitHub-hosted Linux runners support hardware acceleration for Android SDK tools" (the runners reference,
  "Supported runners and hardware resources").
- "While nested virtualization is technically possible while using runners,
  it is not officially supported.
  Any use of nested VMs is experimental and done at your own risk,
  we offer no guarantees regarding stability,
  performance,
  or compatibility" (the concepts page,
  "Preinstalled software for GitHub-owned images").

What no page promises is the permission on `/dev/kvm`,
the ACL grant this repository's October record needed,
or a general-purpose nested VM.

### This repository's settings that bound any new workflow

Read with `gh api` at 2026-11-28T07:51-05:00:

- the repository is public,
  belongs to an organisation,
  and has 6 forks;
- `allowed_actions: selected` with `sha_pinning_required: true` and the patterns `docker/*`,
  `jdx/*`,
  `actions/*`,
  `changesets/*` plus verified creators;
- the default workflow token permission is `read`,
  and `can_approve_pull_request_reviews` is false;
- 11 repository secret names,
  no value read;
- one active ruleset,
  `Copilot review`,
  on all branches,
  with an empty bypass list.

A workflow triggered from a fork gets no repository secret:
"With the exception of `GITHUB_TOKEN`,
secrets are not passed to the runner when a workflow is triggered from a forked repository.
The `GITHUB_TOKEN` has read-only permissions in pull requests from forked repositories" ([the events reference][events reference],
"Workflows in forked repositories").
So a new workflow here pins its actions by full SHA from that allow-list,
takes the read-only token unless a job asks for more,
and runs fork code with no secret in reach.

### What a required check on `main` would do

Read today,
this is the state of `main`'s protection (`gh api repos/Aquaticats/Monochromatic/branches/main/protection`):

```text
required_signatures.enabled: true
enforce_admins.enabled: false
required_status_checks.strict: true
required_status_checks.contexts: []
required_status_checks.checks: []
```

and of the pushes that land work:

- all 400 of the newest `advisory-core` runs,
  which are pushes to `main`,
  were triggered by `Aquaticat`,
  whose permission on the repository is `admin` (`gh api .../actions/workflows/advisory-core.yml/runs`,
  read 2026-11-28T08:04-05:00,
  and `gh api .../collaborators/Aquaticat/permission`);
- 98 of the newest 100 commits on `main` were committed by `Aquaticat`
  and two by `web-flow`,
  GitHub's own web-interface committer
  (`gh api repos/.../commits?sha=main&per_page=100`,
  read at 2026-11-28T08:2x-05:00;
  a read of the same window hours before had 99 and 1,
  which is the window moving);
  the two are the release bumps of 2026-11-28T12:15:25Z and 13:15:10Z,
  both `github-actions[bot]` commits that landed on protected `main`,
  so today's protection does not stop a bump from landing;
- the repository has no deploy keys,
  so the workflow run's actor is the pushing account (the events reference:
  a deploy-key push would show the repository admin who verified the key).

GitHub's own rule for what that means:
"By default,
the restrictions of a branch protection rule don't apply to people with admin permissions to the repository or custom roles with the 'bypass branch protections' permission" ([protected branches][protected branches],
"Do not allow bypassing the above settings").
So a required status check on `main` would not hold the owner's own pushes,
unless the owner also turns on the setting that page names,
"Do not allow bypassing the above settings",
which this repository does not have on.

What it would stop is the release's bump,
and by GitHub's own pages a stopped push is refused,
not made to wait:

- "Required status checks must have a successful,
  skipped,
  or neutral status before collaborators can make changes to a protected branch",
  and "After all required status checks pass,
  any commits must either be pushed to another branch and then merged or pushed directly to the protected branch" (protected branches,
  "Require status checks before merging");
- the page's own example of a refused protected-branch update,
  for a review requirement,
  is an error:
  `remote: error: GH006: Protected branch update failed for refs/heads/main.`
- the bump is an API commit by `github-actions[bot]` under `GITHUB_TOKEN` ([releases run in CI][releases record],
  "Why the push is an API commit"),
  and "if a workflow run pushes code using the repository's `GITHUB_TOKEN`,
  a new workflow will not run even when the repository contains a workflow configured to run when push events occur" ([triggering a workflow][triggering page],
  "Triggering a workflow from a workflow");
- the release record says the same of its own consequences:
  "The push of the bump starts no workflow,
  so the checks that run on `push` to `main` ...
  skip that commit" (releases run in CI,
  "Consequences").

So:
a required check would arrive at the bump commit with a check that no run can produce,
and the push would be refused.
That last step is **inferred** from those three pages and two records;
no push was made to test it,
and the release record itself says of its own reading,
"Rulesets and branch protection were read,
not exercised".
Whether the `github-actions` app could be added to a bypass list is not checked;
the protected-branches page says only that bypass lists need an organisation-owned repository,
which this is.

## What the checks need, measured

### The wrapper's three TypeScript checks

Measured in the placement record for issue 6584,
at `1c8acd5bfb` on 2026-11-27,
each in its own capped scope on this host ([where the TypeScript checks run][placement record],
"What was measured"):

- `lint:types` exited 0 in 2,810 ms and 2,639 ms,
  peaks of 452.9 MB and 447.1 MB;
- `lint:oxlint` exited 1 in 12,791 ms,
  a peak of 987.1 MB,
  printing `Found 1856 warnings and 850 errors.` and `Finished in 10.0s on 242 files with 491 rules using 4 threads.`;
- `test:unit` exited 1 in 22,166 ms,
  a peak of 4,541.9 MB,
  with two test files failing.

Those are that record's figures and its date,
not this round's.
For a hosted step they bound the memory such a step needs:
4.5 GB at `1c8acd5bfb`,
and 1.8 GB once issue 6580's fix is in the tree,
which the same record gives at `64e3eb1a55` ("What this does not settle",
question 5).

### The three package unit tasks, and the wrapper's placement record

This proposal's earlier round ran three package unit tasks in capped scopes on a clean worktree at
`origin/main` on 2026-11-28,
one run each:
`//package/logger/core:test:unit`,
`//package/toml-edit/core:test:unit` and `//package/container-limit/core:test:unit`.
All three exited 1 on this host,
naming the failing files,
and the second gate read reproduced that.
Those are this host's figures of that day and not a runner's:
on a runner,
three of the fast subset's tasks passed in both 2026-11-29 runs,
and the fourth's red was the container ledger,
which `2b491736c6` fixed.
The ledger's own history is the lesson the placement record draws:
it is the shape of issue 6588,
closed on 2026-11-27 for one missing entry,
and missing another by 2026-11-29,
because nothing on this project's loop runs these tests after a merge.

## The container gate: what it runs, what it needs, what a runner must still answer

### What it runs, read from its source

The gate is `mise run //package/git-policy/cli:native:test:container` (`package/git-policy/cli/mise.toml`),
whose first step is `cargo-shadow lean records target/verification`,
and whose second is `node bin/test-native-container.ts`.

- The image build is awaited and runs with `--network=none --http-proxy=false --pull=never`,
  so the base image must already be pulled;
  `native-test-base.ts` pulls `docker.io/cachyos/cachyos-v4:latest` on every run and,
  when that pull returns an image it does not already hold,
  "builds a new derived base with network" (`package/git-policy/cli/bin/native-test-base.ts`,
  its header).
  A fresh runner is that case on its first run,
  and every layer is cold.
- The suite and Clippy then start together and the gate waits for both.
- Containers run as `user: '1000:1000'`,
  against the runner user of 1001.
- The bounds are in `native-gate-container-limits.ts`:
  `gateContainerCpus = 4`,
  which is also the test-thread and compile-job count,
  `gateBuildMemory = '8g'` against a measured compile peak of 5,363.4 MiB,
  `gateClippyMemory = '8g'` against Clippy peaks up to 5,278.7 MiB,
  `gateSuiteMemory = '4g'` against a suite peak of 1,486.0 MiB,
  and 256 processes per test thread,
  so 1,024 at four.
- The containers get the host's `/usr/share/containers/seccomp.json`,
  with `listmount` and `statmount` added to the rule that names `mount`.
- The gate runs as its own capped systemd user unit (`native:gate`),
  and `native:gate:main-tip` detaches a worktree at `main`'s tip and gates there.

The peaks are measured on this host,
on this kernel.
They bound the two phases,
not the gate's total:
build alone is about 5.2 GiB,
and Clippy beside the suite is 5,278.7 + 1,486.0 = 6,764.7 MiB,
about 6.6 GiB.
The four first-trial runs measured `MemAvailable` of 15,159,
15,170,
15,104 and 14,922 MiB at job start,
and the gate's own trial run 14,888 MiB,
so 6,764.7 MiB of container peak fits a 16 GB runner with 7.9 GiB to spare at the lowest figure,
provided nothing else in the job holds that much,
which is not measured:
the image build's own peak is the one phase no reader watched.

### How long it takes on this host, and why that is a spread

Two gates are read whole,
and they are the newest of each kind.

The newest gate on this machine,
on `cdda34f89f`,
created 2026-11-29T18:42:59-05:00 and last written 19:04:55-05:00,
printed in its own log:

```text
    Starting 12983 tests across 4 binaries (53 tests skipped)
     Summary [ 962.428s] 12983 tests run: 12983 passed (7 slow), 53 skipped
Clippy passed beside the test run.
gate-exit-status=0
```

Its suite is 962.4 seconds,
16.0 minutes,
at four test threads,
the gate around it is longer,
and the whole log spans 21 minutes 56 seconds from its first line to its last.

The gate before it,
on `9d32bf07f7`,
created 2026-11-29T17:30:54-05:00 and last written 17:51:53-05:00,
printed `Summary [ 908.153s] 12983 tests run: 12982 passed (6 slow), 1 failed, 53 skipped`
and `gate-exit-status=1`,
on the forced act's pin control,
whose fix is `cdda34f89f` and whose record is
`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`.
That red is why the green above matters:
the difference between the two gates is one test.

The gate's whole length is not one number,
and this file does not pretend it is:

- every gate log of the wrapper on this machine whose run reached the suite's summary was measured,
  from file creation to last write,
  on 2026-11-29:
  there are twenty of them,
  they span 18.7 to 38.6 minutes,
  and the median is 22.9;
  fourteen of the twenty end `gate-exit-status=0` and six `gate-exit-status=1`;
  the method is an upper bound on each unit's length because a log carries no timestamps,
  and it matches the two recorded start-to-stop figures within 12 s and 4 s,
  on the two gates it can be compared with;
- the suites among those twenty run from 883.5 to 1,573.7 seconds;
- two gates of 2026-11-27 took 20 minutes 36 seconds and 21 minutes 43 seconds from unit start to stop,
  of which the suite was 889 s and 1,259 s (the placement record,
  "For scale",
  reading `doc/planning/git-policy-cli-cachyos-test-containers.md`);
- the same placement record says a gate costs "20 minutes to 50 minutes of wall time plus its queue".

That spread is this host's,
under its own load:
gates of one binary on different commits differ by twenty minutes.

A runner's length is unmeasured,
and one run would be one sample of it.
Three things about a runner are outside that spread:
the cold derived-base build with network on its first run,
which since `510a50cfbd` downloads through a program of the repository's own;
the runner's four vCPUs carrying the image build,
podman and every shell step,
where this host's containers get four CPUs of their own;
and the fact that the runner compiled 280 crates from cold in the trial's step
(`Compiling ` occurs 280 times in the trial's log),
which this host does not do at all when its shared build directory is warm.

### The gate's disk

Measured at 2026-11-29T20:07:21-05:00 with `podman images --format '{{.Repository}}:{{.Tag}} {{.Size}}'`,
whose 88 rows hold no digest-only duplicates:
the gate images named for a wrapper commit are 4.32 to 4.35 GB each,
the derived bases 2.22 to 2.27 GB,
and the pulled CachyOS base 1.24 GB.
The trial's own after-gate listing on the runner was 1.22 GB,
2.21 GB and 4.33 GB,
7.76 GB together.
A standard runner's SSD is 14 GB by the reference table,
and the trial measured `145G` with `87G` available,
so the numbers in the table and in the log are not the same figure,
and no record shows the gate's full disk footprint on a runner.
`ide-release.yml` already copies a free-disk step for its own containers,
and a hosted gate would copy it.

### The one refusal the repository has already recorded

The gate's containers are started with a block-layer weight:
`diskWeightArguments()` returns `['--blkio-weight=10', '--cgroup-conf=io.weight=10']`,
and returns nothing when `CONTAINER_LIMIT_DISK_WEIGHT` is `off` (`package/container-limit/core/src/index.ts`).
Measured today,
by importing the gate's own module (`package/git-policy/cli/bin/container-limits.ts`) and printing its answer:

```text
CONTAINER_LIMIT_DISK_WEIGHT unset: ["--memory=4g","--cpus=4","--pids-limit=1024","--blkio-weight=10","--cgroup-conf=io.weight=10"]
CONTAINER_LIMIT_DISK_WEIGHT=off:  ["--memory=4g","--cpus=4","--pids-limit=1024"]
```

The refusal itself is the repository's own,
recorded in `ide-release.yml`:

```yaml
# .github/workflows/ide-release.yml:215 to :220, an excerpt: the file's own line breaks are kept, and the
#   comment's first sentence, about the three probe containers' process limit, is the head of line 215 and is not
#   repeated here.
# There is no disk weight in this job: hosted runners do not delegate
# the cgroup io controller, and run 42447009237 of music-player-release.yml (2026-11-08), on the same runner images, failed with
# `crun: opening file 'io.weight' for writing: No such file or directory`. CONTAINER_LIMIT_DISK_WEIGHT=off tells
# package/container-limit/core (read by package/ide/app/bin/container-bounds.ts and the task bodies) to leave the weight out.
CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024'
CONTAINER_LIMIT_DISK_WEIGHT: 'off'
# the excerpt ends at line 220
```

GitHub's documentation does not mention `io.weight` at all:
a search of `docs.github.com` on 2026-11-28 returned no result,
so the evidence is that one failed run,
on the images of 2026-11-08,
not on the image a gate would use today.
The switch makes the gate work either way;
what is unproven is the weight itself,
not the gate.

### What a gate on a runner must still answer

The trial run of 2026-11-28 answered all of the following on a fresh runner,
and "The trial run of 2026-11-28" records each answer with the line it printed:

- the `docker.io` pull of the CachyOS base image,
  at `cachyos-v4` on one machine and `cachyos-v3` on another,
  and its anonymous pull is counted per address,
  whose limit no record here reads;
- the `pacman` transaction with network access,
  which the derived base image's build ran in 19 seconds on each of the two full runs;
- `cargo-shadow lean records target/verification` inside the worktree;
- the cgroup read at `/sys/fs/cgroup/.../libpod-<id>.scope` on a runner whose user manager differs,
  which the peaks reader made for both containers;
- container user `1000:1000` against the runner's user 1001 and its `/home/runner` workspace;
- the host seccomp profile edit,
  derived from `/usr/share/containers/seccomp.json` with no write to it;
- the runner's kernel version,
  `7.0.0-1020-azure`,
  against this host's `7.3.5-2-cachyos`,
  and the runner's podman 5.7.0 against this host's 6.2.1;
- which CPU level the base image resolves to there,
  because `-v4` needs AVX-512 and `-v3` AVX2,
  and a machine with AVX-512 got `x86-64-v4 (supported, searched)` while one without it got `cachyos-v3`;
- the gate's disk footprint,
  7.76 GB and 7.81 GB of images on the two full runs.

What those runs did not settle is listed under "What one run does not show" in that subsection.

## The trial of the container gate

This is the session's own step,
not a question for the owner.
The project's rule is that a session acts and reports on local work and on current-repository GitHub mutations,
and a workflow file on a branch of this repository is one of those;
the first trial was made that way.
What the owner is asked is what to do with the result.

The mechanism has one constraint that the previous revision got wrong:
a `workflow_dispatch`-only file on a trial branch cannot start.
"This event will only trigger a workflow run if the workflow file exists on the default branch",
and "Once a workflow has run at least once,
you can dispatch it against any branch or tag via the GitHub API or GitHub CLI" ([the events reference][events reference],
`workflow_dispatch`).
This repository's own release record says the same of its own workflow:
"It cannot be dispatched before it is on the default branch" (releases run in CI,
"Limits").
So a trial that must not land on `main` is started by a push to its own branch,
which is what the first trial did:
its four runs are `push` events on the trial branch.

A hosted gate dispatched afterwards needs its own file on `main`,
because a dispatch of a file that exists only on a branch cannot start
(the same page;
releases run in CI,
"Limits").
The trial's own push also starts every other workflow of this repository whose filters match that branch,
which the first trial's record did not check and this round's did:
a parse of every `.github/workflows/*.yml` finds every `push` trigger filtered to `main`,
so a push to the trial branch started nothing but the trial's own workflow.

The trial the decision-2 options rest on:

- one workflow file on a branch,
  triggered by a push to that branch alone,
  adding no required check,
  no schedule and no push trigger for `main`;
- the gate's own task,
  with `CONTAINER_LIMIT_DISK_WEIGHT=off`,
  the free-disk step copied from `ide-release.yml`,
  and steps printing `uname --kernel-release`,
  `podman info`,
  `df --human-readable /` before and after,
  and both containers' `memory.peak`;
- read once,
  against the figures in this file,
  and recorded before any option of decision 2 is chosen.

### The trial run of 2026-11-28

The trial took six pushes,
and the sixth is the run this trial is read from:
`46198745678`,
2026-11-28T22:51:41Z,
a `push` to `trial/hosted-runner-container-gate-2026-11-28`,
ending on the gate's own last line,
`gate-exit-status=1`,
with one failing test.
Each of the five before it stopped on something the job lacked,
and each stop is the workflow file's and not the gate's:

- `46194765184`,
  2026-11-28T22:04:16Z,
  commit `55acf10414`:
  the job asked `task-run` for the gate's task,
  and `task-run` reads `task.ts` files,
  which the wrapper's package does not have.
  It stopped in five seconds with `task-cli: missing task file:` and the absolute path of
  `package/git-policy/cli/task.ts` after it.
  The gate's own unit runs the task with `mise`,
  so the job installs mise.
- `46195110340`,
  2026-11-28T22:08:15Z,
  commit `f46985e99a`:
  the gate reached its sidecar lock check and refused,
  because the job had fetched only the wrapper's locked crates while the fuzz sidecar's lock names `libfuzzer-sys`,
  which was not in the registry cache:
  `cli.fuzz: its Cargo.lock no longer agrees with cli/Cargo.lock`.
- `46195363977`,
  2026-11-28T22:11:08Z,
  commit `0f63dd6b33`:
  the gate's own pull refused,
  `Pulling docker.io/cachyos/cachyos-v4:latest failed (status 125) and the host holds no copy. Error: unknown flag: --policy`,
  because that job ran on `ubuntu-24.04`,
  whose podman is 4.9.3 and has no `--policy` on `pull`.
- `46195788134`,
  2026-11-28T22:16:06Z,
  commit `14c40329ea`:
  with the image pulled by the job,
  the gate's pull failed with its documented warning and the gate went on to build the derived base,
  where buildah read the Containerfile's `RUN <<'PY'` heredoc as a step with no body and then `Build error: Unknown instruction: "IMPORT"`.
  Same image,
  same reason:
  podman 4.9.3.
- `46196169797`,
  2026-11-28T22:20:38Z,
  commit `23c0ebadcd`:
  on `ubuntu-latest`,
  whose podman is 5.7.0,
  the gate ran to its summary and then the step ended with `Process completed with exit code 1` and no verdict line at all,
  because GitHub runs a `shell: bash` step as `bash -e` and the failing pipeline ended the script before it read the gate's status.
- `46198745678`,
  2026-11-28T22:51:41Z,
  commit `7d1edff8e9`:
  the run read here.

Two of the six,
`46196169797` and `46198745678`,
ran the whole gate:
the derived base image,
the test image,
the suite and Clippy.
The four before them never started a container.

#### What the runner was

Run `46198745678`'s own prints,
from its steps "Print the runner before the gate" and "Print the runner after the gate":

- image `ubuntu-26.04`,
  kernel release `7.0.0-1020-azure`;
- processor `AMD EPYC 7763 64-Core Processor`,
  four CPUs,
  `VT-x`,
  no AVX-512 among the CPU flags,
  and the loader's report `x86-64-v4` with no `(supported, searched)` beside `x86-64-v3 (supported, searched)`,
  so the repository's resolver chose `docker.io/cachyos/cachyos-v3:latest`;
- podman 5.7.0,
  buildah 1.42.1,
  `cgroupManager: systemd`,
  `cgroupControllers` of `cpu`,
  `memory` and `pids` with no `io`,
  and `seccompEnabled: true` at `/usr/share/containers/seccomp.json`;
- `MemTotal` 15,983 MiB,
  `MemAvailable` 14,888 MiB,
  and 3,071 MiB of swap with none of it used;
- free disk on `/`:
  145G of size and 86G available (41 percent used) before the free-disk step,
  105G available (28 percent) after it,
  and 97G available (34 percent) after the gate;
- the images after the gate:
  `cachyos/cachyos-v3` 1.22 GB,
  the derived base 2.21 GB and the test image 4.33 GB,
  7.76 GB together.

The run before it,
`46196169797`,
landed on a different machine and a different CPU level:
`Intel(R) Xeon(R) Platinum 8370C`,
with AVX-512,
the loader reporting `x86-64-v4 (supported, searched)`,
`cachyos-v4` (1.24 GB),
a derived base of 2.23 GB,
a test image of 4.34 GB and `MemAvailable` 14,892 MiB,
with the same kernel release and the same podman.
So the runner's processor is not one model,
and the resolver took the level each machine could run.

#### Each step, from the run's own timestamps

Run `46198745678`,
step start to step end as GitHub recorded them:

- Set up job,
  2026-11-28T22:51:44Z to 22:51:45Z,
  one second;
- Checkout,
  22:51:45Z to 22:52:12Z,
  27 seconds;
- Print the runner before the gate,
  22:52:12Z to 22:52:24Z,
  12 seconds;
- Free disk space on the runner,
  22:52:24Z to 22:54:06Z,
  102 seconds;
- Set up node,
  pnpm and the task CLI,
  22:54:06Z to 22:54:18Z,
  12 seconds;
- Install the repository tools,
  Install mise and Resolve the pinned Rust toolchain,
  each under two seconds;
- Install the pinned Rust toolchain,
  22:54:19Z to 22:54:29Z,
  10 seconds;
- Fetch the locked crates,
  22:54:29Z to 22:54:32Z,
  three seconds;
- Pull the CachyOS base image at this CPU's level,
  22:54:32Z to 22:54:47Z,
  15 seconds;
- Run the gate,
  22:54:47Z to 23:22:12Z,
  27 minutes 25 seconds;
- Print the runner after the gate,
  23:22:12Z to 23:22:14Z,
  two seconds.

Inside the gate's own log,
from its own timestamps:
`cargo-shadow lean records target/verification` at 22:54:49Z,
the derived base image's `COMMIT` at 22:55:08Z,
the test image's `COMMIT` at 23:02:20Z,
the suite's first test at 23:02:29Z,
nextest's summary at 23:22:04Z and the verdict line at 23:22:12Z.
The Clippy container's cgroup took its last sample at 23:08:43Z,
so Clippy ran about six minutes beside the suite.

#### The gate's own lines

```text
# run 46198745678, the step "Run the gate", from its own log
    Starting 12787 tests across 4 binaries (52 tests skipped)
     Summary [1174.720s] 12787 tests run: 12786 passed (9 slow), 1 failed, 52 skipped
gate-exit-status=1
```

The `gate-exit-status=` value is the gate task's own exit status,
which the file writes the way `package/git-policy/cli/bin/native-gate-unit.ts` writes it.
It is `1` and not the `2` of the example under decision 2 option 2,
because the number is whatever the failing step returns and a red suite returns `1`.

#### Both containers' `memory.peak`

`bin/native-gate-container-peaks.ts` followed the gate's log,
read each container's own `libpod-*.scope` every 500 ms,
and printed its own last line,
`3079 samples of suite, clippy written to /home/runner/work/_temp/container-gate-peaks.jsonl; every container ended`.
The file those samples went to held 3,081 lines,
and the next step grouped 741 Clippy records and 2,340 suite ones
(3,081 together),
so two of the file's lines are not samples:
the reader's `end` records for the two containers.
The step "Print the runner after the gate" read their maxima:

```text
# run 46198745678, the step "Print the runner after the gate"
clippy container: memory.peak 5610471424 bytes, memory.max 8589934592 bytes, oom_kill 0, 741 samples
suite container: memory.peak 1145188352 bytes, memory.max 4294967296 bytes, oom_kill 0, 2340 samples
```

So the suite's container peaked at 1,092.1 MiB of its 4,096 MiB bound and Clippy's at 5,350.6 MiB of its 8,192 MiB bound,
and neither bound killed anything.
Both scopes were read at `/sys/fs/cgroup/user.slice/user-1001.slice/user@1001.service/user.slice/libpod-<id>.scope`,
which is the path `bin/native-gate-container-cgroup-memory.ts` builds,
on a runner whose user manager is the runner image's own.

#### Every failure, by name

Run `46198745678` failed one test,
and its log holds the assertion and the reason:

```text
# run 46198745678, the step "Run the gate"
    thread 'landing::service_object_questions_left_to_git::tests::a_request_too_large_for_one_command_line_reaches_git' (53867) panicked at src/native/landing/service_object_questions_left_to_git_tests.rs:307:5:
    assertion `left == right` failed: a request this large still reaches Git
      left: None
     right: Some(true)
```

That log's own warning line names what happened to the Git step the test waits for:
the step `ran for 120 seconds, the longest the wrapper lets one step run, and was ended`,
so the landing had no answer to give.

Run `46196169797` failed the same test at 120.232 s and one more,
`merge_isolation::a_clean_index_conflict_is_native_gits` (0.676 s),
whose log holds a fixture copy that found `maintenance.lock` gone:

```text
# run 46196169797, the step "Run the gate"
    cp: cannot stat '/work/package/git-policy/cli/target/gate-fixtures/process-288179/native-binary-288179-0-merge-clean-index-conflict/wrapped/.git/objects/maintenance.lock': No such file or directory
    thread 'merge_isolation::a_clean_index_conflict_is_native_gits' (288183) panicked at src/native/binary/binary_merge_isolation_tests.rs:155:5:
    the copy of "/work/package/git-policy/cli/target/gate-fixtures/process-288179/native-binary-288179-0-merge-clean-index-conflict/wrapped" failed
```

That test passed in the next run,
so it reads as a raced copy of a fixture that `git maintenance` is writing in,
not a verdict about the wrapper on a runner.
The four stops listed at the start of this subsection are failures of the job,
and each is named there with the line it printed.

#### Beside this machine

Each figure this file already held,
and the run's own beside it:

- kernel release:
  the runner `7.0.0-1020-azure`,
  this host `7.3.5-2-cachyos`;
- podman:
  the runner 5.7.0 on `ubuntu-latest` and 4.9.3 on `ubuntu-24.04`,
  this host 6.2.1;
- processor:
  the runner one of `AMD EPYC 7763` and `Intel Xeon Platinum 8370C`,
  four CPUs each,
  this host an `AMD Ryzen 9 7950X` with 32 threads;
- the CPU level the base image needs:
  the machine with AVX-512 reported `x86-64-v4 (supported, searched)` and ran `cachyos-v4`,
  the machine without it reported `x86-64-v4` alone and ran `cachyos-v3`,
  and this host reports `x86-64-v4 (supported, searched)`;
- `MemAvailable` at job start:
  the runner 14,888 MiB,
  against the four first-trial runs' 15,159,
  15,170,
  15,104 and 14,922 MiB,
  and this host's 22,524 MiB measured at 2026-11-28T17:03:50-05:00 under other sessions' work;
- free disk:
  the runner 105G available after its free-disk step and 97G after the gate,
  this host 1.6T available on a 1.7T pool;
- the gate's images:
  the runner 7.76 GB from three images,
  this host's gate images of 4.32 to 4.35 GB,
  derived bases of 2.22 to 2.27 GB and the pulled base of 1.24 GB,
  measured at 2026-11-29T20:07:21-05:00;
- the suite:
  the runner `Summary [1174.720s] 12787 tests run: 12786 passed (9 slow), 1 failed, 52 skipped`,
  this host `Summary [ 962.428s] 12983 tests run: 12983 passed (7 slow), 53 skipped` at `cdda34f89f`,
  which is the newest crate commit either has run;
- the suite's container peak:
  the runner 1,092.1 MiB,
  this host 1,486.0 MiB,
  both inside the 4,096 MiB bound;
- Clippy's container peak:
  the runner 5,350.6 MiB,
  this host 5,278.7 MiB at the highest of its five gates of 2026-11-27,
  both inside the 8,192 MiB bound;
- the gate's own length:
  the runner 27 minutes 25 seconds,
  this host 20.4 to 41.8 minutes over twelve logs,
  median 26.1,
  with two recorded unit runs of 20 minutes 36 seconds and 21 minutes 43 seconds;
- the image build's memory:
  unmeasured on the runner,
  because the peaks reader watches the suite's container and Clippy's and not the build's,
  against this host's measured compile peak of 5,363.4 MiB.

#### What one run does not show

- Whether the failing test is the runner's or the wrapper's.
  It failed in both runs that reached the suite,
  at 120.2 and 120.3 seconds,
  against a wrapper bound of 120 seconds,
  and it passed in this host's gates;
  nothing here says which side of that bound is wrong.
- Whether a green gate is reachable on a runner.
  Both runs that ran the suite were red,
  one on two tests and one on one.
- The gate's length on a green run:
  both were red and both ended at the suite's summary.
- The image build's own peak memory.
- The disk the containers write beside their images,
  which this run did not press.
- Anything about a second machine at once:
  the two runs that ran the suite went one after the other,
  so the `MemAvailable` figures are one job's on an otherwise idle runner.
- Whether the anonymous pull of the base image meets a Docker Hub limit,
  which a trial of one run per machine cannot reach.
- How the gate behaves when its containers are killed at their bounds,
  which this scenario does not meet.

#### Which other workflows the push started, and what the accident left

A push to `trial/hosted-runner-container-gate-2026-11-28` starts no workflow of `main`:
every `push` trigger in the repository names `branches: ['main']`,
which a parse of every file under `.github/workflows/` with `python3` and `yaml.safe_load` prints file by file.
The six pushes therefore started only the trial's own workflow,
whose runs are the six above.

The trial's first commit reached `main` by accident,
and this file records it because the branch's own record is where a later round looks.
The branch was made in the round's worktree with `git switch --create trial/hosted-runner-container-gate-2026-11-28 origin/main --no-enforce-worktree-branch`,
which set its upstream to `origin/main`,
and this repository's commit service pushes a commit to the branch its branch tracks.
Four workflows of `main` started on it at 2026-11-28T22:04:10Z,
all concluded `success`,
and none of them publishes or writes:
`advisory-core`,
`catalog-specifiers`,
`forbidden-strings` and `Scorecard supply-chain security`.
The coordinating session removed the file from `main` in `9b13b58e21`,
2026-11-28T22:11:40Z.
A branch made this way for a trial is made with `--no-track` instead,
and the check before a commit is that `git rev-parse --abbrev-ref '@{upstream}'` names that same branch.

#### The workflow file, quoted whole

This is the file run `46198745678` ran,
whose `sha256sum` is `4689dfd5d59a08a251a7e72acac24dda5c125e17514bbd2bf6480c10597a7145`.
The trial branch and this file were deleted from GitHub once the run was read,
so the file lives here.

```yaml
# .github/workflows/hosted-runner-container-gate-trial.yml, the whole file
# One trial run of the wrapper's container gate on a GitHub-hosted runner, asked for by
# doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md, "The trial of the container gate".
#
# This file exists on the trial branch `trial/hosted-runner-container-gate-2026-11-28` and nowhere else, starts on a push
# to that branch alone, adds no required check, reads the repository and writes nothing. It is deleted with the branch
# once its run has been read, so the run's record quotes it whole.
name: hosted runner trial of the container gate

on:
  push:
    branches: ['trial/hosted-runner-container-gate-2026-11-28']

# The default token, read-only: no secret, no write, no attestation.
permissions:
  contents: read

concurrency:
  group: hosted-runner-container-gate-trial-${{ github.ref }}
  cancel-in-progress: true

jobs:
  gate:
    name: the wrapper's container gate on a hosted runner
    # The gate needs a podman of 5 or later: its base Containerfile uses a `RUN <<'PY'` heredoc, which the buildah of
    # ubuntu-24.04's podman 4.9.3 reads as a step with no body and then chokes on (run 46195788134: `/bin/sh: line 1:
    # warning: here-document at line 1 delimited by end-of-file` and `Build error: Unknown instruction: "IMPORT"`), and
    # its own pull uses `podman pull --policy=newer`, which 4.9.3 does not know (run 46195363977). The earlier trial of
    # 2026-11-28 measured podman 5.7.0 on this label, so the trial runs where the gate can run at all. The free-disk step
    # below is still the one ide-release.yml's container job carries.
    runs-on: ubuntu-latest
    # This host's gate ran 20 to 42 minutes; a runner adds a cold derived base image build with network, cold layers of
    # the test image, a cold cargo registry and the tool installs above. Each of the gate's two checks stops itself at its
    # own 60-minute bound (bin/native-gate-checks.ts), so four hours bound a step that hangs instead of the six-hour default.
    timeout-minutes: 240
    steps:
    - name: Checkout
      uses: actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd
      with:
        fetch-depth: 1
        persist-credentials: false

    # The gate's own source reads the base image for this host's CPU level out of the loader's report
    # (package/test-harness/core-matrix/src/cachyos-image.ts, which runs `/lib64/ld-linux-x86-64.so.2 --help`), so the same
    # report is printed here, before anything installs.
    - name: Print the runner before the gate
      shell: bash
      run: |
        set -euo pipefail
        uname --kernel-release
        uname --machine
        nproc
        lscpu | grep --extended-regexp 'Architecture|Model name|Virtualization|^CPU\(s\):|^Flags'
        /lib64/ld-linux-x86-64.so.2 --help | grep --extended-regexp 'x86-64-v[234]' || true
        podman --version
        podman info
        podman pull --help | grep --extended-regexp -- '--policy' || echo 'this runner podman pull has no --policy option'
        free --mebi
        df --human-readable /

    # Copied from .github/workflows/ide-release.yml, step "Free disk space on the runner": the preinstalled Android SDK,
    # .NET, GHC and CodeQL bundles are not used by this job, and the gate's images take several GB.
    - name: Free disk space on the runner
      run: |
        set -euo pipefail
        df --human-readable /
        sudo rm -rf /usr/local/lib/android /usr/share/dotnet /opt/ghc /opt/hostedtoolcache/CodeQL
        df --human-readable /

    # From .github/workflows/advisory-core.yml, steps "Set up node, pnpm and the task CLI" and "Install the repository
    # tools": the task CLI and the pinned Node and pnpm, then the prebuilt binaries this repository publishes.
    # `cargo-shadow` is the gate task's first step (`cargo-shadow lean records target/verification`).
    - name: Set up node, pnpm and the task CLI
      uses: ./.github/actions/task-cli-setup

    - name: Install the repository tools
      uses: ./.github/actions/repo-tools-setup
      with:
        tools: cargo-shadow

    # The gate's task is a `mise.toml` task, and `task-run`, the node-native task CLI every other workflow on `main`
    # uses, reads `task.ts` files only: a run that asks it for this task stops at once with `task-cli: missing task file:
    # package/git-policy/cli/task.ts` (run 46194765184, step "Run the gate"). So mise itself is installed here, at the
    # version this round's machine runs, from its own release artifact with the digest of the artifact recorded beside
    # it, because no workflow on `main` installs mise and this repository's actions allow-list is not a trial's to change.
    - name: Install mise, the runner the gate's task needs
      shell: bash
      env:
        MISE_VERSION: v2026.11.14
        MISE_DIGEST: 6fa596291e9758106f761fea4f8e7fac6c3e7ff4714d5c0b9a76e16068db14f6
      run: |
        set -euo pipefail
        url="https://github.com/jdx/mise/releases/download/${MISE_VERSION}/mise-${MISE_VERSION}-linux-x64"
        curl --fail --silent --show-error --location --output "$RUNNER_TEMP/mise" "$url"
        echo "${MISE_DIGEST}  ${RUNNER_TEMP}/mise" | sha256sum --check --strict
        chmod 755 "$RUNNER_TEMP/mise"
        echo "$RUNNER_TEMP" >> "$GITHUB_PATH"
        "$RUNNER_TEMP/mise" --version

    # From .github/workflows/git-policy-cli-fuzz.yml, steps "Resolve the pinned Rust toolchain", "Install the pinned Rust
    # toolchain" and "Fetch the locked crates". The gate starts `cargo vendor --offline` and `cargo metadata --offline`
    # on the host, so every locked crate must be in the registry cache first, and its Clippy step mounts the sysroot of
    # the locked toolchain and refuses when that sysroot holds no Clippy, which the minimal profile alone does not install.
    - name: Resolve the pinned Rust toolchain
      run: jq --raw-output '"RUST_TOOLCHAIN=\(.tools.rust.version)"' toolchain.lock.json >> "$GITHUB_ENV"

    - name: Install the pinned Rust toolchain
      run: |
        rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal --component clippy --no-self-update
        rustup default "$RUST_TOOLCHAIN"

    # The fuzz sidecar's lock is fetched too, not only the wrapper's: before it builds anything the gate compares the
    # sidecar's resolution with the wrapper's (bin/native-sidecar-lock-check.ts), and run 46195110340 stopped there with
    # `cli.fuzz: its Cargo.lock no longer agrees with cli/Cargo.lock` because `cargo` was refused the sidecar's lock with
    # `no matching package named libfuzzer-sys found`, a crate only the sidecar's own lock names. git-policy-cli-fuzz.yml
    # fetches both for the same reason.
    - name: Fetch the locked crates
      run: |
        cargo fetch --locked --manifest-path package/git-policy/cli/Cargo.toml
        cargo fetch --locked --manifest-path package/git-policy/cli.fuzz/Cargo.toml

    # The gate's own base-image pull cannot work on this image: bin/native-test-base.ts pulls with
    # `podman pull --quiet --policy=newer`, and this runner's podman is 4.9.3, whose `pull` has no `--policy` (run
    # 46195363977: `Error: unknown flag: --policy`, status 125, and the host held no copy). The gate tolerates a failed
    # pull whenever the host already holds the image (bin/native-test-base.ts prints `continuing with the copy the host
    # holds, which may not be the registry's latest`), so this job pulls the image first, at the level the repository's
    # own resolver picks for this CPU, and the gate's own log then says what it found. The pull's duration lands in this
    # step, not in the gate's.
    - name: Pull the CachyOS base image at this CPU's level
      shell: bash
      run: |
        set -euo pipefail
        image=$(node package/test-harness/core-matrix/src/bin/cachyos-image.ts --image-name git-policy-cli-native-test-base)
        echo "base image for this CPU: $image"
        podman pull "$image"
        podman images --format '{{.Repository}}:{{.Tag}} {{.Size}}'

    # The gate, as package/git-policy/cli's own gate unit runs it (bin/native-gate-unit.ts, `gateTask` and
    # `gateUnitShellCommand`): `mise run //package/git-policy/cli:native:test:container -- --pids-limit 1024`, the status
    # captured, and the verdict as the line this step ends with. A refused gate must therefore not end the script early:
    # GitHub runs a `shell: bash` step as `bash --noprofile --norc -e -o pipefail {0}`, and run 46196169797 ended at the
    # failing pipeline with no verdict line printed at all, so `set +e` is turned back on below.
    #
    # The reader beside it is bin/native-gate-container-peaks.ts, the reader this package added for the 2026-11-27 suite
    # peak measurement: a `--rm` container's cgroup goes with the container, so both containers' `memory.peak` is read
    # while they run, never after. Its 500 ms interval is not the default 100 ms because the gate is what this run
    # measures and four vCPUs are all it has: `memory.peak` is the kernel's own high-water mark, so a wider interval
    # does not lose the figure, only the moment it was reached.
    - name: Run the gate
      id: gate
      shell: bash
      env:
        # Hosted runners do not delegate the cgroup io controller, so the block-layer weight is left out
        # (ide-release.yml, "The one refusal the repository has already recorded").
        CONTAINER_LIMIT_DISK_WEIGHT: 'off'
      run: |
        set -uo pipefail
        set +e
        gate_log="$RUNNER_TEMP/container-gate.log"
        peaks_file="$RUNNER_TEMP/container-gate-peaks.jsonl"
        node package/git-policy/cli/bin/native-gate-container-peaks.ts \
          --log "$gate_log" --out "$peaks_file" --interval-ms 500 --deadline-seconds 8400 &
        peaks_pid=$!
        mise run //package/git-policy/cli:native:test:container -- --pids-limit 1024 2>&1 | tee "$gate_log"
        gate_status=${PIPESTATUS[0]}
        wait "$peaks_pid"
        echo "peaks reader exit status: $?"
        printf '\ngate-exit-status=%s\n' "$gate_status"
        exit "$gate_status"

    # The trial's own figures, printed after the gate whether it passed or refused: `always()` is what lets a refused gate
    # still hand over what the runner is and what its containers held.
    - name: Print the runner after the gate
      if: always()
      shell: bash
      run: |
        set -uo pipefail
        gate_log="$RUNNER_TEMP/container-gate.log"
        peaks_file="$RUNNER_TEMP/container-gate-peaks.jsonl"
        echo "--- the gate log's own lines: the evidence directory, the summary and the verdict"
        grep --extended-regexp '^Native wrapper verification evidence|^Summary \[|^Clippy |gate-exit-status=' "$gate_log" || true
        echo "--- both containers, memory.peak from the kernel's own accounting while they ran"
        if [ -s "$peaks_file" ]; then
          wc --lines "$peaks_file"
          jq --slurp --raw-output 'group_by(.role)[]
            | (.[0].role) as $role
            | (map(.peakBytes) | map(select(. != null)) | max) as $peak
            | (map(.maxBytes) | map(select(. != null)) | first) as $bound
            | (map(.events.oom_kill) | map(select(. != null)) | max) as $kills
            | "\($role) container: memory.peak \($peak) bytes, memory.max \($bound) bytes, oom_kill \($kills), \(length) samples"' \
            "$peaks_file" || true
          jq --slurp --raw-output 'group_by(.role)[] | "\(.[0].role) container: cgroup read \(.[0].cgroupPath), last sample \(.[-1].readAt), ended \(.[-1].end)"' \
            "$peaks_file" || true
        else
          echo "no peak sample was written: $peaks_file is absent or empty"
        fi
        echo '--- the runner after the gate'
        uname --kernel-release
        podman --version
        podman info
        podman images
        free --mebi
        df --human-readable /
```

## The guest arms

Guests left this machine by the owner's rule:
"from 2026-11-28T08:00-05:00 no guest work runs on this machine" ([the OVHcloud record][ovh record],
"All guest work runs on OVHcloud,
2026-11-28"),
and since `a4cffe6940` a guest run refuses to start unless a caller names its backend,
with `--backend` or `MVM_BACKEND`
(`package/mvm/cli/src/cli.ts:150`).
Two rounds have run arms there since,
and the newer record is the one this file's option 1 rests on.

The first,
2026-11-28T08:16:54-05:00,
moved the guest drivers (merge `034df18341`):
the driver `e2e:doctor-zfs-route` ran on one OVHcloud machine of four cores and 16 GiB,
through the shared guest steps and with no arm script changed,
and its steps took create 75 s,
prepare 7 min 5 s,
the crate's build in the guest 9 min 40 s,
the arm 2 min 3 s,
and destroy 35 s.
Two of the driver's three guest tests passed;
the third differs from what the arm expects,
which the record words as the arm expecting the cancel command's check to answer `unknown`
while two steps' facts are unread,
where the product answers `pass`,
and no local control was run for it.

The second,
merge `deb135bf18`,
2026-11-28T23:42:20-05:00,
ran the arms the evening's removal merges owed on one rented `b3-8-flex` machine:
the forced removal's eleven arms green,
the step 21 arms green,
the slot-state arm green while its step ends 1,
three of the removal lineage proof's five library arms green,
the destruction arm red at its fifth scene (issue 6679),
and the refusal arm red at its second scene.
Its record is a section of `package/git-policy/cli/e2e/README.md`,
"The ZFS removal's guest arms on the merged tree,
2026-11-28",
with the tree,
the machine's four facts,
each step's wall time and every marker line.

What does not run there:
the recipe's steps whose subject is a reboot or a power cut,
because `mvm` never stops or resumes an OVHcloud machine,
and the step 22 measurement driver,
whose wait reads the host's own side of the folder a local guest shares.
Under the owner's rule both of those run nowhere,
and a nested guest on a runner is the only path left that could give them a home.

Each ZFS arm runs only inside a throwaway guest,
and the guest's bounds are recorded
([`package/git-policy/cli/bin/mvm-guest-bounds.ts`](../../package/git-policy/cli/bin/mvm-guest-bounds.ts)):

- the guest has 8 GiB of RAM:
  a guest is created asking for 8,192 MiB (`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`,
  "What that costs per guest");
- the guest makes a 6 GiB swap file for itself,
  inside the guest's own disk (`fallocate --length ${SWAP_GIBIBYTES} /swapfile`,
  in the arm scripts),
  "so one `rustc` of this crate's tests at 6.7 to 6.9 GiB does not exhaust the guest's 8 GiB".
  That 6 GiB is guest disk,
  not runner memory,
  and the two do not add;
- one guest-recipe step may take `RECIPE_STEP_TIMEOUT_MS`,
  which is 120 seconds times 60,
  that is two hours.
  It is a bound,
  not a length,
  and no record gives the recipe's wall time on a runner.

So a guest arm asks a runner for 8,192 MiB of guest RAM plus QEMU's own overhead,
and for the guest's disk on top of the image.
One measured arm's charge on this host peaked at 7.98 GiB,
of which 7.71 GiB was resident.
That figure is from `doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` ("What that costs per guest"),
which the owner shelved on 2026-11-26 until the crate split,
so it measures a guest building today's single crate and not what an arm would take on a runner.
Against the trial's `MemAvailable`,
15,104.6 MiB (14.75 GiB) at its third run and 14,921.7 MiB (14.57 GiB) at its fourth,
7.98 GiB leaves about 6.8 and 6.6 GiB:
one arm alone fits.
An arm beside the gate's containers does not:
the two come to 14.59 GiB,
which leaves 0.16 GiB at the third run's figure and nothing at the fourth's,
for QEMU's overhead,
the shell steps and the page cache.

The October record on `ubuntu-24.04` says what the device does ([the platform comparison][platform comparison],
"Standard GitHub KVM access disappears after successful QEMU controls" and the section after it):

- "the named `user:1001:rw-` entry disappears after successful QEMU execution",
  and "The bounded raw workaround is a fresh named ACL grant before each QEMU invocation";
- "Its tradeoff is that this does not protect a libvirt operation that opens the device repeatedly";
- under "Corrected actual GitHub guest lifecycle",
  "Standard GitHub,
  Depot's GitHub runner and native Depot CI now each have a passing actual guest lifecycle in this cohort",
  with the child holding UID/GID 1001 and device group 993;
- the run that section names,
  `39125868595`,
  answers 404 today (`gh run view`,
  read 2026-11-28),
  so the record's text is all that is left of it.

## The trial that was made

The first trial was a workflow file on a trial branch,
`.github/workflows/hosted-runner-specimen.yml`,
triggered by a push to that branch alone,
installing nothing that needs a secret,
using no larger runner and registering no self-hosted runner.
It ran four times,
each run teaching the next what to ask.
Every job concluded `success`,
which proves less than it looks:
the boot step carries `continue-on-error: true`,
so a run can end green with a failed guest,
and the second run did exactly that.

- Run `46123229560`,
  2026-11-28T07:53:04Z,
  job 4 seconds:
  `Region: eastus2`,
  `Image: ubuntu-26.04`,
  `Model name: AMD EPYC 9V74 80-Core Processor`,
  `Virtualization: AMD-V`,
  `MemTotal: 16366636 kB`,
  `MemAvailable: 15523076 kB`,
  `/dev/root ext4 145G 58G 87G /`,
  `Docker version 29.4.2`,
  `podman version 5.7.0`,
  `crw-rw---- 1 root kvm 10, 232 Nov 28 07:52 /dev/kvm`,
  and after the grant `opened after the grant`.
  The boot step was skipped.
- Run `46123307937`,
  2026-11-28T07:54:09Z,
  job 17 seconds:
  `Region: westus3`,
  the same AMD model and `AMD-V`,
  `MemAvailable: 15533176 kB`,
  `after the grant: opened, KVM_GET_API_VERSION answered 12`,
  then QEMU ended at once with `qemu-system-x86_64: --memory: invalid option`,
  and the step's own line read `qemu pid 2626, answered=false, seconds to login prompt 1`.
- Run `46123397702`,
  2026-11-28T07:55:20Z,
  job 59 seconds:
  `Region: centralus`,
  `Model name: INTEL(R) XEON(R) PLATINUM 8573C`,
  `Virtualization: VT-x`,
  `MemAvailable: 15467100 kB`,
  `KVM_GET_API_VERSION answered 12`,
  `qemu pid 2600, answered=true, seconds to login prompt 44`,
  and the guest's own line `=== cirros: current=0.6.2 uptime=42.98 ===`.
- Run `46124148349`,
  a `push` to the same branch at 2026-11-28T08:05:10Z,
  concluded `success`:
  `Region: us-west-2`,
  `Image: ubuntu-26.04`,
  `Model name: Intel(R) Xeon(R) 6975P-C`,
  `Virtualization: VT-x`,
  `MemTotal: 16077512 kB`,
  `MemAvailable: 15279824 kB`,
  `after the grant: opened, KVM_GET_API_VERSION answered 12`,
  `qemu pid 2741, answered=true, seconds to login prompt 45`,
  and `=== cirros: current=0.6.2 uptime=42.86 ===`.

So two vendors opened the device,
and two Intel runs booted a 512 MiB CirrOS image,
in 44 and 45 seconds,
while the AMD runs skipped the boot step once and failed on the QEMU option once:
no AMD run has booted a guest.
The fourth run printed the lowest `MemAvailable` of the four and a third processor model,
so the runner's CPU is not limited to the two models the first runs saw.
The trial's workflow file was removed from the branch after the runs,
and until this section nothing durable in this repository held their logs.

What the trial establishes:
a standard public runner gives a working `/dev/kvm` after a named ACL grant;
the runner image carries podman 5.7.0,
Docker 29.4.2 and 87 GB of free disk;
and the device and the grant are documented as unsupported for general use,
so anything built on them is what GitHub may change without notice.

## The session's trial of one guest arm

This is the session's own step and not a question,
the same act as the gate's trial:
a workflow file on a branch of this repository,
started by a push to that branch,
spending free hosted minutes and adding no trigger or required check on `main`.
It runs whatever the owner answers to decision 3,
because the answer applies to what its log shows,
and its figures are recorded here before that answer is read as settled.

- one job,
  with `setfacl --modify "u:$(id --user):rw" /dev/kvm` before the QEMU invocation,
  a guest of 8,192 MiB under `qemu-system-x86_64 --accel kvm`,
  the OpenZFS recipe inside the guest,
  and then the arm's own steps;
- steps printing `uname --kernel-release`,
  `free --mebi`,
  `df --human-readable /` before and after,
  the QEMU process's resident size while the guest runs,
  and the device's ACL before and after;
- read once,
  against the figures in this file,
  and recorded before any option of decision 3 is chosen.

## Unknowns a hosted gate carries

Named here so the trial's prints can answer them,
and so nothing in the decisions rests on them.
The trial run of 2026-11-28 answered these,
which its own subsection records,
and one of them was answered again by the merges after it:
the base image's download now goes through a program of the repository's own,
which races a name's addresses (`510a50cfbd`).
the anonymous pull of the base image
(`cachyos-v4` 1.24 GB on one machine and `cachyos-v3` 1.22 GB on another),
the pull's duration,
the CPU level each machine resolved to,
the cgroup read at `/sys/fs/cgroup/user.slice/user-1001.slice/user@1001.service/user.slice/libpod-<id>.scope`,
container user `1000:1000` against the runner's user 1001,
the seccomp profile the gate derives from `/usr/share/containers/seccomp.json`,
the runner's kernel release,
and the gate's disk footprint.
What is still open is the list at the end of that subsection,
not this one.

- **the cache cap.**
  GitHub's cache is 10 GB per repository on this plan,
  and the repository's own cache policy record has it over that cap:
  "11.3 GB of 10 GB at the first reading,
  7.5 GB after eviction" ([the cache record][ci caching record]).
  Measured today the repository holds 0.99 GB in 10 entries,
  most of it `codeql-trap` entries of 132 MB each.
  A gate that cached its 4.33 GB image plus a cargo cache would press that cap,
  and the same third-person note of the Depot-era interview records
  that the user "considers that prohibitively expensive",
  and that "Paid GitHub cache expansion is not an accepted fallback",
  beside "The user highlighted GitHub's 10 GB cache space as another concern".
- **the runner label.**
  `advisory-core.yml` names `ubuntu-latest`;
  `ide-release.yml` names `ubuntu-24.04` because "GitHub moves that label to Ubuntu 26.04 (glibc 2.43) in November 2026".
  What the label resolved to is in this repository's own records:
  the dispatch log of 2026-11-25 prints `Image: ubuntu-26.04` for both of its jobs (run `45531170934`,
  `Set up job`),
  and all four trial runs printed the same.
  What a pin cannot say is which image a later run resolves to,
  because the images are updated weekly.
- **the pull-request path.**
  `advisory-core.yml` admits every `pull_request` and every `workflow_dispatch` without counting,
  so the window removal of question 1a changes pushes only,
  and an open pull request has always run the checks.
- **memory beside the guests.**
  The gate's 6.6 GiB of container peak,
  plus one measured arm's 7.98 GiB of guest charge,
  is 14.59 GiB against the 14.75 GiB of `MemAvailable` the trial's third run printed
  and the 14.57 GiB of its fourth,
  which leaves 0.16 GiB at best and nothing at the lowest figure,
  for QEMU's overhead,
  the page cache and the shell steps.
  Two arms in one job do not fit;
  one arm beside the gate's containers fits at no figure the trial printed.
- **the CPU level the gate's image needs.**
  The gate's base image is `docker.io/cachyos/cachyos-v4:latest` on a CPU with AVX-512
  and `cachyos-v3` otherwise ([the base distro record][base distro record]),
  and the resolver picks on the host that builds and runs it.
  The four first-trial runs saw three processor models and no AVX-512 reading.
  The trial run of 2026-11-28 answered it:
  the machine with AVX-512 reported `x86-64-v4 (supported, searched)` and ran the `cachyos-v4` image,
  and the machine without it reported `x86-64-v4` with no `(supported, searched)` beside it and ran `cachyos-v3`.
- **the anonymous pull of the base image.**
  `native-test-base.ts` pulls `docker.io/cachyos/cachyos-v4:latest` on every run,
  and Docker Hub counts anonymous pulls per address,
  so a runner starting many gate jobs at once may meet a limit this file did not read.
  The trial run of 2026-11-28 pulled the image twice,
  once per machine,
  and the two pull steps took 15 and 12 seconds,
  which settles nothing about many jobs at once and settles that one job's pull works.
- **the gate's share of the night's memory pressure.**
  This proposal moves,
  at most,
  one block of about 6.6 GiB and four CPUs per batch.
  How much of the 2026-11-27 out-of-memory came from gates rather than guests is not measured here,
  and since 2026-11-28T08:00-05:00 no guest of a round holds this machine's memory,
  so the gate's block is what is left to move.

## Decisions for the owner

Five questions stand in this file,
and each says in its own heading where it stands.

- Decision 2 is asked now.
- Decisions 3 and 4 are taken from the owner's recorded words,
  each with the veto open,
  and each says what a veto reverts.
- Decision 5 is a session routine adopted with the veto open,
  beside one account setting that only the owner can change.
- Decision 1 waits for a single green dispatch,
  and is asked in the two halves its old form bundled:
  1a and 1b.

Each option states how it works,
what it stores or changes for good,
what it gives up,
one example from this repository's own history,
and what a yes still leaves undecided.
Every ranking reason is about what an option delivers;
what an option costs to build is stated beside it and is never a ranking reason.

Every figure about the advisory profile's admission rules and its group comes from one arithmetic run on the 400 push
arrival times read from GitHub on 2026-11-28.
It is committed beside this file,
with the arrival times it reads and the output it prints,
so that every figure here can be rerun after a round's scratch expires:

```sh
# in this folder, with node on the path
node admission-arithmetic-over-those-arrivals.ts advisory-core-newest-400-push-arrivals-2026-11-28.json
```

Its model is stated in the script's own header:
one run executing and one waiting per ref,
a cap checked when a push arrives,
and no attempt to say how GitHub schedules.
Its output prices three job lengths,
401,
476 and 557 seconds.
The newest executed core jobs measured on 2026-11-29 are 490 and 510 seconds
(run `46257259129`,
11:26:46Z to 11:34:56Z,
and run `46258168787`,
11:37:40Z to 11:46:10Z),
and the whole run holds the concurrency slot,
which the timing endpoint gives as 502 and 519 seconds.

The same script with only its length list changed,
run once on 2026-11-29,
prints the starts below.
That copy is a one-time reading:
it lives in that round's scratch and expires with it,
so it is stated as a reading and not as a committed figure.

- at 476 seconds:
  option 2,
  the eight-an-hour cap,
  starts 156 runs,
  and option 1,
  no cap,
  starts 160;
- at 490 seconds:
  155 and 159;
- at 502 seconds:
  154 and 156;
- at 510 seconds:
  152 and 152;
- at 519 seconds:
  150 and 150;
- at 557 seconds:
  142 and 142,
  which is the third row of the committed output.

So the two are a tie at every length now measured but the shortest,
and their gap is four runs of the sample at the length the committed output uses.
What separates them is the counter and not the delivery,
and the ranking for 1a says so.

The same script,
at the same three lengths,
gives the starts and hosted job-hours of 1a's four options:

- keep counting arrivals with today's numbers:
  3 at every length,
  which is about 0.4 hosted job-hours a day
  (the workflow's own step drops the current run and admits 4;
  the script counts the arriving push);
- count executions with today's numbers:
  13 at every length,
  about 1.7 hosted job-hours a day;
- count executions,
  8 an hour and no day cap:
  162,
  156 and 142,
  about 20 hosted job-hours a day;
- no cap,
  the group alone:
  187,
  160 and 142,
  about 20 to 21 hosted job-hours a day.

### 1a. Should a push's advisory run be capped, and what should a cap count? (waits for one green dispatch)

Asked in plain words:
every push to `main` starts a run of `advisory-core`,
and a job in front of it decides whether that push's run may start.
That job counts the workflow's recent runs,
and refuses the push when 2 in a minute,
4 in an hour or 8 in a day are already there.
At 379 pushes a day the day's eighth run is spent in the first two hours,
so the nearly four hundred pushes after it are refused,
and refused runs stay in the history as reasons to refuse the next one.
Measured at 2026-11-28,
all hundred newest pushes' job lists read `advisory core=skipped`;
measured again at 2026-11-29T19:53-05:00,
the newest three read the same.
The question is what that job should count,
if anything.

What the numbers were for is in no record.
The nearest is an agent's note of a Depot-era interview,
written in the third person,
and the Depot adoption the interview served was withdrawn on 2026-11-01:
"The user wants sliding-window rate limits,
or an inexpensive way to express them without GitHub's overhead.
They rejected hypothetical burst/debounce questions and requested inspection of actual GitHub CI history"
(`doc/handover/depot-trial-grilling.md:3846`).
So the record names a wish for a bound,
and a sliding-window rate limit is not what a concurrency group is:
a group lets one run go and one wait,
which bounds how many execute at once,
while a sliding window bounds how many may start in a period.
The window came from the withdrawn Depot adoption record,
which named the Scorecard workflow's sliding windows as its starting point and "adjusts from measured capacity"
([the Depot CI adoption record][depot adoption record],
"Execution routing"),
and that record opens with "withdrawn on 2026-11-01".
Options 2 to 4 below differ in exactly that:
option 1 has no bound of either kind,
options 2 and 3 keep a rate bound over executions,
and option 4 keeps a rate bound over arrivals,
which is what the workflow does today.

#### Option 1: no cap; the concurrency group alone (recommended)

How it works:
the counting step,
its job and the `needs.gate.outputs.allowed` condition are deleted,
and `advisory-core-${{ github.ref }}` keeps `cancel-in-progress: false`
(`.github/workflows/advisory-core.yml:12` and `.github/workflows/advisory-core.yml:13`).
Every push is admitted,
one run executes and one waits per ref.

What it stores or changes for good:
no rate ceiling exists for this workflow any more.
The group is the only bound,
and a push that arrives while another waits replaces it,
so the repository keeps no record that the replaced push was ever admitted.

What it gives up:
a push whose waiting run was replaced starts no run at all:
239 of the sample's 400 at 476 seconds,
180 of them under option 2's hourly cap at the same length.
Nothing names those commits again.

Example:
the commit that wrote this gate,
`e4a40ea3c1`,
says what the setting was for in its own words:
"Keep cancel-in-progress false so the rate gate,
not concurrency,
decides admission;
pending runs still coalesce".
Option 1 removes the rate gate and leaves exactly the coalescing that message describes.
One visible result:
a run starting at 09:00:00Z ends at about 09:07:56,
and the push that starts then is the newest one waiting,
so a push at 09:02 lost its place to one at 09:04.

What a yes leaves undecided:
whether an advisory run is worth about 0.8 concurrent jobs of the twenty the plan allows at all times.

#### Option 2: count executions, 8 an hour and no day cap

How it works:
the counting step asks each recent run's `core` job conclusion and skips the runs whose job never ran,
as `scorecard.yml`'s `rate-limit` job counts analysis checks that ran;
the day window is removed and the hour window stays at 8.

What it stores or changes for good:
a paginated query with a cursor and a 32-page bound enters the workflow where one REST page stands now,
and an hourly rate ceiling on executions is the bound.

What it gives up:
at job lengths under about 514 seconds,
which is where eight back-to-back starts still fit in a rolling hour,
the hourly count refuses pushes the group would have started:
63 of the sample's 400 at 476 seconds.
At every length now measured it refuses none,
and it starts the same runs as option 1.

Example:
the sample's 25.34 hours admit 13 runs,
because the first 8 start before any day's history exists;
in steady state it is 8 a day,
and 8 a day would take 37 days to examine the newest 300 pushes,
which the repository makes in under a day at 379 a day.

What a yes leaves undecided:
whether 8 an hour is the number the owner wants,
and what a refusal should tell the push's author.

#### Option 3: count executions with today's numbers

How it works:
as option 2,
with the day,
hour and minute numbers unchanged.

What it stores or changes for good:
the same paginated query,
and the same 2,
4 and 8 in three windows.

What it gives up:
it examines 2 percent of the pushes:
8 executions a day against 379 pushes,
and its first eight are spent as soon as a day begins.

Example:
a push at 09:00Z reads the last day's executions,
sees 8,
and refuses;
at 10:34Z the day window has not moved and it refuses again.
This is today's shape with a different thing counted,
and the sample gives 13 runs for it.

What a yes leaves undecided:
whether the numbers matter to the owner at all,
once the counting is right.

#### Option 4: leave it as it is: count arrivals with today's numbers

How it works:
nothing changes.
The step reads `databaseId` and `createdAt` for the newest 100 runs,
counts every run except the current one,
and refuses when any window is full.

What it stores or changes for good:
nothing;
the numbers stay where they are and the count keeps counting runs whose checks were skipped.

What it gives up:
a push after the first two hours of a day is never admitted:
371 of the day's 379 at this rate,
and the refused runs are what fills the next window.

Example:
the measured stretch is the example:
400 pushes in 25.34 hours,
4 admitted by the workflow's own rule and 3 by the committed script's,
and the other 396 reading `- skipped: newest tip <sha> marked pending` in the gate job's summary.

What a yes leaves undecided:
what an admitted run is for.

#### Ranking, by how many of the day's pushes end with a finished advisory run

1 and 2 tie,
then 3,
then 4.

- 1 and 2 over 3:
  at every job length now measured they start the same runs (152 at 510 seconds,
  150 at 519,
  142 at 557),
  where option 3 starts 13 a day.
  The tie between 1 and 2 is real and this file does not pretend otherwise:
  what differs is whether a rate ceiling exists,
  which is a judgement the delivery figures cannot make.
- 3 over 4:
  option 3 starts 156 runs of the sample where option 4 starts 3,
  because it counts the executions that happened rather than the arrivals that were refused.

Costs,
stated and not ranked:
option 1 and option 2 come to about 20 hosted job-hours a day at a green run's length and option 4 to 0.4,
the minutes are free,
and option 1 needs one step deleted where option 2 keeps a paginated query.

What every option leaves undecided:
what a red should cause.

### 1b. What is the advisory profile for, and should it exist? (waits for one green dispatch)

Asked in plain words:
the profile is what an admitted run does:
five drift gates,
a lint of the files the push range changed,
five builds and six unit tasks.
Nothing requires it,
no merge waits for it,
and it is red today.
The question is whether it should exist,
and what it is for.

What the records say it is for:
the same interview note records two sentences of the owner's:
"The user emphasized twice that current CI is far from sufficient or comprehensive.
The target includes missing checks,
not merely faster execution of the existing workflows."
(`doc/handover/depot-trial-grilling.md:3843`).
That is an agent's third-person note of a Depot-era interview,
written before this file existed,
and it is the one recorded aim the profile serves:
coverage of checks,
not speed.
The profile is also the only place several of those checks run at all,
which is not an aim and is a fact.

#### Option 1: keep it as it is (recommended)

How it works:
nothing changes in the workflow.
The work that makes its red say which package is red has landed:
the unit step reports every task separately since `ff7a6f6df7`.

What it stores or changes for good:
the five drift gates keep their only automated home:
their five commands appear in `advisory-core.yml` and in no other file under `.github/`,
read by search at this revision.

What it gives up:
a red run names every failing task and no cause for any of them,
so a red still says which packages are red and not why.

Example:
both 2026-11-29 runs show the old shape,
with five drift steps green and a red at the fourth task,
and the run at `35f5f3fec5` shows the new one:
`2 of the fast subset's tasks failed: //package/container-limit/core:test:unit
//package/linter/monochromatic-lint:test`.

What a yes leaves undecided:
what a red should cause,
which is decision 5.

#### Option 2: delete it, and with it the five drift gates

How it works:
`.github/workflows/advisory-core.yml` is deleted.
Nothing else runs `file-enforcer check --outputs committed`,
`mpm-shadow install --lockfile-only`,
`file-enforcer check --outputs local`,
`task-run //package/config/pnpr:check:config` or `cargo-shadow install --frozen-lockfile`.

What it stores or changes for good:
a generated file that drifts is found by whoever runs `mise run sync:files` or a release,
not by CI,
and the repository loses the one record that says a drift was found on the push that caused it.

What it gives up:
the drift gates,
the static step's lint of changed files,
and the fast subset's three green unit tasks.

Example:
the workflow was written to carry the drift gates a decision record calls gates
(`doc/decision/file-enforcer-rust-rewrite.md`,
"checking committed outputs before any regeneration,
then local outputs separately"),
and deleting it deletes them.

What a yes leaves undecided:
what would replace the drift gates.

#### Ranking, by what each delivers

1 > 2.

- 1 over 2:
  option 1 reports a drift finding on the push that causes it,
  and option 2 reports none anywhere.

### 2. Where should the wrapper's container gate run? (asked now)

Asked in plain words:
after a batch of merges,
one whole run of the wrapper's container gate runs on `main`'s tip in a unit capped at ten
CPUs and 20 GiB of this machine.
It is the largest single block of this machine's CPU and memory that a routine task takes,
and its length here spans 18.7 to 38.6 minutes over the twenty logs that reached the suite's summary.
The question is where it should run:
here as it does,
on a GitHub-hosted runner,
or in both places with the local one after a red.

The project's own rule fixes the shape the question moves:
"A round runs no whole gate of its own;
it runs the host checks of the modules it touched."
([merges and publishes do not wait][merge bar record],
"What runs after a merge").

What a release waits for is not this question:
a release of the wrapper waits for `native:release:host-controls` on this machine
(`package/crate-release/cli/releasable-crates.json`,
the `dispatchGate` entry),
which a runner cannot run.
So a hosted gate moves the batch gate and leaves the release path where it is.

The trial this question waited for has run:
one hosted run reached the gate's own verdict line on 2026-11-28,
and both hosted runs that reached the suite were red.
The local gate on this machine has a green at `cdda34f89f`,
the merge this revision is based on,
with 12,983 tests and `Summary [ 962.428s]`.

#### Option 1: the batch gate runs on a hosted runner, and the local one does not run

How it works:
the session dispatches one hosted run of the gate after each batch instead of starting `native:gate:main-tip`,
from a workflow file on `main` with `CONTAINER_LIMIT_DISK_WEIGHT=off` and the gate's own task.
The workflow's steps are one-line steps over programs of the repository,
because a step of the shape the trial used fails the repository's shell rules,
and the container start-sites ledger is widened with the new file.

What it stores or changes for good:
a batch's gate verdict becomes a hosted run's verdict,
and a red is a hosted red with no local check behind it.
The gate's evidence manifest (`native-gate-manifest.ts`,
written into `target/verification/<run-id>/`)
and its verdict reader `native:gate:verdict` stay on this machine only if something here still runs them.

What it gives up:
the verdict,
while the hosted red stands.
Both hosted runs that reached the suite failed,
one of them on the test that passes here in 0.556 seconds,
so a batch would end with no verdict at all:
no fix round could say what to fix.

Example:
run `46198745678` ended on the gate's own line,
`gate-exit-status=1`,
after `Summary [1174.720s] 12787 tests run: 12786 passed (9 slow), 1 failed, 52 skipped`,
and the container gate's whole step took 27 minutes 25 seconds of a 30-minute 33-second job.

What a yes leaves undecided:
the bounds the hosted containers get,
what a red on it means,
and whether the manifest stays here.

#### Option 2: both run, the hosted one first and the local one on a red (recommended)

How it works:
as option 1,
and a red hosted gate is re-run here with `native:gate:main-tip` before a fix round starts,
because a red on a fresh runner may be the runner's own.

What it stores or changes for good:
every red has a local log behind it,
and on a green batch the machine is free of the gate.
Two paths must be kept in step,
and one rule decides which of them decides.

What it gives up:
the gate's minutes on this machine on every red batch:
the hosted run of about half an hour,
and then the local gate.
Since every hosted run measured is red,
that is every batch measured so far.

Example:
the hosted run's one failure is the test above;
the local gate at `cdda34f89f` passes it in 0.556 seconds and ends `gate-exit-status=0` at 12,983 tests,
which is the log a fix round would start from.

What a yes leaves undecided:
who decides that a hosted red is the runner's,
and how long the local copy of the image stays.

#### Option 3: the local batch gate stays, and no hosted gate is added (leave it as it is)

How it works:
nothing changes.
The gate keeps running here in its own capped unit.

What it stores or changes for good:
nothing;
the machine keeps the block,
and the gate keeps the verdict this repository has measured
fourteen times green out of the twenty logs that reached a summary.

What it gives up:
the memory and CPU block stays here:
ten CPUs of quota and a 20 GiB cap per batch,
and 18.7 to 38.6 minutes of the machine's own time per batch.

Example:
the gate at `cdda34f89f`:
12,983 tests green in `Summary [ 962.428s]`,
21 minutes 56 seconds from the log's first line to its last,
`Clippy passed beside the test run.` and `gate-exit-status=0`.

What a yes leaves undecided:
nothing.
This is the answer that rejects the aim,
and no other question here needs an answer if the gate stays.

#### Ranking, by what each delivers, under each of the owner's recorded aims

The figures are one run each and are stated with their commits,
so they compare two runs and are not a benchmark:

- the hosted gate's suite:
  `Summary [1174.720s]`,
  12,787 tests,
  on run `46198745678`;
- the local gate's suite:
  `Summary [ 962.428s]`,
  12,983 tests,
  on `cdda34f89f`;
- the hosted gate's step:
  27 minutes 25 seconds,
  in a job of 30 minutes 33 seconds;
- the local gate's log:
  21 minutes 56 seconds from first line to last.

On the memory aim:
1 > 2 > 3.

- 1 over 2:
  option 1 takes the block off this machine on every batch,
  and option 2 only on a green one,
  of which there are none yet.
- 2 over 3:
  option 2 takes it off on a green batch,
  and option 3 never does.

On the minutes aim (`Wherever results in fewest total minutes overall`):
3 > 2 > 1.

- 3 over 2:
  option 3 delivers the verdict once per batch in about 22 minutes here,
  and option 2 delivers it after about half an hour of queue and then the same local gate on every red.
- 2 over 1:
  option 2 ends with a verdict and option 1 can end with none.

This file recommends option 2 on the memory aim,
which is the aim it is written against,
and says plainly that its own minutes figures prefer option 3,
that no hosted run has been green,
and that the choice between the two aims is the owner's.
A reader whose rule is minutes chooses option 3,
and that answer closes this file.

### 3. Should the wrapper's ZFS guest arms gain a hosted second path? (taken, veto open)

Asked in plain words:
an arm boots a guest and drives a ZFS pool inside it.
Since 2026-11-28T08:00-05:00 every guest of a round runs on OVHcloud,
so the question is not where the arms run but whether a second path should exist,
on a GitHub-hosted runner that boots the guest in a nested virtual machine.

What decides it:
the owner's rule of 2026-11-28 puts every guest on OVHcloud
([the OVHcloud record][ovh record],
"Set a reminder for yourself for OVH for 8am.
By then,
switch to OVH for all guest work no matter what."),
and the arms have run there since,
most of them green.
GitHub documents nested virtualization on a runner as unsupported and experimental,
and no arm's recipe has run on a runner.
This file therefore takes option 1 and records it here.
The veto is one word:
choosing option 2 reopens it,
and nothing else in this file depends on the answer.

#### Option 1: no hosted arm path; the arms run on OVHcloud (taken)

How it works:
nothing is added.
A round starts an arm through `mvm`'s OVHcloud backend,
naming it with `--backend` or `MVM_BACKEND`,
because a command that names no backend is refused
(`package/mvm/cli/src/cli.ts:150`).

What it stores or changes for good:
the arms' home is a billed machine whose lifecycle `mvm` owns,
and every guest is off this machine.

What it gives up:
the recipe's steps whose subject is a reboot or a power cut,
because `mvm` never stops or resumes an OVHcloud machine,
and the step 22 measurement driver,
whose wait reads this host's side of the folder a guest would share.
Both run nowhere under this option.

Example:
the removal's forced arms on a rented `b3-8-flex` guest at 2026-11-28T20:50-05:00,
whose own lines include
`REMOVAL-FORCE arm=3 refused=none-and-one destroyed=two recorded-guid=7516834036818637097 pool-guid=4500559792514865393 destroyed-snapshots=["arm-own-a"]`
(`package/git-policy/cli/e2e/README.md`,
"The forced removal's arms").
Create took 1 minute 55 seconds,
prepare 12 minutes 2 seconds,
the build 16 minutes 20 seconds,
and the arms that followed ran in minutes.

What a yes leaves undecided:
what an arm-run costs at the sizes a larger recipe asks for,
and whether those two steps are worth a path of their own.

#### Option 2: a hosted arm job per arm

How it works:
a workflow file on `main` with one job per arm:
a fresh `setfacl` grant on `/dev/kvm`,
then `qemu-system-x86_64 --accel kvm` with an 8 GiB guest,
the OpenZFS recipe inside it,
then the arm's steps,
and a loud failure when the device cannot be opened.
The steps would be one-line steps over programs,
as for decision 2,
and the ledger widened.

What it stores or changes for good:
a second path that costs no rented machine,
and a job whose guest is a nested virtual machine GitHub says it may change at any time.

What it gives up:
the promise of the device:
the ACL grant "disappears after successful QEMU execution",
so each job must grant it again,
and two Intel machines booted a CirrOS guest while no AMD machine has.
It fits one arm per job and nothing beside it:
one measured arm's 7.98 GiB of guest charge plus the gate's 6.6 GiB of container peak is 14.59 GiB,
against the trial's 14.57 to 14.80 GiB of `MemAvailable`.

Example:
the trial's fourth run printed these lines:
`MemAvailable: 15279824 kB`,
`after the grant: opened, KVM_GET_API_VERSION answered 12`,
`qemu pid 2741, answered=true, seconds to login prompt 45`,
and `=== cirros: current=0.6.2 uptime=42.86 ===`,
which is a 512 MiB image and not an arm.

What a yes leaves undecided:
whether an arm's recipe completes in a nested guest,
and what to do when the device changes.

#### Ranking, by what each delivers

1 > 2.

- 1 over 2:
  option 1 has run the arms end to end,
  with times,
  markers and one known red per run recorded in the package's own README;
  option 2 has booted a guest twice on Intel machines and no arm's recipe at all.

### 4. Should any check become required? (taken, veto open)

Asked in plain words:
a required status check on `main` refuses a push that does not carry a passing check of that name.
Today nothing is required.
The question is whether anything should be.

What decides it:
the owner's standing rule about merges.
Read from its own file,
`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md:15`:
"Merging to main shouldn't need a gate or a pass.",
and in the same file,
at `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md:27`
to `doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md:32`:
"No container gate,
Sonnet pass,
review or mutation run is a condition of the merge."
and "A gate or a pass that is already running goes on as a check after the merge;
what it finds becomes a fix round against `main`,
not a verdict on the merge."
What those sentences do:
they name gates,
passes,
reviews and mutation runs as things a merge does not wait for,
and a required status check is the branch-protection form of a merge waiting for a check.
What they do not do:
they do not name a required status check,
so this file records the answer as taken with the veto open rather than as the owner's own.
The veto is one word:
choosing option 2 or 3 amends those words,
and then that record needs an amendment of its own.

#### Option 1: nothing becomes required (taken)

How it works:
nothing changes.
`main` keeps its empty required-status list
(`required_status_checks.contexts: []` and `checks: []`,
read 2026-11-29T20:02:33-05:00 with `gh api`).

What it stores or changes for good:
nothing;
every push lands as it does today,
and a red never stops a landing.

What it gives up:
a red cannot stop a landing,
which is why a red needs a reader,
which is decision 5.

Example:
the release bump `f7c23421e9`,
2026-11-30T00:07:25Z,
landed on `main` with a commit no push-triggered run examines;
it is one of twenty-five such bumps since 2026-11-28T12:00Z.

What a yes leaves undecided:
who reads a red.

#### Option 2: a required check on `main`, once a check is green on `main`

How it works:
the owner sets one required status check in branch protection after that check has run green for a while.
The nearest candidate is `catalog-specifiers`'s `check` job,
green on all of its newest 20 push runs at 2026-11-29T20:01-05:00
(`gh run list --workflow catalog-specifiers.yml --limit 20 --json conclusion`).

What it stores or changes for good:
a push that does not carry the check is refused,
not delayed,
and the repository's landing rule becomes a check rather than a person's reading.

What it gives up:
the owner's own pushes,
which are the pushes that land work:
`enforce_admins` is off,
and GitHub exempts admins from protection by default.
It also gives up the routine bump:
a bump commit starts no workflow under `GITHUB_TOKEN`,
so its check can never pass and its push would be refused.
And a cancelled run satisfies nothing,
so a check that `cancel-in-progress` cancels before it reports satisfies nothing either.

Example:
the twenty-five bumps since 2026-11-28T12:00Z are the example:
each would meet a check no run of it can produce.

What a yes leaves undecided:
how a release dispatches its bump without a check that never runs,
and whether the owner also turns on "Do not allow bypassing the above settings".

#### Option 3: a required check on pull requests only

How it works:
the owner requires a check in the ruleset or the protection for `pull_request` runs.

What it stores or changes for good:
nothing about pushes;
a pull request's merge would wait for a check.

What it gives up:
almost nothing is gated,
because merges here are local:
the newest merged pull request is #1776,
merged 2026-10-19T01:54:50Z (`gh pr list --state merged --limit 3`).

Example:
an outside contributor's pull request would wait for a check that no merge of this repository's own work waits for.

What a yes leaves undecided:
what the setting was for.

#### Ranking, by whether a red reaches a person who lands work here

1 > 2 > 3.

- 1 over 2:
  option 1 leaves the owner's rule as it stands and refuses no push,
  where option 2 refuses the routine bump and cannot hold the pushes that land work.
- 2 over 3:
  option 2 covers pushes,
  which is how work lands here,
  where option 3 covers pull requests,
  of which the newest merged is from 2026-10-19.

Options 2 and 3 can both be chosen,
in either order,
if the owner amends the merge rule:
the same check can be required on `main` and for pull requests.

### 5. Who reads a hosted red? (a session routine, with one account setting that waits)

Asked in plain words:
a red is a failed run.
A hosted run's red stands in GitHub's own run list until something reads it,
and the question is what reads it.

What is measured:
nothing on this project's loop reads a push's CI result,
and the project's own gate rule already says what a gate's finding becomes:
"A gate or a pass that is already running goes on as a check after the merge;
what it finds becomes a fix round against `main`",
in [merges and publishes do not wait][merge bar record],
"What follows".
The tallies are read for what they say about reading:
of the newest 300 runs of `forbidden-strings.yml`,
190 succeeded and 110 were cancelled,
none failed
(`gh run list --workflow forbidden-strings.yml --limit 300 --json conclusion`,
read 2026-11-29T20:02-05:00);
of `git-policy-cli-fuzz.yml`,
24 succeeded,
127 failed and 149 were cancelled,
in the same read.
So reds arrive and are not read:
that is the fact this question rests on,
and no tally here is its premise.
The tallies move,
and one moved after this file was first written:
`forbidden-strings.yml` had 92 failures in its newest 300 runs on 2026-11-28 and none on 2026-11-29.

The session's routine is option 2,
adopted here with the veto open.
Option 3 is the owner's own account setting,
and only the owner can set it,
so it waits.
Both can be chosen.

#### Option 1: nothing new reads it; the Actions tab is the record

How it works:
nothing changes.
A red stands in the run list until someone opens it.

What it stores or changes for good:
nothing.

What it gives up:
any red reaching a person who did not go looking,
which is what the tallies above show happening.

Example:
a `git-policy-cli-fuzz` run fails on a commit in a batch,
and the next batch check starts and ends without naming it.

What a yes leaves undecided:
who ever reads it.

#### Option 2: the session names each red at its batch check (taken, veto open)

How it works:
the coordinating session reads the hosted runs of the checks it dispatches at the batch check it already runs,
and names a red in its report to the owner with the commit and the failing step.
No branch-protection change and no account setting changes.

What it stores or changes for good:
a reading duty on the session,
and one line per red in its report.

What it gives up:
nothing on this machine;
what it cannot do is cover a red raised by a push no batch covers,
and it depends on a routine that can leave a check out.

Example:
at a batch check the session runs one query,
`gh run list --limit 20 --json conclusion,headSha,workflowName`,
sees a failed `git-policy-cli-fuzz` run on a commit in the batch,
and names it with the commit and the failing step.

What a yes leaves undecided:
who reads a red raised between batches.

#### Option 3: the owner's own Actions notifications carry a red (waits)

How it works:
the owner turns on Actions notifications for the account,
choosing "only when a workflow run has failed",
so GitHub notifies the account that triggered each failed run
([the notifications page][notifications page]).
No workflow and no branch-protection change.

What it stores or changes for good:
an account setting this repository can neither read nor set.

What it gives up:
nothing on this machine;
it cannot make a red stand out once there are many,
and it tells only the account that triggered the run,
which is always the same one here.

Example:
a push starts an advisory run that fails at `//package/container-limit/core:test:unit`,
and the account receives one failed-run notification naming that run.

What a yes leaves undecided:
whether the notifications stay readable,
and what happens to a red on a run the owner did not trigger.

#### Ranking, by how surely a red reaches a person who acts on it

2 > 3 > 1.

- 2 over 3:
  option 2 names each red once,
  with the commit and the failing step,
  at a moment someone reads reports;
  option 3 sends one notification per failed run and depends on a setting neither this file nor the session can read.
- 3 over 1:
  option 3 reaches the owner for a red raised by a push no batch covers,
  which option 1 leaves in the run list.

What any answer leaves undecided:
how long a red may stand,
and whether a round or a person acts on it.

## Two settings this file records with the veto open

These stand beside the decisions taken the same way.
Neither is a question for the owner:
a measurement or a record settles each,
so this file records the answer here and leaves the veto open.

### The advisory group keeps `cancel-in-progress: false`

The arithmetic settles it.
With the window gone,
keeping the setting starts 160 runs in 25.34 hours and finishes 160,
at about 20 job-hours a day;
cancelling starts 400,
finishes 49 and spends about 50 job-hours for 46 finished checks a day,
so it spends two and a half times the minutes for less than a third of the checks.
Question 1a's option 1 therefore goes with `cancel-in-progress: false`,
which is what the workflow carries today,
and option 2 picks the same setting for the same reason.

One visible result of keeping it:
a run that starts at 09:00:00Z ends at 09:07:56,
and the push that starts then is the newest one waiting,
say the push of 09:06;
the push of 09:05 was replaced while it waited,
so its commit is examined only by a later run whose range happens to include it.

GitHub documents one more setting this file examined and did not adopt:
`queue: max`,
where "Up to 100 jobs or workflow runs can be pending in the concurrency group",
and which cannot be combined with `cancel-in-progress: true` ([the concurrency page][concurrency page]).
It examines pushes in order rather than replacing them,
at the price of staleness:
379 pushes a day against the 160 runs in 25.34 hours the group can finish leaves about 229 pushes a day queueing,
so a queue of 100 would be full within hours and the run that starts would examine a commit that waited the whole queue
(this last step is inferred from the page's bound and this round's counts,
and nothing here models it).

What stays open,
for the owner's word or veto:
how stale an examined commit may be.
The push rate decides that,
and the setting itself is unchanged by any answer to question 1a.

### The wrapper's TypeScript checks stay where issue 6584 asks

Issue 6584 is where the owner answers where `//package/git-policy/cli`'s `test:unit`,
`lint:types` and `lint:oxlint` run.
The proposal it asks for exists and ranks seven placements,
A > C > B > E > D > F > G ([where the TypeScript checks run][placement record],
"Ranking"),
in which a hosted workflow of its own is E,
fourth.
What the issue's own last sentence settles until then is who runs them:
"Until then the coordinating session runs `test:unit`,
`lint:types` and `lint:oxlint` on `main` with each batch check and names what is red" (issue 6584).
So this file does not ask that question here,
and a yes to decision 4 does not answer it.

What the checks cost where they run now,
for whoever answers there:
37.8 seconds of wall time and peaks of 0.45,
0.99 and 4.5 GB at `1c8acd5bfb`,
the last of which the record puts at 1.8 GB at `64e3eb1a55`.
A per-package workflow would need one entry per manifest,
and this revision counted 278 of them:
`git ls-tree --name-only -r HEAD package/ | rg -c '^package/[^/]+/[^/]+/mise\.toml$'`,
of which 208 name a `test:unit` task
(`rg -l 'test:unit' --glob 'package/*/*/mise.toml' package/ | wc --lines`),
both at 2026-11-29T20:05:59-05:00.
An earlier count of the same two commands gave 276 and 206 on 2026-11-28,
which is the rate at which they move.
278 is a count of manifests and not of packages whose unit task is red.

## Combinations that cannot be built, and ones that can

Seven combinations,
each labelled for what it is:
cannot be built,
can be built,
or an unmeasured tight fit.
Three cannot be built,
three can be built,
and one is a tight fit no measurement here settles.

Cannot be built:

- **A required check on `main` satisfied by the release's current bump push.**
  The bump commit starts no workflow (read:
  the release record's "Consequences",
  and GitHub's sentence about `GITHUB_TOKEN`),
  so the check can never pass,
  and the push is refused rather than delayed (inferred,
  not exercised).
  It becomes buildable only by changing how the release dispatches its publish,
  or by adding the bot to a bypass list,
  which is not checked.
- **A required check produced by a path-filtered workflow.**
  A workflow skipped by path filtering leaves its check `Pending` (read:
  the triggering page,
  which states it of pull requests),
  and a required check that never resolves blocks that pull request forever;
  that a push is blocked the same way is inferred here and not exercised.
- **A required check produced by an advisory run the group replaced.**
  With any option of question 1a that keeps the group,
  a push whose waiting run is replaced starts no run,
  so no check is produced for that commit;
  at 476 seconds that is 239 pushes of 400 with no cap,
  and 180 under the eight-an-hour cap,
  and the required context would stay unsatisfied for each of them
  (inferred from the concurrency page and this round's arithmetic;
  not exercised).

Can be built:

- **A required check that a skipped `advisory core` job satisfies.**
  A required check passes on "a successful,
  skipped,
  or neutral status" (read:
  the protected-branches page),
  `advisory core` is `skipped` on 100 of the newest 100 pushes,
  so requiring it would pass every push without examining anything.
  It can be built,
  and it delivers nothing.
- **A hosted gate for every wrapper-touching push under the one-gate rule.**
  About 105 wrapper-touching pushes a day (measured:
  111 of 399 push ranges) at 18.7 to 38.6 minutes each is 33 to 67 job-hours a day,
  one to four of the twenty slots.
  It can be built,
  and the owner's rule does not want it:
  the rule asks for one gate per batch and says a merge needs no gate,
  and a gate on a push holds no merge.
- **A finished check on most pushes with `cancel-in-progress: true`.**
  The setting is one line and can be built;
  at 476 seconds of job and the sample's gaps it starts 400 runs,
  cancels 351 and finishes 49 (this round's arithmetic),
  so it delivers a verdict on 49 pushes of 400.

An unmeasured tight fit:

- **A guest arm beside the gate's containers in one 16 GB job.**
  One measured arm's guest charge,
  7.98 GiB,
  plus 6.6 GiB of container peak is 14.59 GiB against the trial's 14.57 to 14.80 GiB of `MemAvailable`,
  which leaves nothing at the fourth run's figure and 0.16 GiB at the third's,
  for QEMU's overhead,
  the shell steps and the page cache (measured:
  the trial's `MemAvailable`,
  the gate's peaks and the guest's charge;
  inferred:
  the sum is too close).
  No measurement here settles it either way.

Combinations that look sealed and are not:

- question 1a's option 1 with `cancel-in-progress: true`:
  reachable,
  and its arithmetic is 400 starts,
  49 finishes and 50 job-hours,
  which is why the setting is not taken (see "Two settings this file records with the veto open").
- question 1a's option 4 with `cancel-in-progress: true`:
  also reachable,
  and there the cancel almost never fires,
  because 3 or 4 runs a day rarely overlap.
- question 4's option 2 with a hosted gate:
  a required check and a hosted batch gate are separate settings on separate files,
  and both can exist.

## What this round did not measure

- Anything on a hosted runner:
  no workflow was dispatched,
  no file under `.github/` was edited,
  and no hosted guest was tried.
  Every GitHub-side figure here is a read of a run that already existed,
  with the command and the time it was read.
- Whether a green advisory run is reachable now that every task reports its own result.
  Run `46328522201` is the nearest,
  and three reds of the repository's own state stand in its way,
  named in "What still keeps the profile red".
- Whether the linter's `run_directive_tests::semantic_findings_follow_the_same_directive_rules`
  still fails at this revision;
  that needs a run of the linter's own suite,
  which this round did not start.
- Whether a green gate is reachable on a hosted runner:
  both hosted runs that ran the suite were red.
- Whether the one failure that repeated on a hosted run is the wrapper's or the runner's.
  Five local gates ran the same test at five commits of 2026-11-29 and it passed in 0.550 to 0.618 seconds each time,
  which is not the same-commit measurement the question asks for.
- Whether OpenZFS builds and loads in a nested guest on a runner,
  and how long its recipe takes there.
- Whether a required status check refused the release bot's bump,
  which needs a write.
- How much of the 2026-11-27 out-of-memory came from gates rather than guests.
- Whether the owner's Actions notification setting is on,
  which is an account setting and not a repository one.
- How a green advisory run's length compares with the red ones,
  which is what question 1a's figures wait for.

## Gate reads of this proposal

Four,
all same-vendor second passes,
as the status says.
What the fourth found is carried in this file under "What the fourth gate read found",
finding by finding,
with what this revision did about each,
because that folder expires a day after its last change.
The first three are kept outside the repository and expire the same way;
what this revision took from the third is its corrections to the figures,
which stand here without its text.
An earlier revision's changelog does not belong in a proposal the owner reads to decide;
what this revision changed is in the report of the run that made it.

The arithmetic behind every admission figure is in this folder,
and reruns with `node` and no other input:

- `github-hosted-runners-for-package-checks-and-a-guest-evidence/advisory-core-newest-400-push-arrivals-2026-11-28.json`,
  the 400 runs read from GitHub at 2026-11-28T07:51-05:00;
- `github-hosted-runners-for-package-checks-and-a-guest-evidence/admission-arithmetic-over-those-arrivals.ts`,
  the rules and the group,
  with its model in its header;
- `github-hosted-runners-for-package-checks-and-a-guest-evidence/admission-arithmetic-output-at-401-476-and-557-seconds.json`,
  what it printed,
  which is what this file quotes,
  and the file the length figures of 1a are rerun against.

Two checks of this file are in the same folder,
and both are read-only and rerun from the repository root:

- `github-hosted-runners-for-package-checks-and-a-guest-evidence/check-cited-lines.ts`,
  which reads every `path:line` citation this file makes out of its prose and confirms the file and the line exist,
  and whose last run found sixteen citations and no failure:
  `node doc/planning/github-hosted-runners-for-package-checks-and-a-guest-evidence/check-cited-lines.ts doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md`;
- `github-hosted-runners-for-package-checks-and-a-guest-evidence/check-quotations-in-their-record.ts`
  with `github-hosted-runners-for-package-checks-and-a-guest-evidence/quotations-of-records.json`,
  which finds every passage this file quotes from a record of this repository in that record,
  with whitespace collapsed,
  and whose last run found forty-seven of forty-seven in their record and in this file,
  given the page and the list as its two arguments.

[owner answers]: ../decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md
[oomd record]: ../troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md
[owner answers 29]: ../decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md
[linter record]: ../planning/repository-linter-stays-at-zero.md
[placement record]: ../planning/git-policy-cli-where-the-typescript-unit-tests-and-lint-run.md
[releases record]: ../decision/releases-run-in-ci.md
[merge bar record]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[ovh record]: ../decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md
[platform comparison]: ../troubleshooting/depot-ci-versus-github-runner-platforms.md
[runners reference]: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
[concepts page]: https://docs.github.com/en/actions/concepts/runners/github-hosted-runners
[events reference]: https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows
[triggering page]: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/trigger-a-workflow
[protected branches]: https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches
[notifications page]: https://docs.github.com/en/actions/concepts/workflows-and-actions/notifications-for-workflow-runs
[concurrency page]: https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency
[limits page]: https://docs.github.com/en/actions/reference/limits
[ci caching record]: ../decision/ci-caching.md
[depot adoption record]: ../decision/depot-ci-adoption.md
[base distro record]: ../decision/container-base-distro.md
