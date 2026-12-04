/**
 The launcher finds a batch list by the batch name a held file carries, whatever day the list was written on: the list each of this
 package's three writers named for a day of its own is found and started, a name two lists carry is refused with both files named and
 nothing started, and a name no list carries gives the line the launcher already printed.

 Every program is a stand-in of the test's own under its temporary folder: the stand-in `systemd-run` leaves a run folder for every
 round of the list it is given, and writes its own words to a log the test reads. No test starts a unit, a run or a container, and no
 test reads this workstation's runs folder or its queue.

 @module
 */

import {
  mkdir,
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
 The launcher, whose search this file is about.
 */
const LAUNCHER = new URL('start-batches-in-turn-and-say-which-rounds-did-not-start.ts', import.meta.url,).pathname;

/**
 The command that turns a file of briefs into prompts, batch lists and held files.
 */
const BRIEFS_COMMAND = new URL('write-the-prompts-and-batches-of-a-file-of-briefs.ts', import.meta.url,).pathname;

/**
 The command that writes a prompt and its batch entry out of a frame.
 */
const FRAME_COMMAND = new URL('write-a-prompt-and-its-batch-entry-from-a-frame.ts', import.meta.url,).pathname;

/**
 The command that writes the batch list of one resumed round.
 */
const RESUME_COMMAND = new URL('resume-one-ended-round-with-a-note-from-the-session.ts', import.meta.url,).pathname;

/**
 A brief that carries every key and every value the command that reads a file of briefs reads, written as a stand-in of a test's own.

 The shape is the session's, and no record of this repository decides it.
 */
const A_WHOLE_BRIEF = {
  kind: 'driver-host',
  name: 'a-round',
  branch_type: 'feat',
  title: 'A round that adds the command',
  body: '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: add the command, and its section.\n',
  report: 'what stood on main, with file and line; and what you did not do, and why.',
  files: ['package/a/src/a-round.ts',],
  waits_for: [],
  sized_as: 'cheapest safe change and one control',
};

/**
 The words a round of a frame's prompt needs, which is a file of the round's own sections and one of its report items.
 */
const A_ROUNDS_BODY = '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: add the command.\n';

/**
 Reads the path of the batch list a runs folder holds for one batch name, by the name alone.

 The names in this file are unique, so a list is the entry that begins with `batch-of-` and ends with the batch's own name.

 @param request - the runs folder and the batch's name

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
   The runs folder's entries of that name.
   */
  const named = (await readdir(folder.runs,)).filter(function isItsList(entry,) {
    return entry.startsWith('batch-of-',) && entry.endsWith(`-${batch}.json`,);
  },);
  /**
   The one entry, which a writer of this file wrote once.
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
 The words the launcher is given, which name one batch and the folder it is looked for in.

 @param request - the folder and the batch's name

 @returns the launcher's words

 @example
 ```ts
 const words = launcherWords({ folder, batch: 'a-round' },);
 ```
 */
function launcherWords({
  folder,
  batch,
}: {
  readonly folder: LauncherFolder;
  readonly batch: string;
},): readonly string[] {
  return [
    `--batch=${batch}`,
    `--runs-folder=${folder.runs}`,
    '--most-rounds-at-once=64',
    '--period-seconds=1',
    '--start-deadline-seconds=2',
  ];
}

/**
 The words the file-of-briefs command is given for one brief that waits on nothing.

 @param request - the folder, and the file of briefs it reads

 @returns the command's words

 @example
 ```ts
 const words = briefsWords({ folder, briefsFile: '/t/briefs.json' },);
 ```
 */
function briefsWords({
  folder,
  briefsFile,
}: {
  readonly folder: LauncherFolder;
  readonly briefsFile: string;
},): readonly string[] {
  return [
    `--briefs=${briefsFile}`,
    '--first-order=98',
    `--waiting-folder=${folder.waiting}`,
    `--runs-folder=${folder.runs}`,
    '--frame-for-a-driver-host-round=round-on-a-package-of-this-repository',
  ];
}

/**
 Runs the launcher for one batch name and answers what it printed.

 @param request - the folder and the batch's name

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheLauncher({ folder, batch: 'a-round' },);
 ```
 */
async function runTheLauncher({
  folder,
  batch,
}: {
  readonly folder: LauncherFolder;
  readonly batch: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runACommand({
    folder,
    command: LAUNCHER,
    words: launcherWords({
      folder,
      batch,
    },),
  },);
}

await describe({
  name: 'start-batches-in-turn-and-say-which-rounds-did-not-start',
  children: [
    it({
      name: 'starts the batch whose list the file-of-briefs command wrote on a day of its own',
      fn: async () => {
        await using folder = await makeLauncherFolder();
        /**
         The file of briefs the command reads.
         */
        const briefsFile = join(
          folder.path,
          'briefs.json',
        );
        await writeFile(
          briefsFile,
          `${JSON.stringify(
            [A_WHOLE_BRIEF,],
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
          words: briefsWords({
            folder,
            briefsFile,
          },),
        },);
        expect(written.status,).toBe(0,);
        const list = await listNamedFor({
          folder,
          batch: 'a-round',
        },);
        expect(written.stdout,).toContain(`batch list ${list}, held at order 98 as 98-a-round`,);
        /**
         What the launcher printed for that batch's name.
         */
        const ran = await runTheLauncher({
          folder,
          batch: 'a-round',
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('starting a-round (1 rounds; 1 running)',);
        expect(ran.stdout,).toContain('a-round: 0 of 1 rounds not yet started, 0 failed to start',);
        /**
         The run folder the stand-in left for the round the list names, which is what a start leaves.
         */
        expect(await runFoldersOf({
          folder,
          name: 'a-round',
        },),).toHaveLength(1,);
        /**
         The words the stand-in `systemd-run` was given, which name the list the launcher found.
         */
        expect(await readFile(folder.systemdRunLog, 'utf8',),).toContain(`--batch-file=${list}`,);
      },
    },),
    it({
      name: 'starts the batch whose list the frame command wrote on a day of its own',
      fn: async () => {
        await using folder = await makeLauncherFolder();
        /**
         The file of the round's own sections, and the one of its report items.
         */
        const body = join(
          folder.path,
          'body.md',
        );
        await writeFile(
          body,
          A_ROUNDS_BODY,
        );
        /**
         The file of the round's own report items.
         */
        const report = join(
          folder.path,
          'report.md',
        );
        await writeFile(
          report,
          'what stood on `main`, with file and line.\n',
        );
        /**
         What the frame command printed.
         */
        const written = await runACommand({
          folder,
          command: FRAME_COMMAND,
          words: [
            '--frame=round-on-a-package-of-this-repository',
            '--title=A round whose list is named for the day it was written on',
            '--name=b-round',
            '--branch=feat/b-round',
            `--body=${body}`,
            `--report=${report}`,
            `--runs-folder=${folder.runs}`,
          ],
        },);
        expect(written.status,).toBe(0,);
        const list = await listNamedFor({
          folder,
          batch: 'b-round',
        },);
        expect(written.stdout,).toContain(`and ${list}, a batch of one entry`,);
        /**
         What the launcher printed for that batch's name.
         */
        const ran = await runTheLauncher({
          folder,
          batch: 'b-round',
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('starting b-round (1 rounds; 1 running)',);
        expect(ran.stdout,).toContain('b-round: 0 of 1 rounds not yet started, 0 failed to start',);
        expect(await runFoldersOf({
          folder,
          name: 'b-round',
        },),).toHaveLength(1,);
        expect(await readFile(folder.systemdRunLog, 'utf8',),).toContain(`--batch-file=${list}`,);
      },
    },),
    it({
      name: 'starts the batch whose list the resume command wrote on a day of its own',
      fn: async () => {
        await using folder = await makeLauncherFolder();
        // The list naming the round before it is resumed, and the run folder its finished run left, which the test writes as the
        // session's own commands left them.
        await writeFile(
          join(folder.runs, 'batch-of-2026-11-29-a-round.json',),
          JSON.stringify([{
            name: 'a-round',
            branch: 'feat/a-round',
          },],),
        );
        await mkdir(
          join(folder.runs, 'a-round-1',),
          { recursive: true, },
        );
        await writeFile(
          join(folder.runs, 'a-round-1', 'summary.json',),
          JSON.stringify({ endReason: 'idle', },),
        );
        /**
         The note the resumed round reads, which is the session's own words for what holds the round.
         */
        const note = join(
          folder.path,
          'a-note.md',
        );
        await writeFile(
          note,
          'Finish the second of the three points the issue names.\n',
        );
        /**
         What the resume command printed.
         */
        const written = await runACommand({
          folder,
          command: RESUME_COMMAND,
          words: [
            '--round=a-round',
            `--note=${note}`,
            '--slug=the-guards-list',
            `--runs-folder=${folder.runs}`,
          ],
        },);
        expect(written.status,).toBe(0,);
        expect(written.stdout,).toContain('BATCH one-round-resumed-with-a-note-the-guards-list',);
        /**
         The list the resume command wrote, found by the batch name it carries.
         */
        const list = await listNamedFor({
          folder,
          batch: 'one-round-resumed-with-a-note-the-guards-list',
        },);
        /**
         What the launcher printed for the resumed batch's name.
         */
        const ran = await runTheLauncher({
          folder,
          batch: 'one-round-resumed-with-a-note-the-guards-list',
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('starting one-round-resumed-with-a-note-the-guards-list (1 rounds; 1 running)',);
        expect(ran.stdout,).toContain('one-round-resumed-with-a-note-the-guards-list: 0 of 1 rounds not yet started, 0 failed to start',);
        expect(await readFile(folder.systemdRunLog, 'utf8',),).toContain(`--batch-file=${list}`,);
      },
    },),
    it({
      name: 'refuses a batch name two lists carry, names both lists, and starts nothing',
      fn: async () => {
        await using folder = await makeLauncherFolder();
        // Two days of the test's own, which is the state no writer of this package makes on one day and two days can make.
        /**
         The two lists that carry one batch name.
         */
        const twoDays = ['batch-of-2026-12-03-c-round.json', 'batch-of-2026-12-04-c-round.json',];
        /* oxlint-disable eslint/no-await-in-loop -- two files written in turn, which is the state the test is about. */
        for (const name of twoDays) {
          await writeFile(
            join(folder.runs, name,),
            JSON.stringify([{
              name: 'c-round',
              branch: 'feat/c-round',
            },],),
          );
        }
        /* oxlint-enable eslint/no-await-in-loop */
        /**
         What the launcher printed.
         */
        const ran = await runTheLauncher({
          folder,
          batch: 'c-round',
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('2 batch lists carry the batch name c-round',);
        /* oxlint-disable eslint/no-await-in-loop -- one line of the refusal named for each list it names. */
        for (const name of twoDays) {
          expect(ran.stderr,).toContain(join(folder.runs, name,),);
        }
        /* oxlint-enable eslint/no-await-in-loop */
        expect(ran.stdout,).toBe('',);
        // Nothing was started: no unit was asked for, and the round has no run folder.
        expect(await readFile(folder.systemdRunLog, 'utf8',),).toBe('',);
        expect(await runFoldersOf({
          folder,
          name: 'c-round',
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'gives the line it already printed for a batch name no list carries, and starts nothing',
      fn: async () => {
        await using folder = await makeLauncherFolder();
        await writeFile(
          join(folder.runs, 'batch-of-2026-12-05-d-round.json',),
          JSON.stringify([{
            name: 'd-round',
            branch: 'feat/d-round',
          },],),
        );
        /**
         What the launcher printed for a name that no list carries.
         */
        const ran = await runTheLauncher({
          folder,
          batch: 'a-batch-nobody-wrote',
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('cannot be read (',);
        expect(ran.stderr,).toContain('so nothing could be started from it.',);
        expect(ran.stderr,).toContain(join(folder.runs, 'batch-of-*-a-batch-nobody-wrote.json',),);
        expect(await readFile(folder.systemdRunLog, 'utf8',),).toBe('',);
      },
    },),
  ],
},);
