```text
  NAME: git-policy-cli-the-two-guest-driver-unit-files-report-green-in-the-package-unit-suite
  KIND: fix
  ISSUES: 6728
  TITLE: The two guest-driver unit files report green in the same `test:unit` run as the rest of the package, with the measured cause of their in-suite failure named in the package's records
  CPU: 400
  MEMORY: 12G
  QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
  QUOTE: package/git-policy/cli/bin/mvm-guest-detached-script.unit.test.ts :: Milliseconds a case waits for the driver program to end.
  REPORT: the measured cause and the run shape that made the failure common; each arm's output; what changed and why that removes the cause; the `test:unit` run in which both files reported green, with its counts; what you did not verify, and why
```
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`,
written in Rust,
with a set of TypeScript programs beside it under `package/git-policy/cli/bin/` that drive its guest runs.
`mise run //package/git-policy/cli:test:unit` runs every `*.unit.test.ts` file of the package,
one node process per file,
in parallel (the root task template `test:unit`,
`mise.toml:498`,
which the package's task at `package/git-policy/cli/mise.toml:259` extends).
The package's own `native:ts-checks` task runs that and `lint:types`,
each in its own capped scope
(`package/git-policy/cli/mise.toml:88`).

Two of those files test the shared steps every guest driver runs,
against a stand-in `mvm` on a fixture's own search path,
so no guest is started:

- `package/git-policy/cli/bin/mvm-guest-step-command.unit.test.ts`,
  719 lines,
  whose controls start the driver as a program of its own because a signal's disposition belongs to a whole process.
- `package/git-policy/cli/bin/mvm-guest-detached-script.unit.test.ts`,
  385 lines,
  which starts a driver program of its own per case and reads its end through its own bound of
  60,000 ms (`Milliseconds a case waits for the driver program to end.`,
  `:38`),
  throwing `the driver program exited <number> and printed: <what it printed>` at `:308` when it ends nonzero.

What issue 6728 saw,
in its own words:

```text
`mise run //package/git-policy/cli:test:unit` fails on files the rounds report did not touch, and a different one each run.
…
What was seen: the rounds report the failure as `a spawned driver program exiting -1 and printing nothing`; measured here on main (`059db1f982`, fetched 2026-11-30) in a capped scope, `node --test --test-timeout=240000 bin/mvm-guest-detached-script.unit.test.ts` in the package folder ends 0 with `pass 1`, `fail 0` in 60,252 ms, so the file passes when it is the only one running.
```

and what it asks:

```text
Done would be a measured cause, named in the package's records, and a suite that reports both files green in the same run.
```

A control's failure in this package is a contention or ordering defect until it is measured otherwise,
which is the project's own rule in `AGENTS.md`:

```text
A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
```

**The cause is not known**,
and this brief states none.
What is known is where to look:

- Neither file needs a guest;
  both start stand-in programs on a fixture's own search path.
- Both drive a program of their own,
  so both depend on how fast this host starts and ends a `node`,
  and one of them holds a bound of 60 seconds that is longer than its whole file's own run.
- This round ran the two files alone,
  through node in a capped scope,
  and both passed:
  `node --test --test-timeout=240000 bin/mvm-guest-detached-script.unit.test.ts bin/mvm-guest-step-command.unit.test.ts`
  reported `tests 2`,
  `pass 2`,
  `fail 0`,
  `duration_ms 60550.607247`,
  with `bin/mvm-guest-detached-script.unit.test.ts (60537.761871ms)` and
  `bin/mvm-guest-step-command.unit.test.ts (30660.714129ms)`.
  So the failure appears only with the package's other unit files in the run,
  and the file that took 60 seconds is the one to explain first.
- The shared steps these files test were changed at `39e22d0fcf` (2026-11-29T19:36:14-05:00,
  "a guest driver watches its signals from before it starts a step"),
  which added a watch to `bin/mvm-guest-live-steps.ts` and `bin/mvm-guest-step-command.ts`
  and added cases to the first file.
  The issue was measured at `059db1f982` (2026-11-30T04:21:27-05:00),
  which holds that commit.
  Whether it is the cause is not known,
  and measuring that is yours.

## Your task

One thing:
the cause,
measured,
and both files green in the same suite run.

1.  **Find the cause by measurement,
    not by reading.**
    The suite the issue names is the whole TypeScript unit suite of the package,
    so a shape that runs a smaller union of files while keeping the thing that makes
    the failure appear is what you want first:
    the failing pair with a handful of the files that run beside them,
    the pair under a run that saturates this host's processors,
    a trace of the driver program's exit and of every child it started,
    or a delay planted in the driver's own start.
    A loop that runs one file dozens of times to catch a rare failure is banned as synthetic load;
    find a shape that makes the failure common with a few arms,
    which is what this repository's rules ask.
    Name in your report what each arm ran,
    what it printed,
    and which difference between the arms moved the failure.
2.  **Fix the cause,
    and nothing else.**
    Whatever the cause is:
    a fixture that two cases share,
    a case that reads another case's scratch folder or process,
    a child whose streams outlive its case,
    a bound sized from this host's speed rather than from the code's promise,
    or a program the stand-in leaves running.
    The fix must make both files pass in the suite as the suite runs today:
    default concurrency,
    no skipped case,
    no serialised package suite,
    and no longer path from the suite to a green.
    Where the cause is another program's behaviour and not these files',
    the file's own fixture must be made independent of it,
    and that program's behaviour goes in a troubleshooting record.
3.  **Name the cause in the package's records**,
    under `package/git-policy/cli/doc/`,
    in the register of the files already there:
    what the failure was,
    what showed it,
    and what change removes it.
    Where the cause is a defect or a quirk of another program,
    the record of it belongs under `doc/troubleshooting/`
    (rule `DL3` of `AGENTS.md`),
    and the package's record names it and points there.
    Any control you add to hold the cause is shown red first:
    it fails against the code as it stands.

## What the build has to meet

- **Each control shown red first**,
  with its red output quoted:
  a control that holds a fix you make,
  and any control that makes the failure common enough to see.
  Rule `GFP` of `AGENTS.md` binds every control:
  a guard test proves nothing until it has been shown to fail.
- **What a person sees afterwards**:
  one run of the package's unit suite in which both files report green,
  named with their own passing lines and the suite's counts,
  quoted whole in your report.
  A green that is only a smaller run is not this:
  the issue asks for the same run.
- **Once,
  after your last change**,
  each in its own capped scope,
  with its output quoted:
  `mise run //package/git-policy/cli:test:unit`,
  and `mise run //package/git-policy/cli:lint:types`,
  or `mise run //package/git-policy/cli:native:ts-checks`,
  which runs both in their own scopes
  and refuses a pass that reports no suite.
  Read that task's own description in the package's `mise.toml` before you use it.
  A run of the two files alone is worth quoting beside the suite's run,
  never in its place.

## How this package's code and tests are written

`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` and
`.agents/skills/testing-practices/SKILL.md`;
read the guide whole before your first edit,
and the skill where the file you change is a TypeScript test.

## What your report must say

The measured cause,
in one sentence,
with the arms that showed it and what each printed;
what changed,
and why that removes the cause rather than hiding it;
each control red and then green,
with the red output;
the one whole-suite run in which both files reported green,
quoted with its counts;
the record you wrote and where it stands;
what you did not verify,
and why;
anything you decided that this brief did not decide,
with the way not taken and what each costs.
