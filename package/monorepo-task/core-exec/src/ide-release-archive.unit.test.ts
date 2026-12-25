/**
 Exercises `ide-release-archive.ts`: the package step stages the IDE and writes its archive with the real `cp`, `find`,
 `chmod`, `tar` and `gzip`, and the check step unpacks that archive and refuses each way it can differ.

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

import { IDE_ARCHIVE_FILES, } from '../dist/final/node/testing-release-step-programs.mjs';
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
const NOTICES = `Monochromatic IDE ${VERSION} carries these 1 license and notice texts, each in full below.\n`;

/**
 The archive's top folder.
 */
const STAGE = `ide-${VERSION}-linux-x64`;

/**
 Where the program of the fixture stands, as the workflow's `PROGRAM` names it.
 */
const PROGRAM = 'package/ide/app/dist/monochromatic-ide';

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

 @param versionLine - What it prints for `--version`

 @example
 ```ts
 await putProgram({ fixture, versionLine: 'monochromatic-ide 1.2.3', },);
 ```
 */
async function putProgram(
  {
    fixture,
    versionLine,
  }: {
    readonly fixture: StepFixture;
    readonly versionLine: string;
  },
): Promise<void> {
  await put({
    path: join(
      fixture.checkout,
      PROGRAM,
    ),
    text: `#!${process.execPath}
process.stdout.write(process.argv[2] === '--licenses' ? ${JSON.stringify(NOTICES,)} : ${JSON.stringify(`${versionLine}\n`,)});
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

 @param versionLine - What the program prints for `--version`

 @example
 ```ts
 await prepare({ fixture, },);
 ```
 */
async function prepare(
  {
    fixture,
    versionLine = `monochromatic-ide ${VERSION}`,
  }: {
    readonly fixture: StepFixture;
    readonly versionLine?: string;
  },
): Promise<void> {
  await putProgram({
    fixture,
    versionLine,
  },);
  await Promise.all([
    [
      'LICENSE',
      'license\n',
    ] as const,
    [
      'package/ide/app/LICENSES/GPL-3.0-or-later.txt',
      'gpl\n',
    ] as const,
    [
      'package/ide/app/LICENSES/LGPL-3.0-or-later.txt',
      'lgpl\n',
    ] as const,
    [
      'package/ide/app/share/applications/monochromatic.ide.desktop',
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
      'ide-assets',
      `ide-${VERSION}-third-party-licenses.txt`,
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
    program: 'ide-release-archive.ts',
    args: [step,],
    env: {
      VERSION,
      ARCH: 'x64',
      MACHINE: 'x86_64',
      PROGRAM,
    },
  },);
}

/**
 The bytes of the archive the package step wrote.

 @param fixture - The disposable runner

 @returns The bytes

 @example
 ```ts
 const bytes = await archiveOf(fixture,);
 ```
 */
async function archiveOf(fixture: StepFixture,): Promise<Buffer> {
  return await readFile(join(
    fixture.runnerTemp,
    'ide-assets',
    `${STAGE}.tar.gz`,
  ),);
}

await describe({
  name: 'ide-release-archive',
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
              'ide-assets',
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
          `-rwxr-xr-x 0/0 ${STAGE}/bin/monochromatic-ide`,
          `drwxr-xr-x 0/0 ${STAGE}/share/`,
          `drwxr-xr-x 0/0 ${STAGE}/share/applications/`,
          `-rw-r--r-- 0/0 ${STAGE}/share/applications/monochromatic.ide.desktop`,
        ],);
        const notes = await readFile(
          join(
            fixture.runnerTemp,
            'ide-stage',
            STAGE,
            'INSTALL.txt',
          ),
          'utf8',
        );
        expect(notes,).toContain('Monochromatic IDE for Linux x86_64 (pre-release, built by CI)\n',);
        expect(notes,).not.toContain('@MACHINE@',);
      },
    },),
    it({
      name: 'writes the same bytes again from the same inputs',
      fn: async function deterministic() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        const first = await archiveOf(fixture,);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        expect((await archiveOf(fixture,)).equals(first,),).toBe(true,);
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
        expect(run.stdout,).toBe(`monochromatic-ide ${VERSION}\nThe archive holds the verified program, its notices and a valid launcher entry.\n`,);
        expect((await callsOf({
          fixture,
          name: 'desktop-file-validate',
        },)).length,).toBe(1,);
        // One file of the list per member that is a file.
        expect(IDE_ARCHIVE_FILES.length,).toBe(7,);
      },
    },),
    it({
      name: 'refuses an archive that holds another file, after showing the difference',
      fn: async function extraFile() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await put({
          path: join(
            fixture.checkout,
            'package/ide/app/LICENSES/MIT.txt',
          ),
          text: 'mit\n',
        },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        const run = await runArchiveStep({
          fixture,
          step: 'check',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('::error::Unexpected archive contents.',);
        expect(run.stdout,).toContain('> ./LICENSES/MIT.txt',);
      },
    },),
    it({
      name: 'refuses a program that prints another version',
      fn: async function otherVersion() {
        await using fixture = await createStepFixture();
        await prepare({
          fixture,
          versionLine: 'monochromatic-ide 1.2.4',
        },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        const run = await runArchiveStep({
          fixture,
          step: 'check',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain("::error::The archived program printed 'monochromatic-ide 1.2.4', expected 'monochromatic-ide 1.2.3'.",);
      },
    },),
    ...[
      [
        'a program other than the verified one',
        'checkout',
      ] as const,
      [
        'notices other than the release carries',
        'notices',
      ] as const,
    ].map(function changedAfterPacking([title, what,],) {
      return it({
        name: `refuses ${title}`,
        fn: async function refuses() {
          await using fixture = await createStepFixture();
          await prepare({ fixture, },);
          await runArchiveStep({
            fixture,
            step: 'package',
          },);
          await put({
            path: what === 'checkout' ? join(
              fixture.checkout,
              PROGRAM,
            ) : join(
              fixture.runnerTemp,
              'ide-assets',
              `ide-${VERSION}-third-party-licenses.txt`,
            ),
            text: 'changed\n',
          },);
          const run = await runArchiveStep({
            fixture,
            step: 'check',
          },);
          expect(run.status,).toBe(1,);
          expect(run.stdout,).toContain('differ',);
        },
      },);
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
