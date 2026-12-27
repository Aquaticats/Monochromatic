/**
 Exercises the step that tests every package the desktop player is built from: the list comes from the app's Cargo
 metadata for the target, one failing package does not stop the others, a package without a test is a failure, and the
 app's target directory is shared.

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
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appPathPackagesOf,
  ownArtifactPatternsOf,
} from '../dist/final/node/testing-music-player-release.mjs';
import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The two step programs that run the package tests.
 */
const PROGRAMS = {
  windows: join(import.meta.dirname, 'music-player-windows-tests-action.ts',),
  macos: join(import.meta.dirname, 'music-player-desktop-action.ts',),
} as const;

/**
 The target triple of the Windows run in these tests.
 */
const WINDOWS_TARGET = 'x86_64-pc-windows-msvc';

/**
 The target triple of the macOS run in these tests.
 */
const MACOS_TARGET = 'aarch64-apple-darwin';

/**
 A stand-in cargo that answers metadata from an environment variable, records every call, and exits each nextest run
 with the status its package folder names.
 */
const STAND_IN_CARGO = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(
  path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'cargo.jsonl'),
  JSON.stringify({
    args,
    cwd: process.cwd(),
    targetDir: process.env.CARGO_TARGET_DIR ?? '',
  }) + '\\n',
);
if (args[0] === 'metadata') {
  process.stdout.write(process.env.FAKE_CARGO_METADATA ?? '{}');
  process.exit(Number(process.env.FAKE_CARGO_METADATA_EXIT ?? 0));
}
if (args[0] === 'nextest') {
  const statuses = JSON.parse(process.env.FAKE_NEXTEST_STATUSES ?? '{}');
  const folder = path.basename(path.dirname(process.cwd()));
  const status = Number(statuses[folder] ?? 0);
  process.stdout.write('fake nextest in ' + folder + '\\n');
  process.exit(status);
}
process.stderr.write('stand-in cargo: no answer for ' + args[0] + '\\n');
process.exit(1);
`;

/**
 Reads the records the stand-in cargo kept.

 @param fixture - The disposable runner

 @returns One object per cargo call
 */
async function cargoRecordsOf(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
): Promise<readonly {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly targetDir: string;
}[]> {
  /**
   The record file's text.
   */
  const text = await readFile(
    join(fixture.records, 'cargo.jsonl',),
    'utf8',
  );
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as {
        readonly args: readonly string[];
        readonly cwd: string;
        readonly targetDir: string;
      };
    },);
}

/**
 Builds a Cargo metadata document whose app reaches four repository packages and one registry package, for the fixture
 checkout.

 @param checkout - The disposable checkout

 @returns The metadata text
 */
function metadataTextOf(checkout: string,): string {
  /**
   The forward-slashed checkout root Cargo prints on the runner.
   */
  const root = checkout.replaceAll('\\', '/',);
  /**
   The app's manifest path.
   */
  const appManifest = `${root}/package/music-player/desktop-app/Cargo.toml`;
  return JSON.stringify({
    packages: [
      {
        id: 'path+app',
        name: 'music-player',
        manifest_path: appManifest,
        targets: [{ name: 'music_player', }, { name: 'music-player', },],
      },
      {
        id: 'path+desktop-notification',
        name: 'monochromatic-desktop-notification',
        manifest_path: `${root}/package/desktop-notification/core-rust/Cargo.toml`,
        targets: [{ name: 'monochromatic_desktop_notification', },],
      },
      {
        id: 'path+media-controls',
        name: 'monochromatic-media-controls',
        manifest_path: `${root}/package/media-controls/core-rust/Cargo.toml`,
        targets: [{ name: 'monochromatic_media_controls', },],
      },
      {
        id: 'path+no-tests',
        name: 'monochromatic-no-tests',
        manifest_path: `${root}/package/no-tests/core-rust/Cargo.toml`,
        targets: [{ name: 'monochromatic_no_tests', },],
      },
      {
        id: 'path+opened-files',
        name: 'monochromatic-opened-files',
        manifest_path: `${root}/package/opened-files/core-rust/Cargo.toml`,
        targets: [{ name: 'monochromatic_opened_files', },],
      },
      {
        id: 'registry+serde',
        name: 'serde',
        manifest_path: '/home/runner/.cargo/registry/src/serde/Cargo.toml',
        targets: [{ name: 'serde', },],
      },
    ],
    resolve: {
      root: 'path+app',
      nodes: [
        {
          id: 'path+app',
          deps: [
            { pkg: 'path+desktop-notification', },
            { pkg: 'path+media-controls', },
            { pkg: 'path+no-tests', },
            { pkg: 'path+opened-files', },
            { pkg: 'registry+serde', },
          ],
        },
        { id: 'path+desktop-notification', deps: [], },
        { id: 'path+media-controls', deps: [], },
        { id: 'path+no-tests', deps: [], },
        { id: 'path+opened-files', deps: [], },
        { id: 'registry+serde', deps: [], },
      ],
    },
  },);
}

/**
 Runs one program's `test-app-packages` subcommand.

 @param options - The fixture, program, metadata and nextest statuses

 @returns What the step left
 */
async function runPackagesStep({
  fixture,
  program,
  metadata,
  statuses,
  target,
}: {
  readonly fixture: Awaited<ReturnType<typeof createStepFixture>>;
  readonly program: string;
  readonly metadata: string;
  readonly statuses: Readonly<Record<string, number>>;
  readonly target: string;
}): Promise<StepRun> {
  await Promise.all([
    'package/desktop-notification/core-rust',
    'package/media-controls/core-rust',
    'package/no-tests/core-rust',
    'package/opened-files/core-rust',
  ].map(async function makeFolder(folder: string,) {
    await mkdir(
      join(fixture.checkout, folder,),
      { recursive: true, },
    );
  },),);
  await fixture.writeProgram({
    name: 'cargo',
    source: STAND_IN_CARGO,
  },);
  return await fixture.run({
    command: [process.execPath, program, 'test-app-packages',],
    env: {
      TARGET: target,
      FAKE_CARGO_METADATA: metadata,
      FAKE_NEXTEST_STATUSES: JSON.stringify(statuses,),
    },
  },);
}

await describe({
  name: 'the packages the desktop app is built from',
  children: [
    it({
      name: 'lists every repository package the app reaches from its metadata for the target, development dependencies included, without the app or registry packages',
      fn: async function packagesFromMetadata() {
        /**
         The fixture checkout root.
         */
        const root = '/checkout';
        /**
         The metadata document.
         */
        const metadata = JSON.parse(metadataTextOf(root,),) as unknown;
        const packages = appPathPackagesOf({
          metadata,
          repoRoot: root,
        },);
        expect(packages.map(function nameOf(packageEntry,) {
          return packageEntry.name;
        },),).toStrictEqual([
          'monochromatic-desktop-notification',
          'monochromatic-media-controls',
          'monochromatic-no-tests',
          'monochromatic-opened-files',
        ],);
        expect(packages.map(function folderOf(packageEntry,) {
          return packageEntry.folder;
        },),).toStrictEqual([
          'package/desktop-notification/core-rust',
          'package/media-controls/core-rust',
          'package/no-tests/core-rust',
          'package/opened-files/core-rust',
        ],);
      },
    }),
    it({
      name: 'also reads Windows backslash manifest paths and leaves out packages outside the repository',
      fn: async function windowsManifestPaths() {
        /**
         The fixture checkout root with backslashes as Cargo prints it on Windows.
         */
        const root = String.raw`D:\a\owner\repository`;
        /**
         The metadata document with backslash manifest paths.
         */
        const metadata = {
          packages: [
            {
              id: 'app',
              name: 'music-player',
              manifest_path: `${root}\\package\\music-player\\desktop-app\\Cargo.toml`,
              targets: [{ name: 'music_player', },],
            },
            {
              id: 'dep',
              name: 'monochromatic-opened-files',
              manifest_path: `${root}\\package\\opened-files\\core-rust\\Cargo.toml`,
              targets: [{ name: 'monochromatic_opened_files', },],
            },
            {
              id: 'outside',
              name: 'outside',
              manifest_path: String.raw`C:\other\outside\Cargo.toml`,
              targets: [],
            },
          ],
          resolve: {
            root: 'app',
            nodes: [
              {
                id: 'app',
                deps: [{ pkg: 'dep', }, { pkg: 'outside', },],
              },
              { id: 'dep', deps: [], },
              { id: 'outside', deps: [], },
            ],
          },
        };
        expect(appPathPackagesOf({
          metadata,
          repoRoot: root,
        },).map(function nameOf(packageEntry,) {
          return packageEntry.name;
        },),).toStrictEqual(['monochromatic-opened-files',],);
        for (const pattern of [
          'monochromatic_opened_files-*',
          'libmonochromatic_opened_files-*',
          'music_player-*',
          'libmusic_player-*',
          'music-player.*',
        ]) expect(ownArtifactPatternsOf({
          metadata,
          repoRoot: root,
        },),).toContain(pattern,);
        expect(ownArtifactPatternsOf({
          metadata,
          repoRoot: root,
        },),).not.toContain('outside-*',);
      },
    }),
    it({
      name: 'runs every package on Windows even when one fails and another has no test, names every failed package at the end, and reuses the app target directory',
      fn: async function windowsPackages() {
        await using fixture = await createStepFixture();
        const metadata = metadataTextOf(fixture.checkout,);
        const run = await runPackagesStep({
          fixture,
          program: PROGRAMS.windows,
          metadata,
          statuses: {
            'desktop-notification': 0,
            'media-controls': 101,
            'no-tests': 4,
            'opened-files': 100,
          },
          target: WINDOWS_TARGET,
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('monochromatic-media-controls',);
        expect(run.stdout,).toContain('monochromatic-opened-files',);
        expect(run.stderr,).toContain('::error::monochromatic-media-controls (package/media-controls/core-rust) failed: cargo nextest ended with status 101',);
        expect(run.stderr,).toContain('::error::monochromatic-opened-files (package/opened-files/core-rust) failed: cargo nextest ended with status 100',);
        expect(run.stderr,).toContain('::error::monochromatic-no-tests (package/no-tests/core-rust) has no test for x86_64-pc-windows-msvc, so nothing says whether it works there: write one',);
        expect(run.stderr,).toContain('package test suites failed: monochromatic-media-controls (package/media-controls/core-rust), monochromatic-no-tests (package/no-tests/core-rust), monochromatic-opened-files (package/opened-files/core-rust)',);
        const records = await cargoRecordsOf(fixture,);
        expect(records[0]?.args,).toStrictEqual([
          'metadata',
          '--format-version',
          '1',
          '--locked',
          '--filter-platform',
          WINDOWS_TARGET,
          '--manifest-path',
          'package/music-player/desktop-app/Cargo.toml',
        ],);
        const nextest = records.slice(1,);
        expect(nextest.map(function folderOf(record,) {
          return record.cwd.slice(fixture.checkout.length + 1,);
        },),).toStrictEqual([
          'package/desktop-notification/core-rust',
          'package/media-controls/core-rust',
          'package/no-tests/core-rust',
          'package/opened-files/core-rust',
        ],);
        const appTarget = join(fixture.checkout, 'package/music-player/desktop-app/target',).replaceAll('\\', '/',);
        for (const record of nextest) {
          expect(record.args,).toStrictEqual([
            'nextest',
            'run',
            '--locked',
            '--no-fail-fast',
            '--no-tests=fail',
            '--target',
            WINDOWS_TARGET,
          ],);
          expect(record.args,).not.toContain('--run-ignored',);
          expect(record.targetDir,).toBe(appTarget,);
        }
      },
    }),
    it({
      name: 'fails on macOS when the only thing wrong is a package without a test for the system',
      fn: async function macosPackageWithoutTests() {
        await using fixture = await createStepFixture();
        const run = await runPackagesStep({
          fixture,
          program: PROGRAMS.macos,
          metadata: metadataTextOf(fixture.checkout,),
          statuses: {
            'desktop-notification': 0,
            'media-controls': 0,
            'no-tests': 4,
            'opened-files': 0,
          },
          target: MACOS_TARGET,
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('::error::monochromatic-no-tests (package/no-tests/core-rust) has no test for aarch64-apple-darwin, so nothing says whether it works there: write one',);
      },
    }),
    it({
      name: 'passes on macOS when every package passes',
      fn: async function macosPackages() {
        await using fixture = await createStepFixture();
        const run = await runPackagesStep({
          fixture,
          program: PROGRAMS.macos,
          metadata: metadataTextOf(fixture.checkout,),
          statuses: {
            'desktop-notification': 0,
            'media-controls': 0,
            'no-tests': 0,
            'opened-files': 0,
          },
          target: MACOS_TARGET,
        },);
        expect(run.status,).toBe(0,);
        const records = await cargoRecordsOf(fixture,);
        expect(records.length,).toBe(5,);
        expect(records.slice(1,)
          .every(function usesTarget(record,) {
            return record.args.includes('--target',)
              && record.args.includes(MACOS_TARGET,)
              && (record.targetDir === join(fixture.checkout, 'package/music-player/desktop-app/target',).replaceAll('\\', '/',));
          },),).toBe(true,);
      },
    }),
  ],
},);
