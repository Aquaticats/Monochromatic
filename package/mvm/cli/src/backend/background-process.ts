/**
 One shared way to start a detached background job and leave its later line for
 the next command to read on standard error, so the command that triggered the
 job ends at once and never writes that line into another program's standard
 output.

 @module
 */

import { randomBytes, } from 'node:crypto';
import { spawn, } from 'node:child_process';
import {
  mkdir,
  readFile,
  readdir,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { pathExists, } from '../path-exists.ts';

//region Constants

/**
 Bytes in the random part of a message file name or claim name.
 */
const MESSAGE_TOKEN_BYTES = 8;

//endregion Constants

//region This program's own workers

/**
 Whether this program answers the hidden words its background workers start with.
 */
const program = { runsItsOwnWorkers: false, };

/**
 Declares that this program answers the hidden words a background worker starts
 with, as the `mvm` command does before it reads its own arguments.

 @example
 ```ts
 declareThatThisProgramRunsItsOwnWorkers();
 ```
 */
export function declareThatThisProgramRunsItsOwnWorkers(): void {
  program.runsItsOwnWorkers = true;
}

/**
 The script a background worker of this program is started with, or nothing for a
 program that has not declared that it answers a worker's hidden words. Such a
 program (a server or a test's helper that uses mvm's code) would run its own work
 a second time beside itself instead of the worker's.

 @returns path of the running script, or empty text when no worker may be started

 @example
 ```ts
 const entry = scriptOfThisProgramsWorkers();
 if (entry === '')
   return;
 ```
 */
export function scriptOfThisProgramsWorkers(): string {
  return program.runsItsOwnWorkers ? (process.argv[1] ?? '') : '';
}

/**
 Script the mvm command runs from, for a background unit or worker.

 The mvm command itself answers the script it runs from after it declared that
 it answers its background workers' hidden words. Any other program that uses
 mvm's code answers the mvm command's file beside this module: `cli.ts` when
 this code runs from source, `cli.mjs` beside the built modules, only when that
 file exists; otherwise empty text, so no unit starts a copy of the caller.

 @returns path of the mvm command's script, or empty text when none stands beside this code

 @example
 ```ts
 const entry = await scriptOfTheMvmCommand();
 if (entry === '')
   return;
 ```
 */
export async function scriptOfTheMvmCommand(): Promise<string> {
  if (program.runsItsOwnWorkers)
    return scriptOfThisProgramsWorkers();
  /**
   Folder holding this module, where the command's file stands beside it or one folder above it.
   */
  const here = import.meta.dirname;
  /**
   File holding this module, whose ending says whether it runs from source.
   */
  const thisFile = import.meta.filename;
  /**
   The mvm command file beside this module, from source or from the built modules.
   */
  const command = thisFile.endsWith('.ts',)
    ? join(
      here,
      '..',
      'cli.ts',
    )
    : join(
      here,
      'cli.mjs',
    );
  return await pathExists(command,)
    ? command
    : '';
}

//endregion This program's own workers

//region Background process

/**
 Starts a detached process and lets the caller return without waiting for it. A
 refusal to start it is swallowed, so the command that asked for it is not
 failed by the background job.

 @param executable - program to run

 @param args - arguments passed to the program

 @example
 ```ts
 startDetachedProcess({ executable: process.execPath, args: [entry, flag] });
 ```
 */
export function startDetachedProcess({
  args,
  executable,
}: {
  readonly args: readonly string[];
  readonly executable: string;
},): void {
  /**
   Detached child whose failure no one waits for.
   */
  const child = spawn(
    executable,
    [...args,],
    {
      detached: true,
      stdio: 'ignore',
    },
  );
  child.on(
    'error',
    function ignoreStartFailure(): void {
      // A detached job that could not start is not the caller's failure.
    },
  );
  child.unref();
}

//endregion Background process

//region Pending lines

/**
 Leaves one line for a later command to read on standard error.

 @param dir - folder holding pending message files

 @param key - provider or job key the line belongs to

 @param text - line to leave, without its ending newline

 @example
 ```ts
 await writeBackgroundMessage({ dir, key: 'beam', text: 'ended mvm-x' });
 ```
 */
export async function writeBackgroundMessage({
  dir,
  key,
  text,
}: {
  readonly dir: string;
  readonly key: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(
    dir,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  /**
   Unique file holding this one line.
   */
  const path = join(
    dir,
    `${key}.${randomBytes(MESSAGE_TOKEN_BYTES,)
      .toString('hex',)}.txt`,
  );
  await writeFile(
    path,
    `${text}\n`,
    { mode: 0o600, },
  );
}

/**
 Prints every pending line of one key to the supplied writer, once each: a line
 is claimed with an atomic rename before it is read, so a second command never
 prints it again.

 @param dir - folder holding pending message files

 @param key - provider or job key the lines belong to

 @param write - function that writes to the command's standard error

 @example
 ```ts
 await printBackgroundMessages({ dir, key: 'beam', write: (text) => process.stderr.write(text) });
 ```
 */
export async function printBackgroundMessages({
  dir,
  key,
  write,
}: {
  readonly dir: string;
  readonly key: string;
  readonly write: (text: string,) => void;
},): Promise<void> {
  /**
   Entries of the pending message folder, empty when the folder stands not yet.
   */
  const entries = await (async function entriesOrNone(): Promise<readonly string[]> {
    try {
      return await readdir(dir,);
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  })();
  for (const entry of entries) {
    if ((!entry.startsWith(`${key}.`,)) || (!entry.endsWith('.txt',)))
      continue;
    /**
     Path of one pending line.
     */
    const path = join(
      dir,
      entry,
    );
    /**
     Claimed path that only one command can take.
     */
    const claimed = join(
      dir,
      `.${entry}.${String(process.pid,)}.${randomBytes(MESSAGE_TOKEN_BYTES,)
        .toString('hex',)}.read`,
    );
    try {
      // oxlint-disable-next-line no-await-in-loop -- one message file at a time, each claimed once
      await rename(
        path,
        claimed,
      );
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        continue;
      throw error;
    }
    /* oxlint-disable no-await-in-loop -- one claimed line at a time, printed once before its removal */
    /**
     Claim of one message file, which removes the claimed file on scope exit.
     A reader killed after the rename leaves its claimed dot file behind, so
     at most that one line is lost and never printed twice.
     */
    await using _claimed = {
      async [Symbol.asyncDispose](): Promise<void> {
        try {
          await unlink(claimed,);
        }
        catch (error: unknown) {
          if (!(Error.isError(error,) && ('code' in error)
            && (error.code === 'ENOENT')))
            throw error;
        }
      },
    };
    /* oxlint-enable no-await-in-loop */
    /**
     Text of the claimed message, printed once then removed.
     */
    // oxlint-disable-next-line no-await-in-loop -- read the claimed message before printing it once
    const text = await readFile(
      claimed,
      'utf8',
    );
    write(text,);
  }
}

//endregion Pending lines
