# Node ends a signal it has no listener for before a handler can be installed

## Symptom

A Node program installs a handler for `SIGINT` or `SIGTERM` a few milliseconds too late,
and the signal ends the process silently:
no handler line,
no stack,
and nothing of the program's own running work stopped.

In this repository the shape was a guest driver.
`package/git-policy/cli/bin/mvm-guest-step-command.unit.test.ts`'s case "a signal that ends a driver" failed
inside the package's whole `test:unit` run and passed alone,
with either of two observations:
`AssertionError: expected '' to include 'git-policy guest step: SIGTERM'` at `mvm-guest-step-command.unit.test.ts:559`,
which is a driver that ended by the signal and said nothing,
and `AssertionError: expected false to equal true` at `mvm-guest-step-command.unit.test.ts:558`,
which is the step command that driver started,
still running after the case's 30 s bound.

Those two observations are two sub-cases of one window of the product,
described in `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"The kernel lists a step command before the driver has recorded it".

## Root cause

Two facts of Node's process and signal machinery meet in that window.

The kernel lists a forked child from the moment it is forked,
while `spawn` answers its caller only once the child has been exec'd:
libuv forks,
runs the child's own initialisation and `execvp`,
and the parent's `spawn` returns when that handshake completes.
A program inside `spawn` runs no line of its own,
so nothing of it can record the child while the child is already in the process table.

A JavaScript listener is also not what the kernel acts on before the program asks for one.
`process.on('SIGINT', …)` is what makes libuv catch the signal and queue it for the event loop,
and until that call the disposition is Node's own,
so a signal there ends the process at once with no JavaScript run at all.

Measured on this host with Node `v26.13.1`,
the three quantities of that window:

- a plain `node some-file.ts` holds `SigCgt: 0000000100004402`,
  which is `SIGINT`,
  `SIGSEGV` and `SIGTERM`,
  and adding a `SIGHUP` listener makes it `0000000100004403`,
  so Node's own startup already catches `SIGINT` and `SIGTERM` and a program adds `SIGHUP`.
- a `detached: true` fork whose child writes `date +%s%N` before exec'ing `sleep` ran that first command
  1.7 ms to 4.6 ms after `spawn` answered,
  over 20 forks.
- in the driver under test,
  `spawn` itself took 2.2 ms and 7.8 ms from the module's last line before it,
  and the module recorded the step 0.38 ms after `spawn` answered.

A step command is therefore in the process table for 2.6 to 8.2 ms before the line that records it can run,
and a signal in that stretch is acted on by Node's own disposition:
the process ends,
the handler never runs,
and the forked child keeps running.

An earlier reading of this was wrong,
and the measurement that disproved it is worth keeping:
"`spawn` answers at the fork,
so the child is not yet listed" is false,
because `spawn` answers after `execve` while the kernel lists the child at the fork.

## Verification

Node `v26.13.1`,
`--input-type=module-typescript` and `--eval`,
on this host,
under a capped `systemd-run` scope.

The disposition a program holds,
and what one listener adds:

```sh
cat > mask.ts <<'EOF'
import { readFileSync } from 'node:fs'
const mask = () => /^SigCgt:\s*([0-9a-f]+)$/m.exec(readFileSync('/proc/self/status','utf8'))![1]!
console.log('plain', mask())
process.on('SIGTERM', () => {})
console.log('after SIGTERM listener', mask())
process.on('SIGHUP', () => {})
console.log('after SIGHUP listener', mask())
EOF
node mask.ts
```

```text
plain 0000000100004402
after SIGTERM listener 0000000100004402
after SIGHUP listener 0000000100004403
```

The window between the fork and the parent's next line,
read from the child's own side:

```ts
const child = spawn('/bin/sh', ['-c', `printf '%s' "$(date +%s%N)" > ${stampPath}; exec sleep 600`],
  { detached: true, stdio: ['ignore', sink, sink] });
const afterTheSpawn = Date.now();
// later: the child's own stamp minus afterTheSpawn was +1.686 ms to +4.646 ms over 20 forks
```

The product's own behaviour,
with a 200 ms delay planted between the fork and the record,
which is what a descheduled host does inside that stretch.
The plant is `Atomics.wait` on a word nothing sets,
so it spends no processor:

```text
before the fix, SIGTERM sent 1 ms after the kernel listed the step:
  said: ''   step still alive at the 30 s bound: yes   driver ended 3 ms after the signal
after the fix, the same plant and the same signal:
  said: 'git-policy guest step: SIGTERM, so this run stopped every step command it had started and still had running: sleep 600 (process group ...)'
  the step's group gone with the driver, which ended 191 ms and 206 ms after the signal, in two interleaved rounds
```

What works cleanly is a handler installed before the fork:
a `SIGTERM` that arrives while the program is inside `spawn` is then held by libuv,
and it is dispatched once the program's own line has run,
so the handler finds the child recorded.

What fails is any ordering that records the child first and installs the handler after it:
a handler installed after `spawn` answers cannot cover the signal that arrived before it,
and a program cannot install one inside `spawn`,
because no JavaScript runs there.

## Verified workarounds

Keep the handler on for the whole stretch a child's life covers,
and not only for the wait after it:

```ts
using watching = keepTheWatchWhileAStepStarts();
const child = spawn(program, argumentWords, { detached: true, stdio: 'ignore' });
```

Tradeoffs:
a signal that arrives before the child exists now reaches a handler instead of ending the process,
so the handler must cope with an empty list of children.
It does here,
and it says `this run had no step command still running` rather than naming a command never started.
A program that starts no child at all still keeps the default disposition of every signal,
which is what the case "a step that has already ended" in the same unit file asserts.

## What does not work

- Reading `/proc/<pid>/status`'s `SigCgt` as proof that a particular handler is installed:
  Node's own startup already catches `SIGINT` and `SIGTERM`,
  so only a signal no default covers moves that mask.
- Installing the handler after `spawn` returns,
  whichever side of the record it lands on:
  both are after the signal can already have acted,
  because no JavaScript runs while `spawn` blocks.
- Sending the signal from the child command's own first line,
  to reproduce the window from a fixture:
  the child's first command runs 1.7 ms to 4.6 ms after `spawn` answered,
  so the record has run by then.

## Upstream filing decision

No filing is proposed,
and this audit is what the decision rests on.
What was measured follows from Node's documented signal semantics and from JavaScript not running inside a
synchronous `spawn`,
so no claim about a bug is made.

1. Is it upstream's fault?
   No.
   The behaviour follows the documented contract:
   a listener is what makes a signal catchable,
   and a process with none ends the way the kernel ends it.
2. Can upstream fix it?
   Not without making every `spawn` asynchronous,
   which would break every caller.
3. Are they supporting this use case?
   Their documented answer is a listener installed before the work starts,
   which is the workaround this repository took.
4. Would the repo welcome our contribution?
   Not applicable,
   because no change is proposed.
5. Will they likely fix it?
   No signal of that,
   and none is needed.
6. Has a minimal fix been prototyped?
   Yes,
   in this repository,
   which owns the driver,
   and it is committed with its guard (`package/git-policy/cli/bin/mvm-guest-live-steps.ts`).

Nothing is filed.
The `.out-of-scope/` check and the duplicate search were not run,
because no artifact is proposed.
