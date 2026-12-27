/**
 Which tasks the workflow and action files name word for word, for the check that asks what the jobs run and for the job
 that starts a crate's inspections unless another job does.

 Imports only `node:` modules and a sibling file that does, because the jobs run it with the runner's own Node.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region The tasks one file names

/**
 What separates the words of a line of a workflow that could be a task's address.
 */
const WORD_ENDS: readonly string[] = [
  '\t',
  '"',
  '\'',
];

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

//endregion The tasks one file names

//region The tasks every workflow names

/**
 Every task the workflow and action files of a checkout name.

 @param cwd - the checkout root

 @returns the addresses

 @example
 ```ts
 (await tasksTheWorkflowsName({ cwd: process.cwd() })).has('//package/ide/app:inspect.no-software-renderer');
 ```
 */
export async function tasksTheWorkflowsName({ cwd, }: { readonly cwd: string; },): Promise<ReadonlySet<string>> {
  /**
   The workflow and action files, from the checkout root.
   */
  const paths = await Array.fromAsync(glob(
    '.github/{workflows,actions}/**/*.{yml,yaml}',
    { cwd, },
  ),);
  /**
   What each of them says.
   */
  const texts = await Promise.all(paths.map(async function textOf(path: string,): Promise<string> {
    return await readFile(
      join(
        cwd,
        path,
      ),
      'utf8',
    );
  },),);
  return new Set(texts.flatMap(addressesNamedIn,),);
}

//endregion The tasks every workflow names
