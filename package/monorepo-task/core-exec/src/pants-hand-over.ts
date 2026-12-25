/**
 Turns the guard's own process into Pants, so that signals, the exit status, the terminal and standard streams are
 Pants' own, with no process in between.

 Node ignores `SIGPIPE` and `SIGXFSZ` in itself, and blocks `SIGUSR1` until its inspector's signal handler starts,
 which it never does under the permission model (agent sessions here set `NODE_OPTIONS=--permission-audit`) or with
 `--disable-sigusr1`. A replaced process keeps all of it, down to the tasks Pants runs. GNU `env` puts all three back.
 Where `env` cannot (macOS), `SIGPIPE` and `SIGXFSZ` are put back by listening to them, and a blocked `SIGUSR1` stays
 blocked. Record: `doc/troubleshooting/node-execve-hands-on-nodes-own-signal-state-and-non-blocking-streams.md`.
 Imports only `node:` modules.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- one short question to env before this process is replaced. */

import {
  spawnSync,
} from 'node:child_process';

/**
 Program that can put signals back before it runs another.
 */
const ENVIRONMENT_PROGRAM = '/usr/bin/env';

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
 Replaces this process with Pants.

 @param program - Pants program

 @param words - arguments for Pants

 @param environment - environment for Pants

 @throws Error when this Node cannot replace its process, or the program cannot be started

 @example
 ```ts
 replaceWithPants({ program: '/repo/.cache/chromapm-bin/pants', words: ['--version'], environment: process.env });
 ```
 */
export function replaceWithPants({
  program,
  words,
  environment,
}: {
  readonly program: string;
  readonly words: readonly string[];
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): never {
  if (process.execve === undefined)
    throw new Error(`this Node, ${process.version}, has no process.execve; the Pants command guard needs Node 22.18 or later`,);
  /**
   What `env` answers when asked to put the signals back and print its version.
   */
  const asked = spawnSync(
    ENVIRONMENT_PROGRAM,
    [
      SIGNAL_RESET_OPTION,
      '--version',
    ],
    { stdio: 'ignore', },
  );
  /**
   Whether `env` can put the signals back. A program path holding `=` would be read by `env` as a variable.
   */
  const resettable = (!program.includes('=',))
    && (asked.status === 0);
  if (resettable)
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
