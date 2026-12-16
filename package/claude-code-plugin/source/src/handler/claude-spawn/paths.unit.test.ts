/**
 Spawn path helpers derive the user's home from an injected HOME or the runtime
 homedir, never a `/tmp` fallback whose backing device is unknowable.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { spawnResultsDir, } from './paths.ts';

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
      ],
    },),
  ],
},);
