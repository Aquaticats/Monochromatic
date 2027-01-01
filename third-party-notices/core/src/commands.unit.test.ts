/**
 Tests for the command runner and rustc queries.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { withEnvironmentVariables, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';

import {
  runCommand,
  rustcSysroot,
  rustcVersion,
} from '../dist/final/neutral/index.mjs';

/**
 Writes an executable stand-in script.
 
 @param path - file to write
 
 @param contents - script text
 */
async function writeScript(path: string, contents: string,): Promise<void> {
  const { chmod, } = await import('node:fs/promises',);
  await writeFile(path, contents,);
  await chmod(path, 0o755,);
}

await describe({
  name: runCommand.name,
  children: [
    it({
      name: 'captures standard output and error',
      fn: async () => {
        /**
         Captured result of a successful node run.
         */
        const result = await runCommand({
          command: process.execPath,
          args: ['--version',],
          cwd: '.',
        },);
        expect(result.stdout.trim(),).toBe(`v${process.versions.node}`,);
      },
    },),
    it({
      name: 'reports a non-zero exit with its first failure line',
      fn: async () => {
        /**
         Caught failure text.
         */
        let failure = '';
        try {
          await runCommand({
            command: process.execPath,
            args: ['-e', String.raw`process.stderr.write("boom\nmore\n"); process.exit(2);`,],
            cwd: '.',
          },);
        }
        catch (error) {
          failure = caughtValueText(error,);
        }
        expect(failure,).toContain('failed:',);
      },
    },),
  ],
},);

await describe({
  name: 'rustc queries',
  concurrency: 1,
  children: [
    it({
      name: 'rustcSysroot returns the trimmed sysroot path',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'notices-rustc-',),);
        /**
         Stand-in rustc script.
         */
        const fakeRustc = join(directory.path, 'rustc',);
        await writeScript(fakeRustc, '#!/usr/bin/env node\nconsole.log(process.argv[2] === "--print" ? "/fake/sysroot" : "rustc 1.0");\n',);
        const { dirname, } = await import('node:path',);
        /**
         Environment with the fixture directory first on PATH.
         */
        const path = `${dirname(fakeRustc,)}:${process.env.PATH ?? ''}`;
        using _path = withEnvironmentVariables({ changes: [{ name: 'PATH', value: path, },], },);
        expect(await rustcSysroot({ cwd: directory.path, },),).toBe('/fake/sysroot',);
        expect(await rustcVersion({ cwd: directory.path, },),).toBe('rustc 1.0',);
      },
    },),
  ],
},);
