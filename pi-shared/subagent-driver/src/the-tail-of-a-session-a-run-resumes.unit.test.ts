/**
 A session file a killed run leaves can end in the middle of a turn, and the copy a continued run resumes is cut at the last whole
 entry: no line the writer had not finished, and no assistant message whose tool calls nothing answered.

 Pi reads a session line by line and skips a line it cannot parse (`@earendil-works/pi-coding-agent` 1.8.0,
 `dist/core/session-manager.js:93`), and it keeps an assistant message whose calls have no result and puts it into the transcript it
 builds (`sessionEntryToContextMessages`, `dist/core/session-manager.js:166`). Pi does repair that second shape: its request builder
 inserts a result reading "No result provided" for every call nothing answered, at the next user message and at the end of the
 conversation (`@earendil-works/pi-ai` 1.8.0, `dist/api/transform-messages.js:138-210`). The cut is therefore this package's choice,
 and it is held here: the control below cuts the trailing assistant message, and says by its name what that buys and what it costs.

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
  maskASessionIntoACopy,
} from '../dist/final/node/index.mjs';
import {
  aHalfWrittenLine,
  anAssistantAskingFor,
  anAssistantSaying,
  aResultFor,
  aUserMessage,
} from './a-session-file-of-a-run-fixture.ts';

/**
 A folder one test throws away, holding the session it cuts and the copy it writes.
 */
type ATestFolder = {
  readonly path: string;
  readonly sessionFile: string;
  readonly copyFile: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 What copying a session into the copy a continued run resumes left.
 */
type ACopiedSession = {
  readonly text: string;
  readonly dropped?: unknown;
};

/**
 Makes a folder of the test's own, with the paths of one session and of its copy.

 @returns the folder and those two paths

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<ATestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'a-session-a-run-resumes-',),);
  return {
    path,
    sessionFile: join(path, 'a-session.jsonl',),
    copyFile: join(path, 'resumed-session.jsonl',),
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one session and masks it into the copy the way a continued run does.

 @param folder - the folder of this test

 @param shown - the session file's text

 @returns the copy's text, and what the copy answered about what it left behind

 @example
 ```ts
 const copied = await copyOf({ folder, shown: '' });
 ```
 */
async function copyOf({
  folder,
  shown,
}: {
  readonly folder: ATestFolder;
  readonly shown: string;
},): Promise<ACopiedSession> {
  await writeFile(folder.sessionFile, shown,);
  /**
   What masking the session into a copy answered.
   */
  const copied = await maskASessionIntoACopy({
    sessionFile: folder.sessionFile,
    copyFile: folder.copyFile,
    mask: MASKING_NOTHING,
  },);
  if (!('path' in copied)) {
    throw new Error(`the copy of a session was not written: ${JSON.stringify(copied,)}`,);
  }
  return {
    text: await readFile(
      copied.path,
      'utf8',
    ),
    dropped: 'dropped' in copied ? copied.dropped : undefined,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: maskASessionIntoACopy.name,
      children: [
        it({
          name: 'leaves a session that ends on a whole entry exactly as it was',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A session that ends with a whole exchange, which is what a run that was not killed mid-turn leaves.
             */
            const shown = aUserMessage({ text: 'the first thing that run was told', },)
              + anAssistantAskingFor({ id: 'call-1', },)
              + aResultFor({ id: 'call-1', },)
              + aUserMessage({ text: 'and the second', },);
            /**
             What the copy holds.
             */
            const copied = await copyOf({
              folder,
              shown,
            },);
            expect(copied.text,).toBe(shown,);
            // Nothing was dropped, so the run's own log carries no line about a cut.
            expect(copied.dropped,).toBeUndefined();
          },
        },),
        it({
          name: 'cuts the assistant message of a turn nothing answered, which this package chooses so the continued run makes that step again, and at the price of that message\'s text',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What stands before the turn the kill landed in.
             */
            const whole = aUserMessage({ text: 'the first thing that run was told', },);
            /**
             What the copy holds.
             */
            const copied = await copyOf({
              folder,
              shown: whole + anAssistantAskingFor({ id: 'call-the-kill-landed-in', },),
            },);
            expect(copied.text,).toBe(whole,);
          },
        },),
        it({
          name: 'cuts the half-written last line, so the copy starts at the last whole entry',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             What stands before the line the writer had not finished.
             */
            const whole = aUserMessage({ text: 'the first thing that run was told', },);
            /**
             What the copy holds.
             */
            const copied = await copyOf({
              folder,
              shown: whole + aHalfWrittenLine(),
            },);
            expect(copied.text,).toBe(whole,);
          },
        },),
        it({
          name: 'keeps an assistant message that only wrote text, which ends a whole turn even when nothing follows it',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A session whose last entry is an answer with no call in it.
             */
            const shown = aUserMessage({ text: 'one', },) + anAssistantSaying({ text: 'done', },);
            /**
             What the copy holds.
             */
            const copied = await copyOf({
              folder,
              shown,
            },);
            expect(copied.text,).toBe(shown,);
          },
        },),
      ],
    },),
  ],
},);
