/**
 Starts the built `pants-build` command as a person or a task does, on a disposable repository, and reads the file it
 wrote and what it printed. It starts no other program.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  cp,
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Constants

/**
 Built command the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/generate.mjs', import.meta.url,),);

/**
 Folder of the built command, which a copy of it brings along.
 */
const BUILT_FOLDER = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);

/**
 Lockfile of the fixture: a store dependency of the root, and a package that links another.
 */
const LOCK_TEXT = `lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      '@demo/dep':
        specifier: 1.2.3
        version: 1.2.3
  package/demo/ts:
    dependencies:
      '@monochromatic-dev/config-typescript':
        specifier: 'workspace:*'
        version: link:../../config/typescript
  package/config/typescript:
    dependencies: {}
`;

/**
 The manifest that lockfile gives.
 */
const MANIFEST_TEXT = `${
  JSON.stringify(
    {
      packages: {
        '.': { '@demo/dep': { kind: 'store', version: '1.2.3', }, },
        'package/config/typescript': {},
        'package/demo/ts': {
          '@monochromatic-dev/config-typescript': { kind: 'workspace', path: 'package/config/typescript', },
        },
      },
    },
    undefined,
    2,
  )
}\n`;

/**
 Exit status of a command line the command cannot act on.
 */
const USAGE_STATUS = 2;

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

//endregion Constants

//region Helpers

/**
 Write a disposable repository holding the lockfile.

 @param root - folder that becomes the repository

 @example
 ```ts
 await writeRepository('/a/disposable/folder');
 ```
 */
async function writeRepository(root: string,): Promise<void> {
  await mkdir(root, { recursive: true, },);
  await Promise.all([
    writeFile(join(root, 'pants.toml',), '[GLOBAL]\n', 'utf8',),
    writeFile(join(root, 'pnpm-lock.yaml',), LOCK_TEXT, 'utf8',),
  ],);
}

/**
 Start a command file and read how it ended.

 @param command - command file

 @param args - command-line arguments

 @param cwd - folder it is started in

 @returns exit status and both streams

 @example
 ```ts
 await startCommand({ command: COMMAND_PATH, args: ['--check'], cwd: '/a/folder' });
 ```
 */
async function startCommand({
  command,
  args,
  cwd,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The started command, with no program on its `PATH`.
   */
  const child = spawn(process.execPath, [command, ...args,], {
    cwd,
    env: {
      HOME: cwd,
      PATH: '',
      TMPDIR: cwd,
    },
    stdio: ['ignore', 'pipe', 'pipe',],
    timeout: COMMAND_DEADLINE_MS,
  },);
  /**
   Arguments of the close event, of which the first is the exit status.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   What it printed and how it ended, read together so a full pipe never holds it.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
  };
}

//endregion Helpers

await describe({
  name: 'the started pants-build command',
  children: [
    it({
      name: 'writes the manifest of the repository named by --root, then finds that it matches',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-build-started-', },);
        await writeRepository(folder.path,);
        const written = await startCommand({
          command: COMMAND_PATH,
          args: ['--write', '--sandbox-deps-only', '--root', folder.path,],
          cwd: folder.path,
        },);
        expect(written.stderr,).toBe('',);
        expect(written.stdout,).toBe('wrote sandbox-deps.json\n',);
        expect(written.status,).toBe(0,);
        expect(await readFile(join(folder.path, 'sandbox-deps.json',), 'utf8',),).toBe(MANIFEST_TEXT,);
        const checked = await startCommand({
          command: COMMAND_PATH,
          args: ['check', '--root', folder.path,],
          cwd: folder.path,
        },);
        expect(checked.stderr,).toBe('',);
        expect(checked.stdout,).toBe('sandbox-deps.json matches the manifest built from pnpm-lock.yaml\n',);
        expect(checked.status,).toBe(0,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'names a manifest that differs from the lockfile, exits 1 and leaves it as it is',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-build-started-', },);
        await writeRepository(folder.path,);
        await writeFile(join(folder.path, 'sandbox-deps.json',), '{}\n', 'utf8',);
        const { status, stdout, stderr, } = await startCommand({
          command: COMMAND_PATH,
          args: ['--check', '--root', folder.path,],
          cwd: folder.path,
        },);
        expect(stderr,).toBe(
          'sandbox-deps.json differs from the manifest built from pnpm-lock.yaml:\ndiffers: sandbox-deps.json\nrun `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps` to write it\n',
        );
        expect(stdout,).toBe('',);
        expect(status,).toBe(1,);
        expect(await readFile(join(folder.path, 'sandbox-deps.json',), 'utf8',),).toBe('{}\n',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'asks for a mode, exits 2 and writes nothing when given none',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-build-started-', },);
        await writeRepository(folder.path,);
        const { status, stderr, } = await startCommand({
          command: COMMAND_PATH,
          args: ['--root', folder.path,],
          cwd: folder.path,
        },);
        expect(stderr,).toBe('choose --write, --check, or a write or check subcommand\n',);
        expect(status,).toBe(USAGE_STATUS,);
        expect((await readdir(folder.path,)).toSorted(),).toEqual(['pants.toml', 'pnpm-lock.yaml',],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'works on the repository that holds the program, not the folder it is started in, without --root',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'pants-build-started-', },);
        /**
         Repository the copy of the built command stands in.
         */
        const repository = join(folder.path, 'repository',);
        /**
         Another repository the command is started in, which it must leave alone.
         */
        const elsewhere = join(folder.path, 'elsewhere',);
        /**
         Where the copy of the built command stands, as it does in this repository.
         */
        const installed = join(repository, 'package', 'monorepo-task', 'pants-build', 'dist', 'final', 'node',);
        await Promise.all([writeRepository(repository,), writeRepository(elsewhere,),],);
        await cp(BUILT_FOLDER, installed, { recursive: true, },);
        const { status, stdout, stderr, } = await startCommand({
          command: join(installed, 'generate.mjs',),
          args: ['write', '--sandbox-deps-only',],
          cwd: elsewhere,
        },);
        expect(stderr,).toBe('',);
        expect(stdout,).toBe('wrote sandbox-deps.json\n',);
        expect(status,).toBe(0,);
        expect(await readFile(join(repository, 'sandbox-deps.json',), 'utf8',),).toBe(MANIFEST_TEXT,);
        expect(await readdir(elsewhere,),).not.toContain('sandbox-deps.json',);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
