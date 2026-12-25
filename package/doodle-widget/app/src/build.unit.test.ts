/**
 Tests for the build script's package path resolution.
 */

import { execFile, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 This package's root directory.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('..', import.meta.url,),);

/**
 Minutes allowed for the disposable build run.
 */
const BUILD_TIMEOUT_MS = 60_000;

await describe({
  name: '',
  children: [
    describe({
      name: 'build',
      children: [
        it({
          name: 'builds from a package directory whose path contains a space',
          timeout: BUILD_TIMEOUT_MS,
          fn: async () => {
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'doodle widget build ',),);
            await mkdir(join(directory.path, 'dist', 'client',), { recursive: true, },);
            await mkdir(join(directory.path, 'dist', 'pdf-client',), { recursive: true, },);
            await symlink(join(PACKAGE_FOLDER, 'src',), join(directory.path, 'src',), 'dir',);
            await symlink(join(PACKAGE_FOLDER, 'package.json',), join(directory.path, 'package.json',), 'file',);
            await writeFile(
              join(directory.path, 'dist', 'client', 'main.js',),
              'console.log("fixture client");\n',
              'utf8',
            );
            await writeFile(
              join(directory.path, 'dist', 'pdf-client', 'pdf-export-bundle-entry.js',),
              'export function exportAsPdf() {}\n',
              'utf8',
            );

            const ended = await execFileAsync(
              process.execPath,
              ['--preserve-symlinks-main', join(directory.path, 'src', 'build.ts',),],
              {
                cwd: PACKAGE_FOLDER,
                encoding: 'utf8',
                timeout: BUILD_TIMEOUT_MS,
              },
            );

            const indexHtmlPath = join(directory.path, 'dist', 'final', 'index.html',);
            expect(ended.stderr,).toContain('[doodle-widget] wrote',);
            expect(existsSync(indexHtmlPath,),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
