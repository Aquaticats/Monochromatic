/**
 Finds the branch a run was started on from the `.branch` record the brief folder holds, looking first at the brief file's own
 folder and then at the brief folders the state folder's started and queue lists name, newest line first.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  isAbsolute,
  join,
  resolve,
} from 'node:path';

/**
 The name a brief folder gives its branch record.
 */
const BRANCH_FILE_SUFFIX = '.branch';

/**
 The state folder's queue files, in the order an ended run's brief is looked for: started first, since a run that ended was
 started, then the pending queue.
 */
const QUEUE_FILE_NAMES: readonly string[] = [
  'started.txt',
  'queue.txt',
];

/**
 Reads a file's lines, answering no lines when it is missing or unreadable.

 @param path - the file to read

 @returns its non-empty trimmed lines

 @example
 ```ts
 const lines = linesOfAFile('/state/started.txt',);
 ```
 */
async function linesOfAFile(path: string,): Promise<readonly string[]> {
  try {
    return (await readFile(
      path,
      { encoding: 'utf8', },
    )).split('\n',)
      .map(function trimmed(line,) {
        return line.trim();
      },)
      .filter(function nonEmpty(line,) {
        return line !== '';
      },);
  }
  catch (_error: unknown) {
    // A queue file that is not there names no brief folder; the other records are still looked at.
    return [];
  }
}

/**
 Reads the branch in a branch record file, or empty text when the file is missing or empty.

 @param file - the `.branch` record file

 @returns the branch text, trimmed

 @example
 ```ts
 const branch = branchInRecordFile('/briefs/a/a.branch',);
 ```
 */
async function branchInRecordFile(file: string,): Promise<string> {
  try {
    return (await readFile(
      file,
      { encoding: 'utf8', },
    )).trim();
  }
  catch (_error: unknown) {
    return '';
  }
}

/**
 Lists the candidate `.branch` record files for one run, newest queue lines first.

 @param stateFolder - the state folder holding started.txt and queue.txt

 @param name - the run's full name

 @param briefFile - the new brief's file, when the caller named one

 @returns the record files in the order they are read

 @example
 ```ts
 const files = branchRecordFilesOf({ stateFolder: '/state', name: 'a', }); 
 ```
 */
async function branchRecordFilesOf({
  stateFolder,
  name,
  briefFile,
}: {
  readonly stateFolder: string;
  readonly name: string;
  readonly briefFile?: string;
}): Promise<readonly string[]> {
  /**
   The record files to try, most direct first.
   */
  const files: string[] = [];
  if (briefFile !== undefined) {
    files.push(join(
      dirname(briefFile,),
      `${name}${BRANCH_FILE_SUFFIX}`,
    ),);
  }
  files.push(
    join(
      stateFolder,
      `${name}${BRANCH_FILE_SUFFIX}`,
    ),
    join(
      stateFolder,
      name,
      `${name}${BRANCH_FILE_SUFFIX}`,
    ),
    join(
      stateFolder,
      'queue',
      `${name}${BRANCH_FILE_SUFFIX}`,
    ),
    join(
      stateFolder,
      'queue',
      name,
      `${name}${BRANCH_FILE_SUFFIX}`,
    ),
  );
  /**
   The queue files' lines, read together, each in the order they were written.
   */
  const queueLines = await Promise.all(QUEUE_FILE_NAMES.map(async function readQueue(fileName,) {
    return await linesOfAFile(join(
      stateFolder,
      fileName,
    ),);
  },),);
  for (const lines of queueLines) {
    for (const line of lines.toReversed()) {
      /**
       The brief folder the line names.
       */
      const folder = isAbsolute(line,)
        ? line
        : resolve(
          stateFolder,
          line,
        );
      if (basename(folder,) !== name) {
        continue;
      }
      files.push(join(
        folder,
        `${name}${BRANCH_FILE_SUFFIX}`,
      ),);
    }
  }
  return files;
}

/**
 Reads the branch a brief's `.branch` record names for one run.

 @param stateFolder - the state folder whose started and queue lists name brief folders

 @param name - the run's full name

 @param briefFile - the new brief's file, when the caller named one

 @returns the branch, or no branch when no record names one

 @example
 ```ts
 const branch = await branchFromBriefRecord({ stateFolder: '/state', name: 'a', });
 ```
 */
export async function branchFromBriefRecord({
  stateFolder,
  name,
  briefFile,
}: {
  readonly stateFolder: string;
  readonly name: string;
  readonly briefFile?: string;
}): Promise<{ readonly branch?: string }> {
  /**
   The candidate record files, in lookup order.
   */
  const files = await branchRecordFilesOf({
    stateFolder,
    name,
    ...((briefFile === undefined) ? {} : { briefFile, }),
  },);
  /**
   Every candidate's branch text, read together so the first non-empty one in lookup order wins.
   */
  const branches = await Promise.all(files.map(async function readRecord(file,) {
    return await branchInRecordFile(file,);
  },),);
  for (const branch of branches) {
    if (branch !== '') {
      return { branch, };
    }
  }
  return {};
}
