/**
 The comparison that tells the work a run started from the work that merely stands where it worked: one process's start on the
 machine's boot clock against the clock the run's own launcher read, on a process table this test writes and owns.

 The reader of 2026-12-08 replaced the two predicates of `lookAtTheRunsWork` so that every process read as started by this run, ran
 the wake and start test files, and all 86 cases stayed green: nothing called this function, and nothing compared a start read from a
 process table with the run's clock. This file is that control.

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
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  NO_CLOCK,
  lookAtTheRunsWork,
} from '../dist/final/node/index.mjs';

/**
 The boot clock this test's machine reads, in seconds, which is also the clock the run of the case started on.
 */
const THE_CLOCK_OF_THE_TEST = 2_000;

/**
 The register a `stat` record counts its start in: `/proc` writes `starttime` in ticks of `USER_HZ`, which is 100 on every Linux.
 */
const TICKS_PER_SECOND = 100;

/**
 A folder one test writes a process table in, removed when the case ends.

 @returns the folder's path, and the disposer that removes it

 @example
 ```ts
 await using table = await makeProcessTable();
 ```
 */
async function makeProcessTable(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-own-work-of-a-run-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 Writes one process's records into a table this test owns.

 @param request - the table's folder, the process's number, when it started in seconds after the boot, or nothing when its `stat`
 record is to be left out, which is a process whose start cannot be read

 @example
 ```ts
 await writeProcess({ folder: table.path, pid: 12, startedSecondsAfterBoot: 1_900 });
 ```
 */
async function writeProcess({
  folder,
  pid,
  startedSecondsAfterBoot,
}: {
  readonly folder: string;
  readonly pid: number;
  readonly startedSecondsAfterBoot?: number;
}): Promise<void> {
  /**
   The process's own folder.
   */
  const processFolder = join(
    folder,
    String(pid,),
  );
  await mkdir(processFolder, { recursive: true, },);
  await writeFile(join(processFolder, 'comm',), 'node',);
  await writeFile(
    join(processFolder, 'cmdline',),
    'node\u0000/tmp/a-build.ts\u0000',
  );
  await writeFile(
    join(processFolder, 'cgroup',),
    '0::/user.slice/user-1000.slice/user@1000.service/app.slice/agent-work.slice/pi-a.service\n',
  );
  if (startedSecondsAfterBoot !== undefined) {
    await writeFile(
      join(processFolder, 'stat',),
      `${String(pid,)} (node) S 1 ${String(pid,)} ${String(pid,)} 0 -1 4194560 100 0 0 0 1 0 0 0 20 0 1 0 ${
        String(startedSecondsAfterBoot * TICKS_PER_SECOND,)
      } 20000 1000 18446744073709551615\n`,
    );
  }
}

/**
 Reads the process numbers of one half of a look, in the order the table was read.

 @param processes - the processes of one half

 @returns their numbers

 @example
 ```ts
 const pids = pidsOfIn(look.olderThanTheRun);
 ```
 */
function pidsOfIn(processes: readonly { readonly pid: number }[],): readonly number[] {
  return processes.map(function pidOf(process,) {
    return process.pid;
  },);
}

await describe({
  name: lookAtTheRunsWork.name,
  children: [
    it({
      name: 'puts a process whose start stands before the run clock among the work that stood there, one at or after it among the run own, and one whose start cannot be read among the run own',
      fn: async () => {
        await using table = await makeProcessTable();
        // The machine's boot clock, which every process's start is read on.
        await writeFile(
          join(table.path, 'uptime',),
          `${String(THE_CLOCK_OF_THE_TEST,)}.00 4000.00\n`,
        );
        /**
         The processes the case compares: one begun a hundred seconds before the run, one at the run's own second, one after it, and
         one whose `stat` record is not there.
         */
        const BEFORE = 12;
        const AT = 13;
        const AFTER = 14;
        const UNREADABLE = 15;
        await writeProcess({
          folder: table.path,
          pid: BEFORE,
          startedSecondsAfterBoot: THE_CLOCK_OF_THE_TEST - 100,
        },);
        await writeProcess({
          folder: table.path,
          pid: AT,
          startedSecondsAfterBoot: THE_CLOCK_OF_THE_TEST,
        },);
        await writeProcess({
          folder: table.path,
          pid: AFTER,
          startedSecondsAfterBoot: THE_CLOCK_OF_THE_TEST + 100,
        },);
        await writeProcess({
          folder: table.path,
          pid: UNREADABLE,
        },);
        /**
         What the real comparison answers about this table.
         */
        const look = await lookAtTheRunsWork({
          matching: [
            BEFORE,
            AT,
            AFTER,
            UNREADABLE,
          ].map(function asMatching(pid,) {
            return {
              pid,
              command: 'node',
            };
          },),
          processFolder: table.path,
          uptimeSeconds: THE_CLOCK_OF_THE_TEST,
          runStartedSecondsAfterBoot: THE_CLOCK_OF_THE_TEST,
        },);
        expect(pidsOfIn(look.olderThanTheRun,),).toEqual([BEFORE,],);
        expect(pidsOfIn(look.startedByTheRun,),).toEqual([
          AT,
          AFTER,
          UNREADABLE,
        ],);
        // The two halves are exhaustive: no process is both, and none is left out.
        expect((look.olderThanTheRun.length + look.startedByTheRun.length),).toBe(4,);
        // And each process is aged from its own start on the same clock, which is what a line or a note names.
        const [oldest,] = look.olderThanTheRun;
        expect(oldest?.ageSeconds,).toBe(100,);
      },
    },),
    it({
      name: 'reads every process as the run own when the run clock could not be read, so no work of the run is ever dropped',
      fn: async () => {
        await using table = await makeProcessTable();
        await writeFile(
          join(table.path, 'uptime',),
          `${String(THE_CLOCK_OF_THE_TEST,)}.00 4000.00\n`,
        );
        await writeProcess({
          folder: table.path,
          pid: 12,
          startedSecondsAfterBoot: THE_CLOCK_OF_THE_TEST - 100,
        },);
        /**
         What the comparison answers when the launcher could not read its own clock.
         */
        const look = await lookAtTheRunsWork({
          matching: [{
            pid: 12,
            command: 'node',
          },],
          processFolder: table.path,
          uptimeSeconds: THE_CLOCK_OF_THE_TEST,
          runStartedSecondsAfterBoot: NO_CLOCK,
        },);
        expect(look.olderThanTheRun,).toEqual([],);
        expect(look.startedByTheRun.map(function pidOf(process,) {
          return process.pid;
        },),).toEqual([12,],);
      },
    },),
  ],
},);
