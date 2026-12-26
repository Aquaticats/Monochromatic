/**
 SSH to a Linux guest on the Mac by way of the Mac: this computer reaches the
 guest through the host's SSH alias (`-J`), with the key this computer keeps for
 that machine, runs commands in it and waits until a fresh guest answers.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  guestSshArgs,
  utmSshCommand,
} from './utm-ssh-keys.ts';

//region Constants

/**
 Pause between two SSH probes while a fresh guest boots, in milliseconds.
 */
const SSH_PROBE_PAUSE_MS = 1_000;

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
     What a successful call printed.
     */
    const result = await nanoSpawn(
      program,
      [
        ...leading,
        ...args,
      ],
      (input === undefined ? { stdin: 'ignore', } : { input, }),
    );
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (error instanceof SubprocessError) {
      return {
        exitCode: error.exitCode ?? 255,
        stderr: error.stderr,
        stdout: error.stdout,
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
  words,
}: {
  readonly alias: string;
  readonly address: string;
  readonly keyPath: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  if (standardInput === 'forward') {
    /**
     Command and leading words.
     */
    const [program, ...leading] = utmSshCommand();
    try {
      /**
       Successful call's streams.
       */
      const result = await nanoSpawn(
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
        { stdin: 'inherit', },
      );
      return {
        exitCode: 0,
        stderr: result.stderr,
        stdout: result.stdout,
      };
    }
    catch (error: unknown) {
      if (error instanceof SubprocessError) {
        return {
          exitCode: error.exitCode ?? 255,
          stderr: error.stderr,
          stdout: error.stdout,
        };
      }
      throw error;
    }
  }
  return await runGuestSsh({
    args: guestSshArgs({
      address,
      alias,
      command: shellLineFromWords({
        osFamily: 'linux',
        words,
      },),
      keyPath,
    },),
  },);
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
