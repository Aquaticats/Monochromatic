# What a one-shot run says when its machine may still stand

This page records what `mvm run` does when the destroy of its throwaway machine cannot confirm that the machine is gone,
what it rests on,
and what was left alone.

## The state before

`mvm run` makes one machine,
runs one command in it,
and destroys it.
A destroy of this package returns only once it has seen its machine gone,
so a destroy that failed leaves a machine that may still stand.
On a rented backend that machine still bills.

Until this round,
`src/backend/ephemeral-run.ts` caught that failure in the teardown and wrote one `info` record,
which says nothing a person acts on and which the run's own status did not reflect:
the run ended with the guest command's own status,
so a run whose machine might still stand read as a success whenever the command had succeeded.
The record also went to the logger's console sink,
which writes `info` to standard output,
where a caller may be reading the guest command's output.

The line is `src/backend/ephemeral-run.ts` line 241 on the branch this round started from;
issue 6902 named it as line 234,
which is the `catch` line above it.

## The sentence

A teardown that fails now writes one sentence to standard error:

```text
# package/mvm/cli/src/machine-may-still-stand.ts
mvm: the destroy of mvm-ephemeral-a8b127a6 did not confirm it gone, so the machine may still stand, and still bill if it was rented; run `mvm --backend ovh list` to see the machines this backend holds, and `mvm --backend ovh destroy ephemeral-a8b127a6` to end it
```

It names three things:
the machine's label as the provider knows it,
which is the run's own random name behind the `mvm-` prefix every machine of this tool carries;
the command that lists the machines of the backend the run used;
and the command that ends this one.

Both commands carry the backend's word because `mvm` refuses a command that names no backend,
and the backend's kind therefore travels with the four operations a one-shot run is given (`EphemeralOps.kind`).

The sentence is written rather than logged:
it has to reach a reader whatever the log level,
it has to stay off standard output,
and the guard's disposal,
the signal handler's teardown and the run's own answer all reach the same teardown,
so each of those paths says it once.

What the destroy itself answered stays in the log record the teardown writes,
which names the provider's own status word where the backend has one.

## The status, and what else the package uses

A run whose guest command succeeded and whose destroy did not confirm the machine gone ends with status `3` (`MACHINE_MAY_STILL_STAND_EXIT_STATUS`).
No other status of a one-shot run means that:

- `0`:
  the machine is confirmed gone,
  and the command succeeded;
- `1`:
  `mvm` reporting a failure of its own,
  which is what every refusal and every thrown failure ends with,
  and what a `mvm destroy` that stops part-way ends with;
- `130` and `143`:
  a run a `SIGINT` or a `SIGTERM` ended,
  which is the signal's own action on the process;
- any other status:
  the guest command's own,
  and `128` plus a signal number when a signal ended that command inside the guest.

`mvm-scan-a-branch` gives `1` and `2` meanings of its own,
but it is a different command,
and no command of `mvm` itself gives `3` a meaning.

When the guest command failed,
the run keeps that command's own status and prints the sentence anyway.
That is the cheaper of the two choices:
a caller that reads the status of the work it asked for is not lied to,
and the sentence on standard error is what says a machine may stand beside it.
What a caller can tell apart:

- a status of `3` with the sentence on standard error is a machine that may still stand and a command that succeeded;
- a nonzero status that is not `3` with the sentence is a command that failed and a machine that may still stand;
- a status of `3` with no sentence is a command that itself exited `3`,
  whose machine is confirmed gone.

So the status alone does not settle the last two apart,
and the sentence is what does.
A caller that reads only statuses still never reads a run whose machine may stand as a success,
which is what issue 6902 asked for.

## What it rests on

The control is `src/a-run-whose-destroy-could-not-confirm-says-so.unit.test.ts`,
which drives the built `mvm run` against this package's stand-in libvirt,
in a sandbox with a disposable home and a stand-in `qemu-img`.
It has three cases:

- a destroy that cannot confirm,
  which must print the sentence on standard error and end `3`;
- the same beside a guest command that failed,
  which must print the sentence and keep the command's own status;
- a destroy that confirms,
  which must end `0` with no sentence,
  and which is the case that must not move.

The stand-in's refusals are its own words,
not captures:
this host runs no `virsh` outside `mvm`.
The `qemu-img` stand-in writes the disk file and touches no image.
No libvirt domain and no guest exists in any arm.

The control was committed red before the fix (`b99a4af576`):
`expected '' to include 'did not confirm'`,
1 passed and 1 failed.
It is green after it,
3 passed.

## What was left alone

`run_in_vm` of `package/mcp/mvm` reaches the same helper through `backend.run`,
and it reads only the command's output and the machine's size line.
A destroy that cannot confirm therefore says nothing to an MCP client beyond what it said before.
Changing that is a change to another package,
which this round's brief does not allow,
so it is named here and in the round's report.

`RunOutcome.machineGone` is optional for the same reason:
a backend outside this package implements `run` too,
and a caller has to read an absent answer as a machine whose fate is unknown.
Every backend of this package answers it.

The one-shot run's dispatch moved from `src/cli.ts` to `src/run-command.ts`,
beside `src/destroy-command.ts`:
the command is the only place that knows both what a caller reads and what a process status means,
and `src/cli.ts` stood within a few lines of its limit.
