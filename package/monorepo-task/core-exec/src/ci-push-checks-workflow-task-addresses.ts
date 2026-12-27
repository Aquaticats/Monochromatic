/**
 The Pants task addresses that workflow and action files name, so a job can leave a task another workflow runs alone.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Constants

/**
 What separates the words of a line of a workflow that could be a task's address.
 */
const WORD_ENDS: readonly string[] = [
  '\t',
  '"',
  '\'',
];

/**
 The folders whose files are read as workflows and composite actions.
 */
const WORKFLOW_FOLDERS: readonly string[] = [
  '.github/workflows',
  '.github/actions',
];

/**
 The endings of a workflow or action file.
 */
const WORKFLOW_SUFFIXES: readonly string[] = [
  '.yml',
  '.yaml',
];

//endregion Constants

//region Reading the addresses

/**
 Whether a failed read found no file or folder.

 @param error - what the read threw

 @returns whether the file or folder is absent

 @example
 ```ts
 isMissingFile({ code: 'ENOENT' }); // true
 ```
 */
function isMissingFile(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Every task a workflow or action file names, as the runner would be given it: each word starting with `//` and holding a
 colon, on a line that is no comment.

 @param text - the file's text

 @returns each word as a Pants address, whether or not a target of that name exists

 @example
 ```ts
 addressesNamedIn('        run: pants export-codegen //package/a/b:test:unit\n'); // ['//package/a/b:test.unit']
 ```
 */
export function addressesNamedIn(text: string,): readonly string[] {
  return text.split('\n',)
    .filter(function isNoComment(line: string,): boolean {
      return !line.trimStart()
        .startsWith('#',);
    },)
    .flatMap(function wordsOfLine(line: string,): readonly string[] {
      return WORD_ENDS.reduce(
        function splitAt(
          words: readonly string[],
          end: string,
        ): readonly string[] {
          return words.flatMap(function splitWord(word: string,): readonly string[] {
            return word.split(end,);
          },);
        },
        line.split(' ',),
      );
    },)
    .filter(function isAddress(word: string,): boolean {
      return word.startsWith('//',) && word.includes(':',);
    },)
    .map(function addressOfWord(word: string,): string {
      return pantsTargetAddressOf({ task: word, },);
    },);
}

/**
 The task addresses a set of workflow and action files names.

 @param workflowTexts - each file's text

 @returns each address once

 @example
 ```ts
 workflowTaskAddressesOf({ workflowTexts: ['run: pants export-codegen //package/a/b:test:unit\n'] });
 ```
 */
export function workflowTaskAddressesOf({
  workflowTexts,
}: {
  readonly workflowTexts: readonly string[];
},): ReadonlySet<string> {
  return new Set(workflowTexts.flatMap(addressesNamedIn),);
}

/**
 One workflow folder's entries, none when the checkout holds no such folder.

 @param cwd - the checkout root

 @param folder - the folder's path from the root

 @returns each entry's path from the folder

 @example
 ```ts
 await workflowEntriesIn({ cwd: process.cwd(), folder: '.github/workflows' });
 ```
 */
async function workflowEntriesIn({
  cwd,
  folder,
}: {
  readonly cwd: string;
  readonly folder: string;
},): Promise<readonly string[]> {
  try {
    return await readdir(
      join(
        cwd,
        folder,
      ),
      { recursive: true, },
    );
  }
  catch (error) {
    if (isMissingFile(error,)) return [];
    throw error;
  }
}

/**
 The task addresses the checkout's workflow and action files name.

 @param cwd - the checkout root

 @returns each address once, empty when the checkout holds no such file

 @example
 ```ts
 await workflowTaskAddressesIn({ cwd: process.cwd() });
 ```
 */
export async function workflowTaskAddressesIn({
  cwd,
}: {
  readonly cwd: string;
},): Promise<ReadonlySet<string>> {
  /**
   Each workflow folder's file texts.
   */
  const textsOfFolders = await Promise.all(WORKFLOW_FOLDERS.map(async function textsOfFolder(folder: string,): Promise<readonly string[]> {
    /**
     The folder's entries.
     */
    const entries = await workflowEntriesIn({
      cwd,
      folder,
    },);
    return await Promise.all(entries
      .filter(function isWorkflowFile(entry: string,): boolean {
        return WORKFLOW_SUFFIXES.some(function endsWith(suffix: string,): boolean {
          return entry.endsWith(suffix,);
        },);
      },)
      .map(async function textOf(entry: string,): Promise<string> {
        return await readFile(
          join(
            cwd,
            folder,
            entry,
          ),
          'utf8',
        );
      },),);
  },),);
  return workflowTaskAddressesOf({ workflowTexts: textsOfFolders.flat(), },);
}

//endregion Reading the addresses
