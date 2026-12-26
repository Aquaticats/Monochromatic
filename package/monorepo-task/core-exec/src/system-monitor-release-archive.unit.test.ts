/**
 Exercises `system-monitor-release-archive.ts`: the package step stages the system monitor and writes its archive with
 the real `cp`, `find`, `chmod`, `tar` and `gzip`, and the check step unpacks that archive and checks what a user would
 get.

 The released program, `git` and `desktop-file-validate` are stand-ins; the program prints the version line it is told
 and, for `--licenses`, the notices it is told.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  SYSTEM_MONITOR_RELEASE_PRODUCT,
} from '../dist/final/node/testing-release-step-programs.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepFixture, } from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 The released version of the fixture.
 */
const VERSION = '1.2.3';

/**
 The commit time the stand-in `git` prints, which every archive member carries.
 */
const COMMIT_EPOCH = '1700000000';

/**
 The notices the program prints and the release carries.
 */
const NOTICES = `Monochromatic System Monitor ${VERSION} carries these 1 license and notice texts, each in full below.\n`;

/**
 The archive's top folder.
 */
const STAGE = `system-monitor-${VERSION}-linux-x64`;

/**
 Where the program of the fixture stands, as the workflow's `PROGRAM` names it.
 */
const PROGRAM = 'package/system-monitor/app/target/release/monochromatic-system-monitor';

/**
 Writes a file of the fixture with the folders it needs.

 @param path - Whole path

 @param text - Its text

 @example
 ```ts
 await put({ path: '/tmp/a/b', text: 'c', },);
 ```
 */
async function put(
  {
    path,
    text,
  }: {
    readonly path: string;
    readonly text: string;
  },
): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    text,
  );
}

/**
 Writes the stand-in program the build would have left.

 @param fixture - The disposable runner

 @example
 ```ts
 await putProgram({ fixture, },);
 ```
 */
async function putProgram({ fixture, }: { readonly fixture: StepFixture; },): Promise<void> {
  await put({
    path: join(
      fixture.checkout,
      PROGRAM,
    ),
    text: `#!${process.execPath}
process.stdout.write(process.argv[2] === '--licenses' ? ${JSON.stringify(NOTICES,)} : ${JSON.stringify(`monochromatic-system-monitor ${VERSION}\n`,)});
`,
  },);
  await fixture.run({
    command: [
      'chmod',
      '755',
      PROGRAM,
    ],
    env: {},
  },);
}

/**
 Writes the checkout files, the notices and the stand-ins the two steps read.

 @param fixture - The disposable runner

 @example
 ```ts
 await prepare({ fixture, },);
 ```
 */
async function prepare({ fixture, }: { readonly fixture: StepFixture; },): Promise<void> {
  await putProgram({ fixture, },);
  await Promise.all([
    [
      'LICENSE',
      'license\n',
    ] as const,
    [
      'package/system-monitor/app/LICENSES/GPL-3.0-or-later.txt',
      'gpl\n',
    ] as const,
    [
      'package/system-monitor/app/LICENSES/LGPL-3.0-or-later.txt',
      'lgpl\n',
    ] as const,
    [
      'package/system-monitor/app/share/applications/monochromatic.system-monitor.desktop',
      '[Desktop Entry]\n',
    ] as const,
  ].map(async function write([path, text,],): Promise<void> {
    await put({
      path: join(
        fixture.checkout,
        path,
      ),
      text,
    },);
  },),);
  await put({
    path: join(
      fixture.runnerTemp,
      'system-monitor-assets',
      `system-monitor-${VERSION}-third-party-licenses.txt`,
    ),
    text: NOTICES,
  },);
  await writeRecorder({
    fixture,
    name: 'git',
    body: `process.stdout.write('${COMMIT_EPOCH}\\n');`,
  },);
  await writeRecorder({
    fixture,
    name: 'desktop-file-validate',
  },);
}

/**
 Runs one subcommand.

 @param fixture - The disposable runner

 @param step - `package` or `check`

 @returns What the step left

 @example
 ```ts
 const run = await runArchiveStep({ fixture, step: 'package', },);
 ```
 */
async function runArchiveStep(
  {
    fixture,
    step,
  }: {
    readonly fixture: StepFixture;
    readonly step: string;
  },
) {
  return await runStepProgram({
    fixture,
    program: 'system-monitor-release-archive.ts',
    args: [step,],
    env: {
      VERSION,
      ARCH: 'x64',
      MACHINE: 'x86_64',
      PROGRAM,
    },
  },);
}

await describe({
  name: 'system-monitor-release-archive',
  children: [
    it({
      name: 'packs the files a release archive holds, with fixed owners, modes and times',
      fn: async function packs() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        const run = await runArchiveStep({
          fixture,
          step: 'package',
        },);
        expect(run.status,).toBe(0,);
        const listed = await fixture.run({
          command: [
            'tar',
            '--list',
            '--verbose',
            '--numeric-owner',
            '--full-time',
            '--utc',
            '--file',
            join(
              fixture.runnerTemp,
              'system-monitor-assets',
              `${STAGE}.tar.gz`,
            ),
          ],
          env: {},
        },);
        /**
         Mode, owner and name of each member, and its time.
         */
        const members = listed.stdout
          .trimEnd()
          .split('\n',)
          .map(function fields(line: string,) {
            const [mode, owner, , date, time, name,] = line.split(' ',)
              .filter(function notEmpty(word: string,) {
                return word !== '';
              },);
            expect(`${String(date,)} ${String(time,)}`,).toBe('2023-11-14 22:13:20',);
            return `${String(mode,)} ${String(owner,)} ${String(name,)}`;
          },);
        expect(members,).toEqual([
          `drwxr-xr-x 0/0 ${STAGE}/`,
          `-rw-r--r-- 0/0 ${STAGE}/INSTALL.txt`,
          `-rw-r--r-- 0/0 ${STAGE}/LICENSE`,
          `drwxr-xr-x 0/0 ${STAGE}/LICENSES/`,
          `-rw-r--r-- 0/0 ${STAGE}/LICENSES/GPL-3.0-or-later.txt`,
          `-rw-r--r-- 0/0 ${STAGE}/LICENSES/LGPL-3.0-or-later.txt`,
          `-rw-r--r-- 0/0 ${STAGE}/THIRD-PARTY-LICENSES.txt`,
          `drwxr-xr-x 0/0 ${STAGE}/bin/`,
          `-rwxr-xr-x 0/0 ${STAGE}/bin/monochromatic-system-monitor`,
          `drwxr-xr-x 0/0 ${STAGE}/share/`,
          `drwxr-xr-x 0/0 ${STAGE}/share/applications/`,
          `-rw-r--r-- 0/0 ${STAGE}/share/applications/monochromatic.system-monitor.desktop`,
        ],);
        const notes = await readFile(
          join(
            fixture.runnerTemp,
            'system-monitor-stage',
            STAGE,
            'INSTALL.txt',
          ),
          'utf8',
        );
        expect(notes,).toContain('Monochromatic System Monitor for Linux x86_64 (pre-release, built by CI)\n',);
        expect(notes,).toContain('glibc 2.39 or newer',);
        expect(notes,).toContain('libfontconfig.so.1',);
        expect(notes,).toContain('A Wayland or X11 desktop.',);
        expect(notes,).toContain('A Vulkan driver.',);
        expect(notes,).not.toContain('@MACHINE@',);
        expect(SYSTEM_MONITOR_RELEASE_PRODUCT.archiveFiles.length,).toBe(7,);
      },
    },),
    it({
      name: 'accepts the archive the package step wrote and validates its launcher entry',
      fn: async function accepts() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        const run = await runArchiveStep({
          fixture,
          step: 'check',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe(`monochromatic-system-monitor ${VERSION}\nThe archive holds the verified program, its notices and a valid launcher entry.\n`,);
        expect((await callsOf({
          fixture,
          name: 'desktop-file-validate',
        },)).length,).toBe(1,);
      },
    },),
    it({
      name: 'refuses an unknown subcommand',
      fn: async function unknown() {
        await using fixture = await createStepFixture();
        const run = await runArchiveStep({
          fixture,
          step: 'publish',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain("takes one of the subcommands package, check, not 'publish'",);
      },
    },),
  ],
},);
