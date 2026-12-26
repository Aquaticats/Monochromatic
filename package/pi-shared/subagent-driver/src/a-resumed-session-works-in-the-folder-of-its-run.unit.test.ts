/**
 A run that resumes a session works in its own folder: the copy Pi reads names that folder, and the first prompt says so.

 Pi works in the folder a session's first line names and ends when that folder is gone, so a session of a removed worktree could not
 be resumed under another name, and one of a standing worktree was resumed inside it.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  MASKING_NOTHING,
  firstPromptOfARun,
  maskASessionIntoACopy,
} from '../dist/final/node/index.mjs';
import {
  anEntry,
  aUserMessage,
} from './a-session-file-of-a-run-fixture.ts';

/**
 The folder the session worked in before, which stands nowhere.
 */
const OLD_FOLDER = '/worktrees/pi-the-earlier-run';

/**
 The folder of the run that resumes it.
 */
const NEW_FOLDER = '/worktrees/pi-the-resuming-run';

/**
 The first line of a session that worked in a folder.

 @param folder - folder the line names

 @returns the line, with its line ending

 @example
 ```ts
 const line = headerNaming({ folder: '/worktrees/pi-a' },);
 ```
 */
function headerNaming({ folder, }: { readonly folder: string },): string {
  return anEntry({
    type: 'session',
    version: 3,
    cwd: folder,
  },);
}

/**
 What copying a session for the resuming run answered.
 */
type ACopiedSession = {
  readonly text: string;
  readonly movedFrom?: string;
};

/**
 A folder one test throws away.

 @returns the folder, removed when the test leaves it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'a-resumed-session-works-in-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Copies a session the way a run that resumes it does.

 @param shown - session file's text

 @returns the copy's text, and the folder the copy says the session came from

 @example
 ```ts
 const copied = await copyFor({ shown: '' },);
 ```
 */
async function copyFor({ shown, }: { readonly shown: string },): Promise<ACopiedSession> {
  await using folder = await makeFolder();
  /**
   The session file the run is given.
   */
  const sessionFile = join(folder.path, 'a-session.jsonl',);
  await writeFile(sessionFile, shown,);
  /**
   What the copy answered.
   */
  const copied = await maskASessionIntoACopy({
    sessionFile,
    copyFile: join(folder.path, 'resumed-session.jsonl',),
    mask: MASKING_NOTHING,
    workingFolder: NEW_FOLDER,
  },);
  if (!('path' in copied)) {
    throw new Error(`the copy of a session was not written: ${JSON.stringify(copied,)}`,);
  }
  // The file the run was given is another run's, and keeps the folder that run worked in.
  expect(await readFile(
    sessionFile,
    'utf8',
  ),).toBe(shown,);
  return {
    text: await readFile(
      copied.path,
      'utf8',
    ),
    ...((copied.movedFrom === undefined) ? {} : { movedFrom: copied.movedFrom, }),
  };
}

await describe({
  name: 'a resumed session works in the folder of its run',
  children: [
    it({
      name: 'names the folder of the resuming run in the copy, and changes nothing else of the session',
      fn: async () => {
        /**
         What stands after the first line.
         */
        const rest = aUserMessage({ text: `look at ${OLD_FOLDER}/a.ts`, },) + aUserMessage({ text: 'and go on', },);
        const copied = await copyFor({ shown: headerNaming({ folder: OLD_FOLDER, },) + rest, },);
        expect(copied.text,).toBe(headerNaming({ folder: NEW_FOLDER, },) + rest,);
        expect(copied.movedFrom,).toBe(OLD_FOLDER,);
      },
    },),
    it({
      name: 'leaves a session of the same folder exactly as it was, however the folder is spelled',
      fn: async () => {
        /**
         A session that names the run's own folder with a separator at its end.
         */
        const shown = headerNaming({ folder: `${NEW_FOLDER}/`, },) + aUserMessage({ text: 'go on', },);
        const copied = await copyFor({ shown, },);
        expect(copied.text,).toBe(shown,);
        expect(copied.movedFrom,).toBeUndefined();
      },
    },),
    it({
      name: 'leaves a session whose first line names no folder exactly as it was, because Pi then works where it is started',
      fn: async () => {
        /**
         A session without a first line of its own, and one whose first line names no folder.
         */
        const withoutAFolder = [
          aUserMessage({ text: 'go on', },),
          anEntry({
            type: 'session',
            version: 3,
          },) + aUserMessage({ text: 'go on', },),
        ];
        /**
         What each copy holds.
         */
        const copies = await Promise.all(withoutAFolder.map(function copied(shown,) {
          return copyFor({ shown, },);
        },),);
        expect(copies,).toEqual(withoutAFolder.map(function unchanged(text,) {
          return { text, };
        },),);
      },
    },),
    it({
      name: 'tells the agent both folders above its brief, and says nothing when the folder is the same',
      fn: async () => {
        /**
         The prompt of a run whose session worked elsewhere before.
         */
        const prompt = firstPromptOfARun({
          brief: 'do the work',
          moved: {
            from: OLD_FOLDER,
            to: NEW_FOLDER,
          },
        },);
        expect(prompt,).toContain(OLD_FOLDER,);
        expect(prompt.startsWith(`You work in ${NEW_FOLDER} now`,),).toBe(true,);
        expect(prompt.endsWith('\n\ndo the work',),).toBe(true,);
        expect(firstPromptOfARun({ brief: 'do the work', },),).toBe('do the work',);
      },
    },),
  ],
},);
