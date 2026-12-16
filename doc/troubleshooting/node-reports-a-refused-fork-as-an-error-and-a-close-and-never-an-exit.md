# Node reports a refused fork as an `error` and a `close`, and never as an `exit`

## Symptom

A test that starts a program of its own,
and judges that program by how it ended,
waits out its whole patience for a program the kernel refused to start,
and then blames its own bound instead of naming the refusal.
`package/git-policy/cli/bin/mvm-guest-detached-script.unit.test.ts` read a bound of 60,000 ms that way
in the package's `test:unit` run,
with the `error` registration of its own wait taken out again:

```text
[error] [mvm-guest-detached-script-red-arm] [FAIL] (60.9s)
Error: says at once that a driver program the kernel refused to start was never started
Caused by: AssertionError: expected 'this case waited 60000 ms for the dri…' to contain
  'the driver program was never started'
```

## Root cause

`child_process.spawn` reports a fork the kernel refused through the process's `error` event,
with the kernel's own answer,
`EAGAIN` for a task bound and `EACCES` for a program with no execute bit,
and through `close` with status minus eleven,
which is the value Node uses for a child that never ran.

It emits no `exit` event at all.
A wait built on `exit`,
which is the shape every bounded wait in this repository has,
therefore never settles for such a child:
only the case's own timer ends the wait,
and the sentence it reports is about its own bound.

## Verification

Measured 2026-11-30 on this host with Node `v26.13.1`,
inside a `systemd-run --user --scope` at `TasksMax=60` whose task bound was filled on purpose,
so the kernel refused every later fork.
The room is filled first,
then each stdio shape is started and its events are read two seconds later:

```ts
const child = spawn(process.execPath, ['--eval', 'console.log("ran")'], { env: process.env, ...options });
child.on('error', (error) => { events.push(`error ${String(error.code)}`); });
child.on('exit', (code, signal) => { events.push(`exit code=${String(code)} signal=${String(signal)}`); });
child.on('close', (code, signal) => { events.push(`close code=${String(code)} signal=${String(signal)}`); });
```

```text
pipes: pid=undefined exitCode=-11 signalCode=null events=error EAGAIN; close code=-11 signal=null
ignore: pid=undefined exitCode=-11 signalCode=null events=error EAGAIN; close code=-11 signal=null
pipes detached: pid=undefined exitCode=-11 signalCode=null events=error EAGAIN; close code=-11 signal=null
```

Every stdio shape answers the same three facts:
`pid` is `undefined`,
the `error` event carries the kernel's answer,
`close` carries minus eleven,
and no `exit` is ever emitted.

The same refusal reaches the package's own step code,
which builds its refusals from that `error` event (`bin/mvm-guest-error.ts`):
a run of the package's unit files on 2026-11-30 printed `the start refused: spawn mvm EAGAIN`
from `bin/mvm-guest-detached-script.unit.test.ts`,
in a harness log under `~/temp/agent/module-test-logs`,
which is a scratch path that expires a day after its last change.

## What the repository does about it

A wait for a program a test started listens for the start's own refusal as well as for the end,
and names which of the two happened:

```ts
child.once('exit', function exited(code, signal) { resolve({ kind: 'ended', code: code ?? NO_STATUS, signal: signal ?? '' }); });
child.once('error', function refused(cause) { resolve({ kind: 'refused', cause }); });
```

The refused branch answers `the driver program was never started: spawn … EACCES`,
which is the kernel's answer and not the case's bound.
A child whose `error` event nothing listens for is worse than a lost sentence:
an `error` event with no listener ends the whole process the test runs in,
so one refused start takes every other case of that file down with it.

`package/git-policy/cli/bin/mvm-guest-detached-script.unit.test.ts` holds the control
(`says at once that a driver program the kernel refused to start was never started`),
shown red at 60.9 s by that removal above,
and green in 628 ms with the registration in place.

## What does not work

- **Reading `pid === undefined` alone**:
  it is true of a refused start,
  but it answers in the same tick as the start,
  so the kernel's answer is not yet there,
  and the sentence cannot name it:
  `EAGAIN` for a task bound,
  `EACCES` for a program with no execute bit,
  and `ENOENT` for a program that is not there.
- **Adding `close` to the race instead of `error`**:
  `close` also comes after a successful run,
  so it cannot be told from an end that already answered,
  and the `error` event is what names the refusal.
- **Treating a refusal as a slow start**:
  the four sentences the rounds' logs hold for the two guest-driver files,
  which are `spawn mvm EAGAIN`,
  `the driver program was started without a process number`,
  `ENOENT: no such file or directory, open '/proc/<pid>/task/<pid>/children'`,
  and `the driver program exited -1 and printed:`,
  are what reading a refusal as a slow end looks like,
  and none of them says what happened.

## Upstream filing decision

No filing is proposed.
The behaviour is Node's documented contract:
a child that could not be spawned reports an `error` and no `exit`,
because `exit` describes a program that ran.
