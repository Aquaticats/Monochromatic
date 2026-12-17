/**
 The programs under one Pi run: which processes belong to it through its unit, its descendants, a scope started from it and the
 working-folder fallback, and the processor average each used. Every process record is one this test writes and throws away.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  symlink,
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
  NO_BUSY_PROGRAM,
  type ProgramUnderARun,
  type ProcessUnderARun,
  averageProcessorsOf,
  averageProcessorsTextOf,
  busyProgramLineOf,
  cpuSecondsInStat,
  programOfCommand,
  programsUnderARun,
} from '../dist/final/node/index.mjs';

/**
 A folder a test throws away.

 @returns the folder and how to remove it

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
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-programs-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 One process row as the process table holds it.

 @param request - the numbers, age and command

 @returns the row

 @example
 ```ts
 const row = processRow({ pid: 1, parentPid: 0, elapsedSeconds: 1, command: 'node', });
 ```
 */
function processRow({
  pid,
  parentPid,
  elapsedSeconds,
  command,
}: {
  readonly pid: number;
  readonly parentPid: number;
  readonly elapsedSeconds: number;
  readonly command: string;
},): ProcessUnderARun {
  return {
    pid,
    parentPid,
    elapsedSeconds,
    state: 'S',
    waitingIn: 'do_wait',
    command,
  };
}

/**
 Writes one fake `/proc/<pid>` record.

 @param request - the process folder, the pid, its cgroup and its processor time

 @example
 ```ts
 await writeProcessRecord({ proc, pid: 12, cgroup: '0::/pi-a.service', utime: 100, stime: 0, });
 ```
 */
async function writeProcessRecord({
  proc,
  pid,
  cgroup,
  utime,
  stime,
}: {
  readonly proc: string;
  readonly pid: number;
  readonly cgroup: string;
  readonly utime: number;
  readonly stime: number;
},): Promise<void> {
  /**
   The process's record folder.
   */
  const folder = join(proc, String(pid,),);
  await mkdir(folder, { recursive: true, },);
  await writeFile(join(folder, 'cgroup',), `${cgroup}\n`,);
  await writeFile(
    join(folder, 'stat',),
    `${String(pid,)} (node) S ${String(pid,)} 1 1 0 -1 0 0 0 0 0 ${String(utime,)} ${String(stime,)} 0 0 20 0 1 0 10 0 0`,
  );
}

await describe({
  name: programsUnderARun.name,
  children: [
    it({
      name: 'finds the unit, its descendants, a scope started from it and a working folder of its own, and leaves other runs out',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The fake process folder.
         */
        const proc = join(folder.path, 'proc',);
        /**
         The runs folder, which holds no attempt of this run.
         */
        const runs = join(folder.path, 'runs',);
        await mkdir(runs, { recursive: true, },);
        /**
         The run's own working folder.
         */
        const own = join(folder.path, 'work', 'own',);
        await mkdir(join(own, 'inside',), { recursive: true, },);
        /**
         Another folder no process of this run works in.
         */
        const other = join(folder.path, 'work', 'other',);
        await mkdir(other, { recursive: true, },);
        await writeProcessRecord({
          proc,
          pid: 100,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-alpha.service',
          utime: 0,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 101,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-alpha.service',
          utime: 0,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 102,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-alpha.service',
          utime: 3_600,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 103,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-alpha.service',
          utime: 0,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 600,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p600-i1.scope',
          utime: 0,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 200,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p200-i1.scope',
          utime: 600,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 300,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p300-i1.scope',
          utime: 300,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 400,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p400-i1.scope',
          utime: 10_000,
          stime: 0,
        },);
        await writeProcessRecord({
          proc,
          pid: 500,
          cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-beta.service',
          utime: 10_000,
          stime: 0,
        },);
        await writeFile(
          join(proc, '100', 'cmdline',),
          `/usr/bin/node\0drive-pi-subagent\0--working-folder=${own}\0`,
        );
        await symlink(join(own, 'inside',), join(proc, '300', 'cwd',),);
        await symlink(other, join(proc, '400', 'cwd',),);
        await symlink(other, join(proc, '500', 'cwd',),);
        /**
         Every process this machine's table would hold.
         */
        const table = [
          processRow({
            pid: 100,
            parentPid: 1,
            elapsedSeconds: 100,
            command: `/usr/bin/node drive-pi-subagent --working-folder=${own}`,
          },),
          processRow({
            pid: 101,
            parentPid: 100,
            elapsedSeconds: 90,
            command: '/usr/bin/node pi',
          },),
          processRow({
            pid: 102,
            parentPid: 101,
            elapsedSeconds: 60,
            command: 'node -e spin',
          },),
          processRow({
            pid: 103,
            parentPid: 1,
            elapsedSeconds: 25,
            command: 'node unit-member',
          },),
          processRow({
            pid: 600,
            parentPid: 103,
            elapsedSeconds: 15,
            command: 'node scope-child',
          },),
          processRow({
            pid: 200,
            parentPid: 101,
            elapsedSeconds: 30,
            command: 'bash build',
          },),
          processRow({
            pid: 300,
            parentPid: 1,
            elapsedSeconds: 20,
            command: 'node detached',
          },),
          processRow({
            pid: 400,
            parentPid: 1,
            elapsedSeconds: 20,
            command: 'node other',
          },),
          processRow({
            pid: 500,
            parentPid: 1,
            elapsedSeconds: 20,
            command: 'node sibling',
          },),
        ];
        /**
         The programs found under the run.
         */
        const programs = await programsUnderARun({
          unit: {
            name: 'alpha',
            unitName: 'pi-alpha.service',
            elapsedMilliseconds: 100_000,
            mainPid: 100,
          },
          table,
          runsFolder: runs,
          processFolder: proc,
        },);
        expect(programs.map(function pidOf(program,) {
          return program.pid;
        },),).toEqual([100, 101, 102, 103, 600, 200, 300,],);
        /**
         The spinning child.
         */
        const spinning = programs.find(function isSpin(program,) {
          return program.pid === 102;
        },);
        expect(spinning?.averageProcessors,).toBeCloseTo(0.6,);
        expect(spinning?.program,).toBe('node',);
      },
    },),
  ],
},);

await describe({
  name: 'reading a process record',
  children: [
    it({
      name: 'reads processor time from a stat record in seconds and leaves a record it cannot read at zero',
      fn: async () => {
        expect(cpuSecondsInStat({
          stat: '12 (node) S 1 1 1 0 -1 0 0 0 0 0 250 50 0 0 20 0 1 0 10 0 0',
        },),).toBe(3,);
        expect(cpuSecondsInStat({ stat: 'not a stat record', },),).toBe(0,);
      },
    },),
    it({
      name: 'gives no average for a process of no age and finds the program name the command line starts with',
      fn: async () => {
        expect(averageProcessorsOf({
          cpuSeconds: 3,
          elapsedSeconds: 0,
        },),).toBe(0,);
        expect(programOfCommand({ command: '/usr/bin/node a.ts', },),).toBe('node',);
        expect(programOfCommand({ command: '   ', },),).toBe('?',);
        expect(averageProcessorsTextOf(16.64,),).toBe('16.6',);
        expect(averageProcessorsTextOf(1,),).toBe('1',);
      },
    },),
  ],
},);

await describe({
  name: busyProgramLineOf.name,
  children: [
    it({
      name: 'prints one masked line naming the run, process, program, age and average when both bars are passed',
      fn: async () => {
        /**
         The program past both bars.
         */
        const program: ProgramUnderARun = {
          pid: 102,
          parentPid: 101,
          elapsedSeconds: 3,
          state: 'R',
          waitingIn: '-',
          command: 'node -e spin --token=super-secret-value-123\nsecond line',
          program: 'node',
          cpuSeconds: 1.8,
          averageProcessors: 0.6,
        };
        /**
         The line printed for it.
         */
        const line = busyProgramLineOf({
          unit: {
            name: 'alpha',
            unitName: 'pi-alpha.service',
            elapsedMilliseconds: 3_000,
            mainPid: 100,
          },
          program,
          bars: {
            averageProcessors: 0.5,
            seconds: 2,
          },
          maskText: function mask(text,) {
            return text.replace('super-secret-value-123', '[masked secret value of TOKEN]',);
          },
          where: '/runs/alpha-1',
        },);
        expect(line,).toBe('SPINNING pi-alpha.service: pid 102 node up 3 s at 0.6 processors on average: node -e spin --token=[masked secret value of TOKEN] second line; /runs/alpha-1',);
        expect(line,).not.toContain('super-secret-value-123',);
        expect(busyProgramLineOf({
          unit: {
            name: 'alpha',
            unitName: 'pi-alpha.service',
            elapsedMilliseconds: 3_000,
            mainPid: 100,
          },
          program,
          bars: {
            averageProcessors: 0.6,
            seconds: 2,
          },
          maskText: text => text,
          where: '/runs/alpha-1',
        },),).toBe(NO_BUSY_PROGRAM,);
        expect(busyProgramLineOf({
          unit: {
            name: 'alpha',
            unitName: 'pi-alpha.service',
            elapsedMilliseconds: 3_000,
            mainPid: 100,
          },
          program,
          bars: {
            averageProcessors: 0.5,
            seconds: 3,
          },
          maskText: text => text,
          where: '/runs/alpha-1',
        },),).toBe(NO_BUSY_PROGRAM,);
      },
    },),
  ],
},);
