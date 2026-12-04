/**
 The whole way from a file of briefs to one start: the file-of-briefs command writes the two briefs' prompts and batch lists and holds
 the one that waits on nothing, and one pass of the starter takes that held file, finds the list the launcher typed no day into, and
 starts it.

 Every program that would start a unit or a run is a stand-in of the test's own under its temporary folder, and the gate is a stand-in
 for the pools' answer. No test starts a unit, a run or a container, and no test reads this workstation's runs folder or its queue.

 @module
 */

import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type LauncherFolder,
  makeLauncherFolder,
  runACommand,
  runFoldersOf,
} from './stand-ins-of-a-launcher-and-a-pass-fixture.ts';

/**
 The command that turns a file of briefs into prompts, batch lists and held files.
 */
const BRIEFS_COMMAND = new URL('write-the-prompts-and-batches-of-a-file-of-briefs.ts', import.meta.url,).pathname;

/**
 The command that takes held batches out of the queue and starts them, one pass at a time.
 */
const PASS_COMMAND = new URL('start-held-batches-at-the-writers-pace.ts', import.meta.url,).pathname;

/**
 The launcher the pass starts one held batch through.
 */
const LAUNCHER = new URL('start-batches-in-turn-and-say-which-rounds-did-not-start.ts', import.meta.url,).pathname;

/**
 The two briefs of this test: one that waits on nothing, and one that waits for the first.

 The shape is the session's, and no record of this repository decides it.
 */
const TWO_BRIEFS = [
  {
    kind: 'driver-host',
    name: 'a-round',
    branch_type: 'feat',
    title: 'A round that waits on nothing',
    body: '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: the first brief of two.\n',
    report: 'what stood on main, with file and line; and what you did not do, and why.',
    files: ['package/a/src/a-round.ts',],
    waits_for: [],
    sized_as: 'cheapest safe change and one control',
  },
  {
    kind: 'driver-host',
    name: 'b-round',
    branch_type: 'feat',
    title: 'A round that waits for the first',
    body: '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: the second brief of two.\n',
    report: 'what stood on main, with file and line; and what you did not do, and why.',
    files: ['package/a/src/b-round.ts',],
    waits_for: ['a-round',],
    sized_as: 'cheapest safe change and one control',
  },
];

/**
 Reads the path of the batch list a runs folder holds for one batch name, by the name alone.

 @param request - the folder and the batch's name

 @returns the list's path

 @example
 ```ts
 const list = await listNamedFor({ folder, batch: 'a-round' },);
 ```
 */
async function listNamedFor({
  folder,
  batch,
}: {
  readonly folder: LauncherFolder;
  readonly batch: string;
},): Promise<string> {
  /**
   The runs folder's entries that carry the batch's name.
   */
  const named = (await readdir(folder.runs,)).filter(function isItsList(entry,) {
    return entry.startsWith('batch-of-',) && entry.endsWith(`-${batch}.json`,);
  },);
  /**
   The one entry, which this command wrote once.
   */
  const [only,] = named;
  if (only === undefined) {
    throw new Error(`the runs folder of the test holds no batch list for ${batch}: it holds ${named.join(', ',)}`,);
  }
  return join(
    folder.runs,
    only,
  );
}

/**
 The words the pass is given for one pass, which starts what the queue holds and then ends.

 @param folder - the folder the test made

 @returns the pass's words

 @example
 ```ts
 const words = passWords(folder);
 ```
 */
function passWords(folder: LauncherFolder,): readonly string[] {
  return [
    `--waiting-folder=${folder.waiting}`,
    `--started-folder=${folder.started}`,
    `--gate=${folder.gate}`,
    `--launcher=${LAUNCHER}`,
    `--runs-folder=${folder.runs}`,
    `--checkout-folder=${folder.path}`,
    '--passes=1',
    '--pass-seconds=1',
    '--deadline-seconds=60',
  ];
}

await describe({
  name: 'a file of briefs, one pass of the starter and one start',
  children: [
    it({
      name: 'holds the brief that waits on nothing, and starts it through the list the launcher found by its batch name',
      fn: async () => {
        await using folder = await makeLauncherFolder();
        /**
         The file of two briefs the command reads.
         */
        const briefsFile = join(
          folder.path,
          'briefs.json',
        );
        await writeFile(
          briefsFile,
          `${JSON.stringify(
            TWO_BRIEFS,
            undefined,
            2
          )}\n`,
        );
        /**
         What the file-of-briefs command printed.
         */
        const written = await runACommand({
          folder,
          command: BRIEFS_COMMAND,
          words: [
            `--briefs=${briefsFile}`,
            '--first-order=98',
            `--waiting-folder=${folder.waiting}`,
            `--runs-folder=${folder.runs}`,
            '--frame-for-a-driver-host-round=round-on-a-package-of-this-repository',
          ],
        },);
        expect(written.status,).toBe(0,);
        /**
         The list each of the two briefs was written as.
         */
        const firstList = await listNamedFor({
          folder,
          batch: 'a-round',
        },);
        /**
         The second brief's list.
         */
        const secondList = await listNamedFor({
          folder,
          batch: 'b-round',
        },);
        expect(written.stdout,).toContain(`a-round: prompt ${join(folder.runs, 'a-round-prompt.md',)}, batch list ${firstList}, held at order 98 as 98-a-round`,);
        expect(written.stdout,).toContain(`b-round: prompt ${join(folder.runs, 'b-round-prompt.md',)}, batch list ${secondList}, written and not held: it waits for a-round`,);
        expect(written.stdout.trimEnd(),).toContain('the next free order is 99');
        // The first brief's prompt and list are written, and its held file is the queue's one entry.
        expect(await readdir(folder.runs,),).toContain('a-round-prompt.md',);
        expect(await readFile(join(folder.waiting, '98-a-round',), 'utf8',),).toBe('a-round\n',);
        expect(await readdir(folder.waiting,),).toEqual(['98-a-round',],);
        // The second brief's prompt and list are written too, and it is held nowhere: the first round's merge is what releases it.
        expect(await readdir(folder.runs,),).toContain('b-round-prompt.md',);
        expect(await readdir(folder.waiting,),).not.toContain('99-b-round',);
        /**
         What the pass printed.
         */
        const started = await runACommand({
          folder,
          command: PASS_COMMAND,
          words: passWords(folder,),
        },);
        expect(started.status,).toBe(0,);
        expect(started.stdout,).toContain('starting the held batch a-round (the pool cut 1 run(s))',);
        expect(started.stdout,).toContain('starting a-round (1 rounds; 1 running)',);
        expect(started.stdout,).toContain('a-round: 0 of 1 rounds not yet started, 0 failed to start',);
        expect(started.stdout,).toContain('started the held batch a-round; its file 98-a-round moved to the folder of started batches',);
        // The held file left the queue for the folder of started batches, and the stand-in started the unit of the list the launcher
        // found by the batch name, leaving that list's one round a run folder.
        expect(await readdir(folder.waiting,),).toEqual([],);
        expect(await readdir(folder.started,),).toEqual(['98-a-round',],);
        expect(await runFoldersOf({
          folder,
          name: 'a-round',
        },),).toHaveLength(1,);
        expect(await runFoldersOf({
          folder,
          name: 'b-round',
        },),).toHaveLength(0,);
        /**
         The words the stand-in `systemd-run` was given.
         */
        const startedUnits = await readFile(folder.systemdRunLog, 'utf8',);
        expect(startedUnits,).toContain(`--batch-file=${firstList}`,);
        expect(startedUnits,).not.toContain(`--batch-file=${secondList}`,);
      },
    },),
  ],
},);
