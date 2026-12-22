/**
 Tests for staging a package without an executable command as an installed
 package in the invented home.
 */

import {
  spawn,
} from 'node:child_process';
import {
  access,
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { constants, } from 'node:fs';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  INSTALLED_HOME_DIRECTORY_NAME,
  placeInstalledHomePackage,
  stageInstalledHomePackage,
} from '../dist/final/node/index.mjs';

/**
 Checks whether a path exists.

 @param path - path to check

 @returns whether the path can be read
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path, constants.R_OK,);
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object')
      && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Writes a package manifest and module entry under a folder.

 @param root - folder holding the package directory
 @param name - package name, scoped or unscoped
 @param manifest - package manifest body
 @param entry - module source of index.js

 @returns the package folder path
 */
async function writePackage({
  root,
  name,
  manifest,
  entry,
}: {
  readonly root: string;
  readonly name: string;
  readonly manifest: Record<string, unknown>;
  readonly entry: string;
}): Promise<string> {
  const directory = join(root, 'node_modules', ...name.split('/'),);
  await mkdir(directory, { recursive: true, },);
  await writeFile(
    join(directory, 'package.json',),
    JSON.stringify({ name, version: '1.0.0', main: 'index.js', ...manifest, },),
    'utf8',
  );
  await writeFile(join(directory, 'index.js',), entry, 'utf8',);
  return directory;
}

/**
 Runs a Node script and returns standard output.

 @param path - script path
 @returns stdout text
 */
async function runNode(path: string,): Promise<string> {
  const child = spawn(process.execPath, [path,], { stdio: ['ignore', 'pipe', 'pipe',], },);
  const stdout: string[] = [];
  child.stdout.setEncoding('utf8',);
  child.stdout.on('data', function onData(chunk: string,): void {
    stdout.push(chunk,);
  },);
  const code = await new Promise<number>(function waitForClose(resolve, reject,) {
    child.once('error', reject,);
    child.once('close', function onClose(status,): void {
      resolve(status ?? 1,);
    },);
  },);
  expect(code,).toBe(0,);
  return stdout.join('',);
}

await describe({
  name: '',
  children: [
    describe({
      name: stageInstalledHomePackage.name,
      children: [
        it({
          name: 'installs the built entry and its runtime dependencies under the staged home node_modules',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-',),
            );
            /**
             Folder holding the fixture package.
             */
            const packageDirectory = join(directory.path, 'pkg',);
            /**
             Built entry path of the fixture package.
             */
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'index.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({
                name: '@scope/fake-cli',
                dependencies: { 'dep-a': '1.0.0', },
              },),
              'utf8',
            );
            await writeFile(
              cliPath,
              [
                'import { value } from "dep-a";',
                'console.log("installed " + value);',
                '',
              ].join('\n',),
              'utf8',
            );
            await writePackage({
              root: packageDirectory,
              name: 'dep-a',
              manifest: { dependencies: { 'dep-b': '1.0.0', }, },
              entry: 'export { value } from "dep-b";\n',
            },);
            await writePackage({
              root: packageDirectory,
              name: 'dep-b',
              manifest: {},
              entry: 'export const value = "dependency";\n',
            },);
            /**
             Staged input folder mounted into the recording container.
             */
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);

            await stageInstalledHomePackage({
              cliExecutablePath: cliPath,
              inputDirectory,
            },);

            /**
             Staged installed entry path inside the input home tree.
             */
            const stagedEntryPath = join(
              inputDirectory,
              INSTALLED_HOME_DIRECTORY_NAME,
              'node_modules',
              '@scope',
              'fake-cli',
              'dist',
              'final',
              'node',
              'index.mjs',
            );
            expect(await exists(stagedEntryPath,),).toBe(true,);
            expect(
              await exists(join(
                inputDirectory,
                INSTALLED_HOME_DIRECTORY_NAME,
                'node_modules',
                'dep-a',
                'index.js',
              ),),
            ).toBe(true,);
            expect(
              await exists(join(
                inputDirectory,
                INSTALLED_HOME_DIRECTORY_NAME,
                'node_modules',
                'dep-b',
                'index.js',
              ),),
            ).toBe(true,);
            expect(await runNode(stagedEntryPath,),).toBe('installed dependency\n',);
          },
        },),
        it({
          name: 'puts a split chunk beside the installed entry and not in the home folder',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-chunk-',),
            );
            /**
             Folder holding the fixture package.
             */
            const packageDirectory = join(directory.path, 'pkg',);
            /**
             Built output folder of the fixture package.
             */
            const outputDirectory = join(packageDirectory, 'dist',);
            await mkdir(outputDirectory, { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'chunked-cli', },),
              'utf8',
            );
            await writeFile(
              join(outputDirectory, 'index.mjs',),
              'import { value } from "./chunk.mjs";\nconsole.log(value);\n',
              'utf8',
            );
            await writeFile(
              join(outputDirectory, 'chunk.mjs',),
              'export const value = "from the chunk";\n',
              'utf8',
            );
            /**
             Staged input folder mounted into the recording container.
             */
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);

            await stageInstalledHomePackage({
              cliExecutablePath: join(outputDirectory, 'index.mjs',),
              inputDirectory,
            },);

            /**
             Staged home folder.
             */
            const stagedHome = join(inputDirectory, INSTALLED_HOME_DIRECTORY_NAME,);
            /**
             Place where the chunk must not land.
             */
            const strayChunkPath = join(stagedHome, 'chunk.mjs',);
            expect(await exists(strayChunkPath,),).toBe(false,);
            expect(
              await runNode(join(stagedHome, 'node_modules', 'chunked-cli', 'dist', 'index.mjs',),),
            ).toBe('from the chunk\n',);
          },
        },),
        it({
          name: 'stages the package manifest, its shipped files and its declared dependencies',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-files-',),
            );
            /**
             Folder holding the fixture package.
             */
            const packageDirectory = join(directory.path, 'pkg',);
            /**
             Built entry path of the fixture package.
             */
            const cliPath = join(
              packageDirectory,
              'dist',
              'final',
              'node',
              'index.mjs',
            );
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await mkdir(join(packageDirectory, 'src',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({
                name: '@scope/files-cli',
                dependencies: { 'dep-a': '1.0.0', },
                files: ['src',],
              },),
              'utf8',
            );
            await writeFile(
              join(packageDirectory, 'src', 'helper.mjs',),
              [
                'import { value } from "dep-a";',
                'export const label = "shipped " + value;',
                '',
              ].join('\n',),
              'utf8',
            );
            await writeFile(
              cliPath,
              [
                'import { readFileSync } from "node:fs";',
                'import { label } from "../../../src/helper.mjs";',
                'const manifest = JSON.parse(readFileSync(new URL("../../../package.json", import.meta.url), "utf8"));',
                'console.log(manifest.name + " " + label);',
                '',
              ].join('\n',),
              'utf8',
            );
            await writePackage({
              root: packageDirectory,
              name: 'dep-a',
              manifest: {},
              entry: 'export const value = "dependency";\n',
            },);
            /**
             Staged input folder mounted into the recording container.
             */
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);

            await stageInstalledHomePackage({
              cliExecutablePath: cliPath,
              inputDirectory,
            },);

            /**
             Staged home folder.
             */
            const stagedHome = join(inputDirectory, INSTALLED_HOME_DIRECTORY_NAME,);
            /**
             Staged installed entry path inside the input home tree.
             */
            const stagedEntryPath = join(
              stagedHome,
              'node_modules',
              '@scope',
              'files-cli',
              'dist',
              'final',
              'node',
              'index.mjs',
            );
            expect(
              await exists(join(stagedHome, 'node_modules', '@scope', 'files-cli', 'package.json',),),
            ).toBe(true,);
            expect(
              await exists(join(stagedHome, 'node_modules', '@scope', 'files-cli', 'src', 'helper.mjs',),),
            ).toBe(true,);
            expect(await runNode(stagedEntryPath,),).toBe('@scope/files-cli shipped dependency\n',);
          },
        },),
        it({
          name: 'stages only the package files named by the scenario',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-selected-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'index.mjs',);
            await mkdir(join(packageDirectory, 'dist',), { recursive: true, },);
            await mkdir(join(packageDirectory, 'src',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'selected-files', files: ['src',], },),
              'utf8',
            );
            await writeFile(join(packageDirectory, 'src', 'kept.txt',), 'kept\n', 'utf8',);
            await writeFile(join(packageDirectory, 'src', 'dropped.txt',), 'dropped\n', 'utf8',);
            await writeFile(cliPath, 'console.log("selected");\n', 'utf8',);
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);

            await stageInstalledHomePackage({
              cliExecutablePath: cliPath,
              inputDirectory,
              packageFiles: ['src/kept.txt',],
            },);

            const stagedPackage = join(
              inputDirectory,
              INSTALLED_HOME_DIRECTORY_NAME,
              'node_modules',
              'selected-files',
            );
            const keptExists = await exists(join(stagedPackage, 'src', 'kept.txt',),);
            const droppedExists = await exists(join(stagedPackage, 'src', 'dropped.txt',),);
            expect(keptExists,).toBe(true,);
            expect(droppedExists,).toBe(false,);
          },
        },),
        it({
          name: 'stages an executable wrapper for each command named by the package bin field',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-bin-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({
                name: '@scope/bin-cli',
                bin: { 'bin-cli': './dist/final/node/cli.mjs', },
              },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("bin");\n', 'utf8',);
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);

            await stageInstalledHomePackage({
              cliExecutablePath: cliPath,
              inputDirectory,
            },);

            const wrapperPath = join(inputDirectory, 'bin', 'bin-cli',);
            const wrapper = await readFile(wrapperPath, 'utf8',);
            expect(wrapper,).toContain("node \"$HOME\"/node_modules/'@scope/bin-cli/dist/final/node/cli.mjs'");
            const { mode, } = await stat(wrapperPath,);
            expect(mode & 0o111,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'refuses a package manifest without a name',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-noname-',),
            );
            /**
             Folder holding the fixture package.
             */
            const packageDirectory = join(directory.path, 'pkg',);
            /**
             Built entry path of the fixture package.
             */
            const cliPath = join(packageDirectory, 'dist', 'index.mjs',);
            await mkdir(join(packageDirectory, 'dist',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ dependencies: {}, },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("no name");\n', 'utf8',);
            /**
             Staged input folder mounted into the recording container.
             */
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);
            let caught: unknown;
            try {
              await stageInstalledHomePackage({
                cliExecutablePath: cliPath,
                inputDirectory,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('has no package name',);
          },
        },),
        it({
          name: 'refuses a package name that would leave the invented home',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-package-unsafe-name-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'index.mjs',);
            await mkdir(join(packageDirectory, 'dist',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: '../escape', dependencies: {}, },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("unsafe name");\n', 'utf8',);
            const inputDirectory = join(directory.path, 'input',);
            await mkdir(inputDirectory, { recursive: true, },);
            let caught: unknown;
            try {
              await stageInstalledHomePackage({
                cliExecutablePath: cliPath,
                inputDirectory,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('cannot be installed in the invented home',);
          },
        },),
      ],
    },),
    describe({
      name: placeInstalledHomePackage.name,
      children: [
        it({
          name: 'copies the staged home package tree into the invented home and ignores an absent tree',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'installed-home-place-',),
            );
            /**
             Staged input folder mounted into the recording container.
             */
            const inputDirectory = join(directory.path, 'input',);
            /**
             Invented home folder receiving the staged tree.
             */
            const homeDirectory = join(directory.path, 'home',);
            await mkdir(join(inputDirectory, INSTALLED_HOME_DIRECTORY_NAME, 'node_modules', 'dep',), { recursive: true, },);
            await writeFile(
              join(inputDirectory, INSTALLED_HOME_DIRECTORY_NAME, 'node_modules', 'dep', 'index.js',),
              'export const installed = true;\n',
              'utf8',
            );
            await mkdir(homeDirectory, { recursive: true, },);

            await placeInstalledHomePackage({
              inputDirectory,
              homeDirectory,
            },);

            expect(
              await readFile(
                join(homeDirectory, 'node_modules', 'dep', 'index.js',),
                'utf8',
              ),
            ).toBe('export const installed = true;\n',);

            /**
             Another home that receives nothing when no home tree was staged.
             */
            const emptyHome = join(directory.path, 'empty-home',);
            await mkdir(emptyHome, { recursive: true, },);
            await placeInstalledHomePackage({
              inputDirectory: join(directory.path, 'empty-input',),
              homeDirectory: emptyHome,
            },);
            const emptyNodeModules = join(
              emptyHome,
              'node_modules',
            );
            const emptyNodeModulesExists = await exists(emptyNodeModules,);
            expect(emptyNodeModulesExists,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
