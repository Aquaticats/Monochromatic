/**
 Exercises the cargo-shadow suite's user-manager delegation step through a subprocess with a stand-in `sudo`, which
 records each program and its standard input.

 The step runs from source, as the workflow runs it. The stand-in `sudo` answers success or one named program's failure,
 so the test sees the drop-in's exact text and the plain-words ending of a machine that cannot write it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import { createStepFixture, type StepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The step program under test, which the workflow runs from source.
 */
const PROGRAM = join(
  import.meta.dirname,
  'ci-push-checks-cargo-shadow-user-manager-delegation.ts',
);

/**
 The drop-in folder the step makes and writes under.
 */
const DROP_IN_DIRECTORY = '/etc/systemd/system/user@.service.d';

/**
 The drop-in file whose `Delegate=` names the controllers the tests need.
 */
const DROP_IN_PATH = `${DROP_IN_DIRECTORY}/10-delegate.conf`;

/**
 The drop-in text, with the io controller Ubuntu's `user@.service` leaves out.
 */
const DROP_IN_TEXT = '[Service]\nDelegate=pids memory cpu io\n';

/**
 Stand-in `sudo`: records the program, its arguments and its standard input, then fails when its program matches
 `FAKE_SUDO_FAIL_ON` and succeeds otherwise.
 */
const FAKE_SUDO_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
const input = fs.readFileSync(0, 'utf8');
fs.appendFileSync(
  path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'sudo-calls.jsonl'),
  JSON.stringify({ args, input }) + '\\n',
);
if (args[0] === (process.env.FAKE_SUDO_FAIL_ON ?? '')) {
  process.exit(1);
}
`;

/**
 One recorded stand-in `sudo` call.
 */
type SudoCall = {
  readonly args: readonly string[];
  readonly input: string;
};

/**
 Makes a disposable runner whose stand-in `sudo` records its calls.

 @returns the runner

 @example
 ```ts
 await using fixture = await fixtureWithStandInSudo();
 ```
 */
async function fixtureWithStandInSudo(): Promise<StepFixture> {
  /**
   The disposable runner.
   */
  const fixture = await createStepFixture();
  await fixture.writeProgram({
    name: 'sudo',
    source: FAKE_SUDO_SOURCE,
  },);
  return fixture;
}

/**
 Reads the stand-in `sudo` calls recorded in a fixture.

 @param fixture - the disposable runner

 @returns each call's arguments and standard input

 @example
 ```ts
 await sudoCallsOf(fixture);
 ```
 */
async function sudoCallsOf(fixture: StepFixture,): Promise<readonly SudoCall[]> {
  /**
   The record text, empty when the step never called `sudo`.
   */
  const text = await readIfPresent(join(
    fixture.records,
    'sudo-calls.jsonl',
  ),);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): SudoCall {
      return JSON.parse(line,) as SudoCall;
    },);
}

/**
 Runs the delegation step in a fixture whose stand-in `sudo` may fail on one program.

 @param fixture - the disposable runner

 @param failOn - program name the stand-in fails on, or undefined for success

 @returns what the step printed and its status

 @example
 ```ts
 const run = await runStep({ fixture, failOn: 'tee' });
 ```
 */
async function runStep({
  fixture,
  failOn,
}: {
  readonly fixture: StepFixture;
  readonly failOn?: string;
},): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: failOn === undefined ? {} : { FAKE_SUDO_FAIL_ON: failOn, },
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the cargo-shadow user manager delegation step',
      children: [
        it({
          name: 'writes the drop-in that delegates pids memory cpu io and reloads the system manager before linger starts the user manager',
          fn: async function writesAndReloads() {
            await using fixture = await fixtureWithStandInSudo();
            /**
             What the step printed and its status.
             */
            const run = await runStep({ fixture, },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toBe('',);
            expect(run.stdout,).toContain('delegates pids memory cpu io to the user manager',);
            expect(await sudoCallsOf(fixture,),).toStrictEqual([
              {
                args: ['mkdir', '--parents', DROP_IN_DIRECTORY,],
                input: '',
              },
              {
                args: ['tee', DROP_IN_PATH,],
                input: DROP_IN_TEXT,
              },
              {
                args: ['systemctl', 'daemon-reload',],
                input: '',
              },
              {
                args: ['systemctl', 'restart', `user@${String(userInfo().uid,)}.service`,],
                input: '',
              },
            ],);
          },
        },),
        it({
          name: 'says in words where the machine cannot write the drop-in, does not reload, and keeps the suite to its own not-run rule',
          fn: async function writesWords() {
            await using fixture = await fixtureWithStandInSudo();
            /**
             What the step printed and its status.
             */
            const run = await runStep({ fixture, failOn: 'tee', },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toContain(`could not write ${DROP_IN_PATH}`);
            expect(await sudoCallsOf(fixture,),).toStrictEqual([
              {
                args: ['mkdir', '--parents', DROP_IN_DIRECTORY,],
                input: '',
              },
              {
                args: ['tee', DROP_IN_PATH,],
                input: DROP_IN_TEXT,
              },
            ],);
          },
        },),
      ],
    },),
  ],
},);
