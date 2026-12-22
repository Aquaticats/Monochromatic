/**
 Tests for staging a TypeScript source CLI entry and the installed packages
 its source graph imports into the recording input folder.
 */

import {
  spawn,
} from 'node:child_process';
import {
  access,
  lstat,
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
  stageTypeScriptCli,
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
 Runs a Node command and returns standard output.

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
  name: stageTypeScriptCli.name,
  children: [
    it({
      name: 'stages relative imports and linked source packages outside node_modules',
      fn: async () => {
        await using directory = await mkdtempDisposable(
          join(scratchRoot(), 'cli-source-staging-',),
        );
        const packageDirectory = join(directory.path, 'pkg',);
        const cliPath = join(packageDirectory, 'src', 'index.ts',);
        await mkdir(join(packageDirectory, 'src',), { recursive: true, },);
        await writeFile(
          join(packageDirectory, 'package.json',),
          JSON.stringify({
            name: 'fake-source-cli',
            type: 'module',
            devDependencies: {
              '@scope/shared': 'workspace:*',
              'plain-dep': '1.0.0',
            },
          },),
          'utf8',
        );
        await writeFile(
          join(packageDirectory, 'src', 'helper.ts',),
          [
            '/**',
            ' @example',
            ' ```ts',
            ' import { example } from "example-only-in-comment";',
            ' ```',
            ' */',
            'export const local = "local";',
            '',
          ].join('\n',),
          'utf8',
        );
        await writeFile(
          cliPath,
          [
            '#!/usr/bin/env node',
            'import { local } from "./helper.ts";',
            'import { shared } from "@scope/shared/ts";',
            'import { plain } from "plain-dep";',
            'console.log(local, shared, plain);',
          ].join('\n',),
          'utf8',
        );
        const sharedDirectory = join(packageDirectory, 'node_modules', '@scope', 'shared',);
        await mkdir(join(sharedDirectory, 'src',), { recursive: true, },);
        await writeFile(
          join(sharedDirectory, 'package.json',),
          JSON.stringify({
            name: '@scope/shared',
            version: '1.0.0',
            type: 'module',
            exports: { './ts': './src/index.ts', },
            devDependencies: { '@scope/leaf': 'workspace:*', },
          },),
          'utf8',
        );
        await writeFile(
          join(sharedDirectory, 'src', 'index.ts',),
          [
            'import { leaf } from "@scope/leaf/ts";',
            'export const shared = "shared-" + leaf;',
            '',
          ].join('\n',),
          'utf8',
        );
        await writeFile(
          join(sharedDirectory, 'src', 'shared.unit.test.ts',),
          'import "missing-test-only-package";\n',
          'utf8',
        );
        const leafDirectory = join(packageDirectory, 'node_modules', '@scope', 'leaf',);
        await mkdir(join(leafDirectory, 'src',), { recursive: true, },);
        await writeFile(
          join(leafDirectory, 'package.json',),
          JSON.stringify({
            name: '@scope/leaf',
            version: '1.0.0',
            type: 'module',
            exports: { './ts': './src/index.ts', },
          },),
          'utf8',
        );
        await writeFile(
          join(leafDirectory, 'src', 'index.ts',),
          'export const leaf = "leaf";\n',
          'utf8',
        );
        const plainDirectory = join(packageDirectory, 'node_modules', 'plain-dep',);
        await mkdir(plainDirectory, { recursive: true, },);
        await writeFile(
          join(plainDirectory, 'package.json',),
          JSON.stringify({
            name: 'plain-dep',
            version: '1.0.0',
            type: 'module',
            main: 'index.js',
          },),
          'utf8',
        );
        await writeFile(
          join(plainDirectory, 'index.js',),
          'export const plain = "plain";\n',
          'utf8',
        );
        const binDirectory = join(directory.path, 'input', 'bin',);
        await mkdir(binDirectory, { recursive: true, },);
        await stageTypeScriptCli({
          cliSourcePath: cliPath,
          commandName: 'fake-source-cli',
          binDirectory,
        },);
        const stagedCommand = join(binDirectory, 'fake-source-cli',);
        expect(await exists(stagedCommand,),).toBe(true,);
        expect(
          (await lstat(join(binDirectory, 'node_modules', '@scope', 'shared',),)).isSymbolicLink(),
        ).toBe(true,);
        expect(await runNode(stagedCommand,),).toBe('local shared-leaf plain\n',);
      },
    },),
  ],
},);
