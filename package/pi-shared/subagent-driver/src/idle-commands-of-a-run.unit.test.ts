/**
 Ending a shell command that wrote no byte past the idle limit, and leaving alone every command that is still working, still
 writing, or running in a unit of its own.

 Every process folder here is a test's own under the harness's scratch root, shaped as `/proc` writes it, so no test signals a
 real process and no test waits for a clock.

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
  type EndedCommand,
  type IdleCommandEnding,
  type KillOfACommand,
  type OpenToolCall,
  startEndingIdleCommands,
} from '../dist/final/node/index.mjs';

/**
 One process a fake process folder describes.
 */
type FakeProcess = {
  readonly pid: number;
  readonly parentPid: number;
  readonly pgroup: number;
  readonly startedTicks: number;
  readonly wchar: number;
  readonly argv: readonly string[];
  readonly cgroupUnit: string;
  readonly children: readonly number[];
};

/**
 A folder this test owns, removed when its scope ends.

 @returns its path
 */
async function makeFolder(): Promise<{ readonly path: string; readonly [Symbol.asyncDispose]: () => Promise<void> }> {
  /**
   The folder's path.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-idle-command-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 The unit the run's own Pi and its commands share in these tests.
 */
const RUN_UNIT = 'run-1.service';

/**
 Writes one process's records into a fake process folder.

 @param processFolder - the folder holding the processes

 @param process - what the process is
 */
async function writeProcess({
  processFolder,
  process,
}: {
  readonly processFolder: string;
  readonly process: FakeProcess;
},): Promise<void> {
  /**
   The folder of this process inside the fake process folder.
   */
  const folder = join(
    processFolder,
    String(process.pid,),
  );
  await mkdir(
    join(
      folder,
      'task',
      String(process.pid,),
    ),
    { recursive: true, },
  );
  /**
   The fields of a `stat` line after the program's name, with the parent, group and start time filled in where the kernel puts
   them.
   */
  const fields = Array.from(
    { length: 22, },
    function emptyField() {
      return '0';
    },
  );
  fields[0] = 'S';
  fields[1] = String(process.parentPid,);
  fields[2] = String(process.pgroup,);
  fields[19] = String(process.startedTicks,);
  await Promise.all([
    writeFile(
      join(folder, 'stat',),
      `${String(process.pid,)} (proc) ${fields.join(' ',)}\n`,
    ),
    writeFile(
      join(folder, 'io',),
      `rchar: 0\nwchar: ${String(process.wchar,)}\n`,
    ),
    writeFile(
      join(folder, 'cmdline',),
      `${process.argv.join('\0',)}\0`,
    ),
    writeFile(
      join(folder, 'cgroup',),
      `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/${process.cgroupUnit}\n`,
    ),
    writeFile(
      join(
        folder,
        'task',
        String(process.pid,),
        'children',
      ),
      process.children.length === 0 ? '' : `${process.children.join(' ',)} `,
    ),
  ],);
}

/**
 The record of what one monitor run announced, killed and noted.
 */
type MonitorRecord = {
  readonly ended: EndedCommand[];
  readonly killed: KillOfACommand[];
  readonly problems: string[];
};

/**
 Builds one idle-command monitor over a fake process folder and a clock the test moves.

 @param processFolder - the fake process folder

 @param openCalls - the shell calls Pi holds open

 @param limitMilliseconds - the idle limit

 @param record - where the monitor's endings, kills and problems go

 @param time - the clock the monitor reads

 @returns the monitor
 */
function monitorOver({
  processFolder,
  openCalls,
  limitMilliseconds,
  record,
  time,
}: {
  readonly processFolder: string;
  readonly openCalls: readonly OpenToolCall[];
  readonly limitMilliseconds: number;
  readonly record: MonitorRecord;
  readonly time: { at: number };
},): IdleCommandEnding {
  return startEndingIdleCommands({
    piPid: 100,
    processFolder,
    limitMilliseconds,
    openCalls: function calls() {
      return openCalls;
    },
    elapsedMilliseconds: function elapsed() {
      return time.at;
    },
    announceEnded: async function announce(ended,) {
      record.ended.push(ended,);
    },
    killCommand: function kill(request,) {
      record.killed.push(request,);
    },
    noteProblem: function noteProblem(problem,) {
      record.problems.push(problem,);
    },
    now: function now() {
      return time.at;
    },
  },);
}

/**
 Writes the run's Pi into a fake process folder, with the roots named as its children.

 @param processFolder - the fake process folder

 @param roots - the process numbers of Pi's detached children
 */
async function writePi({
  processFolder,
  roots,
}: {
  readonly processFolder: string;
  readonly roots: readonly number[];
},): Promise<void> {
  await writeProcess({
    processFolder,
    process: {
      pid: 100,
      parentPid: 1,
      pgroup: 100,
      startedTicks: 10,
      wchar: 0,
      argv: ['node', 'pi',],
      cgroupUnit: RUN_UNIT,
      children: roots,
    },
  },);
}

/**
 One shell call Pi holds open in these tests.
 */
const ONE_CALL: readonly OpenToolCall[] = [{
  tool: 'bash',
  startedMilliseconds: 0,
  argumentsPreview: '{}',
  toolCallId: 'call-1',
  command: 'sleep 3600',
},];

await describe({
  name: '',
  children: [
    describe({
      name: startEndingIdleCommands.name,
      children: [
        it({
          name: 'ends a silent command and what it started after the idle limit, announcing it before the kill',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The fake process folder this test owns.
             */
            const processFolder = folder.path;
            await writePi({
              processFolder,
              roots: [200,],
            },);
            await writeProcess({
              processFolder,
              process: {
                pid: 200,
                parentPid: 100,
                pgroup: 200,
                startedTicks: 1_000,
                wchar: 5,
                argv: ['/bin/bash', '-c', 'sleep 3600',],
                cgroupUnit: RUN_UNIT,
                children: [201,],
              },
            },);
            await writeProcess({
              processFolder,
              process: {
                pid: 201,
                parentPid: 200,
                pgroup: 200,
                startedTicks: 1_001,
                wchar: 7,
                argv: ['sleep', '3600',],
                cgroupUnit: RUN_UNIT,
                children: [],
              },
            },);
            /**
             What the monitor announced, killed and noted.
             */
            const record: MonitorRecord = {
              ended: [],
              killed: [],
              problems: [],
            };
            /**
             The clock the monitor reads, which this test moves itself.
             */
            const time = { at: 0, };
            /**
             The monitor over the fake process folder.
             */
            const monitor = monitorOver({
              processFolder,
              openCalls: ONE_CALL,
              limitMilliseconds: 1_000,
              record,
              time,
            },);
            await monitor.look();
            expect(record.ended,).toEqual([],);
            time.at = 1_000;
            await monitor.look();
            expect(record.ended,).toEqual([{
              tool: 'bash',
              toolCallId: 'call-1',
              command: 'sleep 3600',
              rootPid: 200,
              openMilliseconds: 1_000,
              idleMilliseconds: 1_000,
              limitMilliseconds: 1_000,
            },],);
            expect(record.killed,).toEqual([{
              rootPid: 200,
              pids: [200, 201,],
            },],);
            expect(record.problems,).toEqual([],);
          },
        },),
        it({
          name: 'never ends a command that keeps writing, however long it runs',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The fake process folder this test owns.
             */
            const processFolder = folder.path;
            await writePi({
              processFolder,
              roots: [200,],
            },);
            /**
             What the monitor announced, killed and noted.
             */
            const record: MonitorRecord = {
              ended: [],
              killed: [],
              problems: [],
            };
            /**
             The clock the monitor reads, which this test moves itself.
             */
            const time = { at: 0, };
            /**
             The monitor over the fake process folder.
             */
            const monitor = monitorOver({
              processFolder,
              openCalls: ONE_CALL,
              limitMilliseconds: 1_000,
              record,
              time,
            },);
            await writeProcess({
              processFolder,
              process: {
                pid: 200,
                parentPid: 100,
                pgroup: 200,
                startedTicks: 1_000,
                wchar: 5,
                argv: ['/bin/bash', '-c', 'sleep 3600',],
                cgroupUnit: RUN_UNIT,
                children: [],
              },
            },);
            await monitor.look();
            time.at = 600;
            await writeProcess({
              processFolder,
              process: {
                pid: 200,
                parentPid: 100,
                pgroup: 200,
                startedTicks: 1_000,
                wchar: 8,
                argv: ['/bin/bash', '-c', 'sleep 3600',],
                cgroupUnit: RUN_UNIT,
                children: [],
              },
            },);
            await monitor.look();
            time.at = 1_000;
            await monitor.look();
            time.at = 1_599;
            await monitor.look();
            expect(record.ended,).toEqual([],);
            expect(record.killed,).toEqual([],);
            time.at = 1_600;
            await monitor.look();
            expect(record.ended,).toHaveLength(1,);
            expect(record.killed,).toHaveLength(1,);
          },
        },),
        it({
          name: 'leaves a command waiting on a unit of its own alone while that unit still has processes, and ends it once none is left',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The fake process folder this test owns.
             */
            const processFolder = folder.path;
            await writePi({
              processFolder,
              roots: [200,],
            },);
            await writeProcess({
              processFolder,
              process: {
                pid: 200,
                parentPid: 100,
                pgroup: 200,
                startedTicks: 1_000,
                wchar: 5,
                argv: [
                  '/usr/bin/systemd-run',
                  '--user',
                  '--slice=agent-work.slice',
                  '--unit=agent-build-7',
                  '--wait',
                  '--collect',
                  '/bin/bash',
                  '-c',
                  'sleep 3600',
                ],
                cgroupUnit: RUN_UNIT,
                children: [],
              },
            },);
            await writeProcess({
              processFolder,
              process: {
                pid: 400,
                parentPid: 2_612,
                pgroup: 400,
                startedTicks: 1_010,
                wchar: 0,
                argv: ['sleep', '3600',],
                cgroupUnit: 'agent-build-7.service',
                children: [],
              },
            },);
            /**
             What the monitor announced, killed and noted.
             */
            const record: MonitorRecord = {
              ended: [],
              killed: [],
              problems: [],
            };
            /**
             The clock the monitor reads, which this test moves itself.
             */
            const time = { at: 0, };
            /**
             The monitor over the fake process folder.
             */
            const monitor = monitorOver({
              processFolder,
              openCalls: [{
                tool: 'bash',
                startedMilliseconds: 0,
                argumentsPreview: '{}',
                toolCallId: 'call-1',
                command: 'systemd-run --user --slice=agent-work.slice --unit=agent-build-7 --wait --collect /bin/bash -c "sleep 3600"',
              },],
              limitMilliseconds: 1_000,
              record,
              time,
            },);
            await monitor.look();
            time.at = 2_000;
            await monitor.look();
            expect(record.ended,).toEqual([],);
            expect(record.killed,).toEqual([],);
            await rm(join(processFolder, '400',), { recursive: true, force: true, },);
            time.at = 2_500;
            await monitor.look();
            expect(record.killed,).toEqual([],);
            time.at = 3_000;
            await monitor.look();
            expect(record.ended,).toHaveLength(1,);
            expect(record.killed,).toEqual([{
              rootPid: 200,
              pids: [200,],
            },],);
          },
        },),
        it({
          name: 'leaves a command running in a scope of its own alone',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The fake process folder this test owns.
             */
            const processFolder = folder.path;
            await writePi({
              processFolder,
              roots: [200,],
            },);
            await writeProcess({
              processFolder,
              process: {
                pid: 200,
                parentPid: 100,
                pgroup: 200,
                startedTicks: 1_000,
                wchar: 5,
                argv: ['/bin/bash', '-c', 'sleep 3600',],
                cgroupUnit: 'agent-build-7.scope',
                children: [],
              },
            },);
            /**
             What the monitor announced, killed and noted.
             */
            const record: MonitorRecord = {
              ended: [],
              killed: [],
              problems: [],
            };
            /**
             The clock the monitor reads, which this test moves itself.
             */
            const time = { at: 0, };
            /**
             The monitor over the fake process folder.
             */
            const monitor = monitorOver({
              processFolder,
              openCalls: ONE_CALL,
              limitMilliseconds: 1_000,
              record,
              time,
            },);
            await monitor.look();
            time.at = 5_000;
            await monitor.look();
            expect(record.ended,).toEqual([],);
            expect(record.killed,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
