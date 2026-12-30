# What a long Windows command keeps in memory

Measured 2026-12-29T19:07:00-05:00 with the package's own ssh stand-in only.
No claim about the real Windows computer rests on these numbers.

## Where the output was kept

The guest PowerShell script already streams.
It reads the command's pipes into an 8192-byte buffer and prints each read as one
`O <base64>` or `E <base64>` progress line
(`package/mvm/cli/src/backend/hyper-v/windows-machine-guest-scripts.ts:209` and
`package/mvm/cli/src/backend/hyper-v/windows-machine-guest-scripts.ts:224`),
flushing every line
(`package/mvm/cli/src/backend/hyper-v/windows-machine-guest-scripts.ts:240`).
Nothing in that script collects the whole output.

This side kept every chunk and built a result from all of them.
Before the change,
`applyWindowsExecProgressLine` pushed every decoded chunk into
`stdoutPieces` and `stderrPieces` even when a sink also received it,
`runWindowsExecAttempt` concatenated those pieces at the end,
and `windowsExecResultOfAttempt` turned them into `stdout` and `stderr` text beside the byte buffers
(`package/mvm/cli/src/backend/hyper-v/windows-machine-exec.ts:181` and
`package/mvm/cli/src/backend/hyper-v/windows-machine-exec.ts:186`).
The result therefore held the whole output,
even for a caller that had already received it through the sinks.
Now `applyWindowsExecProgressLine` pushes a chunk into those arrays only when no sink takes it
(`package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts:121` and
`package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts:137`).

## Measurement with the stand-in host

One process imported the built `hyperVBackend`,
made one Windows machine against `package/mvm/cli/src/backend/hosts/fixture.ssh-stand-in.ts`,
and called `exec` with both sinks.
The stand-in printed the requested number of `O` lines,
each holding an 8192-byte chunk.
Memory was read with `process.memoryUsage()` and `/proc/self/status` after `gc()` with `--expose-gc`.

Before the change:

- 1 MiB output:
  `arrayBuffers` grew 1,048,576 bytes;
  `result.stdout.length` was 1,048,576.
- 4 MiB output:
  `arrayBuffers` grew 4,128,697 bytes;
  `result.stdout.length` was 4,194,304.
- 16 MiB output:
  `arrayBuffers` grew 35,808,606 bytes;
  `result.stdout.length` was 16,777,216.

After the change:

- 1 MiB output:
  `arrayBuffers` grew 0 bytes;
  `result.stdout.length` was 0.
- 4 MiB output:
  `arrayBuffers` grew -75,617 bytes;
  `result.stdout.length` was 0.
- 16 MiB output:
  `arrayBuffers` grew 0 bytes;
  `result.stdout.length` was 0.
- `result.stdoutBytes` was empty in every case,
  and the sinks received every chunk.

The 16 MiB before run kept both the chunk pieces and their concatenation,
which is about twice the output size.
Resident memory still moved after the change because the stand-in's ssh process and V8 grow their own working sets;
`heapUsed` grew by 54,112 to 95,456 bytes after the change and by 57,776 to 117,976 bytes before it.

## What the code does now

A stream with a sink is passed to the sink chunk by chunk and is not kept for the result;
a stream with no sink is still collected for the result
(`package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts:121` and
`package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts:137`).
The `stdoutPieces` and `stderrPieces` fields hold a kept stream only
(`package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts:41` and
`package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts:45`).
A streamed result carries empty text and empty bytes for each stream a sink took.
The `S`,
`O`,
`E` and `X` progress lines,
the exit status,
the order within each stream,
the exact bytes and the unknown-result error after a cut connection stay
as they were;
the interrupt,
retry and cut-connection cases of `package/mvm/cli/src/backend/hyper-v/windows-machine.unit.test.ts` exercise them.

`mvm run` still asks for both streams to be captured,
because it must print them
after the command ends;
its result keeps them.
`mvm exec` and a Windows `run-commit` phase pass both streams to sinks and now keep no copy.

## Linux machines under Hyper-V

`runGuestSsh` in `package/mvm/cli/src/backend/hyper-v/guest-ssh.ts` kept both streams too.
Since 2026-12-29 it does not keep standard output that a sink takes.
Standard error is still kept whole:
when the client ends with status 255,
OpenSSH's own words in that stream tell a lost connection from the command's own status.
A command that writes much to standard error therefore still grows this process.
`package/mvm/cli/src/backend/hyper-v/guest-ssh-streams.unit.test.ts` holds both halves.
