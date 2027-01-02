/**
 Running commands in, moving files in and out of, and opening a shell in a Beam
 container sandbox.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { DATA_DIR, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import { lineOnRunCommitMachine, } from '../../run-commit-machine-file.ts';
import {
  maskBeamText,
  runBeam,
} from '../beam-command-runner.ts';
import {
  NO_CONTAINER_ROUTE_RECORD,
  readContainerRouteRecord,
} from '../container-routes/route-store.ts';
import { validateBeamContainerName, } from './config.ts';

//region Constants

/**
 Milliseconds one `beam container exec` may take.
 */
export const EXEC_TIMEOUT_MS: number = 3_600_000;

/**
 Milliseconds in one second, the unit `beam container exec --timeout` takes.
 */
const MILLISECONDS_PER_SECOND: number = 1_000;

/**
 Seconds one `beam container exec` may take, passed past the command's own
 default of 300 seconds so a long build can finish.
 */
export const EXEC_TIMEOUT_SECONDS: number = EXEC_TIMEOUT_MS / MILLISECONDS_PER_SECOND;

/**
 Milliseconds one `beam container cp` may take.
 */
const CP_TIMEOUT_MS: number = 600_000;

/**
 Temporary folder prefix for pulled files.
 */
const PULL_TEMP_PREFIX: string = 'beam-container-pull-';

//endregion Constants

//region Identifier

/**
 Reads the provider identifier stored for one Beam container sandbox.

 @param name - machine name without mvm's prefix

 @returns provider identifier

 @throws Error when no record stands for the name

 @example
 ```ts
 const id = await beamContainerIdOf('dev-01');
 ```
 */
export async function beamContainerIdOf(name: string,): Promise<string> {
  validateBeamContainerName(name,);
  /**
   Record the route wrote when it created the sandbox.
   */
  const record = await readContainerRouteRecord({
    name,
    route: 'beam-container',
  },);
  if (record === NO_CONTAINER_ROUTE_RECORD) {
    throw new Error(
      `no Beam container sandbox named ${name} was recorded on this host; create one with mvm --backend beam-container create ${name}`,
    );
  }
  return record.providerName;
}

//endregion Identifier

//region Exec and shell

/**
 Runs one command in a Beam container sandbox.

 @param name - machine name without mvm's prefix

 @param words - words the caller gave, one a shell line or several an argv

 @param standardInput - whether the command may read this process's input

 @returns captured streams and exit status

 @throws Error when the container is not recorded or Beam refuses the call

 @example
 ```ts
 await beamContainerExec({ name: 'dev-01', words: ['true'] });
 ```
 */
export async function beamContainerExec({
  name,
  standardInput = 'end',
  startWhereRunWorked,
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly startWhereRunWorked?: boolean;
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Provider identifier of the sandbox.
   */
  const containerId = await beamContainerIdOf(name,);
  /**
   Line the container's shell reads.
   */
  const callerLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Line the sandbox's shell reads: the caller's line, or one starting where a
   `run-commit` machine's command worked.
   */
  const line = (startWhereRunWorked === true) ? lineOnRunCommitMachine(callerLine,) : callerLine;
  /**
   What `beam container exec` answered.
   */
  const answer = await runBeam({
    args: [
      'container',
      'exec',
      '--timeout',
      String(EXEC_TIMEOUT_SECONDS,),
      containerId,
      '--',
      '/bin/sh',
      '-c',
      line,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
    forwardStdin: standardInput === 'forward',
  },);
  if (answer.timedOut) {
    throw new Error(
      `beam container exec ${name} did not finish before its deadline`,
    );
  }
  return {
    exitCode: answer.status ?? 1,
    stderr: answer.stderr,
    stdout: answer.stdout,
  };
}

/**
 Opens an interactive shell in a Beam container sandbox.

 @param name - machine name without mvm's prefix

 @throws Error when Beam cannot open an interactive shell

 @example
 ```ts
 await beamContainerShell({ name: 'dev-01' });
 ```
 */
export async function beamContainerShell({ name, }: { readonly name: string; },): Promise<void> {
  /**
   Provider identifier of the sandbox.
   */
  const containerId = await beamContainerIdOf(name,);
  throw new Error(
    `mvm cannot open an interactive shell on the beam-container backend; run a command with \`mvm --backend beam-container exec ${name} -- <command>\`, or attach by hand with \`beam container attach ${containerId}\``,
  );
}

//endregion Exec and shell

//region Files

/**
 Copies one host file into a Beam container sandbox.

 @param name - machine name without mvm's prefix

 @param hostPath - host file to copy

 @param guestPath - path inside the sandbox

 @returns the sandbox path the file landed at

 @throws Error when the copy fails

 @example
 ```ts
 await beamContainerPush({ guestPath: '/tmp/a', hostPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function beamContainerPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  /**
   Provider identifier of the sandbox.
   */
  const containerId = await beamContainerIdOf(name,);
  /**
   Parent directory of the guest path, empty when the path names no folder.
   */
  const parent = guestPath.lastIndexOf('/');
  if (parent > 0) {
    /**
     What `beam container exec mkdir -p` answered.
     */
    const made = await runBeam({
      args: [
        'container',
        'exec',
        containerId,
        '--',
        'mkdir',
        '-p',
        guestPath.slice(
          0,
          parent,
        ),
      ],
      deadlineMs: CP_TIMEOUT_MS,
    },);
    if (made.status !== 0) {
      throw new Error(
        `beam container exec mkdir -p failed with status ${String(made.status ?? 'none',)}: ${
          maskBeamText(`${made.stderr}${made.stdout}`.trim(),)
        }`,
      );
    }
  }
  /**
   What `beam container cp` answered.
   */
  const copied = await runBeam({
    args: [
      'container',
      'cp',
      hostPath,
      `${containerId}:${guestPath}`,
    ],
    deadlineMs: CP_TIMEOUT_MS,
  },);
  if (copied.status !== 0) {
    throw new Error(
      `beam container cp failed with status ${String(copied.status ?? 'none',)}: ${
        maskBeamText(`${copied.stderr}${copied.stdout}`.trim(),)
      }`,
    );
  }
  return guestPath;
}

/**
 Copies one file out of a Beam container sandbox.

 @param name - machine name without mvm's prefix

 @param guestPath - path inside the sandbox

 @returns the file's bytes

 @throws Error when the copy or read fails

 @example
 ```ts
 const bytes = await beamContainerPull({ guestPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function beamContainerPull({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  /**
   Provider identifier of the sandbox.
   */
  const containerId = await beamContainerIdOf(name,);
  /**
   Temporary folder the copied file lands in.
   */
  const folder = await mkdtemp(join(
    DATA_DIR,
    PULL_TEMP_PREFIX,
  ),);
  /**
   Local file name inside that folder.
   */
  const localPath = join(
    folder,
    'file',
  );
  try {
    /**
     What `beam container cp` answered.
     */
    const copied = await runBeam({
      args: [
        'container',
        'cp',
        `${containerId}:${guestPath}`,
        localPath,
      ],
      deadlineMs: CP_TIMEOUT_MS,
    },);
    if (copied.status !== 0) {
      throw new Error(
        `beam container cp failed with status ${String(copied.status ?? 'none',)}: ${
          maskBeamText(`${copied.stderr}${copied.stdout}`.trim(),)
        }`,
      );
    }
    /**
     Bytes read from the pulled local file.
     */
    const bytes = await readFile(localPath,);
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    return bytes;
  }
  catch (error: unknown) {
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
    throw error;
  }
}

//endregion Files
