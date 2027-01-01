/**
 Executing commands and moving files in a Podman container, and opening a
 shell in it.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import { DATA_DIR, } from '../../config.ts';
import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  commandInRunCommitMachineOf,
  runCommitCommandContextOfName,
} from '../run-commit/exec-context.ts';
import {
  podmanCommand,
  podmanContainerName,
  validatePodmanName,
} from './config.ts';
import {
  podmanOutputExcerpt,
  runPodman,
} from './runner.ts';

//region Constants

/**
 Milliseconds one `podman exec` may take.
 */
const EXEC_TIMEOUT_MS: number = 3_600_000;

/**
 Temporary folder prefix for pulled files.
 */
const PULL_TEMP_PREFIX: string = 'podman-pull-';

//endregion Constants

//region Answers

/**
 Turns a Podman answer into an exec result.

 @param answer - what `podman exec` answered

 @returns captured streams and exit status

 @example
 ```ts
 const result = execResultOf({ answer });
 ```
 */
function execResultOf(answer: {
  readonly status?: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly timedOut: boolean;
},): ExecResult {
  if (answer.timedOut) {
    throw new Error(
      `podman exec did not finish before its deadline: ${podmanOutputExcerpt(answer,)}`,
    );
  }
  return {
    exitCode: answer.status ?? 1,
    stderr: answer.stderr,
    stdout: answer.stdout,
  };
}

//endregion Answers

//region Exec and shell

/**
 Runs one command in a Podman container.

 @param name - machine name without mvm's prefix

 @param words - words the caller gave, one a shell line or several an argv

 @param standardInput - whether the command may read this process's input

 @returns captured streams and exit status

 @throws Error when the command times out or the container is absent

 @example
 ```ts
 await podmanExec({ name: 'dev-01', words: ['true'] });
 ```
 */
export async function podmanExec({
  name,
  standardInput = 'end',
  words,
}: {
  readonly name: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  validatePodmanName(name,);
  /**
   Line the container's shell reads.
   */
  const rawLine = shellLineFromWords({
    osFamily: 'linux',
    words,
  },);
  /**
   Account and checkout of a run-commit machine, when this one is one.
   */
  const context = await runCommitCommandContextOfName({ name, },);
  /**
   Line the container's shell reads, starting as a run-commit machine's command did.
   */
  const line = commandInRunCommitMachineOf({
    command: rawLine,
    context,
  },);
  /**
   What `podman exec` answered.
   */
  const answer = await runPodman({
    args: [
      'exec',
      podmanContainerName(name,),
      '/bin/sh',
      '-c',
      line,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
    forwardStdin: standardInput === 'forward',
  },);
  return execResultOf(answer,);
}

/**
 Opens an interactive shell in a Podman container on this process's own terminal
 streams.

 @param name - machine name without mvm's prefix

 @throws Error when Podman cannot be started

 @example
 ```ts
 await podmanShell({ name: 'dev-01' });
 ```
 */
export async function podmanShell({ name, }: { readonly name: string; },): Promise<void> {
  validatePodmanName(name,);
  /**
   Command mvm runs for Podman.
   */
  const [executable, ...leading] = podmanCommand();
  try {
    await nanoSpawn(
      executable,
      [
        ...leading,
        'exec',
        '-it',
        podmanContainerName(name,),
        '/bin/sh',
      ],
      {
        stderr: 'inherit',
        stdin: 'inherit',
        stdout: 'inherit',
      },
    );
  }
  catch (error: unknown) {
    if (error instanceof SubprocessError) {
      throw new Error(
        `podman exec shell exited ${String(error.exitCode ?? 'without a status',)}`,
        { cause: error, },
      );
    }
    throw error;
  }
}

//endregion Exec and shell

//region Files

/**
 Copies one host file into a Podman container.

 @param name - machine name without mvm's prefix

 @param hostPath - host file to copy

 @param guestPath - path inside the container

 @returns the container path the file landed at

 @throws Error when the copy or folder creation fails

 @example
 ```ts
 await podmanPush({ guestPath: '/tmp/a', hostPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function podmanPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  validatePodmanName(name,);
  /**
   Full container name.
   */
  const fullName = podmanContainerName(name,);
  /**
   Parent directory of the guest path, empty when the path names no folder.
   */
  const parent = guestPath.lastIndexOf('/');
  if (parent > 0) {
    /**
     What `mkdir -p` answered.
     */
    const made = await runPodman({
      args: [
        'exec',
        fullName,
        'mkdir',
        '-p',
        guestPath.slice(
          0,
          parent,
        ),
      ],
      deadlineMs: EXEC_TIMEOUT_MS,
    },);
    if (made.status !== 0) {
      throw new Error(
        `podman exec mkdir -p failed with status ${String(made.status ?? 'none',)}: ${
          podmanOutputExcerpt(made,)
        }`,
      );
    }
  }
  /**
   What `podman cp` answered.
   */
  const copied = await runPodman({
    args: [
      'cp',
      hostPath,
      `${fullName}:${guestPath}`,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
  },);
  if (copied.status !== 0) {
    throw new Error(
      `podman cp failed with status ${String(copied.status ?? 'none',)}: ${
        podmanOutputExcerpt(copied,)
      }`,
    );
  }
  return guestPath;
}

/**
 Copies one file out of a Podman container.

 @param name - machine name without mvm's prefix

 @param guestPath - path inside the container

 @returns the file's bytes

 @throws Error when the copy or read fails

 @example
 ```ts
 const bytes = await podmanPull({ guestPath: '/tmp/a', name: 'dev-01' });
 ```
 */
export async function podmanPull({
  guestPath,
  name,
}: {
  readonly name: string;
  readonly guestPath: string;
},): Promise<Buffer> {
  validatePodmanName(name,);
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
     What `podman cp` answered.
     */
    const copied = await runPodman({
      args: [
        'cp',
        `${podmanContainerName(name,)}:${guestPath}`,
        localPath,
      ],
      deadlineMs: EXEC_TIMEOUT_MS,
    },);
    if (copied.status !== 0) {
      throw new Error(
        `podman cp failed with status ${String(copied.status ?? 'none',)}: ${
          podmanOutputExcerpt(copied,)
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
