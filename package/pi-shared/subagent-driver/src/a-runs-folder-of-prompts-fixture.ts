/**
 A runs folder of prompts that a test writes for itself, so no test reads the real runs folder and no test needs a round to have
 run.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The end of the file name a round's prompt is written under, which the folder is read by.
 */
const PROMPT_FILE_END = '-prompt.md';

/**
 A runs folder a test writes its prompts into.

 @internal
 */
export type RunsFolderOfPrompts = {
  /**
   The folder.
   */
  readonly path: string;

  /**
   Removes the folder and everything in it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes a round's prompt.

 @param runsFolder - the folder the prompt belongs in

 @param round - the round's own name, which its prompt's file name is made from

 @param text - the prompt's text

 @example
 ```ts
 await writePrompt({ runsFolder: '/runs', round: 'a-round', text: 'begins `zz-`' });
 ```
 */
async function writePrompt({
  runsFolder,
  round,
  text,
}: {
  readonly runsFolder: string;
  readonly round: string;
  readonly text: string;
},): Promise<void> {
  await writeFile(
    join(
      runsFolder,
      `${round}${PROMPT_FILE_END}`,
    ),
    text,
    { encoding: 'utf8', },
  );
}

/**
 Makes a runs folder holding one prompt per round a test names.

 @param prompts - each round's name and the text of its prompt

 @param folderPrompt - a round whose prompt is a folder rather than an ordinary file, which reading must refuse

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeRunsFolder({ prompts: { 'a-round': 'begins `zz-`' } });
 ```
 */
export async function makeRunsFolder({
  prompts,
  folderPrompt,
}: {
  readonly prompts: Readonly<Record<string, string>>;
  readonly folderPrompt?: string;
},): Promise<RunsFolderOfPrompts> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'pi-machines-standing-',
  ),);
  await Promise.all(Object.entries(prompts,)
    .map(async function promptOf(entry: readonly [
      string,
      string
    ],) {
      await writePrompt({
        runsFolder: path,
        round: entry[0],
        text: entry[1],
      },);
    },),);
  if (folderPrompt !== undefined) {
    await mkdir(join(
      path,
      `${folderPrompt}${PROMPT_FILE_END}`,
    ),);
  }
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
