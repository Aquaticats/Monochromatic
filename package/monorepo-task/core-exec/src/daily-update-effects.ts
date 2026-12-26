/**
 The daily update's real effects over git, files and the desktop.

 @module
 */

import {
  type NotificationChannel,
  postNotification,
} from '@monochromatic-dev/desktop-notification-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';
import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  OUTPUT_TAIL_CHARACTERS,
  runCommandBounded,
} from './daily-update-command.ts';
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
 The error of a Git command that failed, with the last of what Git and its hooks printed.

 The spawning library's own message names the command and the exit status alone, so a refused commit would say nothing of
 why it was refused.

 @param error - what the spawning library threw

 @returns an error whose message ends with the printed words, and whose cause is the first one

 @example
 ```ts
 throw errorWithWhatGitPrinted(error,);
 ```
 */
export function errorWithWhatGitPrinted(error: Readonly<Pick<SubprocessError, 'message' | 'output'>>,): Error {
  /**
   The last of what Git and its hooks printed.
   */
  const printed = error.output
    .slice(-OUTPUT_TAIL_CHARACTERS,);
  return new Error(
    `${error.message}\n${printed}`,
    { cause: error, },
  );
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

//region Telling the owner

/**
 The kind of notification the daily update posts: one entry in System Settings, where the person's switches for it are
 kept under its name. The posting library creates it at the first notification.
 */
export const DAILY_UPDATE_CHANNEL: NotificationChannel = {
  name: 'monochromatic-daily-update',
  title: 'Daily update needs a look',
  description: 'The daily toolchain update stopped or found something',
  icon: 'dialog-warning',
  startsWithoutPopUp: false,
};

/**
 Characters of a notification body that are sent to the desktop.
 */
export const NOTIFICATION_BODY_CHARACTERS = 1_000;

/**
 Sends a desktop notification and writes the same text to the journal.

 The notification has normal urgency and goes away by itself. One that cannot be shown is logged with its reason and
 does not fail the caller, also when the notification library is missing or refuses the request, as one older than its
 sources can. The posting library ends its own wait for a server that does not answer.

 @param title - notification title

 @param body - notification text

 @param post - what posts the notification; a test of a missing library gives its own

 @example
 ```ts
 await notifyOwner({ title: 'Daily toolchain update needs a look', body: 'nothing landed', },);
 ```
 */
export async function notifyOwner({
  title,
  body,
  post = postNotification,
}: {
  readonly title: string;
  readonly body: string;
  readonly post?: typeof postNotification;
},): Promise<void> {
  process.stderr
    .write(`${title}\n${body}\n`,);
  try {
    await post({
      appName: 'toolchain-daily-update',
      appIcon: 'dialog-warning',
      title,
      // The desktop gets the opening; the journal has all of it.
      body: body.slice(
        0,
        NOTIFICATION_BODY_CHARACTERS,
      ),
      channel: DAILY_UPDATE_CHANNEL,
    },);
  }
  catch (error) {
    // A missing desktop must not turn a reported problem into a crash; the journal already has the text.
    process.stderr
      .write(`daily-update: no desktop notification was shown: ${String(error,)}\n`,);
  }
}

//endregion Telling the owner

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
export async function writeUtf8({
  absolutePath,
  text,
}: {
  readonly absolutePath: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(
    dirname(absolutePath,),
    { recursive: true, },
  );
  await writeFile(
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
      try {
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
      }
      catch (error) {
        throw (error instanceof SubprocessError) ? errorWithWhatGitPrinted(error,) : error;
      }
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
