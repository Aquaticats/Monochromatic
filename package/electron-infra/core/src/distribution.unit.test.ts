/**
 Unit tests for reusable Electron distribution helpers.
 
 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DISTRIBUTION_TARGETS,
  distributeElectronApp,
  parseElectronDistributionArgs,
  selectDistributionTargets,
  targetKey,
} from '../dist/final/node/index.mjs';

/**
 Argument token that no distribution option recognises.
 */
const unknownDistributionArgument = '--no-such-option';

/**
 Target key absent from the distribution matrix.
 */
const unknownTargetKey = 'linux-arm';

/**
 Target key of an Intel Mac, which this repository does not support (`doc/decision/no-intel-mac.md`).
 */
const intelMacTargetKey = 'darwin-x64';

/**
 Product name Electron Packager rejects before downloading Electron.
 
 The rejection text is the installed packager's own:
 `package/electron-infra/core/node_modules/@electron/packager/dist/packager.js:236`.
 */
const packagerRejectedProductName = 'electron';

/**
 Expected default target keys.
 */
const expectedTargetKeys = [
  'linux-x64',
  'linux-arm64',
  'win32-x64',
  'win32-arm64',
  'darwin-arm64',
];

/**
 Disposable temp package fixture.
 */
type TempPackage = {
  /** Package root path. */
  readonly packageRoot: string;
  /** Removes package root recursively. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a minimal package fixture for dry-run distribution.
 
 @param productName - Product name stored in the fixture package manifest.
 
 @returns Disposable package fixture.
 
 @example
 ```ts
 await using fixture = await makeTempPackage({ productName: 'Fixture Electron App' });
 ```
 */
async function makeTempPackage(
  { productName = 'Fixture Electron App', }: { readonly productName?: string; } = {},
): Promise<TempPackage> {
  /**
   Temporary package root.
   */
  const packageRoot = await mkdtemp(join(
    scratchRoot(),
    'electron-infra-distribution-',
  ),);

  await writeFile(
    join(
      packageRoot,
      'package.json',
    ),
    `${JSON.stringify({
      name: 'fixture-electron-app',
      productName,
      version: '1.2.3',
    },)}\n`,
    'utf8',
  );

  return {
    packageRoot,
    [Symbol.asyncDispose]: async function cleanup(): Promise<void> {
      await rm(
        packageRoot,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: targetKey.name,
      children: [
        it({
          name: 'formats stable distribution target key',
          fn: async () => {
            expect(targetKey({ target: { platform: 'linux', arch: 'x64', }, },),)
              .toBe('linux-x64',);
          },
        },),
      ],
    },),
    describe({
      name: 'DISTRIBUTION_TARGETS',
      children: [
        it({
          name: 'contains Linux and Windows on x64 and arm64, and macOS on arm64 alone',
          fn: async () => {
            expect(DISTRIBUTION_TARGETS.map(function toKey(target,) {
              return targetKey({ target, },);
            },),).toEqual(expectedTargetKeys,);
          },
        },),
      ],
    },),
    describe({
      name: parseElectronDistributionArgs.name,
      children: [
        it({
          name: 'parses dry-run and repeated target filters',
          fn: async () => {
            expect(parseElectronDistributionArgs({
              argv: [
                '--dry-run',
                '--target',
                'linux-x64',
                '--target',
                'darwin-arm64',
              ],
            },),).toEqual({
              dryRun: true,
              selectedTargetKeys: [
                'linux-x64',
                'darwin-arm64',
              ],
            },);
          },
        },),
        it({
          name: 'throws when target option has no value',
          fn: async () => {
            expect(function parseInvalidArgs(): void {
              parseElectronDistributionArgs({ argv: ['--target',], },);
            },).toThrow('--target requires a target key.',);
          },
        },),
        it({
          name: 'throws naming the token of an unrecognised argument',
          fn: async () => {
            expect(function parseUnknownOption(): void {
              parseElectronDistributionArgs({ argv: [unknownDistributionArgument,], },);
            },).toThrow(`Unknown distribution argument: ${unknownDistributionArgument}`,);
          },
        },),
      ],
    },),
    describe({
      name: selectDistributionTargets.name,
      children: [
        it({
          name: 'filters selected targets by key',
          fn: async () => {
            expect(selectDistributionTargets({ selectedTargetKeys: ['linux-arm64',], },),)
              .toEqual([{ platform: 'linux', arch: 'arm64', },],);
          },
        },),
        it({
          name: 'throws naming the key of an unknown target',
          fn: async () => {
            expect(function selectUnknownTarget(): void {
              selectDistributionTargets({ selectedTargetKeys: [unknownTargetKey,], },);
            },).toThrow(`Unknown distribution target(s): ${unknownTargetKey}`,);
          },
        },),
        it({
          name: 'refuses an Intel Mac target',
          fn: async () => {
            expect(function selectIntelMacTarget(): void {
              selectDistributionTargets({ selectedTargetKeys: [intelMacTargetKey,], },);
            },).toThrow(`Unknown distribution target(s): ${intelMacTargetKey}`,);
          },
        },),
      ],
    },),
    describe({
      name: distributeElectronApp.name,
      children: [
        it({
          name: 'keeps previously built bundles when writing a dry-run manifest',
          fn: async () => {
            await using fixture = await makeTempPackage();
            /**
             Distribution directory that already holds a built bundle.
             */
            const distributionDir = join(
              fixture.packageRoot,
              'dist',
              'distribution',
            );
            await mkdir(
              distributionDir,
              { recursive: true, },
            );
            /**
             Bundle that a dry run must leave in place.
             */
            const keptBundlePath = join(
              distributionDir,
              'kept-bundle.bin',
            );
            await writeFile(
              keptBundlePath,
              'built bundle',
              'utf8',
            );

            await distributeElectronApp({
              appBundleId: 'dev.example.fixture',
              appCategoryType: 'public.app-category.developer-tools',
              appCopyright: 'Copyright Fixture',
              dryRun: true,
              electronVersion: '42.0.0',
              executableName: 'fixture-electron-app',
              packageRoot: fixture.packageRoot,
              selectedTargetKeys: ['linux-x64',],
            },);

            expect(await readFile(
              keptBundlePath,
              'utf8',
            ),).toBe('built bundle',);
          },
        },),
        it({
          name: 'leaves no manifest when packaging a target fails',
          fn: async () => {
            await using fixture = await makeTempPackage({ productName: packagerRejectedProductName, },);
            /**
             Error thrown by the failed distribution run.
             */
            let caught: unknown;
            try {
              await distributeElectronApp({
                appBundleId: 'dev.example.fixture',
                appCategoryType: 'public.app-category.developer-tools',
                appCopyright: 'Copyright Fixture',
                dryRun: false,
                electronVersion: '42.0.0',
                executableName: 'fixture-electron-app',
                packageRoot: fixture.packageRoot,
                selectedTargetKeys: ['linux-x64',],
              },);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain(
              `Application names cannot be set to "${packagerRejectedProductName}"`,
            );
            /**
             Whether the manifest path exists after the failed run.
             */
            let manifestPresent = false;
            try {
              await readFile(
                join(
                  fixture.packageRoot,
                  'dist',
                  'distribution',
                  'manifest.json',
                ),
                'utf8',
              );
              manifestPresent = true;
            }
            catch (error: unknown) {
              /**
               Whether reading the manifest reports the absent file.
               */
              const isMissingManifest = Error.isError(error,)
                && ('code' in error)
                && (error.code === 'ENOENT');
              if (!isMissingManifest)
                throw error;
            }
            expect(manifestPresent,).toBe(false,);
          },
        },),
        it({
          name: 'writes dry-run manifest without invoking packager',
          fn: async () => {
            await using fixture = await makeTempPackage();
            await distributeElectronApp({
              appBundleId: 'dev.example.fixture',
              appCategoryType: 'public.app-category.developer-tools',
              appCopyright: 'Copyright Fixture',
              dryRun: true,
              electronVersion: '42.0.0',
              executableName: 'fixture-electron-app',
              packageRoot: fixture.packageRoot,
              selectedTargetKeys: ['linux-x64',],
            },);

            /**
             Written manifest text.
             */
            const manifestText = await readFile(
              join(
                fixture.packageRoot,
                'dist',
                'distribution',
                'manifest.json',
              ),
              'utf8',
            );

            expect(JSON.parse(manifestText,),).toEqual({
              appBundleId: 'dev.example.fixture',
              electronVersion: '42.0.0',
              targets: [
                {
                  platform: 'linux',
                  arch: 'x64',
                  key: 'linux-x64',
                },
              ],
            },);
          },
        },),
      ],
    },),
  ],
},);
