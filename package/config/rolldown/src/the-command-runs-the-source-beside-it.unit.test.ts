/**
 Guards the two Node build plugins that keep a command from running a copy older than its source.

 The launcher control builds a fixture package whose `bin` names its TypeScript source and checks that
 the chunk an older shim names imports that source, that a chunk with exports re-exports the source's
 names, and that the source runs when the launcher is started. The stale-copy control builds a fixture
 package whose `bin` names its built file, changes one byte of its source without rebuilding, starts the
 built command and requires the warning that names it and the rebuild task, and checks a missing source
 is silent.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  mkdtempSync,
  rmSync,
} from 'node:fs';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  pathToFileURL,
} from 'node:url';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  rolldown,
  type Plugin,
} from 'rolldown';

import {
  COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER,
  nodeConfig,
  perEntryNodeConfig,
  rebuildCommandOf,
  STALE_BUILT_COPY_MARKER,
  theCommandNamesAStaleBuiltCopyPlugin,
  theCommandRunsTheSourceBesideItPlugin,
} from '../dist/final/node/index.node.mjs';

//region Fixtures

/**
 Disposable package folder outside repository state.
 */
type PackageFixture = {
  readonly path: string;
  [Symbol.dispose]: () => void;
};

/**
 Creates a disposable package folder under the test scratch root.

 @param prefix - scratch name prefix naming the fixture

 @returns the folder and its disposer

 @example
 ```ts
 using fixture = createPackageFixture('launcher-');
 ```
 */
function createPackageFixture(prefix: string,): PackageFixture {
  /**
   Fresh folder under the scratch root.
   */
  const path = mkdtempSync(join(
    scratchRoot(),
    prefix,
  ),);
  return {
    path,
    [Symbol.dispose](): void {
      rmSync(path, {
        force: true,
        recursive: true,
      },);
    },
  };
}

/**
 Builds one fixture entry through the plugins given and returns the emitted command file's path.

 @param fixture - package fixture the entry belongs to

 @param sourceFile - package-relative source file to build

 @param plugins - plugins the build runs

 @returns absolute path of the emitted command file

 @example
 ```ts
 const built = await buildFixtureEntry({ fixture, sourceFile: 'src/cli.ts', plugins: [plugin] });
 ```
 */
async function buildFixtureEntry({
  fixture,
  sourceFile,
  plugins,
}: {
  readonly fixture: PackageFixture;
  readonly sourceFile: string;
  readonly plugins: readonly Plugin[];
},): Promise<string> {
  /**
   Output directory of the fixture build.
   */
  const outputDir = join(
    fixture.path,
    'dist',
    'final',
    'node',
  );
  await using build = await rolldown({
    input: [join(
      fixture.path,
      sourceFile,
    ),],
    plugins: [...plugins,],
  },);
  await build.write({
    dir: outputDir,
    entryFileNames: '[name].mjs',
    format: 'es',
  },);
  return join(
    outputDir,
    `${sourceFile.slice(
      sourceFile.lastIndexOf('/',) + 1,
      sourceFile.lastIndexOf('.',),
    )}.mjs`,
  );
}

/**
 Writes a fixture package's manifest.

 @param fixture - package fixture the manifest belongs to

 @param manifest - manifest object to write

 @returns nothing

 @example
 ```ts
 await writeManifest({ fixture, manifest: { name: '@fixture/x' } });
 ```
 */
async function writeManifest({
  fixture,
  manifest,
}: {
  readonly fixture: PackageFixture;
  readonly manifest: Readonly<Record<string, unknown>>;
},): Promise<void> {
  await writeFile(join(
    fixture.path,
    'package.json',
  ), JSON.stringify(manifest,),);
}

//endregion Fixtures

await describe({
  name: 'the command runs the source beside it',
  children: [
    it({
      name: 'writes a launcher importing the source beside a bin source, and the launcher runs it',
      timeout: 30_000,
      fn: async () => {
        using fixture = createPackageFixture('launcher-bin-',);
        await mkdir(join(
          fixture.path,
          'src',
        ), { recursive: true, },);
        await writeManifest({
          fixture,
          manifest: {
            name: '@fixture/launcher-cli',
            type: 'module',
            bin: { 'fixture-cli': 'src/cli.ts', },
          },
        },);
        await writeFile(join(
          fixture.path,
          'src',
          'cli.ts',
        ), "console.log('fixture-cli ran its source');\n",);
        /**
         Built command file.
         */
        const builtPath = await buildFixtureEntry({
          fixture,
          sourceFile: 'src/cli.ts',
          plugins: [theCommandRunsTheSourceBesideItPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
          },),],
        },);
        /**
         Built file an older shim names.
         */
        const builtText = await readFile(builtPath, 'utf8',);
        expect(builtText,).toContain(COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER,);
        expect(builtText,).toContain('../../../src/cli.ts',);
        /**
         Child process that started the launcher.
         */
        const child = spawnSync(
          process.execPath,
          [builtPath,],
          { cwd: fixture.path, encoding: 'utf8', },
        );
        expect(child.status,).toBe(0,);
        expect(child.stdout,).toContain('fixture-cli ran its source',);
      },
    },),
    it({
      name: 're-exports a command source exports so a test importing the old built path still reads them',
      timeout: 30_000,
      fn: async () => {
        using fixture = createPackageFixture('launcher-exports-',);
        await mkdir(join(
          fixture.path,
          'src',
        ), { recursive: true, },);
        await writeManifest({
          fixture,
          manifest: {
            name: '@fixture/launcher-library',
            type: 'module',
            bin: { 'fixture-command': 'src/index.ts', },
          },
        },);
        await writeFile(join(
          fixture.path,
          'src',
          'index.ts',
        ), 'export const answer = 42;\n',);
        /**
         Built file an older shim names.
         */
        const builtPath = await buildFixtureEntry({
          fixture,
          sourceFile: 'src/index.ts',
          plugins: [theCommandRunsTheSourceBesideItPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
          },),],
        },);
        /**
         Imported built file's export map.
         */
        const loaded = await import(pathToFileURL(builtPath,)
          .href,) as { readonly answer?: number; };
        expect(loaded.answer,).toBe(42,);
      },
    },),
    it({
      name: 'emits the published built copy at publishConfig.bin, and it runs without its source beside it',
      timeout: 30_000,
      fn: async () => {
        using fixture = createPackageFixture('published-bin-map-',);
        await mkdir(join(
          fixture.path,
          'src',
        ), { recursive: true, },);
        await writeManifest({
          fixture,
          manifest: {
            name: '@fixture/published-cli',
            type: 'module',
            bin: { 'fixture-cli': 'src/cli.ts', },
            publishConfig: { bin: { 'fixture-cli': 'dist/final/node/cli.published.mjs', }, },
          },
        },);
        await writeFile(join(
          fixture.path,
          'src',
          'cli.ts',
        ), "console.log('fixture-cli ran its published build');\n",);
        /**
         Emitted launcher path an older shim names.
         */
        const builtPath = await buildFixtureEntry({
          fixture,
          sourceFile: 'src/cli.ts',
          plugins: [theCommandRunsTheSourceBesideItPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
          },),],
        },);
        /**
         Emitted built copy a registry install runs through publishConfig.bin.
         */
        const publishedPath = join(
          fixture.path,
          'dist',
          'final',
          'node',
          'cli.published.mjs',
        );
        /**
         Published built copy text.
         */
        const publishedText = await readFile(publishedPath, 'utf8',);
        expect(publishedText,).toContain('#!/usr/bin/env node',);
        expect(publishedText,).toContain('fixture-cli ran its published build',);
        expect(publishedText,).not.toContain(COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER,);
        expect(await readFile(builtPath, 'utf8',),).toContain(COMMAND_RUNS_THE_SOURCE_BESIDE_IT_MARKER,);
        rmSync(join(
          fixture.path,
          'src',
          'cli.ts',
        ),);
        /**
         Child process that started the published built copy after its source was removed.
         */
        const child = spawnSync(
          process.execPath,
          [publishedPath,],
          { cwd: fixture.path, encoding: 'utf8', },
        );
        expect(child.status,).toBe(0,);
        expect(child.stdout,).toContain('fixture-cli ran its published build',);
        expect(child.stderr,).not.toContain('built copy whose source has changed',);
      },
    },),
    it({
      name: 'pairs a string bin with a string publishConfig.bin',
      timeout: 30_000,
      fn: async () => {
        using fixture = createPackageFixture('published-bin-string-',);
        await mkdir(join(
          fixture.path,
          'src',
        ), { recursive: true, },);
        await writeManifest({
          fixture,
          manifest: {
            name: '@fixture/published-string-cli',
            type: 'module',
            bin: 'src/cli.ts',
            publishConfig: { bin: 'dist/final/node/cli.published.mjs', },
          },
        },);
        await writeFile(join(
          fixture.path,
          'src',
          'cli.ts',
        ), "console.log('published string bin ran');\n",);
        await buildFixtureEntry({
          fixture,
          sourceFile: 'src/cli.ts',
          plugins: [theCommandRunsTheSourceBesideItPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
          },),],
        },);
        expect(await readFile(join(
          fixture.path,
          'dist',
          'final',
          'node',
          'cli.published.mjs',
        ), 'utf8',),).toContain('published string bin ran',);
      },
    },),
    it({
      name: 'a built config carries both command plugins',
      fn: async () => {
        /**
         Plugin names of the default node config.
         */
        const names = (nodeConfig().plugins as readonly Plugin[] ?? [])
          .map(function toName(plugin,) {
            return plugin.name;
          },);
        expect(names,).toContain('monochromatic:the-command-runs-the-source-beside-it',);
        expect(names,).toContain('monochromatic:the-command-names-a-stale-built-copy',);
        /**
         Plugin names of a per-entry config.
         */
        const perEntryNames = (perEntryNodeConfig({ entries: ['./src/index.ts',], },)[0]?.plugins as readonly Plugin[] ?? [])
          .map(function toName(plugin,) {
            return plugin.name;
          },);
        expect(perEntryNames,).toContain('monochromatic:the-command-runs-the-source-beside-it',);
        expect(perEntryNames,).toContain('monochromatic:the-command-names-a-stale-built-copy',);
      },
    },),
  ],
},);

await describe({
  name: 'the command names a stale built copy',
  children: [
    it({
      name: 'warns on stderr naming the built file and rebuild task when the source moved without a rebuild',
      timeout: 30_000,
      fn: async () => {
        using fixture = createPackageFixture('stale-built-',);
        await mkdir(join(
          fixture.path,
          'src',
        ), { recursive: true, },);
        await writeManifest({
          fixture,
          manifest: {
            name: '@fixture/stale-cli',
            type: 'module',
            bin: { 'fixture-command': 'dist/final/node/cli.mjs', },
          },
        },);
        await writeFile(join(
          fixture.path,
          'src',
          'cli.ts',
        ), "console.log('built copy ran');\n",);
        /**
         Built command file.
         */
        const builtPath = await buildFixtureEntry({
          fixture,
          sourceFile: 'src/cli.ts',
          plugins: [theCommandNamesAStaleBuiltCopyPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
            rebuildCommand: 'fixture-rebuild-task',
          },),],
        },);
        /**
         Built command's text, which carries the guard.
         */
        const builtText = await readFile(builtPath, 'utf8',);
        expect(builtText,).toContain(STALE_BUILT_COPY_MARKER,);
        await writeFile(join(
          fixture.path,
          'src',
          'cli.ts',
        ), "console.log('built copy ran a changed source');\n",);
        /**
         Built command started after its source moved without a rebuild.
         */
        const staleRun = spawnSync(
          process.execPath,
          [builtPath,],
          { cwd: fixture.path, encoding: 'utf8', },
        );
        expect(staleRun.status,).toBe(0,);
        expect(staleRun.stdout,).toContain('built copy ran',);
        expect(staleRun.stderr,).toContain('built copy whose source has changed',);
        expect(staleRun.stderr,).toContain(builtPath,);
        expect(staleRun.stderr,).toContain('fixture-rebuild-task',);
        /**
         Built command file after rebuilding the changed source.
         */
        const rebuiltPath = await buildFixtureEntry({
          fixture,
          sourceFile: 'src/cli.ts',
          plugins: [theCommandNamesAStaleBuiltCopyPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
            rebuildCommand: 'fixture-rebuild-task',
          },),],
        },);
        /**
         Built command started after its source was rebuilt.
         */
        const freshRun = spawnSync(
          process.execPath,
          [rebuiltPath,],
          { cwd: fixture.path, encoding: 'utf8', },
        );
        expect(freshRun.status,).toBe(0,);
        expect(freshRun.stderr,).not.toContain('built copy whose source has changed',);
      },
    },),
    it({
      name: 'says nothing when the built package was installed without its source',
      timeout: 30_000,
      fn: async () => {
        using fixture = createPackageFixture('stale-built-no-source-',);
        await mkdir(join(
          fixture.path,
          'src',
        ), { recursive: true, },);
        await writeManifest({
          fixture,
          manifest: {
            name: '@fixture/stale-installed',
            type: 'module',
            bin: { 'fixture-command': 'dist/final/node/cli.mjs', },
          },
        },);
        await writeFile(join(
          fixture.path,
          'src',
          'cli.ts',
        ), "console.log('installed built copy');\n",);
        /**
         Built command file.
         */
        const builtPath = await buildFixtureEntry({
          fixture,
          sourceFile: 'src/cli.ts',
          plugins: [theCommandNamesAStaleBuiltCopyPlugin({
            outputDir: 'dist/final/node',
            packageDir: fixture.path,
            rebuildCommand: 'fixture-rebuild-task',
          },),],
        },);
        rmSync(join(
          fixture.path,
          'src',
        ), { force: true, recursive: true, },);
        /**
         Built command started where its source files are absent.
         */
        const installedRun = spawnSync(
          process.execPath,
          [builtPath,],
          { cwd: fixture.path, encoding: 'utf8', },
        );
        expect(installedRun.status,).toBe(0,);
        expect(installedRun.stderr,).not.toContain('built copy whose source has changed',);
      },
    },),
  ],
},);

await describe({
  name: rebuildCommandOf.name,
  children: [
    it({
      name: 'names the package build target through Pants for a package under a workspace',
      fn: async () => {
        using fixture = createPackageFixture('stale-rebuild-command-',);
        await writeFile(
          join(
            fixture.path,
            'pnpm-workspace.yaml',
          ),
          'packages:\n  - package/*\n',
        );
        const packageDir = join(
          fixture.path,
          'package',
          'x',
          'cli',
        );
        await mkdir(
          packageDir,
          { recursive: true, },
        );
        const command = await rebuildCommandOf({ packageDir, },);
        expect(command,).toBe('pants --no-pantsd export-codegen //package/x/cli:build',);
      },
    },),
  ],
},);
