/**
 Controls that every unit test which runs a guest script or the metrics wrapper
 with this computer's shell also installs the stand-in `sync` from
 `fixture.guest-sync-stand-in.ts`, so no test flushes the test machine's disk.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import { it, } from './fixture.test-limits.ts';

//region Constants

/**
 Guest-script entry names a test file imports when it runs one here.
 */
const GUEST_SCRIPT_ENTRY_NAMES = [
  'runCommitSetupScriptOf',
  'runCommitCommandScriptOf',
  'runCommitScriptOf',
  'runCommitGuestScript',
  'runOneShotGuestScript',
  'runCommitTwoPhaseGuestScripts',
  'execWithGuestMetrics',
] as const;

/**
 Import text naming the sync stand-in fixture.
 */
const SYNC_STAND_IN_FIXTURE = 'fixture.guest-sync-stand-in.ts';

/**
 This test's own file name, which names the entries without running one.
 */
const THIS_FILE_NAME = 'guest-script-tests-use-a-sync-stand-in.unit.test.ts';

//endregion Constants

await describe({
  name: 'guest script tests use the sync stand-in',
  children: [
    it({
      name: 'every unit test that runs a guest script with a shell imports the stand-in sync fixture',
      fn: async () => {
        /**
         Every file under this package's source folder.
         */
        const files = await readdir(
          import.meta.dirname,
          { recursive: true, },
        );
        /**
         Unit test files that import a guest script entry and start a shell.
         */
        const withoutStandIn: string[] = [];
        for (const file of files) {
          if ((!file.endsWith('.unit.test.ts',)) || (file === THIS_FILE_NAME))
            continue;
          /**
           File contents.
           */
          const text = await readFile(
            join(import.meta.dirname, file,),
            'utf8',
          );
          if ((!GUEST_SCRIPT_ENTRY_NAMES.some(function namesEntry(name,) {
            return text.includes(name,);
          },)) || (!text.includes('spawnSync(',)))
            continue;
          if (!text.includes(SYNC_STAND_IN_FIXTURE))
            withoutStandIn.push(file,);
        }
        expect(withoutStandIn,).toEqual([],);
      },
    },),
  ],
},);
