import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { mkdir, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  NO_LEFTOVER_PROCESS,
  leftoverProcessesLine,
  leftoverProcessesOf,
  leftoverProgramNamesOf,
  waitForLeftoversGone,
} from './native-check-scope-leftover-processes.ts';
import { createGateScratchDirectory } from './stand-in-gate-programs-for-tests.ts';

/**
 A process number no live process holds on this host.
 */
const vanishedPid = 2_147_483_647;

/**
 A fixture child that stays alive until its owning test leaves its scope.
 */
type HeldChild = AsyncDisposable & {
  /**
   The child's process number.
   */
  readonly pid: number;
};

/**
 Start a child that stays alive, so a fixture cgroup can list a real process.
 */
async function heldChild(): Promise<HeldChild> {
  /**
   The child process, kept off the fixture's streams.
   */
  const child = spawn(process.execPath, ['-e', 'console.log("running"); setInterval(() => {}, 1000);'], { stdio: ['ignore', 'pipe', 'ignore',], },);
  /**
   The child's process number, which a started child always has.
   */
  const startedPid = child.pid;
  if (startedPid === undefined)
    throw new Error('A spawned fixture child has no process number.');
  /**
   The child's process number.
   */
  const pid = startedPid;
  /**
   When the child has ended and its exit has been read.
   */
  const ended = Promise.withResolvers<void>();
  child.once('exit', function childEnded() {
    ended.resolve();
  },);
  // Linux shows an empty command line for a moment while a process starts, and a reader takes that for no program.
  await once(child.stdout, 'data',);
  return {
    pid,
    async [Symbol.asyncDispose](): Promise<void> {
      child.kill('SIGKILL',);
      await ended.promise;
    },
  };
}

await describe({
  name: leftoverProcessesOf.name,
  children: [
    it({
      name: 'names the live process a fixture scope lists and leaves out one that is not there',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'leftover-processes-', });
        /**
         A real process the fixture scope lists.
         */
        await using child = await heldChild();
        /**
         The fixture's control group, holding the live process and a number that names none.
         */
        const cgroupPath = join(
          scratch.path,
          'leftover.scope',
        );
        await mkdir(
          join(
            cgroupPath,
            'nested',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            cgroupPath,
            'cgroup.procs',
          ),
          `${String(child.pid)}\n${String(vanishedPid)}\n`,
        );
        await writeFile(
          join(
            cgroupPath,
            'nested',
            'cgroup.procs',
          ),
          `${String(child.pid)}\n`,
        );
        /**
         What the reader answered.
         */
        const processes = await leftoverProcessesOf({ cgroupPath, },);
        expect(processes,).toEqual([
          {
            pid: child.pid,
            program: 'node -e',
          },
        ],);
      },
    }),
    it({
      name: 'answers no process for a scope whose control group is gone',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'leftover-processes-gone-', });
        expect(await leftoverProcessesOf({
          cgroupPath: join(
            scratch.path,
            'gone.scope'
          ),
        },),).toEqual([],);
      },
    }),
  ],
});

await describe({
  name: waitForLeftoversGone.name,
  children: [
    it({
      name: 'answers at once for a scope that holds no process',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'leftover-wait-empty-', });
        expect(await waitForLeftoversGone({
          cgroupPath: join(
            scratch.path,
            'empty.scope'
          ),
          deadlineMilliseconds: 100,
        },),).toEqual([],);
      },
    }),
    it({
      name: 'answers what is left when its own bound passes',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'leftover-wait-full-', });
        /**
         A real process the fixture scope lists.
         */
        await using child = await heldChild();
        /**
         The fixture's control group, listing the live process.
         */
        const cgroupPath = join(
          scratch.path,
          'full.scope',
        );
        await mkdir(
          cgroupPath,
          { recursive: true, },
        );
        await writeFile(
          join(
            cgroupPath,
            'cgroup.procs',
          ),
          `${String(child.pid)}\n`,
        );
        expect(await waitForLeftoversGone({
          cgroupPath,
          deadlineMilliseconds: 0,
          pollMilliseconds: 1,
        },),).toEqual([
          {
            pid: child.pid,
            program: 'node -e',
          },
        ],);
      },
    }),
  ],
});

await describe({
  name: leftoverProcessesLine.name,
  children: [
    it({
      name: 'answers nothing for a check that left no process',
      fn: async () => {
        expect(leftoverProcessesLine({
          task: '//package/a:b',
          processes: [],
        },),).toBe(NO_LEFTOVER_PROCESS,);
      },
    }),
    it({
      name: 'names each program once, sorted, and keeps a singular count for one process',
      fn: async () => {
        /**
         One process whose program is named.
         */
        const one = leftoverProcessesLine({
          task: '//package/a:b',
          processes: [
            {
              pid: 1,
              program: 'node -e',
            },
          ],
        },);
        expect(one,).toContain('//package/a:b: left 1 process in its scope after the check ended: node -e.',);
        /**
         Three processes of two programs, in an order the line sorts.
         */
        const several = leftoverProcessesLine({
          task: '//package/a:b',
          processes: [
            {
              pid: 1,
              program: 'sleep',
            },
            {
              pid: 2,
              program: 'node -e',
            },
            {
              pid: 3,
              program: 'sleep',
            },
          ],
        },);
        expect(several,).toContain('left 3 processes in its scope after the check ended: node -e, sleep.',);
        expect(leftoverProgramNamesOf({
          processes: [
            {
              pid: 1,
              program: 'sleep',
            },
            {
              pid: 2,
              program: 'node -e',
            },
            {
              pid: 3,
              program: 'sleep',
            },
          ],
        },),).toBe('node -e, sleep',);
      },
    }),
  ],
});
