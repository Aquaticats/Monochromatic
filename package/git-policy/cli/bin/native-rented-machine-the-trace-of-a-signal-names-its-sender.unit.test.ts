/**
 The trace a signal leaves, and the proof that it names the process that sent it.

 `strace --follow-forks --trace=signal` prints one line per signal that reaches a traced process, and that line carries
 the sender's process number (`si_pid`). This file is what makes such a line evidence: the trap a round puts in front of
 a rented call is only worth reading if the same trap, given a signal whose sender the round knows, prints that sender.
 A trace that never shows a sender says nothing about a call it wrapped, so the positive control and the reading of a
 trace with no signal in it are both here.

 The tracer is `strace`, which this machine installs and the package's gate image installs
 (`package/git-policy/cli/native-test-base.Containerfile`, the `strace` and `lsof` the container gate's controls trace a
 command with). A run without it is red here rather than green: the signaller prints the tracer's own refusal, and the
 case names it, which is how `src/testing/strace_the_controls_run_under.rs` answers a missing tracer for the Rust
 controls.

 Unapproved and non-final: the owner declares completion.
 */
import { existsSync, } from 'node:fs';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runGateCommand, } from './native-gate-run.ts';
import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
} from './stand-in-mvm-for-tests.ts';

//region Fixtures

/**
 The words the trap is given, which are the words the round's real calls are trapped with.

 `--follow-forks` reaches every process a call starts, and `--trace=signal` keeps only the signals, so a trace of a
 whole `mise run` call is small and every line of it is a signal or an end.
 */
const TRAP_WORDS: readonly string[] = [
  '--follow-forks',
  '--trace=signal',
];

/**
 Milliseconds a signaller waits for the trace to hold what it is looking for before it says it never did.

 Five seconds is far past the moment a trace file appears and a signalled process ends, and it is below the bound the
 runner gives the child, so a wait that never ends fails by its own sentence rather than by being stopped.
 */
const TRACE_PATIENCE_MS = 5_000;

/**
 The command the signaller runs under the tracer, and the seconds it would run for were it not signalled.

 `sleep` stands in for a call that outlives the signal: it is a real program of this machine, and nothing in this file
 claims anything about `mvm`'s own behaviour from it.
 */
const TRACED_PROGRAM = 'sleep';

/**
 The seconds the traced stand-in is given, which is far past the moment the signaller signals it.
 */
const TRACED_SECONDS = '60';

/**
 The words the signaller prints its own process number with, so this file reads that number by a string scan rather than
 by a pattern (`no-restricted-syntax/no-regex` keeps a regex literal out of a source file).
 */
const SIGNALLER_LINE_PREFIX = 'signaller ';

/**
 The words the tracer writes on the line it keeps when a program it traces is ended by a signal.
 */
const TRACE_END_OF_A_SIGNALLED_PROGRAM = 'killed by SIGTERM';

/**
 The words the tracer writes on the line it keeps for one signal, which this file reads a sender out of.
 */
const SIGNAL_LINE_START = '--- SIGTERM {si_signo=SIGTERM';

/**
 The words the tracer writes on the line it keeps when a traced program ends by itself, which is the trace's own proof
 that it traced the call at all.
 */
const TRACE_END_OF_A_PROGRAM_THAT_ENDED = '+++ exited with 0 +++';

/**
 The field of a signal line that names the process that sent the signal.
 */
const SENDER_FIELD = 'si_pid=';

/**
 What the signaller prints when it could not start the tracer, which is the sentence a machine without `strace` is read
 by.
 */
const TRACER_REFUSED = 'the tracer could not be started';

/**
 The text a child program writes a newline with, so a program written as text holds no escape a reader has to decode.
 */
const NEWLINE = 'String.fromCharCode(10)';

/**
 The program a case starts to be the sender of a signal the trace can name.

 It starts the tracer over the stand-in as its own process group (`detached`), because a signal must reach the traced
 program and not this test's own group: the number it signals is the one its own `spawn` answered with, negated for the
 group that call started, and nothing else of this machine is in that group. It prints its own process number, which the
 case compares with the trace's `si_pid`, and then the trace itself on standard output.

 A failure prints its own sentence and ends nonzero, so a tracer that could not start is a named red rather than a case
 that reads an empty trace as a quiet one.
 */
const signallerProgram = `
const { spawn } = await import('node:child_process')
const { existsSync, readFileSync } = await import('node:fs')
const tracePath = process.env.TRACE_PATH
const patience = Number(process.env.TRACE_PATIENCE_MS)
function traceText() {
  return existsSync(tracePath) ? readFileSync(tracePath, 'utf8') : ''
}
async function waitFor(held, what) {
  const until = Date.now() + patience
  while (Date.now() < until) {
    if (held()) return true
    await new Promise(function tick(resolve) { setTimeout(resolve, 50) })
  }
  process.stderr.write('the trace never held ' + what + ${NEWLINE})
  return false
}
const words = [...${JSON.stringify(TRAP_WORDS,)}, '--output=' + tracePath, process.env.TRACED_PROGRAM, process.env.TRACED_WORD]
const traced = spawn(process.env.TRACER_PROGRAM, words, { detached: true, stdio: 'ignore' })
traced.on('error', function refused(error) {
  process.stderr.write('${TRACER_REFUSED}: ' + String(error) + ${NEWLINE})
})
try {
  await waitFor(function holdsTheFile() { return existsSync(tracePath) }, 'the trace file')
  process.stderr.write('${SIGNALLER_LINE_PREFIX}' + String(process.pid) + ${NEWLINE})
  process.kill(-traced.pid, 'SIGTERM')
  await waitFor(function holdsTheEnd() { return traceText().includes('${TRACE_END_OF_A_SIGNALLED_PROGRAM}') }, 'the signalled end')
  process.stdout.write(traceText())
} catch (error) {
  process.stderr.write('the signal could not be sent: ' + String(error) + ${NEWLINE})
  process.exitCode = 1
} finally {
  // The group is this program's own, so nothing else of the machine can be reached here, and a group already ended
  // answers an error this ignores.
  try { process.kill(-traced.pid, 'SIGKILL') } catch {}
  traced.unref()
}
`;

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region A trace of a signal names its sender

    describe({
      name: 'a trace of a signal',
      children: [
        it({
          name: 'names the process that sent the signal, in the line it keeps for it',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-signal-trace-', },);
            /**
             The trace the trap writes, which this case hands the signaller and reads afterwards.
             */
            const tracePath = join(
              scratch.path,
              'trace-of-the-signal.txt',
            );
            await using standIn = await createMvmStandIn({},);
            /**
             The run of the signaller: its own process number on standard error, and the trace on standard output.
             */
            const run = await runAStandInDriver({
              program: signallerProgram,
              standIn,
              variables: {
                TRACE_PATH: tracePath,
                TRACE_PATIENCE_MS: String(TRACE_PATIENCE_MS,),
                TRACER_PROGRAM: 'strace',
                TRACED_PROGRAM,
                TRACED_WORD: TRACED_SECONDS,
              },
            },);
            // A machine without the tracer is a red here, by the child's own sentence naming it.
            expect(run.stderr,).not.toContain(TRACER_REFUSED,);
            expect(run.stderr,).toContain(SIGNALLER_LINE_PREFIX,);
            expect(run.status,).toBe(0,);
            /**
             The sender's process number, as the signaller printed it.
             */
            const sender = run.stderr.split('\n',)
              .find(function namesTheSignaller(line: string,): boolean {
                return line.startsWith(SIGNALLER_LINE_PREFIX,);
              },)
              ?.slice(SIGNALLER_LINE_PREFIX.length,)
              ?? '';
            expect(sender,).not.toBe('',);
            /**
             The line the trace keeps for the signal: the traced program's own number, the signal, and who sent it.
             */
            const signalLine = run.stdout.split('\n',)
              .find(function namesTheSignal(line: string,): boolean {
                return line.includes(SIGNAL_LINE_START,);
              },);
            expect(signalLine,).toBeDefined();
            expect(signalLine,).toContain(`${SENDER_FIELD}${sender}`,);
            // The sender and the process it reached are two, so the line names a sender rather than the tracee itself.
            expect(signalLine?.split(' ',)[0],).not.toBe(sender,);
            expect(run.stdout,).toContain(TRACE_END_OF_A_SIGNALLED_PROGRAM,);
          },
          timeout: 30_000,
        },),
        it({
          name: 'holds no signal line for a call nothing signalled, and shows it traced that call',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'git-policy-signal-trace-', },);
            /**
             The trace of a call that ends by itself, which is what the round's real calls may leave behind.
             */
            const tracePath = join(
              scratch.path,
              'trace-of-a-call-nothing-signalled.txt',
            );
            /**
             The tracer's own run over a program that ends at once.
             */
            const run = await runGateCommand({
              program: 'strace',
              args: [
                ...TRAP_WORDS,
                `--output=${tracePath}`,
                'true',
              ],
              deadlineMilliseconds: 30_000,
            },);
            expect(run.problem,).toBeUndefined();
            expect(run.status,).toBe(0,);
            const trace = existsSync(tracePath)
              ? await readFile(
                tracePath,
                'utf8',
              )
              : '';
            // The end line is the trace's own proof that it traced this call: without it an empty trace would read as a
            // quiet one.
            expect(trace,).toContain(TRACE_END_OF_A_PROGRAM_THAT_ENDED,);
            expect(trace,).not.toContain(SENDER_FIELD,);
          },
          timeout: 30_000,
        },),
      ],
    },),

    //endregion A trace of a signal names its sender
  ],
},);
