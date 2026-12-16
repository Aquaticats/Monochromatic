# Node 26 cannot pass on a call's bytes or its standard descriptors, so a Node program cannot stand in front of a tool

A program that is first on a `PATH`,
and that then becomes the tool it stands in front of:
such a program must hand that tool the caller's words as the caller wrote them,
and the caller's three standard descriptors as the caller set them.
A Node program can keep neither,
and both failures are silent.
Measured on Node 26.13.1 on this machine,
2026-11-30.
The guard of a run now keeps a shell in front of this program because of both failures,
and the workaround in section `Node 26 cannot pass on a call's bytes or its standard descriptors, so a Node program cannot stand in front of a tool` is the one this repository does.

## Symptom

Two failures in one program,
and neither of them reports a Node error.

- A word with bytes that are not UTF-8 arrives at the tool with each such byte replaced by `U+FFFD`:
  a word `\xff\xfe` arrives as `\xef\xbf\xbd\xef\xbf\xbd`.
- The tool reads its standard input or writes its standard output and is answered `EAGAIN` instead of waiting:
  `cat` then reports `cat: -: Resource temporarily unavailable`,
  and stops after whatever was already in the pipe;
  a megabyte written to it comes back as 65,536 bytes,
  one pipe buffer.

Both surfaced this way.
`package/cargo-shadow/cli`'s suite ran inside an agent round,
whose `PATH` puts the driver's guard first
(`package/pi-shared/subagent-driver/README.md`,
"The system service manager a run may not ask"),
and two of that crate's tests failed in files the round never touched,
once with `left: 65536, right: 1000000`,
and once with `\xff\xfe` compared against `\xef\xbf\xbd\xef\xbf\xbd`.

## Root cause

### A word that is not UTF-8 cannot be held, and cannot be put back

`process.argv` is `string[]`:
the kernel's bytes are decoded as UTF-8,
and a byte that is not part of a UTF-8 sequence becomes `U+FFFD`.
Measured on this machine:

```sh
# what Node is given for one word of two bytes no UTF-8 text can hold
node --input-type=module --eval 'process.stdout.write(JSON.stringify([...Buffer.from(process.argv[2])]))' "$(printf 'a\xff\xfeb')"
# [[97,239,191,189,239,191,189,98]]
```

Putting it back is refused by `process.execve`.
A `Buffer` in the arguments array throws
`TypeError [ERR_INVALID_ARG_VALUE]: The argument 'args[2]' must be a string without null bytes`,
from Node 26.13.1's own check in `node:internal/process/per_thread`,
and a string holding a lone surrogate is encoded as `U+FFFD` rather than as the byte it stands for:

```sh
node --input-type=module --eval 'process.execve("/usr/bin/printf", ["printf", "%s", "\udcff\udcfeA"], process.env)' | od -An -tx1
# ef bf bd ef bf bd 41
```

So a Node program has no representation of the word it was given,
and no way to hand on the word it could not hold.

### Reaching a `node:process` stream puts the descriptor behind it into non-blocking mode

A program started from a pipe inherits blocking pipes.
Node sets `O_NONBLOCK` on the descriptor it makes a stream from,
and that flag lives on the open file description,
which the caller shares.
Measured with the three-pipe shape a test harness gives a child:

```text
at the top of the module, before anything else is touched: 0:02000000 1:02000001 2:02000001
after the stderr stream was reached:                       0:02004000 1:02004001 2:02004001
```

`04000` is `O_NONBLOCK`,
and `02000000` is `O_CLOEXEC` with the read or write bit.
Merely naming `stderr` from `node:process` is enough,
and the flag is not undone when the process `execve`s another program:
the program Node becomes reads the descriptor in the state Node left it.
A read of a pipe in that state with no data answers `EAGAIN`,
and `cat` treats that as an error rather than as a wait for more.

The guard's own entry had exactly that shape.
It imported `stderr` from `node:process` to print a refusal,
and then called `process.execve`,
so the tool it became read a non-blocking pipe.
That entry is `package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts`,
and every run armed before 2026-11-30 holds links to it,
so the shape is still there to be read
(`package/pi-shared/subagent-driver/src/the-old-stand-in-entry-answers-as-main-does.unit.test.ts`
runs it and fails if its answers move).

## Verification

- Node 26.13.1 (`node --version`),
  on CachyOS,
  on 2026-11-30.
- The two measurements in section `Verification` are their own harnesses,
  each one argument and one `od` line.
- A third harness is the crate's own test that a word arrives unchanged.
  It passes a call's words through a shell that `exec`s the tool,
  byte for byte,
  and reads them back NUL-separated
  (`package/pi-shared/subagent-driver/src/the-call-a-stand-in-passes-on.unit.test.ts`).
- Catalog of words:
  a dollar sign,
  a braced name,
  a percent sign,
  a backslash,
  quotes,
  spaces,
  a line feed,
  a leading dash,
  a semicolon and an empty word all survive a Node program's hands as text,
  so only bytes outside UTF-8 fail.
- Catalog of descriptors:
  descriptors 0,
  1 and 2 are each put into non-blocking mode by Node,
  so no choice of which stream to touch avoids it.

## Verified workarounds

The one that works,
and the one this repository does:
keep the decision in Node,
and let a shell be the program that becomes the tool.

- The guard's entry answers with the real tool's path and the words to put in front of the call,
  written to a private descriptor,
  and the shell reads that answer and `exec`s the tool
  (`package/pi-shared/subagent-driver/src/the-call-a-stand-in-passes-on.ts`,
  and the entry that answers it is `package/pi-shared/subagent-driver/src/system-manager-guard-of-a-run.ts`).
- The child is given three descriptors of its own.
  Its input and its standard error are `/dev/null`,
  and its answer comes back through a pipe.
  Node may put any of those into non-blocking mode,
  and none of them is the caller's.
- Tradeoffs:
  the tool's `argv[0]` is its own path rather than the name the call used,
  because a POSIX shell cannot set `argv[0]`;
  the tool is read with `-f` and `-x` before `exec`,
  so a failure says so in the guard's own words rather than in the shell's;
  and the guard costs one shell start beside the Node start it already paid
  (`package/pi-shared/subagent-driver/README.md`,
  "What it costs").

A second shape that works,
at a cost this repository did not take:
write the guard as a compiled program,
which preserves `argv[0]` and byte-exact words naturally.
It was not taken because the guard has to be copied into a run's own folder when the run is armed,
and a compiled program would have to be built before every start
(`package/pi-shared/subagent-driver/README.md`,
"The guard a run executes is its own").

## What does not work

- `process.execve` with a `Buffer` in the arguments array is refused:
  `ERR_INVALID_ARG_VALUE`,
  quoted in section `What does not work`.
- `process.execve` with a lone surrogate to carry the byte fails too:
  it arrives as `U+FFFD`,
  measured in section `What does not work`.
- Reading the words from `process.argv` and re-encoding them:
  the bytes are already lost at that point,
  so nothing recovers them.
- Avoiding only `process.stdout` and `process.stderr` while still touching `process.stdin`,
  or the reverse:
  every one of the three puts its own descriptor into non-blocking mode.
- Undoing the flag with `fcntl` before `execve`:
  that can be done from Node through a native module,
  but it does not help the caller's other descriptors that Node has already touched,
  and it leaves the word problem untouched.

## Upstream filing decision

Nothing is filed,
and nothing needs to be.
Node's own types state both behaviours:
`process.execve?(file: string, args?: readonly string[], env?: ProcessEnv)` in `@types/node` says no argument can contain a null byte,
and `process.argv: string[]` says every word is text.
A guard that has to pass bytes through is a program that should not be written in Node,
which is a design conclusion and not an upstream defect,
so the fix belongs in this repository,
and it is in it.
