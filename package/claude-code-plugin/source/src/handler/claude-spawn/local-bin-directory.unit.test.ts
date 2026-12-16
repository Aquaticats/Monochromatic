/**
 The SessionStart hook places its `spawn-claude` symlink under the user's home,
 derived from an injected HOME or the runtime homedir, never a `/tmp` fallback.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { localBinDirectory, } from './hook-session-start.ts';

/**
 Runtime home of this test process, used when HOME is absent or empty.
 */
const RUNTIME_HOME = homedir();

/**
 Injected home a helper must honor when the environment carries one.
 */
const INJECTED_HOME = '/injected/home';

await describe({
  name: '',
  children: [
    describe({
      name: localBinDirectory.name,
      children: [
        it({
          name: 'uses the runtime homedir when HOME is unset',
          fn: async function testUnsetHome(): Promise<void> {
            expect(localBinDirectory({},),).toBe(join(
              RUNTIME_HOME,
              '.local',
              'bin',
            ),);
          },
        },),
        it({
          name: 'uses the runtime homedir when HOME is empty',
          fn: async function testEmptyHome(): Promise<void> {
            expect(localBinDirectory({ HOME: '', },),).toBe(join(
              RUNTIME_HOME,
              '.local',
              'bin',
            ),);
          },
        },),
        it({
          name: 'uses an injected HOME when it is present',
          fn: async function testInjectedHome(): Promise<void> {
            expect(localBinDirectory({ HOME: INJECTED_HOME, },),).toBe(join(
              INJECTED_HOME,
              '.local',
              'bin',
            ),);
          },
        },),
      ],
    },),
  ],
},);
