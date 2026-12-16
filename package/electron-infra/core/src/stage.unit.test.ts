/**
 Unit tests for reusable Electron app staging helpers.
 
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

import { stageElectronApp, } from '../dist/final/node/index.mjs';

/**
 Disposable staging fixture.
 */
type StageFixture = {
  /** Package root path. */
  readonly packageRoot: string;
  /** Removes package root recursively. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Name of the license file the fixture writes when it includes license texts.
 */
const fixtureLicenseFileName = 'LGPL-3.0-or-later.txt';

/**
 Text of the license file the fixture writes.
 */
const fixtureLicenseText = 'license text\n';

/**
 Creates a minimal Electron package source tree.
 
 @param withLicenseText - Whether the fixture also holds a LICENSES directory.
 
 @returns Disposable staging fixture.
 
 @example
 ```ts
 await using fixture = await makeStageFixture({ withLicenseText: true });
 ```
 */
async function makeStageFixture(
  { withLicenseText = false, }: { readonly withLicenseText?: boolean; } = {},
): Promise<StageFixture> {
  /**
   Temporary package root.
   */
  const packageRoot = await mkdtemp(join(
    scratchRoot(),
    'electron-infra-stage-',
  ),);

  await mkdir(
    join(
      packageRoot,
      'src',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      packageRoot,
      'package.json',
    ),
    `${JSON.stringify({
      name: 'fixture-electron-app',
      productName: 'Fixture Electron App',
      version: '1.2.3',
      description: 'Fixture description',
      license: 'LGPL-3.0-or-later',
    },)}\n`,
    'utf8',
  );
  await writeFile(
    join(
      packageRoot,
      'src',
      'index.html',
    ),
    '<!doctype html>\n',
    'utf8',
  );

  if (withLicenseText) {
    await mkdir(
      join(
        packageRoot,
        'LICENSES',
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        packageRoot,
        'LICENSES',
        fixtureLicenseFileName,
      ),
      fixtureLicenseText,
      'utf8',
    );
  }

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
  name: stageElectronApp.name,
  children: [
    it({
      name: 'copies static assets and writes runtime package manifest',
      fn: async () => {
        await using fixture = await makeStageFixture();

        await stageElectronApp({
          packageRoot: fixture.packageRoot,
          staticAssets: ['index.html',],
        },);

        expect(await readFile(
          join(
            fixture.packageRoot,
            'dist',
            'app',
            'index.html',
          ),
          'utf8',
        ),).toBe('<!doctype html>\n',);

        expect(
          JSON.parse(await readFile(
            join(
              fixture.packageRoot,
              'dist',
              'app',
              'package.json',
            ),
            'utf8',
          ),),
        ).toEqual({
          name: 'fixture-electron-app',
          productName: 'Fixture Electron App',
          version: '1.2.3',
          description: 'Fixture description',
          license: 'LGPL-3.0-or-later',
          main: 'main.mjs',
          type: 'module',
        },);
      },
    },),
    it({
      name: 'copies license texts from the package LICENSES directory into the staged app',
      fn: async () => {
        await using fixture = await makeStageFixture({ withLicenseText: true, },);

        await stageElectronApp({
          packageRoot: fixture.packageRoot,
          staticAssets: [],
        },);

        expect(await readFile(
          join(
            fixture.packageRoot,
            'dist',
            'app',
            'LICENSES',
            fixtureLicenseFileName,
          ),
          'utf8',
        ),).toBe(fixtureLicenseText,);
      },
    },),
    it({
      name: 'copies a static asset mapping from its source to its destination name',
      fn: async () => {
        await using fixture = await makeStageFixture();

        await stageElectronApp({
          packageRoot: fixture.packageRoot,
          staticAssets: [
            {
              destination: 'renamed.html',
              source: 'index.html',
            },
          ],
        },);

        expect(await readFile(
          join(
            fixture.packageRoot,
            'dist',
            'app',
            'renamed.html',
          ),
          'utf8',
        ),).toBe('<!doctype html>\n',);
      },
    },),
    it({
      name: 'stages with custom output, source, main, and license directories',
      fn: async () => {
        await using fixture = await makeStageFixture({ withLicenseText: true, },);
        /**
         Custom source directory holding one asset.
         */
        const sourceRoot = join(fixture.packageRoot, 'assets',);
        await mkdir(sourceRoot, { recursive: true, },);
        await writeFile(
          join(sourceRoot, 'entry.html',),
          '<p>entry</p>\n',
          'utf8',
        );
        /**
         Custom staged app output directory.
         */
        const appOutDir = join(fixture.packageRoot, 'custom-out', 'app',);
        /**
         Custom license directory.
         */
        const licenseDir = join(fixture.packageRoot, 'custom-licenses',);
        await mkdir(licenseDir, { recursive: true, },);
        await writeFile(
          join(licenseDir, fixtureLicenseFileName,),
          fixtureLicenseText,
          'utf8',
        );

        await stageElectronApp({
          appOutDir,
          licenseDir,
          main: 'custom-main.mjs',
          packageRoot: fixture.packageRoot,
          sourceRoot,
          staticAssets: ['entry.html',],
        },);

        expect(await readFile(
          join(appOutDir, 'entry.html',),
          'utf8',
        ),).toBe('<p>entry</p>\n',);
        expect(await readFile(
          join(
            appOutDir,
            'LICENSES',
            fixtureLicenseFileName,
          ),
          'utf8',
        ),).toBe(fixtureLicenseText,);
        expect(
          JSON.parse(await readFile(
            join(appOutDir, 'package.json',),
            'utf8',
          ),),
        ).toHaveProperty('main', 'custom-main.mjs',);
      },
    },),
    it({
      name: 'rethrows a license directory access error that is not a missing path',
      fn: async () => {
        await using fixture = await makeStageFixture();
        /**
         Regular file where a license directory parent is expected, so access fails with ENOTDIR.
         */
        const blockingFile = join(fixture.packageRoot, 'not-a-directory',);
        await writeFile(blockingFile, 'blocks a path below it\n', 'utf8',);
        /**
         Error raised by the failed staging run.
         */
        let caught: unknown;
        try {
          await stageElectronApp({
            licenseDir: join(blockingFile, 'LICENSES',),
            packageRoot: fixture.packageRoot,
            staticAssets: [],
          },);
        }
        catch (error: unknown) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as NodeJS.ErrnoException).code,).toBe('ENOTDIR',);
      },
    },),
  ],
},);
