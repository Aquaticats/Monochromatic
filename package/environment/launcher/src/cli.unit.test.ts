/**
 Exercises the committed launcher bundle and its TypeScript source in disposable checkouts without Mise.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  writeGitMarker,
  writeJsonFile,
  writeRepositoryDeclaration,
} from './fixture.ts';

//region Constants

/**
 Committed launcher bundle under test.
 */
const CLI = fileURLToPath(
  new URL('../bundle/node/bin.mjs', import.meta.url,),
);

/**
 TypeScript source the committed launcher bundle is built from.
 */
const SOURCE_CLI = fileURLToPath(
  new URL('./bin/launcher.ts', import.meta.url,),
);

/**
 Directory holding the Node executable, kept on a fixture PATH instead of Mise.
 */
const NODE_DIRECTORY = join(process.execPath, '..',);

/**
 Fixture PATH entries after the launcher removes duplicates.
 */
const INHERITED_PATH_ENTRIES: readonly string[] = Array.from(
  new Set([NODE_DIRECTORY, '/usr/bin', '/bin',],),
);

//endregion Constants

//region Helpers

/**
 Runs a launcher CLI in a fixture checkout.

 @param options - fixture root, environment, arguments and CLI file

 @returns spawnSync result

 @example
 ```ts
 const result = runCli({ root, env: { HOME: root, PATH: NODE_DIRECTORY }, argv: ['--help'], cli: CLI });
 ```
 */
function runCli(
  { root, env, argv, cli = CLI, }: {
    readonly root: string;
    readonly env: NodeJS.ProcessEnv;
    readonly argv: readonly string[];
    readonly cli?: string;
  },
) {
  return spawnSync(
    process.execPath,
    [cli, ...argv,],
    {
      cwd: root,
      encoding: 'utf8',
      env: {
        HOME: join(root, 'home',),
        MONOCHROMATIC_LOG_FILE: 'off',
        PATH: `${NODE_DIRECTORY}:/usr/bin:/bin`,
        ...env,
      },
    },
  );
}

/**
 Creates a disposable checkout fixture with the committed declaration.

 @param options - fixture prefix and optional declaration contents

 @returns disposable directory

 @example
 ```ts
 await using dir = await createFixture({ prefix: 'launcher-cli-' });
 ```
 */
async function createFixture(
  { prefix, pathEntries = ['.cache/chromapm-bin',], variables = {}, }: {
    readonly prefix: string;
    readonly pathEntries?: readonly string[];
    readonly variables?: Readonly<Record<string, string>>;
  },
) {
  const dir = await mkdtempDisposable(join(scratchRoot(), prefix,),);
  await writeGitMarker({ dir: dir.path, },);
  await writeRepositoryDeclaration({
    root: dir.path,
    pathEntries,
    variables,
  },);
  return dir;
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: 'launcher CLI',
      children: [
        it({
          name: 'runs exec -- node --version in a clean checkout without Mise',
          fn: async () => {
            await using dir = await createFixture({
              prefix: 'launcher-cli-version-',
            },);
            const result = runCli({
              root: dir.path,
              env: {},
              argv: ['exec', '--', 'node', '--version',],
            },);
            expect(result.status,).toBe(0,);
            expect(result.stdout,).toBe(`${process.version}\n`,);
            expect(result.stderr,).toBe('',);
          },
        },),
        it({
          name: 'passes declared PATH entries and variables to the child',
          fn: async () => {
            await using dir = await createFixture({
              prefix: 'launcher-cli-env-',
              variables: {
                FROM_ROOT: 'root-value',
                HOME_VALUE: '{{home}}/x',
              },
            },);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/package-bin-dirs.json',
              value: ['package/a/b/node_modules/.bin',],
            },);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/chromapm.env.json',
              value: { RUSTUP_TOOLCHAIN: 'nightly-2026-12-19', },
            },);
            const result = runCli({
              root: dir.path,
              env: {},
              argv: [
                'exec',
                '--',
                'node',
                '--eval',
                'console.log(JSON.stringify({ path: process.env.PATH, fromRoot: process.env.FROM_ROOT, homeValue: process.env.HOME_VALUE, toolchain: process.env.RUSTUP_TOOLCHAIN }))',
              ],
            },);
            expect(result.status,).toBe(0,);
            const observed = JSON.parse(result.stdout,) as {
              readonly path: string;
              readonly fromRoot: string;
              readonly homeValue: string;
              readonly toolchain: string;
            };
            expect(observed.path.split(':',),).toEqual([
              join(dir.path, '.cache/chromapm-bin',),
              join(dir.path, 'package/a/b/node_modules/.bin',),
              ...INHERITED_PATH_ENTRIES,
            ],);
            expect(observed.fromRoot,).toBe('root-value',);
            expect(observed.homeValue,).toBe(`${join(dir.path, 'home',)}/x`,);
            expect(observed.toolchain,).toBe('nightly-2026-12-19',);
          },
        },),
        it({
          name: 'returns the child exit status',
          fn: async () => {
            await using dir = await createFixture({ prefix: 'launcher-cli-exit-', },);
            const result = runCli({
              root: dir.path,
              env: {},
              argv: ['exec', '--', 'node', '--eval', 'process.exit(7)',],
            },);
            expect(result.status,).toBe(7,);
          },
        },),
        it({
          name: 'prints shell assignments for bash and fish',
          fn: async () => {
            await using dir = await createFixture({
              prefix: 'launcher-cli-shell-',
              variables: { SLINT_EMIT_DEBUG_INFO: '1', },
            },);
            const bash = runCli({
              root: dir.path,
              env: {},
              argv: ['shell', '--shell', 'bash',],
            },);
            expect(bash.status,).toBe(0,);
            expect(bash.stdout,).toBe(
              `export PATH='${join(dir.path, '.cache/chromapm-bin',)}:${INHERITED_PATH_ENTRIES.join(':',)}'\n`
                + "export SLINT_EMIT_DEBUG_INFO='1'\n",
            );
            const fish = runCli({
              root: dir.path,
              env: {},
              argv: ['shell', '--shell=fish',],
            },);
            expect(fish.status,).toBe(0,);
            expect(fish.stdout,).toContain("set -gx SLINT_EMIT_DEBUG_INFO '1'\n",);
          },
        },),
        it({
          name: 'prints usage for help and exits 0',
          fn: async () => {
            await using dir = await createFixture({ prefix: 'launcher-cli-help-', },);
            const result = runCli({
              root: dir.path,
              env: {},
              argv: ['--help',],
            },);
            expect(result.status,).toBe(0,);
            expect(result.stdout,).toContain('usage: launcher exec --',);
          },
        },),
        it({
          name: 'exits 2 with usage on malformed command lines',
          fn: async () => {
            await using dir = await createFixture({ prefix: 'launcher-cli-usage-', },);
            const result = runCli({
              root: dir.path,
              env: {},
              argv: ['exec', 'node',],
            },);
            expect(result.status,).toBe(2,);
            expect(result.stderr,).toContain('exec requires -- before the program name',);
            expect(result.stderr,).toContain('usage: launcher exec --',);
          },
        },),
        it({
          name: 'exits 1 with a diagnostic when a declaration is missing or unsafe',
          fn: async () => {
            await using missing = await mkdtempDisposable(join(scratchRoot(), 'launcher-cli-missing-',),);
            await writeGitMarker({ dir: missing.path, },);
            const missingResult = runCli({
              root: missing.path,
              env: {},
              argv: ['exec', '--', 'node', '--version',],
            },);
            expect(missingResult.status,).toBe(1,);
            expect(missingResult.stderr,).toContain('is missing',);
            await using unsafe = await createFixture({ prefix: 'launcher-cli-unsafe-', },);
            await chmod(
              join(
                unsafe.path,
                'package/environment/launcher/repository-declaration.json',
              ),
              0o666,
            );
            const unsafeResult = runCli({
              root: unsafe.path,
              env: {},
              argv: ['exec', '--', 'node', '--version',],
            },);
            expect(unsafeResult.status,).toBe(1,);
            expect(unsafeResult.stderr,).toContain('writable by group or others',);
          },
        },),
        it({
          name: 'exits 127 when the program cannot be found',
          fn: async () => {
            await using dir = await createFixture({ prefix: 'launcher-cli-not-found-', },);
            const result = runCli({
              root: dir.path,
              env: {},
              argv: ['exec', '--', 'program-that-does-not-exist-xyz',],
            },);
            expect(result.status,).toBe(127,);
            expect(result.stderr,).toContain('launcher: cannot start',);
          },
        },),
        it({
          name: 'runs the TypeScript source and the committed bundle with the same output, errors and status',
          fn: async () => {
            await using dir = await createFixture({
              prefix: 'launcher-cli-both-',
              variables: { SLINT_EMIT_DEBUG_INFO: '1', },
            },);
            /**
             Command lines whose output, errors and status the source and the bundle must share.
             */
            const commandLines: readonly (readonly string[])[] = [
              ['exec', '--', 'node', '--version',],
              ['exec', '--', 'node', '--eval', 'process.exit(7)',],
              ['exec', '--', 'node', '--eval', 'console.error("child error"); process.exit(3)',],
              ['shell', '--shell', 'bash',],
              ['shell', '--shell=fish',],
              ['--help',],
              ['exec', 'node',],
              ['exec', '--', 'program-that-does-not-exist-xyz',],
            ];
            for (const argv of commandLines) {
              /**
               What starting the TypeScript source gave.
               */
              const fromSource = runCli({
                root: dir.path,
                env: {},
                argv,
                cli: SOURCE_CLI,
              },);
              /**
               What starting the committed bundle gave.
               */
              const fromBundle = runCli({
                root: dir.path,
                env: {},
                argv,
              },);
              expect(
                {
                  status: fromBundle.status,
                  stdout: fromBundle.stdout,
                  stderr: fromBundle.stderr,
                },
                `argv ${JSON.stringify(argv,)}`,
              ).toEqual({
                status: fromSource.status,
                stdout: fromSource.stdout,
                stderr: fromSource.stderr,
              },);
            }
            await using missing = await mkdtempDisposable(join(scratchRoot(), 'launcher-cli-both-missing-',),);
            await writeGitMarker({ dir: missing.path, },);
            /**
             What each CLI gave for a checkout with no declaration.
             */
            const missingArgv = ['exec', '--', 'node', '--version',];
            const sourceMissing = runCli({
              root: missing.path,
              env: {},
              argv: missingArgv,
              cli: SOURCE_CLI,
            },);
            const bundleMissing = runCli({
              root: missing.path,
              env: {},
              argv: missingArgv,
            },);
            expect(bundleMissing.status,).toBe(1,);
            expect(
              {
                status: bundleMissing.status,
                stdout: bundleMissing.stdout,
                stderr: bundleMissing.stderr,
              },
            ).toEqual({
              status: sourceMissing.status,
              stdout: sourceMissing.stdout,
              stderr: sourceMissing.stderr,
            },);
          },
        },),
      ],
    },),
  ],
},);
