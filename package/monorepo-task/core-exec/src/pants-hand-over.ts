/**
 Turns one process into another program, as the Pants command guard and the `cargo-nextest` wrapper do, so that signals,
 the exit status, the terminal and standard streams are that program's own, with no process in between.

 Node ignores `SIGPIPE` and `SIGXFSZ` in itself, and blocks `SIGUSR1` until its inspector's signal handler starts,
 which it never does under the permission model (agent sessions here set `NODE_OPTIONS=--permission-audit`) or with
 `--disable-sigusr1`. A replaced process keeps all of it, down to the tasks Pants runs.

 Listening to `SIGPIPE` and `SIGXFSZ` puts those two back. Only when `SIGUSR1` is blocked does the process go through
 GNU `env`, which unblocks it. The `env` of uutils (Ubuntu 26.04) does not, and macOS has no such option: there a blocked
 `SIGUSR1` stays blocked. Record:
 `doc/troubleshooting/node-execve-hands-on-nodes-own-signal-state-and-non-blocking-streams.md`. Imports only `node:`
 modules.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- short questions about this process and env before it is replaced. */

import {
  spawnSync,
} from 'node:child_process';
import {
  existsSync,
  readFileSync,
} from 'node:fs';

/**
 Program that can put signals back before it runs another.
 */
const ENVIRONMENT_PROGRAM = '/usr/bin/env';

/**
 What the version of an `env` that unblocks signals says about itself.
 */
const UNBLOCKING_ENVIRONMENT_NAME = 'GNU coreutils';

/**
 Where Linux lists the signals the running thread blocks.
 */
const THREAD_STATUS_FILE = '/proc/thread-self/status';

/**
 Name of the line of blocked signals in that file.
 */
const BLOCKED_SIGNALS_LINE = 'SigBlk:';

/**
 Bit of `SIGUSR1`, signal 10 on Linux, in a signal mask.
 */
const SIGUSR1_BIT = 0x2_00n;

/**
 Option of GNU `env` that unblocks these signals and gives them their default actions.
 */
const SIGNAL_RESET_OPTION = '--default-signal=PIPE,XFSZ,USR1';

/**
 Signals Node ignores in itself; a listener makes the replaced program start with their default actions.
 */
const SIGNALS_NODE_IGNORES: readonly NodeJS.Signals[] = [
  'SIGPIPE',
  'SIGXFSZ',
];

/**
 Listener that does nothing.
 */
function ignoreSignal(): void {
  // Listening is what matters: a listened signal returns to its default action when the process is replaced.
}

/**
 Whether the running thread blocks `SIGUSR1`, as far as Linux says; `false` where nothing says.

 @returns true for a blocked signal

 @example
 ```ts
 blocksUserSignal(); // false in a Node whose inspector runs
 ```
 */
function blocksUserSignal(): boolean {
  if (!existsSync(THREAD_STATUS_FILE,))
    return false;
  /**
   What Linux says of the thread.
   */
  const status = readFileSync(
    THREAD_STATUS_FILE,
    'utf8',
  );
  /**
   The line holding the mask as hexadecimal digits.
   */
  const line = status
    .split('\n',)
    .find(function isBlockedLine(text,) {
      return text.startsWith(BLOCKED_SIGNALS_LINE,);
    },)
    ?? `${BLOCKED_SIGNALS_LINE}0`;
  /**
   The mask's digits.
   */
  const digits = line.slice(BLOCKED_SIGNALS_LINE.length,)
    .trim();
  return (BigInt(`0x${digits}`,) & SIGUSR1_BIT) !== 0n;
}

/**
 Whether the system's `env` unblocks the signals it gives their default actions.

 @returns true for GNU `env`

 @example
 ```ts
 environmentProgramUnblocks();
 ```
 */
function environmentProgramUnblocks(): boolean {
  /**
   What `env` says about itself.
   */
  const asked = spawnSync(
    ENVIRONMENT_PROGRAM,
    ['--version',],
    {
      encoding: 'utf8',
      stdio: [
        'ignore',
        'pipe',
        'ignore',
      ],
    },
  );
  return (asked.status === 0)
    && asked.stdout
      .includes(UNBLOCKING_ENVIRONMENT_NAME,);
}

/**
 Replaces this process with a program.

 @param program - program to become

 @param words - arguments for that program

 @param environment - environment for that program

 @throws Error when this Node cannot replace its process, or the program cannot be started

 @example
 ```ts
 replaceWithProgram({ program: '/repo/.cache/chromapm-bin/pants', words: ['--version'], environment: process.env });
 ```
 */
export function replaceWithProgram({
  program,
  words,
  environment,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): never {
  if (process.execve === undefined)
    throw new Error(`this Node, ${process.version}, has no process.execve; handing over to a program needs Node 22.18 or later`,);
  // A program path holding `=` would be read by `env` as a variable.
  if (blocksUserSignal() && (!program.includes('=',))
    && environmentProgramUnblocks())
    process.execve(
      ENVIRONMENT_PROGRAM,
      [
        'env',
        SIGNAL_RESET_OPTION,
        program,
        ...words,
      ],
      environment,
    );
  for (const signal of SIGNALS_NODE_IGNORES)
    process.on(
      signal,
      ignoreSignal,
    );
  return process.execve(
    program,
    [
      program,
      ...words,
    ],
    environment,
  );
}
