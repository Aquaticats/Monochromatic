/**
 The units a run started, as the guard recorded them: ending one through its own `cgroup.kill`, falling back to the manager's own
 kill where that file cannot be written, naming what could not be ended, and leaving this driver's own unit alone.

 Every manager answer here is a fixture, and every cgroup file is under the harness's scratch root: no test asks any service manager
 for anything.

 @module
 */

import {
  mkdir,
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
  UNITS_STARTED_FILE_NAME,
  endTheUnitsOfARun,
  unitsRecordedIn,
} from '../dist/final/node/index.mjs';

/**
 The text this test's cgroup path carries under its root.
 */
const CONTROL_GROUP_OF_A_TEST = '/test/probe-a.scope';

/**
 A folder a test writes in, removed when the test ends.
 */
type AFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder of one test's own.

 @param name - what the folder holds

 @returns the folder

 @example
 ```ts
 await using folder = await makeFolder('units');
 ```
 */
async function makeFolder(name: string,): Promise<AFolder> {
  /**
   The folder's path.
   */
  const path = await mkdtemp(join(scratchRoot(), `units-ended-${name}-`,),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: unitsRecordedIn.name,
      children: [
        it({
          name: 'reads each unit once, in order, and leaves a partial last line out',
          fn: async () => {
            const units = unitsRecordedIn({
              text: `${JSON.stringify({ unit: 'probe-a.scope', })}\n${JSON.stringify({ unit: 'probe-b.service', })}\n${JSON.stringify({ unit: 'probe-a.scope', })}\n{"unit":"cut`,
            },);
            expect(units,).toStrictEqual(['probe-a.scope', 'probe-b.service',],);
          },
        },),
      ],
    },),
    describe({
      name: endTheUnitsOfARun.name,
      children: [
        it({
          name: 'ends both kinds of run unit and leaves the shared mvm service, driver and inactive unit alone',
          fn: async () => {
            await using folder = await makeFolder('ends-units',);
            /**
             The run folder holding the manifest.
             */
            const runFolder = join(folder.path, 'run',);
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(
              join(runFolder, UNITS_STARTED_FILE_NAME,),
              [
                JSON.stringify({ unit: 'probe-a.scope', },),
                JSON.stringify({ unit: 'probe-b.service', },),
                JSON.stringify({ unit: 'probe-inactive.scope', },),
                JSON.stringify({ unit: 'pi-own.service', },),
                JSON.stringify({ unit: 'mvm-libvirt-session.service', },),
                JSON.stringify({ unit: 'mvm-libvirt-session', },),
              ].join('\n',),
            );
            /**
             The fake process folder, whose self record names the driver's own unit.
             */
            const processFolder = join(folder.path, 'proc',);
            await mkdir(join(processFolder, 'self',), { recursive: true, },);
            await writeFile(
              join(processFolder, 'self', 'cgroup',),
              '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-own.service\n',
            );
            /**
             The fake cgroup hierarchy, holding the first unit's own folder.
             */
            const cgroupRoot = join(folder.path, 'cgroup',);
            await mkdir(join(cgroupRoot, 'test', 'probe-a.scope',), { recursive: true, },);
            /**
             Every command the fixture manager was asked.
             */
            const asked: string[] = [];
            /**
             What the fixture manager answers one call with.

             @param request - the command and its words

             @returns the manager's answer
             */
            async function runOne({ command, words }: {
              readonly command: string;
              readonly words: readonly string[];
            },): Promise<{ readonly status: number; readonly stdout: string; readonly stderr: string }> {
              asked.push(`${command} ${words.join(' ',)}`,);
              if (words[1] === 'show') {
                /**
                 The unit asked about, which is the last word of a show call.
                 */
                const unit = words.at(-1,);
                if (unit === 'probe-a.scope') {
                  return {
                    status: 0,
                    stdout: `Id=probe-a.scope\nLoadState=loaded\nActiveState=active\nControlGroup=${CONTROL_GROUP_OF_A_TEST}\n`,
                    stderr: '',
                  };
                }
                if ((unit === 'probe-b.service') || (unit === 'mvm-libvirt-session.service')) {
                  return {
                    status: 0,
                    stdout: `Id=${unit}\nLoadState=loaded\nActiveState=active\nControlGroup=/test/${unit}\n`,
                    stderr: '',
                  };
                }
                if (unit === 'probe-inactive.scope') {
                  return {
                    status: 0,
                    stdout: 'Id=probe-inactive.scope\nLoadState=loaded\nActiveState=inactive\nControlGroup=\n',
                    stderr: '',
                  };
                }
                return {
                  status: 0,
                  stdout: 'Id=unknown\nLoadState=not-found\nActiveState=inactive\nControlGroup=\n',
                  stderr: '',
                };
              }
              if (words[1] === 'kill') {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              }
              return {
                status: 1,
                stdout: '',
                stderr: 'unexpected call',
              };
            }
            const ended = await endTheUnitsOfARun({
              runFolder,
              run: runOne,
              cgroupRoot,
              processFolder,
            },);
            expect(ended,).toStrictEqual({
              ended: ['probe-a.scope', 'probe-b.service',],
              problems: [],
            },);
            expect(await readFile(join(cgroupRoot, 'test', 'probe-a.scope', 'cgroup.kill',), 'utf8',),).toBe('1',);
            expect(asked.some(function killedByManager(line,) {
              return line === 'systemctl --user kill --signal=SIGKILL probe-b.service';
            },),).toBe(true,);
            expect(asked.some(function mentionsOwn(line,) {
              return line.includes('pi-own.service',);
            },),).toBe(false,);
            expect(asked.some(function mentionsSharedDaemon(line,) {
              return line.includes('mvm-libvirt-session',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'names a unit whose cgroup.kill and manager kill both failed, and returns nothing for a run with no manifest',
          fn: async () => {
            await using folder = await makeFolder('names-a-problem',);
            /**
             The run folder holding the manifest.
             */
            const runFolder = join(folder.path, 'run',);
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(
              join(runFolder, UNITS_STARTED_FILE_NAME,),
              `${JSON.stringify({ unit: 'probe-c.scope', })}\n`,
            );
            /**
             What the fixture manager answers one call with.

             @param request - the command's words

             @returns the manager's answer
             */
            async function runOne({ words }: {
              readonly words: readonly string[];
            },): Promise<{ readonly status: number; readonly stdout: string; readonly stderr: string }> {
              if (words[1] === 'show') {
                return {
                  status: 0,
                  stdout: 'Id=probe-c.scope\nLoadState=loaded\nActiveState=active\nControlGroup=/test/probe-c.scope\n',
                  stderr: '',
                };
              }
              return {
                status: 1,
                stdout: '',
                stderr: words[1] === 'kill' ? 'the manager refused' : '',
              };
            }
            const ended = await endTheUnitsOfARun({
              runFolder,
              run: runOne,
              cgroupRoot: join(folder.path, 'no-cgroup',),
              processFolder: join(folder.path, 'no-proc',),
            },);
            expect(ended.ended,).toStrictEqual([],);
            expect(ended.problems,).toHaveLength(1,);
            expect(ended.problems[0],).toContain('probe-c.scope',);
            const none = await endTheUnitsOfARun({
              runFolder: join(folder.path, 'no-run',),
              run: runOne,
              cgroupRoot: join(folder.path, 'no-cgroup',),
              processFolder: join(folder.path, 'no-proc',),
            },);
            expect(none,).toStrictEqual({
              ended: [],
              problems: [],
            },);
          },
        },),
      ],
    },),
  ],
},);
