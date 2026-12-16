#!/usr/bin/env node
/**
 `run-gh-outside-its-apparmor-profile`: the program a run's unit finds first on its `PATH` under the name `gh`, which runs the
 account's real `gh` under the unconfined AppArmor profile.

 Why: `gh` has an AppArmor profile on this machine, and inside the user and mount namespace a unit with `ReadOnlyPaths=` gets, that
 profile's file rule for `/run/user/<uid>/bus` no longer permits writing the connected D-Bus socket. The D-Bus connection opens, the
 first one-byte `sendmsg` with `SCM_CREDENTIALS` succeeds, and the next `write` ends with `EACCES`, so `gh` never sends its D-Bus
 authentication, never reaches the keyring, and answers HTTP 401. `aa-exec --profile=unconfined` changes the profile of the same
 process immediately before `execve` of the real `gh`, and the measured run then reads `/run/user/<uid>/bus` as the account does.

 What this does not change: the unit's mount namespace, its `ReadOnlyPaths=` and its `ReadWritePaths=` stay as the launcher wrote
 them, so the main checkout stays read-only for `gh` as for every other program of the run. Every other program of a run already
 runs unconfined, so this gives `gh` no reach inside the unit that a run's own shell did not have.

 What it does when `aa-exec` is not on the run's `PATH`: it runs the real `gh` directly, which is the behaviour a machine without
 AppArmor needs.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  delimiter,
  dirname,
  resolve,
} from 'node:path';
import { env, } from 'node:process';
import {
  NO_SUCH_PROGRAM,
  programOnAPath,
} from './program-on-a-path.ts';

/**
 The profile name `aa-exec` takes to change the process to the unconfined profile before the real `gh` is executed.
 */
const UNCONFINED_PROFILE: string = 'unconfined';

/**
 The program searched for under the name the run types and under the tool that changes its profile.
 */
const GH_PROGRAM_NAME: string = 'gh';

/**
 The tool that changes the profile a process will run under.
 */
const AA_EXEC_PROGRAM_NAME: string = 'aa-exec';

/**
 The status a shell gives a command whose program is not on the search path, which the wrapper answers when it finds no real `gh`.
 */
const COMMAND_NOT_FOUND_STATUS = 127;

/**
 One entry of `PATH` removed by its absolute path, leaving the search path a shell would use without the wrapper's own folder.

 @param path - the search path, as `PATH` holds it

 @param ownFolder - the folder of this wrapper, which must not be searched or the search finds this wrapper again

 @returns the search path without that folder, in the order it was given

 @example
 ```ts
 const path = searchPathWithout({ path: '/runs/a/bin:/usr/bin', ownFolder: '/runs/a/bin', });
 ```
 */
function searchPathWithout({
  path,
  ownFolder,
}: {
  readonly path: string;
  readonly ownFolder: string;
},): string {
  /**
   The wrapper's own folder as an absolute path, which a relative `PATH` entry is compared after resolving from this folder too.
   */
  const excluded = resolve(
    ownFolder,
  );
  return path.split(delimiter,)
    .filter(function isNotTheWrappersFolder(entry,) {
      return (entry !== '') && (resolve(entry,) !== excluded);
    },)
    .join(delimiter,);
}

/**
 Starts the account's real `gh` with this process's words, under the unconfined profile when `aa-exec` can be found.

 @returns the status the program ended with

 @throws Error when no real `gh` is on the search path, or when the program could not be started

 @example
 ```ts
 process.exitCode = await runGhOutsideItsProfile();
 ```
 */
async function runGhOutsideItsProfile(): Promise<number> {
  /**
   The process's own words after this program's name.
   */
  const words: readonly string[] = process.argv
    .slice(2,);
  /**
   The folder this wrapper was reached through, whose `PATH` entry must not resolve `gh` back to this wrapper.
   */
  const ownFolder = dirname(resolve(process.argv[1] ?? '.',),);
  /**
   The search path with this wrapper's own folder left out.
   */
  const searchPath = searchPathWithout({
    path: env.PATH ?? '',
    ownFolder,
  },);
  /**
   The account's real `gh`, or that this search path holds none.
   */
  const realGh = await programOnAPath({
    name: GH_PROGRAM_NAME,
    path: searchPath,
    folder: process.cwd(),
  },);
  if (realGh === NO_SUCH_PROGRAM) {
    /**
     What this wrapper says when no real `gh` is on its search path.
     */
    const missingMessage = `this run's gh wrapper found no real gh on its PATH without its own folder ${ownFolder}, so it cannot start the command.\n`;
    process.stderr
      .write(missingMessage,);
    return COMMAND_NOT_FOUND_STATUS;
  }
  /**
   The profile-changing tool, when this machine has one.
   */
  const aaExec = await programOnAPath({
    name: AA_EXEC_PROGRAM_NAME,
    path: searchPath,
    folder: process.cwd(),
  },);
  /**
   The program to start, and its words: `aa-exec` changes the profile and execs the real `gh`, and a machine without `aa-exec`
   starts the real `gh` itself.
   */
  const program = (aaExec === NO_SUCH_PROGRAM) ? realGh : aaExec;
  /**
   The words the program is started with.
   */
  const programWords = (aaExec === NO_SUCH_PROGRAM)
    ? [...words,]
    : [
      `--profile=${UNCONFINED_PROFILE}`,
      '--',
      realGh,
      ...words,
    ];
  try {
    /**
     The program, with this process's own standard input, output and error, so no byte of them is copied or re-encoded.
     */
    const started = spawn(
      program,
      programWords,
      { stdio: 'inherit', },
    );
    await once(
      started,
      'exit',
    );
    return started.exitCode ?? 1;
  }
  catch (error) {
    /**
     What this wrapper says when the program could not be started.
     */
    const startMessage = `this run's gh wrapper could not start ${program}: ${String(error,)}\n`;
    process.stderr
      .write(startMessage,);
    return 1;
  }
}

process.exitCode = await runGhOutsideItsProfile();
