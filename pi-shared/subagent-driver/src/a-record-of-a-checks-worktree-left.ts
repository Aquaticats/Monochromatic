/**
 The record of a checks worktree a landing could not remove: where it lives under the checkout's `.git` folder, how it is
 written whole, and how a later landing reads it back, telling an unreadable file apart from a record.

 @module
 */

import {
  mkdir,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import {
  parsedJSON,
  textOfAFile,
} from './text-of-a-file.ts';

//region Constants

/**
 The folder under the checkout that holds every worktree of the repository.
 */
const WORKTREES_FOLDER = '.claude/worktrees';

/**
 The prefix of the worktree one landing's checks run in.
 */
export const CHECKS_WORKTREE_PREFIX = 'landing-checks-';

/**
 The folder under the checkout's `.git` folder that holds one record per checks worktree a failed removal left.
 */
const CHECKS_WORKTREE_RECORDS_FOLDER = 'landing-checks-worktrees-left';

/**
 The suffix of one checks worktree record file.
 */
const RECORD_FILE_SUFFIX = '.json';

//endregion Constants

/**
 One checks worktree a landing failed to remove, with the process of the landing that made it.
 */
export type ChecksWorktreeLeftRecord = {
  /**
   The checks worktree folder.
   */
  readonly worktree: string;

  /**
   The landing process number that made the worktree.
   */
  readonly pid: number;
};

/**
 What one checks worktree record file holds, or why it could not be read as a record.
 */
export type RecordInFile =
  | {
    /**
     The record the file holds.
     */
    readonly record: ChecksWorktreeLeftRecord;
  }
    | {
    /**
     Why the file holds no record.
     */
      readonly problem: string;
    };

//region Paths

/**
 The prefix every checks worktree path of one checkout starts with.

 @param checkoutFolder - the checkout the worktrees belong to

 @returns the path prefix

 @example
 ```ts
 const prefix = checksWorktreePathPrefixOf({ checkoutFolder: '/repo', });
 ```
 */
export function checksWorktreePathPrefixOf({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return join(
    checkoutFolder,
    ...WORKTREES_FOLDER.split('/',),
    CHECKS_WORKTREE_PREFIX,
  );
}

/**
 The folder holding the records of failed checks-worktree removals.

 @param checkoutFolder - the checkout the worktrees belong to

 @returns the records folder's path

 @example
 ```ts
 const folder = checksWorktreeRecordsFolderOf({ checkoutFolder: '/repo', });
 ```
 */
export function checksWorktreeRecordsFolderOf({ checkoutFolder, }: { readonly checkoutFolder: string },): string {
  return join(
    checkoutFolder,
    '.git',
    CHECKS_WORKTREE_RECORDS_FOLDER,
  );
}

/**
 The record file of one checks worktree.

 @param recordsFolder - the records folder

 @param worktree - the checks worktree

 @returns the record file's path

 @example
 ```ts
 const file = checksWorktreeRecordFileOf({ recordsFolder: '/repo/.git/landing-checks-worktrees-left', worktree: '/repo/.claude/worktrees/landing-checks-1-a', });
 ```
 */
function checksWorktreeRecordFileOf({
  recordsFolder,
  worktree,
}: {
  readonly recordsFolder: string;
  readonly worktree: string;
},): string {
  return join(
    recordsFolder,
    `${basename(worktree,)}${RECORD_FILE_SUFFIX}`,
  );
}

//endregion Paths

//region Writing and reading a record

/**
 Writes the record of a checks worktree a landing could not remove, under its own name so no lock is shared with another landing.

 @param checkoutFolder - the checkout the worktree belongs to
 
 @param worktree - the checks worktree that stands

 @param pid - the landing process number, this process by default

 @example
 ```ts
 await recordChecksWorktreeLeft({ checkoutFolder: '/repo', worktree: '/repo/.claude/worktrees/landing-checks-1-a', pid: 1, });
 ```
 */
export async function recordChecksWorktreeLeft({
  checkoutFolder,
  worktree,
  pid = process.pid,
}: {
  readonly checkoutFolder: string;
  readonly worktree: string;
  readonly pid?: number;
},): Promise<void> {
  /**
   The records folder.
   */
  const recordsFolder = checksWorktreeRecordsFolderOf({ checkoutFolder, },);
  await mkdir(
    recordsFolder,
    { recursive: true, },
  );
  /**
   The file the complete record replaces.
   */
  const file = checksWorktreeRecordFileOf({
    recordsFolder,
    worktree,
  },);
  /**
   The file written first, whose rename publishes the record whole.
   */
  const writing = `${file}.writing.${String(process.pid,)}`;
  await writeFile(
    writing,
    `${JSON.stringify({
      worktree,
      pid,
    },)}\n`,
    { encoding: 'utf8', },
  );
  await rename(
    writing,
    file,
  );
}

/**
 Reads one record file, naming why it holds no record when it does not.

 @param file - the record file

 @param prefix - the checks worktree path prefix

 @returns the record, or why the file holds none

 @example
 ```ts
 const shown = await recordInFileOf({ file: '/repo/.git/landing-checks-worktrees-left/landing-checks-1-a.json', prefix: '/repo/.claude/worktrees/landing-checks-', });
 ```
 */
export async function recordInFileOf({
  file,
  prefix,
}: {
  readonly file: string;
  readonly prefix: string;
},): Promise<RecordInFile> {
  /**
   The record file's text.
   */
  const shown = await textOfAFile({ path: file, },);
  if (shown.text === undefined) {
    return {
      problem: (shown.missing === true)
        ? 'it is no longer there'
        : (shown.problem ?? 'it could not be read'),
    };
  }
  /**
   What its text parsed as.
   */
  const parsed = parsedJSON({ text: shown.text, },);
  if ('why' in parsed) {
    return { problem: parsed.why, };
  }
  /**
   The object the text parsed as.
   */
  const { value, } = parsed;
  if (((typeof value) !== 'object') || (value === null)) {
    return { problem: 'its content is no record of a checks worktree', };
  }
  /**
   The worktree field.
   */
  const worktree: unknown = Reflect.get(
    value,
    'worktree',
  );
  /**
   The process number field.
   */
  const pid: unknown = Reflect.get(
    value,
    'pid',
  );
  if (((typeof worktree) !== 'string')
    || (!worktree.startsWith(prefix,))
    || ((typeof pid) !== 'number')
    || (!Number.isSafeInteger(pid,))
    || (pid <= 0)) {
    return { problem: 'its content names no checks worktree of this checkout and no landing process', };
  }
  return {
    record: {
      worktree,
      pid,
    },
  };
}

//endregion Writing and reading a record
