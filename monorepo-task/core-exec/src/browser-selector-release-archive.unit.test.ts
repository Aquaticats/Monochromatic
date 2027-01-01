/**
 Exercises `browser-selector-release-archive.ts`: the package step stages the three Browser Selector programs and writes
 their archive with the real `cp`, `find`, `chmod`, `tar` and `gzip`, and the check step unpacks that archive and refuses
 each way it can differ.

 The released programs, `git` and `desktop-file-validate` are stand-ins; a program prints the version line it is told
 and ends with failure when asked for `--licenses`, which Browser Selector does not have.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  BROWSER_SELECTOR_RELEASE_PRODUCT,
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
 The notices the release carries.
 */
const NOTICES = `Browser Selector ${VERSION} carries these 1 license and notice texts, each in full below.\n`;

/**
 The archive's top folder.
 */
const STAGE = `browser-selector-${VERSION}-linux-x64`;

/**
 The Browser Selector package folder.
 */
const APP = 'package/browser-selector/desktop-app';

/**
 The folder the build leaves the programs in, as the workflow's `PROGRAM_DIR` names it.
 */
const PROGRAM_DIR = `${APP}/target/release`;

/**
 The three programs the archive carries, in product order.
 */
const PROGRAMS = [
  'monochromatic-browser-selector',
  'monochromatic-browser-selector-server',
  'monochromatic-browser-selector-file-pages-holder',
] as const;

/**
 The test-only program beside the three released programs, which must not be packed.
 */
const MEMORY_PROBE = 'monochromatic-browser-selector-server-memory-probe';

/**
 The desktop entry's file name.
 */
const DESKTOP = 'monochromatic.browser-selector.desktop';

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
 Writes the stand-in programs the build would have left.

 @param fixture - The disposable runner

 @param versionLines - What each named program prints for `--version` instead of its own version line

 @example
 ```ts
 await putPrograms({ fixture, },);
 ```
 */
async function putPrograms(
  {
    fixture,
    versionLines = {},
  }: {
    readonly fixture: StepFixture;
    readonly versionLines?: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await Promise.all([...PROGRAMS, MEMORY_PROBE,].map(async function write(name: string,): Promise<void> {
    /**
     The line this stand-in prints for `--version`.
     */
    const line = versionLines[name] ?? `${name} ${VERSION}`;
    /**
     Path of the stand-in.
     */
    const path = join(
      fixture.checkout,
      PROGRAM_DIR,
      name,
    );
    await put({
      path,
      text: `#!${process.execPath}
if (process.argv[2] === '--licenses') process.exit(7);
process.stdout.write(${JSON.stringify(`${line}\n`,)});
`,
    },);
    await chmod(
      path,
      0o755,
    );
  },),);
}

/**
 Writes the checkout files, the notices and the stand-ins the two steps read.

 @param fixture - The disposable runner

 @param versionLines - What each named program prints for `--version` instead of its own version line

 @example
 ```ts
 await prepare({ fixture, },);
 ```
 */
async function prepare(
  {
    fixture,
    versionLines = {},
  }: {
    readonly fixture: StepFixture;
    readonly versionLines?: Readonly<Record<string, string>>;
  },
): Promise<void> {
  await putPrograms({
    fixture,
    versionLines,
  },);
  await Promise.all([
    [
      `${APP}/README.md`,
      '# Browser Selector\n',
    ] as const,
    [
      `${APP}/LICENSES/GPL-3.0-or-later.txt`,
      'gpl\n',
    ] as const,
    [
      `${APP}/LICENSES/LGPL-3.0-or-later.txt`,
      'lgpl\n',
    ] as const,
    [
      `${APP}/share/applications/${DESKTOP}`,
      `[Desktop Entry]\nType=Application\nName=Browser Selector\nExec=monochromatic-browser-selector %u\n`,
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
      'browser-selector-assets',
      `browser-selector-${VERSION}-third-party-licenses.txt`,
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
    program: 'browser-selector-release-archive.ts',
    args: [step,],
    env: {
      VERSION,
      ARCH: 'x64',
      MACHINE: 'x86_64',
      PROGRAM_DIR,
    },
  },);
}

/**
 Extracts the packed archive, changes its top folder and packs it again.

 @param fixture - The disposable runner

 @param change - What to change in the unpacked top folder

 @example
 ```ts
 await remakeArchive({ fixture, change: async root => { await rm(join(root, 'README.md',),); }, });
 ```
 */
async function remakeArchive(
  {
    fixture,
    change,
  }: {
    readonly fixture: StepFixture;
    readonly change: (root: string,) => Promise<void>;
  },
): Promise<void> {
  /**
   Where the archive is unpacked for the change.
   */
  const work = await mkdtemp(join(
    fixture.runnerTemp,
    'repack-',
  ),);
  /**
   The archive the package step wrote.
   */
  const archive = join(
    fixture.runnerTemp,
    'browser-selector-assets',
    `${STAGE}.tar.gz`,
  );
  /**
   Extraction of the archive.
   */
  const extracted = await fixture.run({
    command: [
      'tar',
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      work,
    ],
    env: {},
  },);
  if (extracted.status !== 0) throw new Error(extracted.stderr,);
  /**
   The unpacked top folder.
   */
  const root = join(
    work,
    STAGE,
  );
  await change(root,);
  /**
   Repacking of the changed folder.
   */
  const packed = await fixture.run({
    command: [
      'tar',
      '--create',
      '--gzip',
      '--file',
      archive,
      '--directory',
      work,
      STAGE,
    ],
    env: {},
  },);
  if (packed.status !== 0) throw new Error(packed.stderr,);
}

await describe({
  name: 'browser-selector-release-archive',
  children: [
    it({
      name: 'packs the three programs, README, licenses, desktop entry, notices and install notes with fixed metadata',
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
              'browser-selector-assets',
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
          `drwxr-xr-x 0/0 ${STAGE}/LICENSES/`,
          `-rw-r--r-- 0/0 ${STAGE}/LICENSES/GPL-3.0-or-later.txt`,
          `-rw-r--r-- 0/0 ${STAGE}/LICENSES/LGPL-3.0-or-later.txt`,
          `-rw-r--r-- 0/0 ${STAGE}/README.md`,
          `-rw-r--r-- 0/0 ${STAGE}/THIRD-PARTY-LICENSES.txt`,
          `-rwxr-xr-x 0/0 ${STAGE}/monochromatic-browser-selector`,
          `-rwxr-xr-x 0/0 ${STAGE}/monochromatic-browser-selector-file-pages-holder`,
          `-rwxr-xr-x 0/0 ${STAGE}/monochromatic-browser-selector-server`,
          `-rw-r--r-- 0/0 ${STAGE}/monochromatic.browser-selector.desktop`,
        ],);
        const notes = await readFile(
          join(
            fixture.runnerTemp,
            'browser-selector-stage',
            STAGE,
            'INSTALL.txt',
          ),
          'utf8',
        );
        expect(notes,).toContain('Browser Selector for Linux x86_64 (pre-release, built by CI)\n',);
        expect(notes,).toContain('glibc 2.39 or newer',);
        expect(notes,).toContain('update-desktop-database',);
        expect(notes,).toContain('gio mime x-scheme-handler/http monochromatic.browser-selector.desktop',);
        expect(notes,).toContain('"$HOME/.local/bin"',);
        expect(notes,).not.toContain('@MACHINE@',);
        expect(BROWSER_SELECTOR_RELEASE_PRODUCT.archiveFiles.length,).toBe(9,);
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
        expect(run.stdout,).toBe(`${PROGRAMS.map(function line(name: string,): string {
          return `${name} ${VERSION}\n`;
        },).join('',)}The archive holds the verified programs, its notices and a valid launcher entry.\n`,);
        expect((await callsOf({
          fixture,
          name: 'desktop-file-validate',
        },)).length,).toBe(1,);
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
            APP,
            'LICENSES/MIT.txt',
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
      name: 'refuses an archive that lacks a file, after showing the difference',
      fn: async function missingFile() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        await remakeArchive({
          fixture,
          change: async function removeReadme(root: string,) {
            await rm(join(
              root,
              'README.md',
            ),);
          },
        },);
        const run = await runArchiveStep({
          fixture,
          step: 'check',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('::error::Unexpected archive contents.',);
        expect(run.stdout,).toContain('< ./README.md',);
      },
    },),
    it({
      name: 'refuses a program that is not executable, naming it',
      fn: async function notExecutable() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        await remakeArchive({
          fixture,
          change: async function removeExecutableBit(root: string,) {
            await chmod(
              join(
                root,
                PROGRAMS[0],
              ),
              0o644,
            );
          },
        },);
        const run = await runArchiveStep({
          fixture,
          step: 'check',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(`::error::The archived program ${PROGRAMS[0]} is not executable.`,);
      },
    },),
    ...PROGRAMS.map(function wrongVersionCase(name: string,) {
      return it({
        name: `refuses ${name} printing another version`,
        fn: async function wrongVersion() {
          await using fixture = await createStepFixture();
          await prepare({
            fixture,
            versionLines: { [name]: `${name} 1.2.4`, },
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
          expect(run.stdout,).toContain(`::error::The archived program printed '${name} 1.2.4', expected '${name} ${VERSION}'.`,);
        },
      },);
    },),
    it({
      name: 'refuses a desktop entry that does not pass desktop-file-validate, naming it',
      fn: async function invalidDesktop() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await runArchiveStep({
          fixture,
          step: 'package',
        },);
        await writeRecorder({
          fixture,
          name: 'desktop-file-validate',
          body: `process.stderr.write(String(args[0]) + ': error: invalid desktop entry\\n');\nprocess.exit(1);`,
        },);
        const run = await runArchiveStep({
          fixture,
          step: 'check',
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(DESKTOP,);
      },
    },),
    ...[
      '../../outside',
      '/etc/passwd',
    ].map(function linkOutsideCase(target: string,) {
      return it({
        name: `refuses a link pointing outside the archive to ${target}`,
        fn: async function linkOutside() {
          await using fixture = await createStepFixture();
          await prepare({ fixture, },);
          await symlink(
            target,
            join(
              fixture.checkout,
              APP,
              'LICENSES',
              'outside-link',
            ),
          );
          await runArchiveStep({
            fixture,
            step: 'package',
          },);
          const run = await runArchiveStep({
            fixture,
            step: 'check',
          },);
          expect(run.status,).toBe(1,);
          expect(run.stdout,).toContain(`::error::The link LICENSES/outside-link points outside the archive: ${target}`,);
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
        expect(run.stderr,).toContain("browser-selector-release-archive.ts takes one of the subcommands package, check, not 'publish'",);
      },
    },),
  ],
},);
