/**
 SSH to a Linux guest on the Mac by way of the Mac: this computer reaches the
 guest through the host's SSH alias (`-J`), with the key this computer keeps for
 that machine, runs commands in it and waits until a fresh guest answers.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import { setTimeout as delay, } from 'node:timers/promises';

import type { ExecResult, } from '../../exec.ts';
import { isMissingExecutable, } from '../../spawn-errors.ts';
import { runCommandKeepingItsOutput, } from '../running-a-command-keeping-its-output.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { lineOnRunCommitMachine, } from '../../run-commit-machine-file.ts';
import {
  guestSshArgs,
  utmSshCommand,
} from './utm-ssh-keys.ts';

//region Constants

/**
 Pause between two SSH probes while a fresh guest boots, in milliseconds.
 */
const SSH_PROBE_PAUSE_MS = 1_000;

/**
 Exit status a shell reports for a command ended by `SIGINT`: 128 plus signal 2.
 */
const SIGINT_EXIT_STATUS = 130;

//endregion Constants

//region Running

/**
 Runs one ssh call to a guest and returns its exit status and both streams.

 @param args - arguments after ssh's own

 @param input - text handed to standard input, when any

 @returns status and streams

 @example
 ```ts
 const result = await runGuestSsh({ args: guestSshArgs({ alias: 'm1', address, command: 'true', keyPath }) });
 ```
 */
export async function runGuestSsh({
  args,
  input,
}: {
  readonly args: readonly string[];
  readonly input?: string;
},): Promise<ExecResult> {
  /**
   Command and leading words.
   */
  const [program, ...leading] = utmSshCommand();
  try {
    /**
     What ssh answered, with both streams kept byte for byte.
     */
    const answer = await runCommandKeepingItsOutput({
      args: [
        ...leading,
        ...args,
      ],
      executable: program,
      ...(input === undefined ? {} : { input, }),
    },);
    return {
      exitCode: answer.status ?? 255,
      stderr: answer.stderr,
      stdout: answer.stdout,
    };
  }
  catch (error: unknown) {
    if (isMissingExecutable(error,)) {
      return {
        exitCode: 255,
        stderr: '',
        stdout: '',
      };
    }
    throw error;
  }
}

/**
 Runs a command in a guest, its words becoming the line the guest shell reads.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param standardInput - `end` gives an input already at its end, `forward` hands this process's own in

 @param words - words the caller gave

 @returns captured stdout, stderr and exit code

 @example
 ```ts
 const result = await utmGuestExec({ alias: 'm1', address, keyPath, words: ['echo', 'hi'] });
 ```
 */
export async function utmGuestExec({
  address,
  alias,
  keyPath,
  standardInput = 'end',
  startWhereRunWorked,
  words,
}: {
  readonly alias: string;
  readonly address: string;
  readonly keyPath: string;
  readonly standardInput?: 'end' | 'forward';
  readonly startWhereRunWorked?: boolean;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Line the guest's shell reads: the caller's words, or one starting where a
   `run-commit` machine's command worked.
   */
  const callerLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  if (standardInput === 'forward') {
    /**
     Command and leading words.
     */
    const [program, ...leading] = utmSshCommand();
    try {
      /**
       What ssh answered, with both streams kept byte for byte.
       */
      const answer = await runCommandKeepingItsOutput({
        args: [
          ...leading,
          ...guestSshArgs({
            address,
            alias,
            command: (startWhereRunWorked === true) ? lineOnRunCommitMachine(callerLine,) : callerLine,
            keyPath,
          },),
        ],
        executable: program,
        forwardStdin: true,
      },);
      return {
        exitCode: answer.status ?? 255,
        stderr: answer.stderr,
        stdout: answer.stdout,
      };
    }
    catch (error: unknown) {
      if (isMissingExecutable(error,)) {
        return {
          exitCode: 255,
          stderr: '',
          stdout: '',
        };
      }
      throw error;
    }
  }
  return await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: (startWhereRunWorked === true) ? lineOnRunCommitMachine(callerLine,) : callerLine,
      keyPath,
    },),
  },);
}

/**
 Runs one command line in a guest, passing both streams onward as they arrive,
 and stops the local ssh client when the run is interrupted.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param signal - abort signal that stops the wait for the guest command

 @param words - words the caller gave

 @returns the guest command's exit code, or 130 when the abort signal stopped the client

 @example
 ```ts
 const code = await utmGuestStreamExec({ address, alias, keyPath, words: ['uname', '-a'] });
 ```
 */
export async function utmGuestStreamExec({
  address,
  alias,
  keyPath,
  signal,
  words,
}: {
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
  readonly signal?: AbortSignal;
  readonly words: readonly string[];
},): Promise<number> {
  if (signal?.aborted === true)
    return SIGINT_EXIT_STATUS;
  /**
   Command and leading words.
   */
  const [program, ...leading] = utmSshCommand();
  /**
   Child running the guest's ssh client.
   */
  const child = startProcess(
    program,
    [
      ...leading,
      ...guestSshArgs({
        address,
        alias,
        command: shellLineFromWords({
          osFamily: 'linux',
          words,
        },),
        keyPath,
      },),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  if ((child.stdout === null) || (child.stderr === null))
    throw new Error('the guest ssh process has no pipes for its streams',);
  child.stdout
    .on(
    'data',
    function got(chunk: Buffer,) {
      process.stdout
        .write(chunk,);
    },
    );
  child.stderr
    .on(
    'data',
    function got(chunk: Buffer,) {
      process.stderr
        .write(chunk,);
    },
    );
  /**
   Exit status of the child, or 255 when it could not be started.
   */
  const ended = Promise.withResolvers<number>();
  child.once(
    'error',
    function failed() {
      ended.resolve(255,);
    },
  );
  child.once(
    'close',
    // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Node types ChildProcess close callback code as number | null
    function closed(code: number | null,) {
      ended.resolve(code ?? 255,);
    },
  );
  /**
   Whether the abort signal killed the client before the guest answered.
   */
  const aborted = { flag: false, };
  /**
   Kills the local ssh client when this run is interrupted, so its wait ends at once.
   */
  function stopOnAbort(): void {
    aborted.flag = true;
    child.kill('SIGKILL',);
  }
  signal?.addEventListener(
    'abort',
    stopOnAbort,
    { once: true, },
  );
  /**
   What the child exited with.
   */
  const exitCode = await ended.promise;
  signal?.removeEventListener(
    'abort',
    stopOnAbort,
  );
  return aborted.flag ? SIGINT_EXIT_STATUS : exitCode;
}

/**
 Waits until SSH answers inside a freshly booted guest, bounded.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param deadlineMs - longest the wait may last

 @example
 ```ts
 await waitForGuestSsh({ alias: 'm1', address, deadlineMs: 60000, keyPath });
 ```
 */
export async function waitForGuestSsh({
  address,
  alias,
  deadlineMs,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly deadlineMs: number;
  readonly keyPath: string;
},): Promise<void> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < deadlineMs) {
    /**
     What one SSH probe answered, tried again until it reaches the guest or the
     wait ends.
     */
    // oxlint-disable-next-line no-await-in-loop -- one probe at a time, ending at the deadline
    const probe = await runGuestSsh({
      args: guestSshArgs({
        address,
        alias,
        command: 'true',
        keyPath,
      },),
    },);
    if (probe.exitCode === 0)
      return;
    // oxlint-disable-next-line no-await-in-loop -- wait between probes
    await delay(SSH_PROBE_PAUSE_MS,);
  }
  throw new Error(`guest at ${address} on host ${alias} did not answer by SSH within ${String(deadlineMs,)} ms`,);
}

//endregion Running
