/**
 Exercises `music-player-desktop-sound-push-check.ts` with stand-ins for apt and Pants: it installs the packages, gives
 the sound tests a short private folder under the runner's temporary folder, and reports a red Pants task last.

 No test here starts a real sound server or asks for root: every fixture begins with stand-ins for the commands that
 reach the system, which answer from the environment.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FAKE_RECORD_DIRECTORY_VARIABLE,
} from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

/**
 The step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-desktop-sound-push-check.ts',);

/**
 File among a fixture's records that names every command asked of `sudo`.
 */
const SUDO_RECORD = 'sudo.txt';

/**
 The stand-in `sudo`: it records what was asked of it and follows `FAKE_SUDO_EXIT`.
 */
const FAKE_SUDO = `
import { appendFileSync } from 'node:fs';
import { join } from 'node:path';
appendFileSync(join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${SUDO_RECORD}'), process.argv.slice(2).join(' ') + '\\n');
process.exit(Number(process.env.FAKE_SUDO_EXIT ?? '0'));
`;

/**
 The stand-in `pants`: it records what it was asked and the temporary folder it got, prints a summary, and follows
 `FAKE_PANTS_EXIT`.
 */
const FAKE_PANTS = `
import { appendFileSync } from 'node:fs';
import { join } from 'node:path';
appendFileSync(
  join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'pants-run.json'),
  JSON.stringify({
    argv: process.argv.slice(2),
    tmpdir: process.env.TMPDIR ?? '',
  }) + '\\n',
);
if (process.env.FAKE_PANTS_EXIT === '1') {
  process.stderr.write('    FAIL [ 0.6s] music-player output::private_server_tests::a_test\\n');
  process.stdout.write('Summary [ 10.0s] 7 tests run: 6 passed, 1 failed\\n');
  process.exit(1);
}
process.stdout.write('Summary [ 10.0s] 7 tests run: 7 passed\\n');
`;

/**
 Makes a fixture with stand-ins for `sudo` and `pants`.

 @returns The fixture with its stand-ins

 @example
 ```ts
 await using fixture = await createSoundFixture();
 ```
 */
async function createSoundFixture(): Promise<StepFixture> {
  const fixture = await createStepFixture();
  await fixture.writeProgram({
    name: 'sudo',
    source: FAKE_SUDO,
  },);
  await fixture.writeProgram({
    name: 'pants',
    source: FAKE_PANTS,
  },);
  return fixture;
}

/**
 Runs the step program in a fixture.

 @param fixture - The disposable fixture

 @param env - Extra environment for the run

 @returns What the program left behind

 @example
 ```ts
 const run = await runProgramIn(fixture);
 ```
 */
async function runProgramIn(
  fixture: StepFixture,
  env: Readonly<Record<string, string>> = {},
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: {
      RUNNER_TEMP: fixture.runnerTemp,
      ...env,
    },
  },);
}

await describe({
  name: 'music-player desktop sound push check',
  children: [
    it({
      name: 'installs the packages, runs the sound test task with a short temporary folder, and reports a green run',
      fn: async () => {
        await using fixture = await createSoundFixture();
        const run = await runProgramIn(fixture,);
        expect(run.status,).toBe(0,);
        expect(await readFile(join(fixture.records, SUDO_RECORD,), 'utf8',),).toContain('apt-get install');
        const recorded = JSON.parse((await readFile(join(fixture.records, 'pants-run.json',), 'utf8')).trim(),) as {
          readonly argv: readonly string[];
          readonly tmpdir: string;
        };
        expect(recorded.argv,).toEqual([
          '--no-pantsd',
          'export-codegen',
          '//package/music-player/desktop-app:test.sound',
        ],);
        expect(recorded.tmpdir,).toContain(join('runner-temp', 'desktop-sound-out',));
        expect(recorded.tmpdir,).toContain('tmp');
        expect((await stat(recorded.tmpdir,)).mode & 0o777,).toBe(0o700,);
        expect(run.stdout.trim()
          .split('\n',)
          .at(-1,),).toBe('the desktop sound tests passed',);
      },
    },),
    it({
      name: 'ends red with the failed task named and keeps the log when the sound tests fail',
      fn: async () => {
        await using fixture = await createSoundFixture();
        const run = await runProgramIn(fixture, { FAKE_PANTS_EXIT: '1', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout.trim()
          .split('\n',)
          .at(-1,),).toContain('FAILED music-player-desktop-sound: //package/music-player/desktop-app:test:sound ended with status 1');
        expect(await readFile(join(fixture.runnerTemp, 'desktop-sound-out', 'run.log',), 'utf8',),)
          .toContain('1 failed');
      },
    },),
    it({
      name: 'ends red as a setup that did not come up when the Ubuntu packages cannot be installed',
      fn: async () => {
        await using fixture = await createSoundFixture();
        const run = await runProgramIn(fixture, { FAKE_SUDO_EXIT: '1', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout.trim()
          .split('\n',)
          .at(-1,),).toContain('SETUP FAILED: the Ubuntu build libraries:');
      },
    },),
  ],
},);
