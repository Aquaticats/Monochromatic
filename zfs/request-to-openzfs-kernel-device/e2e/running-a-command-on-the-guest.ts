// Running one command on the guest: its log, its answer and the command a guest's cut ends.
//
// What:  starts `mvm exec` for one guest script asynchronously, keeps its output in the run's own log, collects what
//        it printed when the step reads that back, and runs the command whose guest is expected to stop answering
//        before the command ends.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  open,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import type { Readable, } from 'node:stream';

import {
  guestCommandOf,
  type GuestScript,
} from './the-command-a-guest-is-sent.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';
import {
  aSuiteStopHasBegun,
  waitPastTheSuiteStop,
} from './the-suites-stop-gate.ts';
import {
  trackChildProgram,
  trackChildThatEndsWithTheArchive,
} from './tracked-child-programs.ts';

//region One command and its log

/**
 The mode every log of this recipe is written with, so another account on this host reads none of it.
 */
const LOG_FILE_MODE = 0o600;

/**
 What one guest command answered: its exit status, whether a signal ended it, and the two streams it wrote.
 */
export type GuestCommandAnswer = {
  readonly status: number;
  readonly endedBySignal: boolean;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 One chunk of a stream, decoded as UTF-8.

 @param chunk - what the stream gave

 @returns the chunk as text

 @throws Error when the chunk is neither text nor bytes
 */
function chunkAsText(chunk: unknown,): string {
  if ((typeof chunk) === 'string')
    return chunk;
  if (ArrayBuffer.isView(chunk,)) {
    return Buffer.from(
      chunk.buffer,
      chunk.byteOffset,
      chunk.byteLength,
    )
      .toString('utf8',);
  }
  throw new Error('a guest command stream gave a chunk that is neither text nor bytes',);
}

/**
 The whole of one stream as text.

 @param stream - the stream the child wrote

 @returns everything the stream printed, decoded as UTF-8
 */
async function readWholeStream(stream: Readable,): Promise<string> {
  /**
   Every chunk the stream gave, in the order it wrote them.
   */
  const chunks: string[] = [];
  for await (const chunk of stream) {
    chunks.push(chunkAsText(chunk,),);
  }
  return chunks.join('',);
}

//endregion One command and its log

//region Running one command

/**
 Run one command through the guest agent and answer what it printed.

 @param options - the run's options, whose backend words and guest name the command goes with

 @param command - the shell command the guest agent runs

 @param timeout - the bound in milliseconds the command is given

 @returns the exit status, whether a signal ended it, and the two streams the command wrote

 @throws Error when the command could not be started at all

 @example
 ```ts
 await answerToAGuestCommand({ options, command: 'uname --kernel-release', timeout: RECORD_TIMEOUT_MS });
 ```
 */
export async function answerToAGuestCommand({
  options,
  command,
  timeout,
}: {
  readonly options: Options;
  readonly command: string;
  readonly timeout: number;
},): Promise<GuestCommandAnswer> {
  /**
   The command's process, its two output streams read as they arrive.
   */
  const child = (options.backend
    .local
    === true)
    ? spawn(
      'sh',
      [
        '-ec',
        command,
      ],
      {
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
        timeout,
      },
    )
    : spawn(
      'mvm',
      [
        ...options.backend
          .mvmArgumentWords,
        'exec',
        options.name,
        '--',
        command,
      ],
      {
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
        timeout,
      },
    );
  trackChildProgram(child,);
  trackChildThatEndsWithTheArchive(child,);
  /**
   The stream the command writes its standard output to, which is a pipe because this call asked for one.
   */
  const stdoutStream = child.stdout;
  /**
   The stream the command writes its standard error to, which is a pipe because this call asked for one.
   */
  const stderrStream = child.stderr;
  if ((stdoutStream === null) || (stderrStream === null))
    throw new Error('mvm exec was started without its two output streams',);
  /**
   The command's two streams and the close event's own arguments.
   */
  const [stdout, stderr, closed,] = await Promise.all([
    readWholeStream(stdoutStream,),
    readWholeStream(stderrStream,),
    once(
      child,
      'close',
    ),
  ],);
  if (aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  return {
    status: ((typeof closed[0]) === 'number') ? closed[0] : 0,
    endedBySignal: (typeof closed[0]) !== 'number',
    stdout,
    stderr,
  };
}

/**
 Run one guest script through the guest agent, its output in its own log.

 @param options - the run's options, whose guest the script runs on

 @param script - the shell text the guest runs

 @param log - the log name under the run's log directory

 @param timeout - the bound in milliseconds the guest script is given

 @throws Error when `mvm exec` failed or ended on a signal

 @example
 ```ts
 await guest({ options, script: 'uname --kernel-release', log: 'guest.log', timeout: RECORD_TIMEOUT_MS });
 ```
 */
export async function guest({
  options,
  script,
  log,
  timeout,
}: GuestScript,): Promise<void> {
  /**
   The log file the command writes its whole output into, closed when this call ends.
   */
  await using output = await open(
    join(
      options.logDir,
      log,
    ),
    'w',
    LOG_FILE_MODE,
  );
  /**
   The guest command line, its name checked and its own bound inside.
   */
  const command = guestCommandOf({
    options,
    script,
    timeout,
  },);
  /**
   The `mvm exec` process, or this machine's own shell, its whole output written into the log.
   */
  const child = (options.backend
    .local
    === true)
    ? spawn(
      'sh',
      [
        '-ec',
        command,
      ],
      {
        stdio: [
          'ignore',
          output.fd,
          output.fd,
        ],
        timeout,
      },
    )
    : spawn(
      'mvm',
      [
        ...options.backend
          .mvmArgumentWords,
        'exec',
        options.name,
        '--',
        command,
      ],
      {
        stdio: [
          'ignore',
          output.fd,
          output.fd,
        ],
        timeout,
      },
    );
  trackChildProgram(child,);
  trackChildThatEndsWithTheArchive(child,);
  /**
   What the child's own `close` event carried: its status first, which is nothing when a signal ended it.
   */
  const closed: readonly unknown[] = await once(
    child,
    'close',
  );
  if (aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
  if (closed[0] !== 0)
    throw new Error(`mvm exec exited ${String(closed[0],)}; see ${log}`,);
}

/**
 Run one guest script and return what it printed, its output kept in its own log.

 @param options - the run's options, whose guest the script runs on

 @param script - the shell text the guest runs

 @param log - the log name under the run's log directory

 @param timeout - the bound in milliseconds the guest script is given

 @returns what the script wrote to standard output

 @throws Error when `mvm exec` failed or ended on a signal

 @example
 ```ts
 const release = await guestCapture({ options, script: 'uname --kernel-release', log: 'release.log', timeout: RECORD_TIMEOUT_MS });
 ```
 */
export async function guestCapture({
  options,
  script,
  log,
  timeout,
}: GuestScript,): Promise<string> {
  /**
   What the guest command answered, its two streams kept together in the log.
   */
  const answer = await answerToAGuestCommand({
    options,
    command: (options.backend
      .local
      === true)
      ? guestCommandOf({
        options,
        script,
        timeout,
      },)
      : `test "$(hostname)" = ${options.backend
        .hostnameOf(options.name)} && ${script}`,
    timeout,
  },);
  await writeFile(
    join(
      options.logDir,
      log,
    ),
    `${answer.stdout}${answer.stderr}`,
    { mode: LOG_FILE_MODE, },
  );
  if (answer.endedBySignal || (answer.status !== 0)) {
    /**
     The status word the refusal names, which is `null` for a command a signal ended.
     */
    const statusWord = answer.endedBySignal ? 'null' : String(answer.status,);
    throw new Error(`mvm exec exited ${statusWord}; see ${log}`,);
  }
  return answer.stdout;
}

/**
 Run one guest script whose guest is expected to stop answering before the script ends, keeping its output in its own
 log.

 Why not {@link guest}: that one throws on a status, and a command whose guest reboots under it fails on the transport
 rather than on anything the guest said, so the step that cuts power reads the log itself, and the arm itself checks the
 boot identifier changed.

 @param options - the run's options, whose guest the script runs on

 @param script - the shell text the guest runs

 @param log - the log name under the run's log directory

 @param timeout - the bound in milliseconds the guest script is given

 @example
 ```ts
 await guestThroughTheCut({ options, script, log: 'step10-power-before.log', timeout: SUITE_TIMEOUT_MS });
 ```
 */
export async function guestThroughTheCut({
  options,
  script,
  log,
  timeout,
}: GuestScript,): Promise<void> {
  /**
   The log file the command writes its whole output into, closed when this call ends.
   */
  await using output = await open(
    join(
      options.logDir,
      log,
    ),
    'w',
    LOG_FILE_MODE,
  );
  /**
   The guest command line, its name checked and its own bound inside.
   */
  const command = guestCommandOf({
    options,
    script,
    timeout
  },);
  /**
   The `mvm exec` process, whose status and error this step ignores because the cut ends its transport.
   */
  const child = spawn(
    'mvm',
    [
      ...options.backend
        .mvmArgumentWords,
      'exec',
      options.name,
      '--',
      command,
    ],
    {
      stdio: [
        'ignore',
        output.fd,
        output.fd,
      ],
      timeout,
    },
  );
  trackChildProgram(child,);
  trackChildThatEndsWithTheArchive(child,);
  // The settled promise swallows the transport's failure as the synchronous spawner did: what the arm wrote on the
  // guest's own disk is what this step judges next.
  await Promise.allSettled([
    once(
      child,
      'close',
    ),
  ],);
  if (aSuiteStopHasBegun())
    await waitPastTheSuiteStop();
}

//endregion Running one command
