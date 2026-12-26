/**
 Exercises `allow-unprivileged-user-namespaces.ts` through Node with type stripping, the way the prepare-runner steps run
 it before any dependency is installed. The setting path is a disposable file, and a stand-in `sudo` records the command
 the helper asks for, so no kernel setting of the machine running these tests is touched.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

/**
 The helper under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'allow-unprivileged-user-namespaces.ts',
);

/**
 The step support module the helper imports.
 */
const SUPPORT = join(
  import.meta.dirname,
  'github-actions-step-support.ts',
);

/**
 Runs the helper inside `runStep`, as the prepare-runner steps do, with the setting path from `SETTING_PATH`.
 */
const RUNNER_SOURCE = `
import { runStep } from ${JSON.stringify(pathToFileURL(SUPPORT,).href,)};
import { allowUnprivilegedUserNamespaces } from ${JSON.stringify(pathToFileURL(PROGRAM,).href,)};
await runStep(async function runHelper() {
  await allowUnprivilegedUserNamespaces({ settingPath: process.env.SETTING_PATH });
},);
`;

/**
 Record file holding one JSON line per stand-in `sudo` call.
 */
const SUDO_CALLS_FILE = 'sudo-calls.jsonl';

/**
 Source of the stand-in `sudo`: records its arguments and exits with `FAKE_SUDO_STATUS` (0 unless set).
 */
const FAKE_SUDO_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.FAKE_RECORD_DIRECTORY, '${SUDO_CALLS_FILE}'), JSON.stringify(process.argv.slice(2)) + '\\n');
process.exit(Number(process.env.FAKE_SUDO_STATUS ?? 0));
`;

/**
 Runs the helper against a setting path, with the stand-in `sudo` first on `PATH`.

 @param fixture - Disposable machine

 @param settingPath - Path the helper looks for and writes

 @param extra - More environment variables

 @returns What the helper left

 @example
 ```ts
 const run = await runHelper({ fixture, settingPath: join(fixture.root, 'missing-setting',), },);
 ```
 */
async function runHelper({
  fixture,
  settingPath,
  extra = {},
}: {
  readonly fixture: StepFixture;
  readonly settingPath: string;
  readonly extra?: Readonly<Record<string, string>>;
},): Promise<StepRun> {
  await fixture.writeProgram({
    name: 'sudo',
    source: FAKE_SUDO_SOURCE,
  },);
  return await fixture.run({
    command: [
      process.execPath,
      '--input-type=module-typescript',
      '--eval',
      RUNNER_SOURCE,
    ],
    env: {
      SETTING_PATH: settingPath,
      ...extra,
    },
  },);
}

/**
 The arguments of every stand-in `sudo` call, empty when it never ran.

 @param fixture - Disposable machine

 @returns One argument list per call

 @example
 ```ts
 const calls = await sudoCalls(fixture,);
 ```
 */
async function sudoCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  if (!(await readdir(fixture.records,)).includes(SUDO_CALLS_FILE,)) return [];
  return (await readFile(
    join(
      fixture.records,
      SUDO_CALLS_FILE,
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

await describe({
  name: 'allow-unprivileged-user-namespaces',
  children: [
    it({
      name: 'does nothing on a kernel without the AppArmor setting and says why',
      fn: async () => {
        await using fixture = await createStepFixture();
        const run = await runHelper({
          fixture,
          settingPath: join(
            fixture.root,
            'missing-apparmor-setting',
          ),
        },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('so AppArmor does not restrict unprivileged user namespaces',);
        expect(await sudoCalls(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'lifts the restriction when the kernel has the AppArmor setting',
      fn: async () => {
        await using fixture = await createStepFixture();
        const settingPath = join(
          fixture.root,
          'apparmor_restrict_unprivileged_userns',
        );
        await writeFile(
          settingPath,
          '1\n',
        );
        const run = await runHelper({ fixture, settingPath, },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('',);
        expect(await sudoCalls(fixture,),).toEqual([
          [
            'sysctl',
            '--write',
            'kernel.apparmor_restrict_unprivileged_userns=0',
          ],
        ],);
      },
    },),
    it({
      name: 'ends with the status sudo gave when the write fails',
      fn: async () => {
        await using fixture = await createStepFixture();
        const settingPath = join(
          fixture.root,
          'apparmor_restrict_unprivileged_userns',
        );
        await writeFile(
          settingPath,
          '1\n',
        );
        const run = await runHelper({
          fixture,
          settingPath,
          extra: { FAKE_SUDO_STATUS: '7', },
        },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(7,);
      },
    },),
  ],
},);
