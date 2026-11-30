/**
 Bringing the built files of a checkout's plugins up to the commit it stands at, against a checkout made for one test and a command
 runner that answers instead of asking the machine.

 Every case here is a state that a merge leaves: no record at all, a record of the commit the checkout still stands at, a commit that
 touched no bundle, a build that fails, a manifest no reader can read, and another start that is already refreshing.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CLAIM_WAIT_SECONDS,
  REFRESH_FOLDER_NAME,
  STAMP_FILE_NAME,
  type PiPluginsRefresh,
  bringTheBuiltFilesOfThePiPluginsUpToDate,
  stampIn,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The folder every fixture checkout is made under, which is this account's own scratch and not the system's temporary folder.
 */
const SCRATCH_ROOT = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The prefix of one fixture checkout's folder, so a reader of the scratch root knows what made it.
 */
const CHECKOUT_FOLDER_PREFIX = 'pi-plugin-built-files-';

/**
 A commit the fixtures call the first one main stood at.
 */
const FIRST_HEAD = '1'.repeat(40,);

/**
 A commit the fixtures call the one a merge landed.
 */
const SECOND_HEAD = '2'.repeat(40,);

/**
 The manifest of the plugin one fixture owes a build, which names a built file.
 */
const MANIFEST = JSON.stringify({
  name: '@monochromatic-dev/pi-plugin-stand-in-plugin',
  pi: { extensions: ['./dist/final/node/index.mjs',], },
},);

/**
 The name of that plugin's folder.
 */
const PLUGIN_NAME = 'stand-in-plugin';

/**
 What the stand-in build writes, which is the bytes a start would load.
 */
const BUILT_TEXT = 'stand-in-version: second\n';

//endregion Constants

//region The fixture

/**
 One fixture checkout, and what its commands answer.
 */
type Fixture = {
  /**
   The checkout's own folder, which the refresh reads and writes.
   */
  readonly mainCheckout: string;

  /**
   The commit `git rev-parse HEAD` answers, which a case changes to stand for a merge.
   */
  head: string;

  /**
   The paths `git diff --name-only` answers, which a case changes to say what a commit touched.
   */
  changed: readonly string[];

  /**
   Whether the stand-in build fails instead of writing the file.
   */
  buildFails: boolean;

  /**
   Every command the refresh ran, in the order it ran them, which is how a case says what it did not do.
   */
  readonly commands: string[];
};

/**
 Makes a fixture checkout holding one plugin package that owes a build, and no record of any refresh.

 @param holdsAPluginFolder - whether the checkout holds the folder of plugin packages at all, which a checkout of another shape does
 not

 @returns the fixture, whose folder is removed when the test's scope ends

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture({ holdsAPluginFolder = true, }: { readonly holdsAPluginFolder?: boolean } = {},): Promise<
  Fixture & AsyncDisposable
> {
  await mkdir(SCRATCH_ROOT, { recursive: true, },);
  /**
   The checkout this test reads and writes, made fresh so no earlier case's record or claim reaches it.
   */
  const checkout = await mkdtempDisposable(join(SCRATCH_ROOT, CHECKOUT_FOLDER_PREFIX,),);
  if (holdsAPluginFolder) {
    /**
     The folder of the one plugin package it holds.
     */
    const packageFolder = join(
      checkout.path,
      'package',
      'pi-plugin',
      PLUGIN_NAME,
    );
    await mkdir(packageFolder, { recursive: true, },);
    await writeFile(join(packageFolder, 'package.json',), MANIFEST, 'utf8',);
  }
  return {
    mainCheckout: checkout.path,
    head: FIRST_HEAD,
    changed: ['package/pi-plugin/stand-in-plugin/src/index.ts',],
    buildFails: false,
    commands: [],
    [Symbol.asyncDispose]: async function removeTheCheckout(): Promise<void> {
      /**
       The same folder, named on its own so the disposal does not read what the fixture still holds.
       */
      const folder = checkout.path;
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The command runner a case gives the refresh, which answers git's two questions from the fixture and makes the build's file itself.

 @param fixture - the checkout the answers come from

 @returns a runner that asks the machine nothing

 @example
 ```ts
 const run = runnerFor({ fixture, });
 ```
 */
function runnerFor({ fixture, }: { readonly fixture: Fixture },) {
  return async function runOneCommand(request: {
    readonly command: string;
    readonly words: readonly string[];
    readonly folder?: string;
  },): Promise<{
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  }> {
    fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
    if ((request.command === 'git') && (request.words.at(0,) === 'rev-parse')) {
      return {
        status: 0,
        stdout: `${fixture.head}\n`,
        stderr: '',
      };
    }
    if ((request.command === 'git') && (request.words.at(0,) === 'diff')) {
      return {
        status: 0,
        stdout: `${fixture.changed.join('\n',)}${fixture.changed.length === 0 ? '' : '\n'}`,
        stderr: '',
      };
    }
    if (fixture.buildFails) {
      return {
        status: 1,
        stdout: '',
        stderr: 'ERROR Build failed with 1 error:\n[TSCONFIG_ERROR] Failed to load tsconfig\n',
      };
    }
    /**
     The built folder the stand-in bundler writes into.
     */
    const builtFolder = join(
      request.folder ?? '/nowhere',
      'dist',
      'final',
      'node',
    );
    await mkdir(builtFolder, { recursive: true, },);
    await writeFile(join(builtFolder, 'index.mjs',), BUILT_TEXT, 'utf8',);
    return {
      status: 0,
      stdout: '',
      stderr: '',
    };
  };
}

/**
 How many commands a fixture's runner was asked to run that were builds, which is what a case counts to say a file was not built
 again.

 @param fixture - the checkout whose commands are counted

 @returns how many of them were the bundler's

 @example
 ```ts
 const builds = buildCountOf({ fixture, });
 ```
 */
function buildCountOf({ fixture, }: { readonly fixture: Fixture },): number {
  return fixture.commands.filter(function isNotGit(command: string,): boolean {
    return !command.startsWith('git ',);
  },).length;
}

/**
 The lines of a refresh, as one text a case reads.

 @param refresh - what the refresh answered

 @returns its lines joined by a line break

 @example
 ```ts
 const said = linesOf({ refresh, });
 ```
 */
function linesOf({ refresh, }: { readonly refresh: PiPluginsRefresh },): string {
  return refresh.lines.join('\n',);
}

//endregion The fixture

await describe({
  name: '',
  children: [
    describe({
      name: bringTheBuiltFilesOfThePiPluginsUpToDate.name,
      children: [
        it({
          name: 'builds the plugin of a checkout that holds no record, and keeps the record of what the file now holds',
          fn: async () => {
            await using fixture = await makeFixture();

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(refresh.rebuilt,).toStrictEqual([PLUGIN_NAME,],);
            expect(refresh.failed,).toStrictEqual([],);
            expect(refresh.current,).toBe(true,);
            expect(refresh.head,).toBe(FIRST_HEAD,);
            expect(linesOf({ refresh, },),).toContain('1 of 1',);
            expect(buildCountOf({ fixture, },),).toBe(1,);
            /**
             The record the refresh left, which the next start reads instead of building.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp?.head,).toBe(FIRST_HEAD,);
            expect(record.stamp?.files[PLUGIN_NAME],).toHaveLength(64,);
          },
        },),
        it({
          name: 'builds nothing and says nothing when the record already names the commit the checkout stands at',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, },);
            await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);

            expect(refresh.lines,).toStrictEqual([],);
            expect(buildCountOf({ fixture, },),).toBe(1,);
          },
        },),
        it({
          name: 'records a commit that touched no source a bundle is made from, and builds nothing',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, },);
            await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);
            fixture.head = SECOND_HEAD;
            fixture.changed = [];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);

            expect(refresh.lines,).toStrictEqual([],);
            expect(buildCountOf({ fixture, },),).toBe(1,);
            /**
             The record now naming the newer commit, so the next start asks nothing.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp?.head,).toBe(SECOND_HEAD,);
          },
        },),
        it({
          name: 'names a plugin whose build failed, and keeps no record so the next start tries the build again',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.buildFails = true;

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(refresh.failed,).toStrictEqual([PLUGIN_NAME,],);
            expect(refresh.current,).toBe(false,);
            expect(linesOf({ refresh, },),).toContain(`could not rebuild ${PLUGIN_NAME}`,);
            expect(linesOf({ refresh, },),).toContain('mise run //package/pi-plugin/stand-in-plugin:build',);
            /**
             The record of the last refresh, which a failed build must not advance.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'says that the commit could not be read, and does nothing else',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.head = '';
            /**
             A runner whose git refuses the question, which a checkout that is not one answers.
             */
            async function runRefusedGit(): Promise<{
              readonly status: number;
              readonly stdout: string;
              readonly stderr: string;
            }> {
              return {
                status: 128,
                stdout: '',
                stderr: 'fatal: not a git repository',
              };
            }

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run: runRefusedGit, },);

            expect(refresh.lines,).toStrictEqual([],);
            expect(refresh.head,).toBeUndefined();
            expect(buildCountOf({ fixture, },),).toBe(0,);
          },
        },),
        it({
          name: 'names a plugin whose manifest cannot be read, and builds the one beside it',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The folder of a second plugin package, whose manifest holds no JSON.
             */
            const brokenFolder = join(
              fixture.mainCheckout,
              'package',
              'pi-plugin',
              'broken-plugin',
            );
            await mkdir(brokenFolder, { recursive: true, },);
            await writeFile(join(brokenFolder, 'package.json',), 'this is not json', 'utf8',);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(refresh.rebuilt,).toStrictEqual([PLUGIN_NAME,],);
            expect(linesOf({ refresh, },),).toContain('broken-plugin/package.json cannot be read',);
          },
        },),
        it({
          name: 'waits for the start that holds the claim, and says nothing when that start recorded the commit',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The folder the record and the claim live in.
             */
            const cacheFolder = join(fixture.mainCheckout, REFRESH_FOLDER_NAME,);
            await mkdir(cacheFolder, { recursive: true, },);
            await writeFile(join(cacheFolder, 'pi-plugin-built-files.claim',), '{"pid":1}\n', 'utf8',);
            /**
             How many times this start looked while it waited, which is what the case counts.
             */
            let looks = 0;

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
              claimWaitMilliseconds: CLAIM_WAIT_SECONDS * 1_000,
              waitBetweenLooks: async function lookOnce(): Promise<void> {
                looks += 1;
                if (looks === 2) {
                  await writeFile(
                    join(cacheFolder, STAMP_FILE_NAME,),
                    JSON.stringify({
                      head: FIRST_HEAD,
                      refreshedAt: new Date().toISOString(),
                      files: {},
                    },),
                    'utf8',
                  );
                }
              },
            },);

            expect(refresh.lines,).toStrictEqual([],);
            expect(looks,).toBeGreaterThanOrEqual(2,);
            expect(buildCountOf({ fixture, },),).toBe(0,);
          },
        },),
        it({
          name: 'says another start is still rebuilding when no record lands before the bound',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The folder the record and the claim live in.
             */
            const cacheFolder = join(fixture.mainCheckout, REFRESH_FOLDER_NAME,);
            await mkdir(cacheFolder, { recursive: true, },);
            await writeFile(join(cacheFolder, 'pi-plugin-built-files.claim',), '{"pid":1}\n', 'utf8',);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
              claimWaitMilliseconds: 0,
              waitBetweenLooks: async function lookOnce(): Promise<void> {
                await readFile(join(cacheFolder, 'pi-plugin-built-files.claim',), 'utf8',);
              },
            },);

            expect(linesOf({ refresh, },),).toContain('another start is still rebuilding',);
            expect(buildCountOf({ fixture, },),).toBe(0,);
          },
        },),
        it({
          name: 'says nothing and builds nothing in a checkout that holds no folder of plugin packages',
          fn: async () => {
            await using fixture = await makeFixture({ holdsAPluginFolder: false, },);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            // A checkout of another shape owes no built file: no line, no build, and no record of a refresh that built nothing.
            expect(refresh.lines,).toStrictEqual([],);
            expect(refresh.rebuilt,).toStrictEqual([],);
            expect(refresh.current,).toBe(true,);
            expect(refresh.head,).toBe(FIRST_HEAD,);
            expect(buildCountOf({ fixture, },),).toBe(0,);
            /**
             What the checkout's record says, which a refresh that built nothing must not have written.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'names a refresh that stopped when the folder of plugin packages cannot be read, and records nothing',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The folder of plugin packages, which this account may not read while the refresh runs.
             */
            const packagesFolder = join(
              fixture.mainCheckout,
              'package',
              'pi-plugin',
            );
            await chmod(packagesFolder, 0o000,);
            try {
              const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
                mainCheckout: fixture.mainCheckout,
                run: runnerFor({ fixture, },),
              },);

              expect(linesOf({ refresh, },),).toContain('stopped',);
              // The line names the folder the operating system refused, which is where a reader mends it.
              expect(linesOf({ refresh, },),).toContain('pi-plugin',);
              expect(refresh.current,).toBe(false,);
              expect(buildCountOf({ fixture, },),).toBe(0,);
              /**
               What the checkout's record says, which a refresh that read nothing must not have written.
               */
              const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
              expect(record.stamp,).toBeUndefined();
            }
            finally {
              // The folder is given back its mode first, so this test's own removal of the checkout reaches what is inside it.
              await chmod(packagesFolder, 0o700,);
            }
          },
        },),
        it({
          name: 'names a refresh that stopped when the checkout leaves no place to keep its record',
          fn: async () => {
            await using fixture = await makeFixture();
            // A checkout whose `.cache` is a file cannot hold the record or the claim, which is a refresh that cannot record itself
            // and so must not claim its files are the ones this commit would produce.
            await writeFile(join(fixture.mainCheckout, REFRESH_FOLDER_NAME,), 'not a folder', 'utf8',);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(linesOf({ refresh, },),).toContain('stopped',);
            expect(refresh.current,).toBe(false,);
            expect(buildCountOf({ fixture, },),).toBe(0,);
          },
        },),
      ],
    },),
  ],
},);
