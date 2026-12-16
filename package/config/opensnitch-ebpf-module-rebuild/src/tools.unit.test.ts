// Unit tests for the command runner, the shim and package extraction, staging and installation, and the log
// and plain failure messages.

import {
  access,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  appendLog,
  buildArguments,
  createStageDirectory,
  createUnameShim,
  extractPackage,
  installStagedObjects,
  localTimestamp,
  missingBcInOutput,
  missingStagedObjects,
  NO_EXIT_STATUS,
  packageFileFromListing,
  packageListArguments,
  recordFailure,
  removeTemporaryDirectory,
  runCommand,
  runMakepkgAsUser,
  stagedObjectDirectory,
  unameShimText,
} from '../dist/final/node/index.mjs';
import {
  makeFixture,
  writeObjects,
} from './fixture.ts';

/**
 Reports whether a path exists.

 @param path - the path to check

 @returns whether it exists
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (_error) {
    return false;
  }
}

/**
 Reports whether a promise failed.

 @param call - the promise to await

 @returns whether it threw
 */
async function failed(call: Promise<unknown>,): Promise<boolean> {
  try {
    await call;
    return false;
  }
  catch (_error) {
    return true;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: runCommand.name,
      children: [
        it({
          name: 'reports success, failure, a missing program and captured output',
          fn: async function runsCommands() {
            expect(await runCommand({
              program: '/usr/bin/true',
              args: [],
            },),).toEqual({
              ok: true,
              status: 0,
              output: '',
            },);
            expect(await runCommand({
              program: '/usr/bin/false',
              args: [],
            },),).toEqual({
              ok: false,
              status: 1,
              output: '',
            },);
            expect(await runCommand({
              program: '/usr/bin/cat',
              args: [],
              input: 'hello\n',
            },),).toEqual({
              ok: true,
              status: 0,
              output: 'hello\n',
            },);
            expect(await runCommand({
              program: '/no/such/program',
              args: [],
            },),).toMatchObject({
              ok: false,
              status: NO_EXIT_STATUS,
            },);
          },
        },),
      ],
    },),
    describe({
      name: createUnameShim.name,
      children: [
        it({
          name: 'writes an executable shim naming the release and removes its folder afterwards',
          fn: async function writesShim() {
            await using fixture = await makeFixture({},);
            expect(unameShimText({
              release: fixture.release,
            },),).toContain(fixture.release,);
            /**
             The shim directory's path.
             */
            const shimDir = await createUnameShim({
              release: fixture.release,
              temporaryRoot: fixture.paths.temporaryRoot,
            },);
            expect(await readFile(join(shimDir, 'uname',), 'utf8',),).toContain(`printf '%s\\n' '${fixture.release}'`,);
            await removeTemporaryDirectory({
              directory: shimDir,
            },);
            expect(await exists(shimDir,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: packageFileFromListing.name,
      children: [
        it({
          name: 'returns an absolute line, resolves a relative one and answers absence for no line',
          fn: async function readsListing() {
            expect(packageFileFromListing({
              output: '/a/b.pkg.tar.zst\n',
              recipeDir: '/r',
            },),).toEqual({
              found: true,
              value: '/a/b.pkg.tar.zst',
            },);
            expect(packageFileFromListing({
              output: 'b.pkg.tar.zst\n',
              recipeDir: '/r',
            },),).toEqual({
              found: true,
              value: '/r/b.pkg.tar.zst',
            },);
            expect(packageFileFromListing({
              output: '\n',
              recipeDir: '/r',
            },),).toEqual({
              found: false,
            },);
            expect(buildArguments(),).toContain('--holdver',);
            expect(packageListArguments(),).toEqual(['--packagelist',],);
          },
        },),
      ],
    },),
    describe({
      name: runMakepkgAsUser.name,
      children: [
        it({
          name: 'runs through runuser with the shim, home, new tree and standard path in its environment',
          fn: async function buildsAsUser() {
            await using fixture = await makeFixture({},);
            /**
             The stand-in build answer.
             */
            const result = await runMakepkgAsUser({
              buildUser: 'builder',
              home: '/var/tmp/builder-home',
              recipeDir: fixture.recipeDir,
              treeDir: '/new/tree',
              shimDir: '/shim',
              args: buildArguments(),
              run: fixture.run,
            },);
            expect(result.ok,).toBe(true,);
            /**
             The first command the runner saw.
             */
            const [command,] = fixture.commands;
            expect(command?.program,).toBe('/usr/bin/runuser',);
            expect(command?.args,).toContain('KERNEL_DIR=/new/tree',);
            expect(command?.args,).toContain('PATH=/shim:/usr/local/sbin:/usr/local/bin:/usr/bin:/usr/sbin:/bin:/sbin',);
            expect(command?.cwd,).toBe(fixture.recipeDir,);
          },
        },),
      ],
    },),
    describe({
      name: extractPackage.name,
      children: [
        it({
          name: 'extracts into the stage and verifies the staged objects name the release',
          fn: async function extracts() {
            await using fixture = await makeFixture({},);
            /**
             The short-lived extraction folder.
             */
            const stageDir = await createStageDirectory({
              temporaryRoot: fixture.paths.temporaryRoot,
            },);
            /**
             What the stand-in `bsdtar` answered.
             */
            const result = await extractPackage({
              packageFile: '/pkg.tar.zst',
              stageDir,
              run: fixture.run,
            },);
            expect(result.ok,).toBe(true,);
            expect(fixture.commands[0]?.program,).toBe('/usr/bin/bsdtar',);
            expect(stagedObjectDirectory({
              stageDir,
            },),).toBe(join(stageDir, 'usr', 'lib', 'opensnitchd', 'ebpf',),);
            expect(await missingStagedObjects({
              stageDir,
              release: fixture.release,
            },),).toEqual([],);
            await removeTemporaryDirectory({
              directory: stageDir,
            },);
          },
        },),
      ],
    },),
    describe({
      name: installStagedObjects.name,
      children: [
        it({
          name: 'replaces every installed object with the staged one',
          fn: async function replacesObjects() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            /**
             The extraction folder holding the new objects.
             */
            const stageDir = await createStageDirectory({
              temporaryRoot: fixture.paths.temporaryRoot,
            },);
            await writeObjects({
              objectDir: stagedObjectDirectory({
                stageDir,
              },),
              release: fixture.release,
            },);
            await installStagedObjects({
              stageDir,
              objectDir: fixture.paths.objectDir,
            },);
            expect(await readFile(join(fixture.paths.objectDir, 'opensnitch-procs.o',), 'utf8',),).toContain(fixture.release,);
            await removeTemporaryDirectory({
              directory: stageDir,
            },);
          },
        },),
        it({
          name: 'keeps the old objects when a staged object is missing',
          fn: async function keepsOld() {
            await using fixture = await makeFixture({
              installedRelease: 'old-release',
            },);
            /**
             The extraction folder holding no objects at all.
             */
            const stageDir = await createStageDirectory({
              temporaryRoot: fixture.paths.temporaryRoot,
            },);
            expect(
              await failed(installStagedObjects({
                stageDir,
                objectDir: fixture.paths.objectDir,
              },),),
            ).toBe(true,);
            expect(await readFile(join(fixture.paths.objectDir, 'opensnitch-procs.o',), 'utf8',),).toContain('old-release',);
            await removeTemporaryDirectory({
              directory: stageDir,
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'logging and plain messages',
      children: [
        it({
          name: 'writes timestamped entries and returns the hook or manual exit status',
          fn: async function writesLog() {
            await using fixture = await makeFixture({},);
            /**
             The text a caller would see.
             */
            const said: string[] = [];
            expect(localTimestamp(),).toContain('T',);
            await appendLog({
              paths: fixture.paths,
              timestamp: '2026-12-15T12:00:00-05:00',
              headline: 'test entry',
              lines: ['first line',],
              details: 'detail text',
            },);
            /**
             The failure outcome in hook mode.
             */
            const hook = await recordFailure({
              paths: fixture.paths,
              say: function records(line: string,): void {
                said.push(line,);
              },
              now: function fixedTime(): string {
                return '2026-12-15T12:00:00-05:00';
              },
              headline: 'test failure',
              message: 'line one\nline two',
              details: 'the output',
              manual: false,
            },);
            expect(hook.exitCode,).toBe(0,);
            expect(said,).toEqual(['line one\nline two',],);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain('test entry',);
            expect(await readFile(fixture.paths.logPath, 'utf8',),).toContain('test failure',);
            /**
             The failure outcome in manual mode.
             */
            const manual = await recordFailure({
              paths: fixture.paths,
              say: function records(line: string,): void {
                said.push(line,);
              },
              now: function fixedTime(): string {
                return '2026-12-15T12:00:00-05:00';
              },
              headline: 'test failure',
              message: 'line one',
              details: '',
              manual: true,
            },);
            expect(manual.exitCode,).toBe(1,);
            expect(missingBcInOutput({
              output: '==> ERROR: Could not resolve all dependencies.\nMissing dependencies:\n  -> bc\n',
            },),).toBe(true,);
            expect(missingBcInOutput({
              output: '==> Missing dependencies:\n  -> bc\n==> ERROR: Could not resolve all dependencies.\n',
            },),).toBe(true,);
            expect(missingBcInOutput({
              output: 'Missing dependencies:\n  -> clang\n',
            },),).toBe(false,);
            expect(missingBcInOutput({
              output: 'build failed\n',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'creates the log folder when it is absent',
          fn: async function writesFolder() {
            await using fixture = await makeFixture({},);
            expect(
              await failed(appendLog({
                paths: {
                  ...fixture.paths,
                  logPath: join(fixture.paths.temporaryRoot, 'nested', 'log',),
                },
                timestamp: '2026-12-15T12:00:00-05:00',
                headline: 'nested',
                lines: [],
              },),),
            ).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
