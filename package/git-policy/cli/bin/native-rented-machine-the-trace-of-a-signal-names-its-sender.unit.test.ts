/**
 The trace a signal leaves, and the proof that it names the process that sent it.

 `strace --follow-forks --trace=signal` prints one line per signal that reaches a traced process, and that line carries
 the sender's process number (`si_pid`). This file is what makes such a line evidence: the trap a round puts in front of
 a rented call is only worth reading if the same trap, given a signal whose sender the round knows, prints that sender.
 A trace that never shows a sender says nothing about a call it wrapped, so the positive control and the reading of a
 trace with no signal in it are both here.

 What these cases need of the machine they run on, said by the source: the `strace` program on the search path, and the
 right to trace a child of this process. The first is `strace` itself, which this machine installs and the package's gate
 image installs (`package/git-policy/cli/native-test-base.Containerfile`, the `strace` and `lsof` the container gate's
 controls trace a command with); the second is what a kernel with `kernel.yama.ptrace_scope` above zero still gives a
 process over its own children, and what a container without `CAP_SYS_PTRACE` may take away. A machine without either
 would turn the package's whole `test:unit` task red for a subject that is not this package's, so the cases say so with a
 plain skip and print their reason, and the run that skipped them is read as a machine that cannot check the trap rather
 than as one that checked it. The probe that decides it is one child, once, when this file is loaded.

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
 whole `mise run` call is small and every line of it is a signal, a signal syscall or an end.
 */
const TRAP_WORDS: readonly string[] = [
  '--follow-forks',
  '--trace=signal',
];

/**
 The command the signaller runs under the tracer.

 `sh` is the traced program, and it is the one whose own first line the signaller waits for before it signals: a shell
 makes a signal syscall as it starts, where `sleep` alone makes none until it ends (measured on this machine, 2026-12-08:
 `sleep 60` writes no line inside ten seconds, `sh -c 'sleep 60'` writes one in 52 ms, `node -e ...` in 12 ms). The
 `sleep` behind it is what makes the program outlive the signal, and nothing in this file claims anything about `mvm`'s
 own behaviour from it.
 */
const TRACED_WORDS: readonly string[] = [
  'sh',
  '-c',
  'sleep 60',
];

/**
 Milliseconds a signaller waits for the tracer to write the traced program's own first line before it gives up.

 The measured cost of that line on this machine is 12 to 52 milliseconds, and the bound is a hundred times the slower of
 the two, so a start that is slow inside the package's whole `test:unit` run still lands inside it; that slowness is the
 one thing this file's first run got wrong, and a signal sent before the line is a trace with no sender in it. The bound
 is below the runner's own 60 seconds for the child, so a start that never shows fails by the signaller's sentence rather
 than by being stopped.
 */
const TRACED_PROGRAM_PATIENCE_MS = 5_000;

/**
 Milliseconds a signaller waits for the trace to hold the end of the program it signalled before it gives up.

 The end line is written by the signal itself, and five seconds is far past it and below the runner's bound for the child,
 for the reason {@link TRACED_PROGRAM_PATIENCE_MS} gives.
 */
const TRACE_PATIENCE_MS = 5_000;

/**
 Milliseconds the probe of this machine's tracer may take before it counts as one this file cannot use.

 A `strace` over `true` answers in tens of milliseconds where it can trace at all, and a child that has not answered in
 half a minute is a child this file stops rather than waits for.
 */
const TRACER_PROBE_MILLISECONDS = 30_000;

/**
 The words the signaller prints its own process number with, so this file reads that number by a string scan rather than
 by a pattern (`no-restricted-syntax/no-regex` keeps a regex literal out of a source file).
 */
const SIGNALLER_LINE_PREFIX = 'signaller ';

/**
 The words the signaller prints the traced program's own process number with, which is the number it signalled.
 */
const TRACED_LINE_PREFIX = 'traced ';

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
 What the signaller prints when it could not start the tracer.
 */
const TRACER_REFUSED = 'the tracer could not be started';

/**
 The text a child program writes a newline with, so a program written as text holds no escape a reader has to decode.
 */
const NEWLINE = 'String.fromCharCode(10)';

/**
 The program a case starts to be the sender of a signal the trace can name.

 It starts the tracer over the traced program as its own process group (`detached`), so nothing but that call's own
 processes can be reached from here. Then it waits for the trace's line for the traced program, which names that program's
 process number, and signals **that process**: a signal sent before that line, or sent to the tracer's group, can reach a
 trace that holds nothing yet, and a trace with no line says nothing about who sent what.

 The number it signals is the trace's own first line for a program this case's own tracer started and still holds, and it
 prints that number beside its own so the case can compare both with the trace's `si_pid`. A failure prints its own
 sentence and ends nonzero, so a tracer that could not start is a named red rather than a case that reads an empty trace
 as a quiet one.
 */
const signallerProgram = `
const { spawn } = await import('node:child_process')
const { existsSync, readFileSync } = await import('node:fs')
const tracePath = process.env.TRACE_PATH
const programPatience = Number(process.env.TRACED_PROGRAM_PATIENCE_MS)
const patience = Number(process.env.TRACE_PATIENCE_MS)
function traceText() {
  return existsSync(tracePath) ? readFileSync(tracePath, 'utf8') : ''
}
/** Whether a word is only digits, which no line of a signal or of an end begins with. */
function digitsOnly(word) {
  if (word === '') return false
  for (const character of word) {
    if (character < '0' || character > '9') return false
  }
  return true
}
/** The first line the tracer wrote for a process of the traced program, which names that process. */
function tracedProgramLine() {
  for (const line of traceText().split(String.fromCharCode(10))) {
    if (digitsOnly(line.split(' ')[0])) return line
  }
  return ''
}
async function waitFor(held, boundMilliseconds, what) {
  const until = Date.now() + boundMilliseconds
  while (Date.now() < until) {
    if (held()) return true
    await new Promise(function tick(resolve) { setTimeout(resolve, 50) })
  }
  process.stderr.write('the trace never held ' + what + ${NEWLINE})
  return false
}
const words = [...${JSON.stringify(TRAP_WORDS,)}, '--output=' + tracePath, ...${JSON.stringify(TRACED_WORDS,)}]
const traced = spawn(process.env.TRACER_PROGRAM, words, { detached: true, stdio: 'ignore' })
traced.on('error', function refused(error) {
  process.stderr.write('${TRACER_REFUSED}: ' + String(error) + ${NEWLINE})
})
try {
  const showed = await waitFor(function showsTheProgram() { return tracedProgramLine() !== '' }, programPatience, 'a line of the traced program')
  if (showed) {
    const tracedPid = Number(tracedProgramLine().split(' ')[0])
    process.stderr.write('${TRACED_LINE_PREFIX}' + String(tracedPid) + ${NEWLINE})
    process.stderr.write('${SIGNALLER_LINE_PREFIX}' + String(process.pid) + ${NEWLINE})
    process.kill(tracedPid, 'SIGTERM')
    await waitFor(function holdsTheEnd() { return traceText().includes('${TRACE_END_OF_A_SIGNALLED_PROGRAM}') }, patience, 'the signalled end')
    process.stdout.write(traceText())
  }
} catch (error) {
  process.stderr.write('the signal could not be sent: ' + String(error) + ${NEWLINE})
  process.exitCode = 1
} finally {
  // The group is this program's own, so nothing else of the machine can be reached here, and a group already ended
  // answers an error this ignores. The shell's own sleep is ended here too.
  try { process.kill(-traced.pid, 'SIGKILL') } catch {}
  traced.unref()
}
`;

//endregion Fixtures

//region What this machine has to have

/**
 Read the line of a text that begins with one prefix.

 @param text - the text, whose lines end in a newline

 @param prefix - the words the line begins with

 @returns the rest of the line, or empty text when no line begins with the prefix

 @example
 ```ts
 restOfTheLine({ text: 'traced 41\n', prefix: 'traced ' }); // '41'
 ```
 */
function restOfTheLine({
  text,
  prefix,
}: {
  readonly text: string;
  readonly prefix: string;
},): string {
  return text.split('\n',)
    .find(function beginsWithThePrefix(line: string,): boolean {
      return line.startsWith(prefix,);
    },)
    ?.slice(prefix.length,)
    ?? '';
}

/**
 Why this machine cannot run the trace cases, which is no reason at all where it can.

 The probe is one `strace` over `true`, which asks both questions at once: whether a tracer of that name starts here, and
 whether it may trace a child of this process.

 @returns one sentence per question the machine answered badly, and none where the tracer works

 @example
 ```ts
 const reasons = await reasonsTheTraceCannotRun();
 ```
 */
async function reasonsTheTraceCannotRun(): Promise<readonly string[]> {
  /**
   What one `strace` over `true` answered.
   */
  const probe = await runGateCommand({
    program: 'strace',
    args: [
      ...TRAP_WORDS,
      '--',
      'true',
    ],
    deadlineMilliseconds: TRACER_PROBE_MILLISECONDS,
  },);
  if (probe.timedOut) {
    return [`this machine's strace did not answer inside ${String(TRACER_PROBE_MILLISECONDS,)} ms, so the trap cannot be checked here`];
  }
  if (probe.problem !== undefined) {
    return [`this machine has no strace this package's control can start (${probe.problem}), so the trap cannot be checked here`];
  }
  if (probe.status !== 0) {
    return [`this machine's strace could not trace a child of this process (it ended ${String(probe.status,)} and said: ${probe.stderr.trim()}), so the trap cannot be checked here`];
  }
  return [];
}

/**
 The reasons the trace cases skip on this machine, which is empty where they run.
 */
const TRACE_CANNOT_RUN_REASONS = await reasonsTheTraceCannotRun();

/**
 What the cases hand the harness's own `skip` option, whose reason it prints.

 A machine that cannot check the trap says which question it could not answer instead of turning the package's whole task
 red, and a machine that can check it hands `false`, which is the harness's own word for not skipping.
 */
const TRACE_SKIP = TRACE_CANNOT_RUN_REASONS.length === 0
  ? false
  : TRACE_CANNOT_RUN_REASONS.join(' ',);

//endregion What this machine has to have

await describe({
  name: '',
  children: [
    //region A trace of a signal names its sender

    describe({
      name: 'a trace of a signal',
      children: [
        it({
          name: 'names the process that sent the signal, in the line it keeps for it',
          skip: TRACE_SKIP,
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
             The run of the signaller: two process numbers on standard error, and the trace on standard output.
             */
            const run = await runAStandInDriver({
              program: signallerProgram,
              standIn,
              variables: {
                TRACE_PATH: tracePath,
                TRACED_PROGRAM_PATIENCE_MS: String(TRACED_PROGRAM_PATIENCE_MS,),
                TRACE_PATIENCE_MS: String(TRACE_PATIENCE_MS,),
                TRACER_PROGRAM: 'strace',
                TRACED_WORDS: JSON.stringify(TRACED_WORDS,),
              },
            },);
            expect(run.stderr,).not.toContain(TRACER_REFUSED,);
            expect(run.status,).toBe(0,);
            /**
             The sender's process number, as the signaller printed it.
             */
            const sender = restOfTheLine({
              text: run.stderr,
              prefix: SIGNALLER_LINE_PREFIX,
            },);
            expect(sender,).not.toBe('',);
            /**
             The process number of the program the signaller signalled, which it read out of the trace first.
             */
            const tracedPid = restOfTheLine({
              text: run.stderr,
              prefix: TRACED_LINE_PREFIX,
            },);
            // The signaller showed the traced program running before it sent anything: that wait is the mend of the
            // race this file's first run lost, and a signal sent before that line leaves no line to read.
            expect(tracedPid,).not.toBe('',);
            expect(run.stderr,).not.toContain('the trace never held',);
            /**
             The line the trace keeps for the signal: the traced program's own number, the signal, and who sent it.
             */
            const signalLine = run.stdout.split('\n',)
              .find(function namesTheSignal(line: string,): boolean {
                return line.includes(SIGNAL_LINE_START,);
              },);
            expect(signalLine,).toBeDefined();
            expect(signalLine,).toContain(`${SENDER_FIELD}${sender}`,);
            // The signal reached the program whose own line the signaller waited for, and not the tracer's group.
            expect(signalLine?.split(' ',)[0],).toBe(tracedPid,);
            // The sender and the process it reached are two, so the line names a sender rather than the tracee itself.
            expect(tracedPid,).not.toBe(sender,);
            expect(run.stdout,).toContain(TRACE_END_OF_A_SIGNALLED_PROGRAM,);
          },
          timeout: 30_000,
        },),
        it({
          name: 'holds no signal line for a call nothing signalled, and shows it traced that call',
          skip: TRACE_SKIP,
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
