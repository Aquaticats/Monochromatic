# Pi run starts of 2026-11-26 that ended without a run

Seven Pi run starts by `package/pi-shared/subagent-driver` ended without a run on 2026-11-26 between 20:28 and 21:31 -05:00,
on a host reported at load average 100 to 235 with a disk stall `some avg10` up to 92 percent (issue 6556).
Each was started again at 2026-11-27T01:20:30 to 01:20:31 and ran.

This record is unapproved and not final:
the owner declares completion (rule `SGO`).
It holds what each of the seven starts left,
which wait ended it and at what bound,
and how each fact was established.

The section "A start refused because the wrapper answered slowly" holds a later incident of the same defect,
on 2026-11-29,
with its own measurements and its own fix;
the title above names the date the record was written for.

## Where the evidence is

Each start wrote into the run folder of its round under `${HOME}/temp/agent/<round>-2026-11-26/run-1`,
with the retried run beside it in `run-2` and the launcher's own output in `starter.log`.
That scratch expires a day after its last change,
so the four journal records below are quoted here whole.

The journal quotes came from `journalctl --user --unit=<unit> --since "2026-11-26 20:00" --until "2026-11-26 22:00" --lines 200`,
read on 2026-11-27,
one unit at a time and bounded as the rules file requires.
No run folder held a copy of what the driver printed,
which is the defect the last section answers.

## The four starts that ended in 32 seconds with no summary and no standard error

The units were `restate-the-scratch-evidence-cited-by-handover-audit-research-and-package-docs`,
`restate-the-scratch-evidence-cited-by-troubleshooting-records`,
`split-mpm-shadow-cli-files-over-the-line-budget-part-3-of-3` and
`subagent-driver-worktree-launcher-skips-pnpm-install-after-the-add`.

Each run folder held one 61-byte feed line,
`{"t":1,"kind":"environment","removedNames":["ICEAUTHORITY"]}`,
and nothing else:
no `summary.json`,
no `stderr.log`,
no session.
The launcher's line for each was `{"unit":"<unit>","runFolder":"<folder>","status":1}` with no `ended` and no `turns`.

Each unit's journal says the same thing,
here for the first of them:

```text
Nov 26 20:28:12 ... Started [systemd-run] ... drive-pi-subagent.ts --run-folder=.../run-1 --working-folder=... --provider=rate-limit-fallback --model=writer --wall-seconds=28200 --turn-cap=500.
Nov 26 20:28:28 ... node[2340681]: logger file sink: No ancestor node_modules directory was found; using fallback "/home/user/.local/state/monochromatic/log"
Nov 26 20:28:44 ... node[2340681]: SecretEnvironmentUnreadableError: the .env.local.json of /home/user/Monochromatic/.claude/worktrees/<worktree> holds values of this machine's secret environment and cannot be read, so no value of it could be masked before it reached the model, and no run was started: sops could not decrypt env store /home/user/Monochromatic/.env.local.json (timeout)
```

The wait was therefore the sops decrypt of the checkout's store,
run by the store reader in
`@monochromatic-dev/env-local-json-core`,
whose bound is `SOPS_TIMEOUT_MS`,
15 000 ms
(`package/env-local-json/core/src/constants.ts`).
The driver's own process spent the first 16 seconds of each unit's 32 seconds before that read began
(the first logger line came at 20:28:28,
sixteen seconds after the unit started),
so 32.285 to 32.322 seconds of unit
runtime is a loaded host's node start plus the 15 seconds the sops child was allowed.

Nothing of this reached the run folder,
and no summary was written,
because `supervisePiRun` throws before it starts Pi
and nothing in that path wrote a record:
the thrown error goes to the unit's journal and nowhere else.

## The one that ended on a TimeoutError

`split-cargo-shadow-cli-files-over-the-line-budget-part-4-of-4`,
run 1,
ended `pi-exited-before-prompt` after
`totalMilliseconds` 169 656,
with `piStartAttempts` 1 and `piStartStoppedBy` `start-sequence-spent`.

Its feed named the exit and the reason in Pi's own words:
`{"t":168385,"kind":"exit","code":1}` then
`{"t":169653,"kind":"start_exited","attempt":1,"code":1,"reason":"DOMException [TimeoutError]: The operation was aborted due to timeout"}`.
Pi's standard error shows the abort was one of its own timers inside an extension
(`pi-plugin-neuralwatt`'s store read,
attempted twice,
the second `aborted`),
not a bound of the driver's:
the driver's start-up bound is 120 000 ms and Pi left at 168 385 ms.
The wait that refused a second start was `START_SEQUENCE_MILLISECONDS`,
one start-up answer,
120 000 ms,
already spent when Pi left.

So this start did name what Pi said,
but not the driver's bound that stopped the starts,
not how long the start had taken,
and not what to do next.

## The two that ended prompt-rejected after four minutes and a half

`issue-6398-daily-update-regenerates-manifests-and-locks-with-a-catalog-floor` and
`issue-6491-forbidden-strings-embedding-control-runs-on-a-utf8only-home`,
run 1 of each,
ended `prompt-rejected` after 272 513 and 272 451 ms with `turns` 0 and `piStartAttempts` 1.

Their feeds put the two start-up answers at their bounds:

```text
{"t":3,"kind":"environment"}
{"t":403,"kind":"secret_values",...}
{"t":120456,"kind":"state"}                       # the get_state answer had 120 000 ms, and came back at ~120 456 ms
{"t":243579,"kind":"commands","names":[]}         # the get_commands answer had 120 000 ms more, and came back at ~243 579 ms
{"t":244717,"kind":"masking_not_armed","handedOver":39,"answered":false,"commands":[]}
{"t":267707,"kind":"problem","problem":"Pi was still running 5000 ms after SIGKILL."}
```

The wait that ended each of them was `START_UP_ANSWER_MILLISECONDS`,
120 000 ms,
spent twice:
once on `get_state` and once on
`get_commands` (`src/supervise-pi-run.ts` asks them one after the other in `noteStartingState`,
each with that bound).
Because the command list never came,
`maskingIsArmedIn` had nothing to read,
and the run ended as `prompt-rejected`
with `sessionStats` `no answer in 5000 ms` (the teardown) and `feedProblem`
`Error [ERR_STREAM_WRITE_AFTER_END]: write after end`.

What those two summaries did not say:
which ask each 120 seconds was spent on,
that the bound is 120 000 ms,
that the get_state wait and the get_commands wait were the two that ended it,
and that no prompt was ever sent.

## What each start would have had to write

- For the four:
  a line naming the sops read of the checkout's store,
  its `SOPS_TIMEOUT_MS` of 15 000 ms,
  the 15 seconds it had
  waited,
  and what to do next.
  A summary could not be written where the run stopped,
  so the line has to live in the run folder
  under a name of its own,
  and the launcher has to print it.
- For the TimeoutError start:
  the bound that refused another start (`START_SEQUENCE_MILLISECONDS`),
  how long the start took,
  and that Pi left on its own error,
  not on a driver bound.
- For the two `prompt-rejected` starts:
  the ask each bound was spent on (`get_state`,
  then `get_commands`),
  the bound itself,
  how long each had waited,
  and that no prompt was sent because the masking could not be confirmed.

## What the driver writes now

Every start that ends without a run leaves `start-ended-without-a-run.txt` in its run folder,
prints the same line where the
ending is printed,
and,
when a summary can be written,
carries the same facts as `startThatEndedWithoutARun`.
The launcher prints the line from the folder,
which is what makes a start that wrote no summary say how it ended.
The package README's section "A start that ended without a run" states the shape,
and issue 6556's first half,
the bound sized from a measurement under load,
is still open:
this change measures nothing and changes no bound.

## A start refused because the wrapper answered slowly

Recorded 2026-11-29T21:00-05:00.
This section is a later incident of the same defect the rest of this record measures:
a bound read as an answer about the program it timed,
rather than about the machine it timed it on.
The title above still names the date of the incident it was written for;
what follows carries its own.

At about 2026-11-29T19:55-05:00 one launcher was starting twenty-five rounds while about forty other agent sessions ran.
The load average read above ninety and the I/O pressure `some avg10` about two thirds,
and the `git worktree add` of a start took up to eleven minutes.
Two of those twenty-five starts were refused,
and the sentence each was refused with says only this:

```text
`monochromatic-git-policy-cli --help` did not answer within 10000 milliseconds
```

The wrapper was there.
It was slow.
Its file was `${HOME}/temp/agent/pi-runs/batch-of-2026-11-29-twenty-five-rounds-that-measure-guest-builds.out`,
which is scratch and expires a day after its last change,
so the two refusals live in this section rather than at that path.

### What the question costs, and where the seconds go

Measured 2026-11-29T20:58:53-05:00 to 21:04:31-05:00 on this machine as it was found:
load average 68.02,
56.08 and 74.06 at the first run and 46.24,
49.51 and 66.18 at the second,
`/proc/pressure/io` `some avg10` 26.94 percent at the first look,
four processors.
Every arm ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=2G`,
`CPUQuota=200%`,
`TasksMax=512`,
`IOWeight=1` and `RuntimeMaxSec=900`.
Nothing synthetic was started:
these are process starts of real programs,
fifteen rounds each,
interleaved inside each round so a burst of another session's work lands on every arm.

Four arms of the question the preflight asks,
each a real program and none a stand-in
(the wrapper is the `git` of this checkout's `.cache/monochromatic-git-policy-cli-bin`,
which is the `git` a session here runs):

```text
arm            median    min     max
/usr/bin/true   2.9 ms   2.2     7.0
git --version   3.5 ms   2.5     7.7
git --help      3.2 ms   2.4     6.3
wrapper --help 54.6 ms  42.4    81.6
```

So one `git monochromatic-git-policy-cli --help` cost 16.85 times plain Git's own `--help` by the medians,
with the round-by-round ratio ranging from 8.69 to 26.18.
That was the cheap half of the evening.
Fifteen minutes later,
at 21:04:13,
the same question asked of the same binary cost this:

```text
arm                                  median      min      max
help in this worktree              1163.3 ms   904.7   1656.9
help in a folder outside any repo     5.1 ms     4.5     18.1
```

226 times the cost,
and the only difference between the arms is that one is inside this repository.
The second arm also skips the wrapper's pass over the repository's Git directory,
so 1158.2 ms of that 1163.3 ms answer is what the pass and the repository cost the answer,
and the spread of the first arm (904.7 ms to 1656.9 ms across fifteen identical rounds) is this disk.

`strace -f` on that same installed binary,
asking the same question in this checkout,
counts where the calls fall
(`strace -f -y -e trace=getdents64` and `strace -f -c -w`,
2026-11-29T21:05-05:00):

- 5,093 `getdents64` calls reading 604,712 bytes of directory entries,
  and 2,814 `openat`,
  2,813 `close` and 2,797 `fstat` around them;
- of those directory reads:
  3,699 read this repository's common Git directory (397,272 bytes),
  914 read the administrative directory of each of the ~86 linked worktrees under `.git/worktrees/` (78,560 bytes),
  and 477 read the worktree-copy journal under `.git/monochromatic-git-policy-cli-worktree-copy` (95,984 bytes),
  which is walked because it sits inside the common directory;
- plain Git's `--help` makes 14 `openat`,
  10 `fstat`,
  9 `close`,
  7 `read` and 17 `mmap` calls,
  with one `execve`;
- two `execve` calls are the wrapper's own launcher and the release it points at,
  and nothing else is started.

The pass is `meet_the_locks_of_the_working_directory`
(`package/git-policy/cli/src/native/invocation/entry.rs`),
which runs before the invocation is planned and walks the worktree's Git directory and the common one to a depth of eight,
so the first thing a wrapper invocation does on this machine is read 604 kB of directory entries of a repository it was not
asked about.
Every one of those reads can wait on a busy disk,
and none of them can be answered from a page cache that a build or another session's work has pushed out,
which is why the same question cost 54.6 ms in one quarter of an hour and 1163.3 ms in the next.

The steps between the wrapper's start and its answer,
in the order the binary takes them,
and which of them can wait on a busy disk:

1. The toolchain launcher's `execve` of the release,
   and the dynamic loader reading that release,
   which is bounded by the loader's own file cache and slow only when the release itself has been evicted.
2. `process_resolution_inputs`,
   which reads this process's own executable and this folder,
   two `/proc` and one `getcwd`,
   and waits on nothing.
3. `meet_the_locks_of_the_working_directory`,
   which is the 5,093 directory reads and the 2,814 opens above,
   plus one record written and removed in `.git/cli-git-lock-holders/`,
   and that write can wait on a busy disk for as long as the disk takes.
4. `plan_invocation` and the namespace grammar,
   which decide that the words are the help request from memory alone;
5. writing one constant to standard output.

Step 3 is the only step whose cost the answer does not need,
and it is the whole of the difference measured above.

### What the preflight asks now, and what a slow answer does

The preflight's question is unchanged:
the same `git monochromatic-git-policy-cli --help` through the same executable the session's `PATH` resolves,
judged against the same first help line,
which is why a program that merely carries the wrapper's name is still refused:
it has to print the wrapper's own line,
and the only way a program prints it is by being the wrapper or by copying it,
and a copy that answers the question as the wrapper does is the wrapper for every purpose this question has.

What changed is what a wait means
(`package/pi-shared/subagent-driver/src/git-wrapper-preflight.ts`):

- The wait for one answer is `GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS`,
  three minutes.
  The measurement beside that value is the 1163.3 ms above:
  the bound is 155 times the slowest real answer measured here,
  and the same evening's worktree adds took up to eleven minutes,
  which is the shape of a wait a busy disk gives.
  A bound below the slowest real answer is what refused the two rounds,
  so this one is far above it rather than slightly above it.
- After `GIT_WRAPPER_PREFLIGHT_SILENCE_MILLISECONDS`,
  five seconds,
  the launcher says on its standard error that the wrapper has not answered yet and that it is still waiting.
  Five seconds is four times the slowest answer measured here,
  so the line is news rather than noise,
  and it is what makes a wait visible while it happens.
- An answer that arrives late is taken:
  the sentence "`did not answer within`" is gone from every refusal,
  because a program that answered used to be refused by that sentence as if it had not.
- A wait that runs out ends the question with `GitWrapperPreflightUnansweredError`,
  whose sentence says a slow wrapper is not a wrong one,
  that this question cannot tell a slow wrapper from a program that never answers,
  and that `--wait-for-the-git-wrapper` asks again instead of ending the question.
  That switch repeats the bounded wait rather than waiting without a bound,
  so nothing waits forever even then.
- A program that cannot be run at all,
  an interpreter that is not there or a file the kernel will not execute,
  is refused as "could not be run",
  naming what the operating system said,
  because it is a fact about the program and not about a bound.

The wrapper's own answer changed too:
`wrapper_invocation::asks_for_the_namespace_help` reads the words behind Git's own global options,
and asks the namespace's grammar whether they are its help request,
and `run_an_invocation` skips the lock pass when they are,
so no spelling of a command that reads the repository is skipped.
The reader lives in the file that already reads an invocation's own words,
because the namespace's grammar file is at its 300-code-line limit without it
(`rust/max-lines`) and `src/native/invocation` is a group folder that takes no new file beside its children
(`rust/folder-uses-links`).
The same strace of the same question against a build with that change counts 3 `getdents64` and 2 `openat` calls,
against the 5,093 and 2,814 above.

### The controls

Each was shown red by removing what it guards.

- A wrapper that answers late is taken,
  and the wait said it was still waiting.
  With the announcement's callback emptied,
  both announcing controls fail
  (`expected +0 to equal 1`,
  `expected 1 to be above 1`).
- A program that is not the wrapper is still refused:
  the stand-in that answers as the system git,
  the stand-in that prints the wrapper's command word and something other than its help,
  and the stand-in that prints nothing but exits 0 all keep their refusals,
  and their sentences name what each answered.
- A wrapper that never answers ends the question with its own sentence.
  With the new error class replaced by the old one,
  the control fails on
  `expected GitWrapperPreflightError: The session was… to be an instance of GitWrapperPreflightUnansweredError`.
- `--wait-for-the-git-wrapper` asks again.
  With that branch disabled,
  the control fails with the unanswered sentence itself.
- A program that cannot run says so.
  With `could not be run` reworded back to `did not answer`,
  the control fails on that text.
- The wrapper's own skip is guarded by three controls over its reader:
  dropping the namespace-word check made `git check --help` read as the question
  (`["check", "--help"] is not the namespace's help question`),
  and replacing the grammar's answer with one spelling made `-h` read as not the question
  (`monochromatic-git-policy-cli -h is the namespace's help question`).

### What this does not decide

The wrapper's pass over the repository is skipped for the namespace help question and for nothing else,
which is a reading of "every command of any kind meets a clear repository":
a `--help` answer touches no lock,
and the next command that does still meets the pass.
Whether the pass should also stop walking the ~86 linked worktrees' own directories for every command,
which is 914 of the 5,093 reads every invocation pays,
is a question about what that pass is for and is not answered here.
The eleven-minute worktree adds measure the disk,
not this question,
and no bound in this record is sized from them beyond the margin named above.
