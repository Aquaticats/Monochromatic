/**
 Exercises the two steps that decide whether a run's assets may become a release: `music-player-release-checksums.ts`, which
 compares the downloaded assets with the platform plan and writes `SHA256SUMS`, and
 `music-player-release-attached-files.ts`, which checks the release job's own download and refuses a real release that a
 subset was planned for.

 Both are run as the workflow runs them, as a program with the runner's environment, so what a test sees is what the run
 would do: an exit status, the log, and the files the step wrote. The platform plan arrives as the `detect` job publishes
 it, a name list between two commas.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import { join, } from 'node:path';

import {
  createReleaseStepFixture,
  type ReleaseStepRun,
  readFixtureFile,
} from './music-player-release-step-fixture.ts';

//region The two programs and their environment

/**
 The step that checks the assets and writes the checksums file.
 */
const CHECKSUMS_PROGRAM = join(import.meta.dirname, 'music-player-release-checksums.ts',);

/**
 The step that checks what the release job would attach.
 */
const ATTACHED_PROGRAM = join(import.meta.dirname, 'music-player-release-attached-files.ts',);

/**
 The version every release file name of these tests carries.
 */
const VERSION = '0.1.15';

/**
 The checksums file `checksums` writes beside the assets, which the release job's own download carries.
 */
const CHECKSUMS_RELEASE_FILE = 'SHA256SUMS';

/**
 The three files the Android job uploads and the plan promises for it.
 */
const ANDROID_FILES = [
  `music-player-${VERSION}-android-arm64-v8a.apk`,
  `music-player-${VERSION}-android-third-party-licenses.txt`,
  `music-player-${VERSION}-android-x86_64.apk`,
];

/**
 The two files a run of the Linux glibc platform promises: its archive and the desktop notices it embeds.
 */
const LINUX_FILES = [
  `music-player-${VERSION}-desktop-third-party-licenses.txt`,
  `music-player-${VERSION}-linux-x64.tar.gz`,
];

/**
 What the release job's assets folder holds: the Android files and the checksums file `checksums` wrote beside them.
 */
const DOWNLOADED = [...ANDROID_FILES, CHECKSUMS_RELEASE_FILE,];

/**
 The SHA-256 of one file's text, as the checksums file carries it.
 
 @param text - The file's contents
 
 @returns the digest in lowercase hexadecimal
 
 @example
 ```ts
 const digest = digestOf('apk bytes');
 ```
 */
function digestOf(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 Runs one of the two programs over a fixture holding the given assets.

 @param program - The step program to run
 @param platforms - The platform names its plan holds, each between two commas
 @param files - The names to write into the assets folder
 @param dryRun - Whether the run only proves the release
 @param assets - The assets folder's name, which the program reads from `ASSETS`

 @returns what the program left behind

 @example
 ```ts
 const run = await runStep({ program: CHECKSUMS_PROGRAM, platforms: ',android,', files: DOWNLOADED, },);
 ```
 */
async function runStep(
  {
    program,
    platforms,
    files,
    dryRun = true,
    assets = 'assets',
  }: {
    readonly program: string;
    readonly platforms: string;
    readonly files: readonly string[];
    readonly dryRun?: boolean;
    readonly assets?: string;
  },
): Promise<ReleaseStepRun> {
  await using fixture = await createReleaseStepFixture();
  await Promise.all(files.map(async function write(name: string,) {
    await fixture.writeFile({ path: join(assets, name,), text: `contents of ${name}`, },);
  },),);
  return await fixture.run({
    program,
    env: {
      VERSION,
      PLATFORMS: platforms,
      DRY_RUN: String(dryRun,),
      ASSETS: assets,
    },
  },);
}

//endregion The two programs and their environment

await describe({
  name: 'music-player release asset checks',
  children: [
    //region The checksums step

    describe({
      name: 'music-player-release-checksums',
      children: [
        it({
          name: 'writes one sorted checksum line per file the plan promised, and one digest per file',
          fn: async function writesChecksums() {
            await using fixture = await createReleaseStepFixture();
            await Promise.all(ANDROID_FILES.map(async function write(name: string,) {
              await fixture.writeFile({ path: join('assets', name,), text: `contents of ${name}`, },);
            },),);
            const run = await fixture.run({
              program: CHECKSUMS_PROGRAM,
              env: { VERSION, PLATFORMS: ',android,', },
            },);
            expect(run.status,).toBe(0,);
            const lines = (await readFixtureFile(join(fixture.work, 'checksums', 'SHA256SUMS',),))
              .split('\n',)
              .filter(function notEmpty(line: string,): boolean {
                return line !== '';
              },);
            expect(lines,).toEqual(ANDROID_FILES.map(function lineOf(name: string,): string {
              return `${digestOf(`contents of ${name}`,)}  ${name}`;
            },),);
            expect(run.stdout,).toContain('::notice title=Checked the asset set::3 release file(s) of 1 platform(s)',);
          },
        },),
        it({
          name: 'accepts the two files of one glibc platform, the desktop notices included',
          fn: async function acceptsDesktopSubset() {
            const run = await runStep({
              program: CHECKSUMS_PROGRAM,
              platforms: ',linux-x64,',
              files: LINUX_FILES,
            },);
            expect(run.status,).toBe(0,);
          },
        },),
        it({
          name: 'fails, naming it, when a file the plan promised is missing, so a job that failed cannot pass here',
          fn: async function failsOnMissing() {
            const run = await runStep({
              program: CHECKSUMS_PROGRAM,
              platforms: ',linux-x64,',
              files: [LINUX_FILES[1] ?? '',],
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The asset set is not the set this run\'s platform plan promised.',);
            expect(run.stderr,).toContain(`Missing: music-player-${VERSION}-desktop-third-party-licenses.txt. Unexpected: none.`,);
          },
        },),
        it({
          name: 'fails, naming it, when a file of a platform the plan did not select is there',
          fn: async function failsOnUnexpected() {
            const run = await runStep({
              program: CHECKSUMS_PROGRAM,
              platforms: ',android,',
              files: ANDROID_FILES,
            },);
            expect(run.status,).toBe(0,);
            const extra = await runStep({
              program: CHECKSUMS_PROGRAM,
              platforms: ',android,',
              files: [...ANDROID_FILES, `music-player-${VERSION}-linux-x64.tar.gz`,],
            },);
            expect(extra.status,).toBe(1,);
            expect(extra.stderr,)
              .toContain('Unexpected: music-player-0.1.15-linux-x64.tar.gz.',);
          },
        },),
        it({
          name: 'fails when the plan names a platform this workflow does not build',
          fn: async function failsOnUnknownPlatform() {
            const run = await runStep({ program: CHECKSUMS_PROGRAM, platforms: ',android,macos-x64,', files: ANDROID_FILES, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platform plan names "macos-x64", which this workflow does not build.',);
          },
        },),
        it({
          name: 'fails when the plan names no platform, because a run that built nothing proves nothing',
          fn: async function failsOnNoPlatform() {
            const run = await runStep({ program: CHECKSUMS_PROGRAM, platforms: ',,', files: [], },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platform plan names no platform, so this run has no release files to check.',);
          },
        },),
        it({
          name: 'fails, naming the folder, when the download step wrote nothing',
          fn: async function failsOnNoFolder() {
            const run = await runStep({
              program: CHECKSUMS_PROGRAM,
              platforms: ',android,',
              files: [],
              assets: 'artifacts',
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,)
              .toContain('::error::The assets folder artifacts could not be read',);
          },
        },),
      ],
    },),

    //endregion The checksums step

    //region The release job's own check

    describe({
      name: 'music-player-release-attached-files',
      children: [
        it({
          name: 'accepts a dry run of a subset whose files, checksums file included, are the plan\'s own',
          fn: async function acceptsDryRunSubset() {
            const run = await runStep({ program: ATTACHED_PROGRAM, platforms: ',android,', files: DOWNLOADED, },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,)
              .toContain(`::notice title=Release files::4 file(s) of 1 platform(s): ${DOWNLOADED.toSorted().join(', ')}`,);
          },
        },),
        it({
          name: 'refuses a real release planned for a subset, because a release cannot take a platform afterwards',
          fn: async function refusesRealSubset() {
            const run = await runStep({
              program: ATTACHED_PROGRAM,
              platforms: ',android,',
              files: DOWNLOADED,
              dryRun: false,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,)
              .toContain('::error::A real release carries every platform, and this run built 1 of 10: android.',);
          },
        },),
        it({
          name: 'fails when the checksums file is not beside the assets, so a release always carries it',
          fn: async function failsWithoutChecksums() {
            const run = await runStep({
              program: ATTACHED_PROGRAM,
              platforms: ',android,',
              files: ANDROID_FILES,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(`Missing: ${CHECKSUMS_RELEASE_FILE}.`,);
          },
        },),
        it({
          name: 'fails when a file of a platform the plan did not build is beside the assets',
          fn: async function failsOnForeignFile() {
            const run = await runStep({
              program: ATTACHED_PROGRAM,
              platforms: ',android,',
              files: [...DOWNLOADED, `music-player-${VERSION}-macos-arm64.dmg`,],
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('Unexpected: music-player-0.1.15-macos-arm64.dmg.',);
          },
        },),
        it({
          name: 'fails when the plan names a platform this workflow does not build',
          fn: async function failsOnUnknownPlatform() {
            const run = await runStep({ program: ATTACHED_PROGRAM, platforms: ',android-x64,', files: DOWNLOADED, },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platform plan names "android-x64", which this workflow does not build.',);
          },
        },),
        it({
          name: 'fails when the plan names no platform, because that release would carry no file',
          fn: async function failsOnNoPlatform() {
            const run = await runStep({ program: ATTACHED_PROGRAM, platforms: '', files: [], },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('::error::The platform plan names no platform, so this release would carry no file of any platform.',);
          },
        },),
      ],
    },),

    //endregion The release job's own check
  ],
},);
