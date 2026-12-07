# Why a rented gate's call ignored its checks, and what its exit status counts now

Unapproved and non-final:
the owner declares completion.
This page records one defect and its mend;
it is not a gate's result and no release waits on it.

## What a round met

Two faults of one call,
both met by the whole gate of 2026-12-06 on a rented machine,
whose record is `doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`:

- the package's `test:unit` check answered exit 1 on that machine,
  the call printed `check test:unit: exit 1`,
  and the call still exited 0;
- the report printed `gate wall time: not shown by this run` and `gate status: not shown by this run`,
  for a run whose suite and Clippy had both finished.

## Why the call ignored the three checks

The call's last line was the whole rule,
and it stood at lines 288 to 290 of `bin/native-rented-gate.ts` before this round:

```ts
  if (options.step === 'checks')
    return status;
  return ((status === 0) && pidNamespaceControlsRan({ gateText, },)) ? 0 : 1;
```

`status` is the status the machine's own script exited with,
from `runTheGate` in `bin/native-rented-gate-run.ts:149`,
which is the gate program's status and nothing else.
`pidNamespaceControlsRan` reads the four controls' count line,
in `bin/native-rented-gate-summary.ts:323`.
The three TypeScript checks were printed by `checkLinesOf`,
at `bin/native-rented-gate-summary.ts:346` before this round,
and their answer never reached the call's own status:
only a `checks` call answered with the script's own read-back of their marks,
because the three are that call's whole subject.

The checks' answers had a producer and no reader on this route.
Each check writes its mark as it ends,
in `checksStartLinesOf` at `bin/native-rented-gate-script.ts:321`:
`<the machine's epoch second> CHECKS-END: <the check's name> <the status it ended with>`.
The workstation route reads the answers' folder a check writes under `--results-directory`,
whose files are in `bin/native-check-answers.ts`,
and a rented machine cannot use that folder:
the checks there are started as their tasks' own lines,
because a machine reached over SSH has no user manager for the scopes `native:ts-checks` puts each check in,
as `CHECK_PROGRAM_WORDS` in `bin/native-rented-gate-script.ts:116` states.
So the marks were the only answers a rented call could count,
and nothing counted them.

## Why the end-mark line was absent

The script writes the run's end mark into the gate's own log as its second to last line,
in `gateScriptOf` at `bin/native-rented-gate-script.ts:416`:

```sh
printf '%s %s%s\n' "$(date +%s)" 'GATE-END=' "$gate_status" | tee --append /home/ubuntu/git-policy-cli-rented/rented-gate.log
```

It then exits with that same status,
so the call's own status of 0 proves the script reached it:
the line was written on the machine.
The call read the log with one `mvm exec <machine> -- cat <path>`,
from `readMachineFile` at `bin/native-rented-gate-run.ts:272` before this round,
and that output is one command's standard output,
captured by `runGateCommand` with `maxBuffer: captureLimitBytes`,
which is `bin/native-gate-run.ts:243` and the constant at `:21`,
16 MiB.
`captureHostCommand` answers with that capture's standard output alone,
at `bin/mvm-guest-step-command.ts:838`,
so a status and a standard error are both dropped,
and a read the bound cut is read as a whole file that stops early.
The report's reader then found no line starting with `GATE-END=`,
in `stageLinesOf` at `bin/native-rented-gate-summary.ts:237` before this round,
and printed `gate status: not shown by this run`.

That the log was cut there and not written short is what the other figures say.
The report printed the image build's and the compile's lengths,
which are read from the log's first lines,
and the stage boundaries it names are before the suite,
while the same gate's end mark was missing.
The alpha.61 gate of 2026-12-04 printed `gate status: 1` and `gate wall time: 802 s`,
from the same call on the same backend,
and its suite stopped at 10,050 tests of 13,770;
those figures are in `doc/the-gate-after-the-release-of-0.6.1-alpha.61-2026-12-04.md`,
and the alpha.63 suite ran all 14,033.
This round did not measure that log's size:
it lived in a scratch folder that expires a day after its last change.

## The mend

- **The three checks are counted.**
  `bin/native-rented-gate-verdict.ts` is new.
  `checksAnswerLinesOf` reads the marks and answers one line per check of `RENTED_GATE_CHECK_TASKS`,
  in the order `bin/native-rented-gate-script.ts` starts them,
  and `gateVerdictOf` answers one whole gate's status.
  A check that ended non-zero,
  one `timeout` stopped at the deadline it was given,
  which is status 124,
  one that never wrote a mark,
  and one whose mark names no status are each printed as not green,
  and each of them leaves the call red.
  The call prints those lines where it printed the marks before,
  so a reader still sees `check test:unit: exit 1`,
  now followed by `, so this gate is not green`.
- **The status line shows the run's status whenever the run finished.**
  `gateStatusLineOf` in `bin/native-rented-gate-summary.ts:202` reads the end mark,
  and when the log holds none it says from the log what ended the run:
  that log's last line and the last step the machine marked,
  from the timeline `RENTED_GATE_TIMELINE` at `bin/native-rented-gate-script.ts:173`,
  which the call now reads as a fourth file.
- **A file the call reads is copied out and not printed.**
  `readMachineFile` in `bin/native-rented-gate-run.ts` uses `mvm pull` and reads the copy,
  which is the package's README's own advice for a large file,
  "redirect large output to a file in the guest and fetch it with `mvm pull`".
  The copy lands in the machine's log folder under a name no other read can be at,
  and it is removed as soon as its text is in hand.
  The four files are read once,
  and the lengths the call prints come from the texts themselves,
  where four more reads used to run for the same figures.
- **Two calls of one machine keep their lines apart.**
  A `gate` call and a `checks` call both streamed into `rented-gate-stream.log`,
  so each could read the other's lines and the other's status line,
  which is the shape issue 6863 recorded for the everyday actions.
  `runTheGate` and `runTheChecks` now name that log with the call's own token,
  as `actionLogOf` and `prepareLogOf` already do,
  through `gateStreamLogOf` in `bin/native-rented-machine-log-names.ts`.
  The whole package's `test:unit` met it:
  two files drove the same step-file name at once,
  and one call read the other's page.
- **The whole rule is in one place.**
  `main` now ends with `gateVerdictOf({ gateRunStatus, controlsRan, checksPassed })`,
  and a `checks` call ends red when its own script said so,
  or when a check's mark is not zero.

- **A checks call reports no gate.**
  The log,
  the samples
  and the timeline are written by a `gate` call's script,
  and a machine a gate has run on holds that run's.
  So a `checks` call printed another run's stages and another run's status as its own,
  which is the shape this round mended.
  A `checks` call now reads its three checks' log alone and prints their three answers,
  and a `gate` call reads all four.

## Where the controls are

`package/git-policy/cli/bin/native-rented-gate-verdict.unit.test.ts` drives the call itself,
which is `main`,
against the package's stand-in `mvm`,
whose answer to a read of the machine's own file is the fixture's own text.
Each case writes the marks,
the end mark,
the timeline and the streamed status line,
the way their producers write them,
and reads the call's exit status and its lines:

- a red check of three:
  the call exits 1 and names it;
- a check the deadline stopped:
  named with its 124 and the deadline;
- a check that left no answer:
  named and counted red;
- a red gate program with three green checks:
  still 1;
- a log with no count of the four controls:
  still 1;
- a log with the end mark:
  `gate status: 0` and a wall time;
- a log without one:
  the last line and the last marked step are named;
- a `checks` call with one red check:
  1 and the check's name.

`bin/native-rented-gate-script.unit.test.ts` has the case
`writes every check's own end mark with the status it ended with, a red check's included`,
and it now reads that fixture's log through `checksAnswerLinesOf`,
so the mark a red check writes is also read the way the call reads it.

The stand-in `mvm` learned the two reads a call makes of a machine's own files,
which are `mvm pull` and `mvm exec -- cat`,
and the page a follower asks for,
each answered from a folder the case names:
without that,
no test could drive a whole call as far as its verdict.

## What this page rests on

The source lines named above,
read in this round's worktree;
the two gate records of 2026-12-04 and 2026-12-06,
and the account of what the alpha.63 call printed,
which the round's own brief gives;
and the kept logs of the controls,
which the round that ran them named in its report.

The alpha.63 log's own size is not measured here,
and no figure on this page is the machine's.
