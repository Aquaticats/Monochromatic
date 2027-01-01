/**
 Exercises `apt-get-update-for-ubuntu-package-lists.ts` through subprocesses with a stand-in `sudo`, as the workflow
 steps start it from source.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  APT_GET_UPDATE_RETRIES,
  aptGetUpdateArgumentsForUbuntuPackageLists,
  UBUNTU_PACKAGE_LISTS_FILE,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { callsOf, runStepProgram, writeRecorder, } from './recording-stand-in-programs-fixture.ts';
import { createStepFixture, } from './github-actions-step-fixture.ts';

/**
 The step program under test.
 */
const PROGRAM = 'apt-get-update-for-ubuntu-package-lists.ts';

/**
 The error message a failing `sudo` prints for the failure case.
 */
const SUDO_REFUSAL = 'sudo: no password for the fixture';

await describe({
  name: '',
  children: [
    it({
      name: 'runs sudo apt-get update with the options that ask only Ubuntu\'s own package lists',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({ fixture, name: 'sudo', },);
        const run = await runStepProgram({
          fixture,
          program: PROGRAM,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stderr,).toBe('',);
        const calls = await callsOf({ fixture, name: 'sudo', },);
        expect(calls,).toStrictEqual([['apt-get', ...aptGetUpdateArgumentsForUbuntuPackageLists(),],],);
        expect(calls[0],).toEqual(['apt-get', '--option', `Dir::Etc::sourcelist=${UBUNTU_PACKAGE_LISTS_FILE}`, '--option', 'Dir::Etc::sourceparts=-', '--option', 'APT::Get::List-Cleanup=0', '--option', `Acquire::Retries=${String(APT_GET_UPDATE_RETRIES,)}`, 'update',],);
      },
    },),
    it({
      name: 'ends with sudo\'s status and message when apt-get update fails',
      fn: async () => {
        await using fixture = await createStepFixture();
        await writeRecorder({
          fixture,
          name: 'sudo',
          body: `process.stderr.write(${JSON.stringify(`${SUDO_REFUSAL}\n`,)}); process.exit(100);`,
        },);
        const run = await runStepProgram({
          fixture,
          program: PROGRAM,
        },);
        expect(run.status,).toBe(100,);
        expect(run.stderr,).toContain(SUDO_REFUSAL,);
      },
    },),
  ],
},);
