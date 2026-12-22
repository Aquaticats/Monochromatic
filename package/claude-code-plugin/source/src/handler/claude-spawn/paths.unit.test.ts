/**
 Spawn path helpers derive the user's home from an injected HOME or the runtime
 homedir, never a `/tmp` fallback whose backing device is unknowable.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  byPidDir,
  spawnResultsDir,
  spawnsDir,
} from './paths.ts';

/**
 Absolute path of the path helpers module under test.
 */
const PATHS_PATH = fileURLToPath(new URL('paths.ts', import.meta.url,),);

/**
 First HOME a child process carries when it imports the path helpers.
 */
const EARLIER_HOME = '/earlier/home';

/**
 HOME assigned after module load to prove lookup happens at call time.
 */
const LATER_HOME = '/later/home';

/**
 Child script that imports before changing HOME and prints the resolved root.
 */
const RUNTIME_LOOKUP_SCRIPT = [
  `const { spawnResultsDir, } = await import(${JSON.stringify(PATHS_PATH,)});`,
  `process.env.HOME = ${JSON.stringify(LATER_HOME,)};`,
  'process.stdout.write(spawnResultsDir(),);',
].join('\n',);

/**
 Runtime home of this test process, which the helpers use when HOME is absent.
 */
const RUNTIME_HOME = homedir();

/**
 Injected home a helper must honor when the environment carries one.
 */
const INJECTED_HOME = '/injected/home';

/**
 Expected coordination folder under a home directory.
 */
const SPAWN_RESULTS_UNDER_INJECTED_HOME = join(
  INJECTED_HOME,
  '.claude',
  'spawn-results',
);

await describe({
  name: '',
  children: [
    describe({
      name: spawnResultsDir.name,
      children: [
        it({
          name: 'uses the runtime homedir when HOME is unset',
          fn: async function testUnsetHome(): Promise<void> {
            expect(spawnResultsDir({},),).toBe(join(
              RUNTIME_HOME,
              '.claude',
              'spawn-results',
            ),);
          },
        },),
        it({
          name: 'uses the runtime homedir when HOME is empty',
          fn: async function testEmptyHome(): Promise<void> {
            expect(spawnResultsDir({ HOME: '', },),).toBe(join(
              RUNTIME_HOME,
              '.claude',
              'spawn-results',
            ),);
          },
        },),
        it({
          name: 'uses an injected HOME when it is present',
          fn: async function testInjectedHome(): Promise<void> {
            expect(spawnResultsDir({ HOME: INJECTED_HOME, },),).toBe(SPAWN_RESULTS_UNDER_INJECTED_HOME,);
          },
        },),
        it({
          name: 'reads HOME again when the same process changes it after import',
          fn: async function testRuntimeHomeLookup(): Promise<void> {
            /**
             Isolated child so the HOME change does not affect other tests.
             */
            const result = spawnSync(
              process.execPath,
              [
                '--input-type=module-typescript',
                '-e',
                RUNTIME_LOOKUP_SCRIPT,
              ],
              {
                encoding: 'utf8',
                env: {
                  ...process.env,
                  HOME: EARLIER_HOME,
                },
                input: '',
                timeout: 30_000,
              },
            );
            expect(result.status,).toBe(0,);
            expect(result.stdout,).toBe(join(
              LATER_HOME,
              '.claude',
              'spawn-results',
            ),);
          },
        },),
      ],
    },),
    describe({
      name: spawnsDir.name,
      children: [
        it({
          name: 'places spawn records under the injected home',
          fn: async function testSpawnsDir(): Promise<void> {
            expect(spawnsDir({ HOME: INJECTED_HOME, },),).toBe(join(
              SPAWN_RESULTS_UNDER_INJECTED_HOME,
              'spawns',
            ),);
          },
        },),
      ],
    },),
    describe({
      name: byPidDir.name,
      children: [
        it({
          name: 'places PID mappings under the injected home',
          fn: async function testByPidDir(): Promise<void> {
            expect(byPidDir({ HOME: INJECTED_HOME, },),).toBe(join(
              SPAWN_RESULTS_UNDER_INJECTED_HOME,
              '.by-pid',
            ),);
          },
        },),
      ],
    },),
  ],
},);
