/**
 The control over the decision the check after a merge to this package's source makes from a run folder, with both arms a test writes:
 a folder where Pi took a turn passes, and a folder holding a note and no feed, or a summary whose reason names a failed start, is
 refused with a sentence naming the file it read and what that file held.

 The two refused states are the ones a real merge left behind on 2026-11-30 (issue 6747): the merge `8a5b19f582` made the launcher write
 a note the driver's own check refuses, so the folder held only the note, and a start whose Pi exits before the prompt leaves a summary
 whose reason names that failed start.

 @module
 */

import {
  mkdir,
  mkdtemp,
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
  PI_PLUGINS_REFRESH_FILE_NAME,
  RUN_FEED_FILE_NAME,
  SUMMARY_FILE_NAME,
  verdictOfARunFolder,
} from '../dist/final/node/index.mjs';

/**
 The line a start that ended without a run leaves.
 */
const START_WITHOUT_A_RUN_FILE_NAME = 'start-ended-without-a-run.txt';

/**
 The note a launcher writes into a run folder before it starts the driver, whose one line is what this file's refused folder holds.
 */
const NOTE_TEXT = 'the driver loads the built file of a Pi plugin older than main at /repo/package/pi-plugin/a/dist/final/node/index.mjs';

/**
 The line the file name of a summary keeps, which the refusals name.
 */
const SUMMARY_REFUSAL_FILE = SUMMARY_FILE_NAME;

/**
 The line the file name of a feed keeps, which the refusals name.
 */
const FEED_REFUSAL_FILE = RUN_FEED_FILE_NAME;

/**
 A folder for one test, removed when the test ends.

 @returns the folder's path, and the disposer that removes it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder this test writes its run folder in.
   */
  const path = await mkdtemp(join(scratchRoot(), 'a-check-of-a-round-started-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
      },);
    },
  };
}

/**
 Writes a run folder holding the files the arm puts in it.

 @param request - the folder, and the files it holds by name

 @returns the run folder's path

 @example
 ```ts
 const run = await runFolderHolding({ folder: '/a', files: { 'summary.json': '{}' }, });
 ```
 */
async function runFolderHolding({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: Readonly<Record<string, string>>;
},): Promise<string> {
  /**
   The run folder this arm writes.
   */
  const runFolder = join(
    folder,
    'the-start-after-a-merge-1',
  );
  await mkdir(runFolder, { recursive: true, },);
  await Promise.all(Object.entries(files,)
    .map(async function writeOne([name, text,],) {
      await writeFile(
        join(runFolder, name,),
        text,
      );
    },),);
  return runFolder;
}

await describe({
  name: 'a run folder a check of a start reads',
  children: [
    //region The arm that passes

    it({
      name: 'passes a folder whose summary counts a turn of Pi\'s, naming the summary and what it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: {
            [SUMMARY_FILE_NAME]: JSON.stringify({
              endReason: 'idle',
              turns: 1,
              settled: 1,
            },),
          },
        },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(true,);
        expect(verdict.started ? verdict.turns : 0,).toBe(1,);
        expect(verdict.started ? verdict.evidence : '',).toContain(join(runFolder, SUMMARY_REFUSAL_FILE,),);
        expect(verdict.started ? verdict.evidence : '',).toContain('over 1 turn(s)',);
      },
    },),

    it({
      name: 'passes a folder whose feed holds a turn and no summary, naming the feed and the turn it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: {
            [RUN_FEED_FILE_NAME]: [
              JSON.stringify({ t: 1, kind: 'prompt_sent', },),
              JSON.stringify({ t: 1, kind: 'turn_start', n: 1, },),
              JSON.stringify({ t: 2, kind: 'settled', n: 1, },),
            ].join('\n',),
          },
        },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(true,);
        expect(verdict.started ? verdict.turns : 0,).toBe(1,);
        expect(verdict.started ? verdict.evidence : '',).toContain(join(runFolder, FEED_REFUSAL_FILE,),);
      },
    },),

    //endregion The arm that passes

    //region The arm that is refused

    it({
      name: 'refuses a folder holding only the launcher\'s note, naming the note and the line it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: { [PI_PLUGINS_REFRESH_FILE_NAME]: `${NOTE_TEXT}\n`, },
        },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(false,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(join(runFolder, PI_PLUGINS_REFRESH_FILE_NAME,),);
        expect(verdict.started ? '' : verdict.refusal,).toContain(NOTE_TEXT,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(RUN_FEED_FILE_NAME,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(SUMMARY_FILE_NAME,);
      },
    },),

    it({
      name: 'refuses a folder holding only the launcher\'s bin folder, naming the folder and saying it is a folder',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote, which the launcher gave its `bin` folder before the driver died.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: {},
        },);
        await mkdir(join(runFolder, 'bin',), { recursive: true, },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(false,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(join(runFolder, 'bin',),);
        expect(verdict.started ? '' : verdict.refusal,).toContain('is a folder',);
        expect(verdict.started ? '' : verdict.refusal,).toContain(RUN_FEED_FILE_NAME,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(SUMMARY_FILE_NAME,);
      },
    },),

    it({
      name: 'refuses a summary whose end reason names a failed start, naming the summary and the reason it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: {
            [SUMMARY_FILE_NAME]: JSON.stringify({
              endReason: 'pi-exited-before-prompt',
              turns: 0,
              piStartAttempts: 3,
            },),
            [START_WITHOUT_A_RUN_FILE_NAME]: 'The start in the run folder ended without a run. Pi exited with status 1 before it took the prompt.\n',
          },
        },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(false,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(join(runFolder, SUMMARY_REFUSAL_FILE,),);
        expect(verdict.started ? '' : verdict.refusal,).toContain('pi-exited-before-prompt',);
        expect(verdict.started ? '' : verdict.refusal,).toContain('The line the start left says:',);
      },
    },),

    it({
      name: 'refuses a summary that names no turn even when its reason is one a run ends on its own terms with',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: {
            [SUMMARY_FILE_NAME]: JSON.stringify({
              endReason: 'idle',
              turns: 0,
            },),
          },
        },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(false,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(join(runFolder, SUMMARY_REFUSAL_FILE,),);
        expect(verdict.started ? '' : verdict.refusal,).toContain('over 0 turns',);
      },
    },),

    it({
      name: 'refuses a feed that holds records and no turn, naming the feed and the records it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder this arm wrote.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          files: {
            [RUN_FEED_FILE_NAME]: [
              JSON.stringify({ t: 1, kind: 'scratch-folder', },),
              JSON.stringify({ t: 1, kind: 'state', },),
              JSON.stringify({ t: 2, kind: 'commands', },),
            ].join('\n',),
          },
        },);

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({ runFolder, },);

        expect(verdict.started,).toBe(false,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(join(runFolder, FEED_REFUSAL_FILE,),);
        expect(verdict.started ? '' : verdict.refusal,).toContain('3 record(s)',);
        expect(verdict.started ? '' : verdict.refusal,).toContain('scratch-folder, state, commands',);
      },
    },),

    it({
      name: 'refuses a run folder the launcher never made, naming the folder and the launcher\'s own last line',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The file the launcher's own output went to.
         */
        const launcherOutputFile = join(
          folder.path,
          'launcher.log',
        );
        await writeFile(
          launcherOutputFile,
          'the launcher refused before it made a run folder\nthe base main names no commit\n',
        );
        /**
         The run folder the launcher never made.
         */
        const runFolder = join(
          folder.path,
          'the-start-after-a-merge-1',
        );

        /**
         What the decision answered.
         */
        const verdict = await verdictOfARunFolder({
          runFolder,
          launcherOutputFile,
        },);

        expect(verdict.started,).toBe(false,);
        expect(verdict.started ? '' : verdict.refusal,).toContain(runFolder,);
        expect(verdict.started ? '' : verdict.refusal,).toContain('the base main names no commit',);
      },
    },),

    //endregion The arm that is refused
  ],
},);
