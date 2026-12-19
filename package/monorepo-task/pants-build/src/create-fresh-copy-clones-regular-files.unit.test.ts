/**
 The fresh copy asks `copyFile` to clone regular files' blocks where the
 filesystem supports copy-on-write, falling back to a byte copy otherwise.
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */

import { constants, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  createRequire,
  syncBuiltinESMExports,
} from 'node:module';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createFreshCopy,
  removeFreshCopy,
} from '../dist/final/node/index.mjs';

/**
 Write one fixture file, creating parent folders.

 @param root - fixture root

 @param relativePath - path under the root

 @param text - file content
 */
async function writeFixtureFile(root: string, relativePath: string, text: string,): Promise<void> {
  /**
   absolute file path.
   */
  const absolute = join(root, relativePath,);
  await mkdir(join(absolute, '..',), { recursive: true, },);
  await writeFile(absolute, text,);
}

/**
 Create a minimal committed repository with one package whose build output can
 be copied.

 @returns fixture root, work directory and the build output path
 */
async function makeFixture(): Promise<{
  readonly root: string;
  readonly workDir: string;
  readonly outputPath: string;
}> {
  const fixture = await mkdtempDisposable(join(scratchRoot(), 'pants-clone-fixture-',),);
  const work = await mkdtempDisposable(join(scratchRoot(), 'pants-clone-work-',),);
  const root = fixture.path;
  await writeFixtureFile(root, 'pants.toml', '[GLOBAL]\npants_version = "2.33.2"\n',);
  await mkdir(join(root, 'node_modules',), { recursive: true, },);
  await writeFixtureFile(root, 'pnpm-lock.yaml', "lockfileVersion: '9.0'\nimporters:\n  .:\n",);
  await writeFixtureFile(root, 'mise.toml', '[tasks.root]\nrun = "node root.js"\n',);
  await writeFixtureFile(root, 'package/demo/ts/mise.toml', '[tasks.build]\nrun = "node build.js"\n',);
  const outputPath = join(root, 'package/demo/ts/dist/copied.txt',);
  await writeFixtureFile(root, 'package/demo/ts/dist/copied.txt', 'prebuilt\n',);
  async function runGit(args: readonly string[],): Promise<void> {
    const { spawn } = await import('node:child_process');
    const child = spawn(standingGitProgram, [...args,], {
      cwd: root,
      env: fixtureGitEnvironment(),
      stdio: ['ignore', 'ignore', 'pipe',],
    },);
    const stderrChunks: string[] = [];
    child.stderr?.on('data', function collect(chunk: Buffer,): void {
      stderrChunks.push(chunk.toString('utf8',),);
    },);
    const status = await new Promise<number | null>(function wait(resolve,) {
      child.once('error', function onError(): void {
        resolve(null,);
      },);
      child.once('close', function onClose(code: number | null,): void {
        resolve(code,);
      },);
    },);
    if (status !== 0) {
      throw new Error(`git ${args.join(' ',)} failed: ${stderrChunks.join('',)}`,);
    }
  }
  await runGit(['init', '--quiet',],);
  await runGit(['add', '--',
    'pants.toml',
    'pnpm-lock.yaml',
    'mise.toml',
    'package/demo/ts/mise.toml',
  ],);
  await runGit([
    '-c',
    'user.name=Fixture',
    '-c',
    'user.email=fixture@example.invalid',
    'commit',
    '--quiet',
    '-m',
    'fixture',
    '--',
    'pants.toml',
    'pnpm-lock.yaml',
    'mise.toml',
    'package/demo/ts/mise.toml',
  ],);
  return {
    root,
    workDir: work.path,
    outputPath,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: createFreshCopy.name,
      children: [
        it({
          name: 'copies regular files with COPYFILE_FICLONE',
          fn: async () => {
            const fixture = await makeFixture();
            const destRoot = join(fixture.workDir, 'clone-copy',);
            /**
             CommonJS view of `node:fs/promises` whose copy function can record its mode.
             */
            const fsPromises = createRequire(import.meta.url,)('node:fs/promises',) as {
              copyFile: (source: string, destination: string, mode?: number,) => Promise<void>;
            };
            const originalCopyFile = fsPromises.copyFile;
            const copyUsedCloneFlag: boolean[] = [];
            fsPromises.copyFile = async function recordCopyMode(
              source: string,
              destination: string,
              mode?: number,
            ): Promise<void> {
              if (source === fixture.outputPath) {
                copyUsedCloneFlag.push(mode === constants.COPYFILE_FICLONE,);
              }
              await originalCopyFile(source, destination, mode,);
            };
            syncBuiltinESMExports();
            await using restoreCopyFile = {
              [Symbol.asyncDispose]: async function restore(): Promise<void> {
                fsPromises.copyFile = originalCopyFile;
                syncBuiltinESMExports();
              },
            };
            await using removeCopy = {
              [Symbol.asyncDispose]: async function remove(): Promise<void> {
                await removeFreshCopy({ destRoot, },);
              },
            };
            await createFreshCopy({
              sourceRoot: fixture.root,
              destRoot,
              packagePaths: ['package/demo/ts',],
            },);
            const copied = await readFile(
              join(destRoot, 'package/demo/ts/dist/copied.txt',),
              'utf8',
            );
            expect(copied,).toBe('prebuilt\n',);
            expect(copyUsedCloneFlag,).toEqual([true,],);
          },
        },),
      ],
    },),
  ],
},);
