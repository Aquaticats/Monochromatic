/**
 Tests for staging the external packages a built CLI imports from
 node_modules into the recording input folder.
 */

import {
  spawn,
} from 'node:child_process';
import {
  access,
  copyFile,
  mkdtempDisposable,
  mkdir,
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
  stageCliDependencies,
} from '../dist/final/node/index.mjs';

/**
 Checks whether a path exists.

 @param path - file path to check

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
      name: stageCliDependencies.name,
      children: [
        it({
          name: 'stages imported packages and their dependencies without dev dependencies',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({
                name: 'fake-cli',
                dependencies: {
                  'dep-a': '1.0.0',
                  '@scope/dep-c': '1.0.0',
                },
                devDependencies: { 'dev-only': '1.0.0', },
              },),
              'utf8',
            );
            await writeFile(
              cliPath,
              [
                'import { value as first } from "dep-a";',
                'import { value as second } from "@scope/dep-c";',
                'console.log(first, second);',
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
              entry: 'export const value = "transitive";\n',
            },);
            await writePackage({
              root: packageDirectory,
              name: '@scope/dep-c',
              manifest: {},
              entry: 'export const value = "scoped";\n',
            },);
            await writePackage({
              root: packageDirectory,
              name: 'dev-only',
              manifest: {},
              entry: 'export const value = "unused";\n',
            },);
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            await stageCliDependencies({
              cliExecutablePath: cliPath,
              binDirectory,
            },);
            expect(
              await exists(join(binDirectory, 'node_modules', 'dep-a', 'index.js',),),
            ).toBe(true,);
            expect(
              await exists(join(binDirectory, 'node_modules', 'dep-b', 'index.js',),),
            ).toBe(true,);
            expect(
              await exists(join(binDirectory, 'node_modules', '@scope', 'dep-c', 'index.js',),),
            ).toBe(true,);
            expect(
              await exists(join(binDirectory, 'node_modules', 'dev-only',),),
            ).toBe(false,);
            const stagedCli = join(binDirectory, 'fake-cli',);
            await copyFile(cliPath, stagedCli,);
            expect(await runNode(stagedCli,),).toBe('transitive scoped\n',);
          },
        },),
        it({
          name: 'stages sibling chunks the built entry imports',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-chunk-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'chunk-cli', dependencies: {}, },),
              'utf8',
            );
            await writeFile(
              cliPath,
              'import { value } from "./chunk-AbCd1234.mjs";\nconsole.log(value);\n',
              'utf8',
            );
            await writeFile(
              join(packageDirectory, 'dist', 'final', 'node', 'chunk-AbCd1234.mjs',),
              'export const value = "chunk";\n',
              'utf8',
            );
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            await stageCliDependencies({
              cliExecutablePath: cliPath,
              binDirectory,
            },);
            expect(
              await exists(join(binDirectory, 'chunk-AbCd1234.mjs',),),
            ).toBe(true,);
            const stagedCli = join(binDirectory, 'fake-cli',);
            await copyFile(cliPath, stagedCli,);
            expect(await runNode(stagedCli,),).toBe('chunk\n',);
          },
        },),
        it({
          name: 'ignores import lines written inside generated module comments',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-comment-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'comment-cli', dependencies: {}, },),
              'utf8',
            );
            await writeFile(
              cliPath,
              [
                '/* example',
                'import { value } from "not-installed-example";',
                '*/',
                '// import "another-example";',
                'console.log("ran");',
                '',
              ].join('\n',),
              'utf8',
            );
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            await stageCliDependencies({
              cliExecutablePath: cliPath,
              binDirectory,
            },);
            expect(
              await exists(join(binDirectory, 'node_modules', 'not-installed-example',),),
            ).toBe(false,);
            const stagedCli = join(binDirectory, 'comment-cli',);
            await copyFile(cliPath, stagedCli,);
            expect(await runNode(stagedCli,),).toBe('ran\n',);
          },
        },),
        it({
          name: 'stages present optional dependencies and skips absent ones',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-optional-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'optional-cli', dependencies: {}, },),
              'utf8',
            );
            await writeFile(
              cliPath,
              'import "dep-with-optional";\n',
              'utf8',
            );
            await writePackage({
              root: packageDirectory,
              name: 'dep-with-optional',
              manifest: {
                optionalDependencies: {
                  'optional-present': '1.0.0',
                  'optional-absent': '1.0.0',
                },
              },
              entry: 'export const value = 1;\n',
            },);
            await writePackage({
              root: packageDirectory,
              name: 'optional-present',
              manifest: {},
              entry: 'export const present = true;\n',
            },);
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            await stageCliDependencies({
              cliExecutablePath: cliPath,
              binDirectory,
            },);
            expect(
              await exists(join(binDirectory, 'node_modules', 'dep-with-optional', 'index.js',),),
            ).toBe(true,);
            expect(
              await exists(join(binDirectory, 'node_modules', 'optional-present', 'index.js',),),
            ).toBe(true,);
            expect(
              await exists(join(binDirectory, 'node_modules', 'optional-absent',),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'takes a different installed copy under the package that needs it',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-nested-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'nested-cli', dependencies: {}, },),
              'utf8',
            );
            await writeFile(
              cliPath,
              [
                'import { value as first } from "dep-a";',
                'import { value as second } from "dep-b";',
                'console.log(first, second);',
              ].join('\n',),
              'utf8',
            );
            const depA = await writePackage({
              root: packageDirectory,
              name: 'dep-a',
              manifest: { dependencies: { shared: '1.0.0', }, },
              entry: 'export { value } from "shared";\n',
            },);
            await writePackage({
              root: depA,
              name: 'shared',
              manifest: {},
              entry: 'export const value = "one";\n',
            },);
            const depB = await writePackage({
              root: packageDirectory,
              name: 'dep-b',
              manifest: { dependencies: { shared: '1.0.0', }, },
              entry: 'export { value } from "shared";\n',
            },);
            await writePackage({
              root: depB,
              name: 'shared',
              manifest: {},
              entry: 'export const value = "two";\n',
            },);
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            await stageCliDependencies({
              cliExecutablePath: cliPath,
              binDirectory,
            },);
            const stagedCli = join(binDirectory, 'nested-cli',);
            await copyFile(cliPath, stagedCli,);
            expect(await runNode(stagedCli,),).toBe('one two\n',);
          },
        },),
        it({
          name: 'skips a declared dependency the install tree omits',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-omitted-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'omitted-cli', dependencies: {}, },),
              'utf8',
            );
            await writeFile(
              cliPath,
              'import { value } from "dep-with-omitted";\nconsole.log(value);\n',
              'utf8',
            );
            await writePackage({
              root: packageDirectory,
              name: 'dep-with-omitted',
              manifest: { dependencies: { 'removed-by-override': '1.0.0', }, },
              entry: 'export const value = "kept";\n',
            },);
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            await stageCliDependencies({
              cliExecutablePath: cliPath,
              binDirectory,
            },);
            const stagedCli = join(binDirectory, 'omitted-cli',);
            await copyFile(cliPath, stagedCli,);
            expect(await runNode(stagedCli,),).toBe('kept\n',);
          },
        },),
        it({
          name: 'refuses a built CLI whose imported package is not installed',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'cli-dependencies-missing-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'missing-cli', dependencies: {}, },),
              'utf8',
            );
            await writeFile(
              cliPath,
              'import "not-installed";\n',
              'utf8',
            );
            const binDirectory = join(directory.path, 'input', 'bin',);
            await mkdir(binDirectory, { recursive: true, },);
            let caught: unknown;
            try {
              await stageCliDependencies({
                cliExecutablePath: cliPath,
                binDirectory,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('not-installed',);
            expect((caught as Error).message,).toContain('built CLI imports');
          },
        },),
      ],
    },),
  ],
},);
