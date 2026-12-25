/**
 The daily update's real effects over git, files and the desktop.

 @module
 */

import spawn, { SubprocessError, } from 'nano-spawn';
import {
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';

import { runCommandBounded, } from './daily-update-command.ts';
import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import {
  mergeThreeTexts,
  readTextAtCommit,
} from './daily-update-merge-git.ts';
import type { MERGE_CONFLICT, } from './daily-update-merge-text.ts';
import type {
  CommandOutcome,
  DailyUpdateEffects,
  LandedCommit,
} from './daily-update-run.ts';

/**
 Length of the two status letters and the space before the path in a `git status --porcelain=v1 -z` entry.
 */
export const PORCELAIN_PREFIX_LENGTH = 3;

/**
 Runs `git` in the repository.

 @param repository - absolute repository path

 @param args - arguments after `git -C <repository>`

 @returns standard output text

 @throws SubprocessError when git exits nonzero

 @example
 ```ts
 const names = await git({ repository: '/r', args: ['ls-files', '-z',], },);
 ```
 */
export async function git({
  repository,
  args,
}: {
  readonly repository: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   What git printed.
   */
  const result = await spawn(
    'git',
    [
      '-C',
      repository,
      ...args,
    ],
  );
  return result.stdout;
}

/**
 Splits NUL-separated git output.

 @param output - text from a `-z` command

 @returns the non-empty entries

 @example
 ```ts
 splitNul('a\0b\0',); // ['a', 'b']
 ```
 */
export function splitNul(output: string,): readonly string[] {
  return output.split('\0',)
    .filter(function isEntry(entry,) {
      return entry !== '';
    },);
}

/**
 The environment the desktop notifier runs with: the caller's, with the session bus address exactly as the caller has
 it. An address the caller does not have is never invented, so a process that was given no bus (a test, a fixture) can
 never reach the owner's desktop by a guessed path; the timer's unit sets the address itself.

 @param environment - the caller's environment

 @returns a copy to give the notifier

 @example
 ```ts
 notifierEnvironment({ environment: { DBUS_SESSION_BUS_ADDRESS: 'unix:path=/run/user/1000/bus', }, },);
 ```
 */
export function notifierEnvironment({
  environment,
}: {
  readonly environment: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  return { ...environment, };
}

/**
 Name of the environment variable that replaces the notification program: `notify-send` when unset or empty.
 */
export const NOTIFIER_VARIABLE = 'MONOCHROMATIC_DAILY_UPDATE_NOTIFIER';

/**
 The program the desktop notification step runs: `notify-send`, or the program the environment names.
 The variable belongs to the machine, never to repository configuration; tests point it at a stand-in that records
 what would have been shown.

 @param environment - the environment the notification step sees

 @returns the program to run

 @example
 ```ts
 notifierProgram({ environment: { MONOCHROMATIC_DAILY_UPDATE_NOTIFIER: '/tmp/stand-in', }, },);
 ```
 */
export function notifierProgram({
  environment,
}: {
  readonly environment: Readonly<Record<string, string>>;
},): string {
  /**
   The configured override, empty when the environment sets none.
   */
  const configured = environment[NOTIFIER_VARIABLE] ?? '';
  return configured === '' ? 'notify-send' : configured;
}

/**
 This process's environment without the variables that are unset.

 @returns the variables that have a value

 @example
 ```ts
 const environment = definedEnvironment();
 ```
 */
export function definedEnvironment(): Readonly<Record<string, string>> {
  /**
   Variables with a value.
   */
  const defined: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if (value !== undefined)
      defined[name] = value;
  }
  return defined;
}

/**
 Sends a desktop notification and writes the same text to the journal.

 @param title - notification title

 @param body - notification text

 @example
 ```ts
 await notifyOwner({ title: 'Daily toolchain update needs a look', body: 'nothing landed', },);
 ```
 */
export async function notifyOwner({
  title,
  body,
}: {
  readonly title: string;
  readonly body: string;
},): Promise<void> {
  process.stderr
    .write(`${title}\n${body}\n`,);
  /**
   Maximum characters of the body shown on the desktop; the journal has all of it.
   */
  const shown = body.slice(
    0,
    NOTIFICATION_BODY_CHARACTERS,
  );
  /**
   The caller's environment, read once for the notification program and its own environment.
   */
  const environment = definedEnvironment();
  try {
    await spawn(
      notifierProgram({ environment, },),
      [
        '--app-name',
        'toolchain-daily-update',
        '--icon',
        'dialog-warning',
        title,
        shown,
      ],
      {
        env: notifierEnvironment({ environment, },),
        timeout: NOTIFY_TIMEOUT_MS,
      },
    );
  }
  catch (error) {
    // A missing desktop must not turn a reported problem into a crash; the journal already has the text.
    process.stderr
      .write(
      `daily-update: no desktop notification was shown: ${String(error,)} ${
          (Error.isError(error,)) && ('stderr' in error) ? String(error.stderr,) : ''
        }\n`,
      );
  }
}

/**
 Longest `notify-send` may take, in milliseconds.
 GLib's D-Bus calls wait 25 seconds for an answer at most, which is the longest `notify-send` can wait on a bus whose
 service does not answer; measured 2026-11-07: 0.6 seconds against a private bus with no notification service.
 */
export const NOTIFY_TIMEOUT_MS = 30_000;

/**
 Characters of a notification body that are sent to the desktop.
 */
export const NOTIFICATION_BODY_CHARACTERS = 1_000;

/**
 Whether an error is the operating system saying a path is not there.

 @param error - the caught value

 @returns true when the operating system answered that nothing is at the path

 @example
 ```ts
 isMissingPathError(Object.assign(new Error('nope',), { code: 'ENOENT', },)); // true
 ```
 */
export function isMissingPathError(error: unknown,): boolean {
  if ((typeof error) !== 'object')
    return false;
  if (error === null)
    return false;
  if (!('code' in error))
    return false;
  return error.code === 'ENOENT';
}

/**
 Reads a file's text, answering that nothing is at the path when there is nothing there.
 A path the operating system refuses for any other reason still rejects, because a file that exists and cannot be read
 is a stop, never "nothing there".

 @param absolutePath - absolute path

 @returns the text, or `FILE_NOT_THERE` when nothing is at the path

 @throws Error when the file exists and cannot be read

 @example
 ```ts
 await readUtf8OrMissing('/etc/hostname',);
 ```
 */
export async function readUtf8OrMissing(absolutePath: string,): Promise<FileText> {
  try {
    return await readFile(
      absolutePath,
      'utf8',
    );
  }
  catch (error) {
    if (isMissingPathError(error,))
      return FILE_NOT_THERE;
    throw error;
  }
}

/**
 Replaces a file's text.

 @param absolutePath - absolute path of the file

 @param text - new contents

 @example
 ```ts
 await writeUtf8({ absolutePath: '/r/a', text: 'x', },);
 ```
 */
export function writeUtf8({
  absolutePath,
  text,
}: {
  readonly absolutePath: string;
  readonly text: string;
},): Promise<void> {
  return writeFile(
    absolutePath,
    text,
  );
}

/**
 Removes a file, leaving a file that is already absent alone.

 @param absolutePath - absolute path of the file

 @example
 ```ts
 await removeFileAt('/r/a',);
 ```
 */
export async function removeFileAt(absolutePath: string,): Promise<void> {
  await rm(
    absolutePath,
    { force: true, },
  );
}

/**
 Writes one line to the journal.

 @param line - text without a newline

 @example
 ```ts
 logLine('running: pants --no-pantsd run //:chromapm.update',);
 ```
 */
export function logLine(line: string,): void {
  process.stderr
    .write(`daily-update: ${line}\n`,);
}

/**
 Lists the commits one commit's history holds that another's does not, newest first, through Git's own log.

 @param repository - absolute repository path

 @param from - commit whose history is left out

 @param to - commit whose history is listed

 @returns one entry per commit with its full object name and subject

 @example
 ```ts
 await readCommitsBetween({ repository: '/r', from: 'abc', to: 'HEAD', },);
 ```
 */
export async function readCommitsBetween({
  repository,
  from,
  to,
}: {
  readonly repository: string;
  readonly from: string;
  readonly to: string;
},): Promise<readonly LandedCommit[]> {
  /**
   Git's log lines, each with the object name, a NUL byte and the subject.
   */
  const output = await git({
    repository,
    args: [
      'log',
      '--format=%H%x00%s',
      `${from}..${to}`,
    ],
  },);
  if (output === '')
    return [];
  return output.split('\n',)
    .flatMap(function parse(line,) {
      /**
       Position of the separator between the object name and the subject.
       */
      const separator = line.indexOf('\0',);
      if (separator === (-1))
        return [];
      return [{
        commit: line.slice(
          0,
          separator,
        ),
        subject: line.slice(separator + 1,),
      },];
    },);
}

/**
 Builds the real effects for a repository.

 @param repository - absolute repository path

 @returns the effects

 @example
 ```ts
 const effects = realEffects('~/Monochromatic',);
 ```
 */
export function realEffects(repository: string,): DailyUpdateEffects {
  return {
    repository,
    textAtCommit: function textAtCommit({
      commit,
      path,
    },): Promise<FileText> {
      return readTextAtCommit({
        repository,
        commit,
        path,
      },);
    },
    mergeTexts: function mergeTexts({
      base,
      head,
      work,
    },): Promise<string | typeof MERGE_CONFLICT> {
      return mergeThreeTexts({
        repository,
        base,
        head,
        work,
      },);
    },
    runCommand: function runInRepository(command,): Promise<CommandOutcome> {
      return runCommandBounded({
        repository,
        command,
      },);
    },
    dirtyPaths: async function dirtyPaths(): Promise<readonly string[]> {
      return splitNul(await git({
        repository,
        args: [
          'status',
          '--porcelain=v1',
          '-z',
        ],
      },),)
        .map(
        function pathOf(entry,) {
          return entry.slice(PORCELAIN_PREFIX_LENGTH,);
        },
        );
    },
    trackedPaths: async function trackedPaths(): Promise<readonly string[]> {
      return splitNul(await git({
        repository,
        args: [
          'ls-files',
          '-z',
        ],
      },),);
    },
    readText: readUtf8OrMissing,
    writeText: writeUtf8,
    removeFile: removeFileAt,
    commit: async function commit({
      message,
      paths,
    },): Promise<void> {
      await git({
        repository,
        args: [
          'commit',
          '--message',
          message,
          '--',
          ...paths,
        ],
      },);
    },
    headCommit: async function headCommit(): Promise<string> {
      return (await git({
        repository,
        args: [
          'rev-parse',
          'HEAD',
        ],
      },)).trim();
    },
    commitsLandedSince: function commitsLandedSince(startHead,): Promise<readonly LandedCommit[]> {
      return readCommitsBetween({
        repository,
        from: startHead,
        to: 'HEAD',
      },);
    },
    notify: notifyOwner,
    log: logLine,
  };
}
