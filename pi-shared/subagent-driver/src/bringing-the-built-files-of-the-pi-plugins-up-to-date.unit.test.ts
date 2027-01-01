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
  PANTS_PROGRAM,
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
 The name of the plugin's own folder, which is what the fixture makes under `package/pi-plugin`.
 */
const PLUGIN_FOLDER_NAME = 'stand-in-plugin';

/**
 The plugin's folder below the checkout, which names it in the record and in every line.
 */
const PLUGIN_NAME = `package/pi-plugin/${PLUGIN_FOLDER_NAME}`;

/**
 What the stand-in build writes, which is the bytes a start would load.
 */
const BUILT_TEXT = 'stand-in-version: second\n';

/**
 The Pants target a package's bundle is, whose execution dependencies the refresh reads as the steps a package runs before it
 bundles.
 */
const BUNDLING_TARGET = 'build.js.node';

/**
 A step a fixture package declares before it bundles, named as this repository names the target that writes a generated module.
 */
const STEP_THAT_WRITES_THE_MODULE = 'generate.stand-in-facts';

/**
 What the stand-in step says when it fails, which is the shape a generator's own throw takes: a line on the standard error and a
 status of 1.
 */
const STEP_COMPLAINT = 'Error: the listing answered 503\n';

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
   Whether the stand-in build answers 0 and leaves no file, which is a build that did nothing.
   */
  buildLeavesNoFile: boolean;

  /**
   The paths `git status --porcelain` answers, which a case fills to stand for source in the working tree that no commit covers.
   */
  changedInTheWorkingTree: readonly string[];

  /**
   Every command the refresh ran, in the order it ran them, which is how a case says what it did not do.
   */
  readonly commands: string[];

  /**
   The target names the fixture package declares as what runs before its bundle, in the execution dependencies of its bundling
   target.
   */
  stepsBeforeTheBundle: readonly string[];

  /**
   The step that answers 1 instead of writing what it was asked for, absent when every declared step succeeds.
   */
  failingStep?: string;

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
async function makeFixture({
  holdsAPluginFolder = true,
  holdsAPackageFolderWithoutAPlugin = false,
}: {
  readonly holdsAPluginFolder?: boolean
  readonly holdsAPackageFolderWithoutAPlugin?: boolean
} = {},): Promise<Fixture & AsyncDisposable> {
  await mkdir(SCRATCH_ROOT, { recursive: true, },);
  /**
   The checkout this test reads and writes, made fresh so no earlier case's record or claim reaches it.
   */
  const checkout = await mkdtempDisposable(join(SCRATCH_ROOT, CHECKOUT_FOLDER_PREFIX,),);
  if (holdsAPackageFolderWithoutAPlugin) {
    /**
     A folder of packages that holds a manifest naming no built file, which is a checkout that owes Pi nothing.
     */
    const notAPluginFolder = join(
      checkout.path,
      'package',
      'pi-shared',
      'stand-in-library',
    );
    await mkdir(notAPluginFolder, { recursive: true, },);
    await writeFile(
      join(notAPluginFolder, 'package.json',),
      JSON.stringify({ name: '@monochromatic-dev/stand-in-library', },),
      'utf8',
    );
  }
  if (holdsAPluginFolder) {
    /**
     The folder of the one plugin package it holds.
     */
    const packageFolder = join(
      checkout.path,
      'package',
      'pi-plugin',
      PLUGIN_FOLDER_NAME,
    );
    await mkdir(packageFolder, { recursive: true, },);
    await writeFile(join(packageFolder, 'package.json',), MANIFEST, 'utf8',);
  }
  return {
    mainCheckout: checkout.path,
    head: FIRST_HEAD,
    changed: ['package/pi-plugin/stand-in-plugin/src/index.ts',],
    buildFails: false,
    buildLeavesNoFile: false,
    changedInTheWorkingTree: [],
    commands: [],
    stepsBeforeTheBundle: [],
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
 Gives a folder a mode for as long as the caller's scope lasts, and its own mode back when that scope ends.

 A folder this account may not read is a state a case needs, and the test's own removal of the checkout above it reaches what is
 inside the folder only once the folder is readable again, so the mode is given back before that removal rather than after it.

 @param folder - the folder whose mode changes

 @param mode - the mode the folder holds while the scope lasts

 @returns the object whose disposal gives the folder 0o700 back

 @example
 ```ts
 await using unreadable = await aFolderWhoseModeIsGivenBack({ folder: '/x/checkout/package/pi-plugin', mode: 0o000, },);
 ```
 */
async function aFolderWhoseModeIsGivenBack({ folder, mode, }: {
  readonly folder: string;
  readonly mode: number
},): Promise<AsyncDisposable> {
  await chmod(folder, mode,);
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await chmod(folder, 0o700,);
    },
  };
}

/**
 Writes the fixture package's committed BUILD file with the execution dependencies the fixture declares for its bundling target.

 @param fixture - the checkout whose package declares the steps

 @example
 ```ts
 await writeBuildFileOf({ fixture, });
 ```
 */
async function writeBuildFileOf({ fixture, }: { readonly fixture: Fixture },): Promise<void> {
  /**
   The folder of the fixture's one plugin package.
   */
  const packageFolder = join(
    fixture.mainCheckout,
    'package',
    'pi-plugin',
    PLUGIN_FOLDER_NAME,
  );
  /**
   The dependency addresses of the bundling target, file sets first and the declared steps after them.
   */
  const dependencies = [
    ':sources',
    '//:gitignore',
    ...fixture.stepsBeforeTheBundle.map(function localTarget(step,) {
      return `:${step}`;
    },),
  ];
  await writeFile(
    join(packageFolder, 'BUILD',),
    `adhoc_tool(\n`
      + `    name="${BUNDLING_TARGET}",\n`
      + `    runnable="//:node",\n`
      + `    args=[],\n`
      + `    execution_dependencies=[${dependencies.map(function quoted(dependency,) {
        return JSON.stringify(dependency,);
      },).join(', ',)}],\n`
      + '    workdir=".",\n'
      + ')\n',
    'utf8',
  );
}

/**
 The folders below a checkout that hold the tools its chromapm install made.
 */
const CHECKOUT_TOOLCHAIN_FOLDER_PARTS: readonly string[] = [
  '.cache',
  'chromapm-bin',
];

/**
 The Pants path a fixture checkout holds when it has its own, the way this repository's `.cache/chromapm-bin` holds one.

 @param fixture - the fixture checkout

 @returns the path the checkout's Pants stands at

 @example
 ```ts
 const pants = pantsInCheckoutOf({ fixture });
 ```
 */
function pantsInCheckoutOf({ fixture, }: { readonly fixture: Fixture },): string {
  return join(
    fixture.mainCheckout,
    ...CHECKOUT_TOOLCHAIN_FOLDER_PARTS,
    PANTS_PROGRAM,
  );
}

/**
 Gives a fixture checkout its own executable Pants, the way this repository's `.cache/chromapm-bin` holds one.

 @param fixture - the fixture checkout

 @example
 ```ts
 await giveFixtureItsPants({ fixture });
 ```
 */
async function giveFixtureItsPants({ fixture, }: { readonly fixture: Fixture },): Promise<void> {
  await mkdir(
    join(
      fixture.mainCheckout,
      ...CHECKOUT_TOOLCHAIN_FOLDER_PARTS,
    ),
    { recursive: true, },
  );
  /**
   The path the checkout's Pants stands at.
   */
  const pants = pantsInCheckoutOf({ fixture, },);
  await writeFile(pants, '#!/bin/sh\nexit 0\n', 'utf8',);
  await chmod(pants, 0o755,);
}

/**
 Whether a command is Pants, whether named on PATH or found in the fixture checkout's own `.cache/chromapm-bin`.

 @param fixture - the fixture checkout

 @param command - the program the runner was asked for

 @returns whether the command is Pants

 @example
 ```ts
 const isPants = isPantsIn({ fixture, command: 'pants', });
 ```
 */
function isPantsIn({ fixture, command, }: {
  readonly fixture: Fixture;
  readonly command: string;
},): boolean {
  return (command === PANTS_PROGRAM) || (command === pantsInCheckoutOf({ fixture, },));
}

/**
 The command runner a case gives the refresh, which answers git's questions from the fixture, answers Pants's step commands from
 the steps a package declares, and makes the build's file itself.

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
    if ((request.command === 'git') && (request.words.at(0,) === 'status')) {
      return {
        status: 0,
        stdout: `${fixture.changedInTheWorkingTree.join('\n',)}${
          fixture.changedInTheWorkingTree.length === 0 ? '' : '\n'
        }`,
        stderr: '',
      };
    }
    if (isPantsIn({ fixture, command: request.command, }) && (request.words.at(1,) === 'export-codegen')) {
      /**
       The step Pants was asked to run, which is the last word.
       */
      const step = request.words.at(-1,);
      return step === `//${PLUGIN_NAME}:${String(fixture.failingStep,)}`
        ? {
          status: 1,
          stdout: '',
          stderr: STEP_COMPLAINT,
        }
        : {
          status: 0,
          stdout: '',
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
    if (fixture.buildLeavesNoFile) {
      return {
        status: 0,
        stdout: '',
        stderr: '',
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

 Only the bundler counts: Pants is asked to run each step a package declares through the same runner, and a case about a build
 says nothing about those.

 @param fixture - the checkout whose commands are counted

 @returns how many of them were the bundler's

 @example
 ```ts
 const builds = buildCountOf({ fixture, });
 ```
 */
function buildCountOf({ fixture, }: { readonly fixture: Fixture },): number {
  return fixture.commands.filter(function isABundler(build: string,): boolean {
    return build.startsWith(`${process.execPath} `,);
  },).length;
}

/**
 The words the refresh runs a declared step with, which are the ones `./steps-a-plugin-declares-before-its-bundle.ts` gives Pants.
 */
const STEP_RUN_PREFIX = 'pants --no-pantsd export-codegen ';

/**
 The steps Pants was asked to run, in the order it was asked, which is how a case says which steps ran and in what order.

 @param fixture - the checkout whose commands are read

 @returns the address of each Pants step, in the order they were asked for

 @example
 ```ts
 const steps = stepsRunOf({ fixture, });
 ```
 */
function stepsRunOf({ fixture, }: { readonly fixture: Fixture },): readonly string[] {
  return fixture.commands
    .filter(function isAStepRun(command: string,): boolean {
      return command.startsWith(STEP_RUN_PREFIX,);
    },)
    .map(function stepOf(command: string,): string {
      return command.slice(STEP_RUN_PREFIX.length,);
    },);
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
        //region What a package declares before it bundles

        it({
          name: 'bundles a package that declares no step before its bundle, without running a Pants step',
          fn: async () => {
            await using fixture = await makeFixture();

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            // The package's own BUILD declares no step before its bundle, so the bundle is the whole of building it.
            expect(stepsRunOf({ fixture, },),).toStrictEqual([],);
            expect(buildCountOf({ fixture, },),).toBe(1,);
            expect(refresh.rebuilt,).toStrictEqual([PLUGIN_NAME,],);
          },
        },),
        it({
          name: 'runs the step a package declares before it bundles, before the bundler rather than after it',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.stepsBeforeTheBundle = [STEP_THAT_WRITES_THE_MODULE,];
            await writeBuildFileOf({ fixture, });

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(stepsRunOf({ fixture, },),).toStrictEqual([`//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}`,],);
            // The step's bundle imports what the step writes, which is why the order is the design: a bundler called first would fail
            // on the import, which is the fault this refresh ends (issue 6792).
            expect(fixture.commands.indexOf(`pants --no-pantsd export-codegen //${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}`,),)
              .toBeLessThan(fixture.commands.findIndex(function isTheBundler(command: string,): boolean {
                return command.startsWith(`${process.execPath} `,);
              },),);
            expect(refresh.rebuilt,).toStrictEqual([PLUGIN_NAME,],);
            expect(refresh.current,).toBe(true,);
          },
        },),
        it({
          name: 'runs a declared step through the checkout\'s own Pants when PATH names none',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.stepsBeforeTheBundle = [STEP_THAT_WRITES_THE_MODULE,];
            await writeBuildFileOf({ fixture, });
            await giveFixtureItsPants({ fixture, },);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(fixture.commands,).toContain(
              `${pantsInCheckoutOf({ fixture, },)} --no-pantsd export-codegen //${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}`,
            );
            expect(refresh.rebuilt,).toStrictEqual([PLUGIN_NAME,],);
            expect(refresh.current,).toBe(true,);
          },
        },),
        it({
          name: 'names the step that failed, keeps the file from before it, and builds the plugin beside it',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.stepsBeforeTheBundle = [STEP_THAT_WRITES_THE_MODULE,];
            fixture.failingStep = STEP_THAT_WRITES_THE_MODULE;
            await writeBuildFileOf({ fixture, });
            /**
             The file built before this start, which a step that failed must leave exactly as it was.
             */
            const builtFile = join(
              fixture.mainCheckout,
              'package',
              'pi-plugin',
              PLUGIN_FOLDER_NAME,
              'dist',
              'final',
              'node',
              'index.mjs',
            );
            await mkdir(join(
              fixture.mainCheckout,
              'package',
              'pi-plugin',
              PLUGIN_FOLDER_NAME,
              'dist',
              'final',
              'node',
            ), { recursive: true, },);
            await writeFile(builtFile, 'built before this start\n', 'utf8',);
            /**
             The folder of a second plugin, which declares no step and must be built whatever the first one answered.
             */
            const besideFolder = join(
              fixture.mainCheckout,
              'package',
              'pi-plugin',
              'stand-in-beside-it',
            );
            await mkdir(besideFolder, { recursive: true, },);
            await writeFile(join(besideFolder, 'package.json',), MANIFEST, 'utf8',);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(refresh.failed,).toStrictEqual([PLUGIN_NAME,],);
            // The line names the step in the words a person acts on: which step, what it said, and the package's own build command.
            expect(linesOf({ refresh, },),).toContain(`the step "//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}"`,);
            expect(linesOf({ refresh, },),).toContain(STEP_COMPLAINT.trim(),);
            expect(linesOf({ refresh, },),).toContain(`pants --no-pantsd export-codegen //${PLUGIN_NAME}:build`,);
            // The bundler never ran for the package whose step failed, and the file this start loads is the one from before it.
            expect(buildCountOf({ fixture, },),).toBe(1,);
            expect(await readFile(builtFile, 'utf8',),).toBe('built before this start\n',);
            expect(refresh.rebuilt,).toStrictEqual(['package/pi-plugin/stand-in-beside-it',],);
            expect(refresh.current,).toBe(false,);
          },
        },),
        it({
          name: 'reports nothing rebuilt when the step writes the bytes the bundle already holds, and records the commit',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, },);
            await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);
            fixture.stepsBeforeTheBundle = [STEP_THAT_WRITES_THE_MODULE,];
            await writeBuildFileOf({ fixture, });
            // A merge lands, so the refresh builds again; the step writes the module, and the module is the one the bundle was made
            // from, so the bundle's bytes are the ones already there.
            fixture.head = SECOND_HEAD;

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);

            expect(stepsRunOf({ fixture, },),).toStrictEqual([`//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}`,],);
            expect(buildCountOf({ fixture, },),).toBe(2,);
            // A file that changed nothing is one the merge did not touch: no line, and the record names the newer commit.
            expect(refresh.lines,).toStrictEqual([],);
            expect(refresh.current,).toBe(true,);
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp?.head,).toBe(SECOND_HEAD,);
          },
        },),
        it({
          name: 'names the BUILD file it cannot read rather than bundling without the step the package declares',
          fn: async () => {
            await using fixture = await makeFixture();
            await mkdir(join(
              fixture.mainCheckout,
              'package/pi-plugin/stand-in-plugin/BUILD',
            ), { recursive: true, },);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(linesOf({ refresh, },),).toContain('could not read the Pants targets',);
            // Nothing is bundled: a bundle made without the step cannot be told from one made after it, and the safe direction is the
            // file from before this start.
            expect(buildCountOf({ fixture, },),).toBe(0,);
            expect(refresh.current,).toBe(false,);
          },
        },),

        //endregion What a package declares before it bundles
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
            expect(linesOf({ refresh, },),).toContain('pants --no-pantsd export-codegen //package/pi-plugin/stand-in-plugin:build',);
            /**
             The record of the last refresh, which a failed build must not advance.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'says that the commit could not be read, why, and what this start loads, and builds nothing',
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

            // A commit no reader could read used to end in no line at all, and a reader learned nothing of the files this start loads.
            expect(linesOf({ refresh, },),).toContain('could not read the commit',);
            expect(linesOf({ refresh, },),).toContain('fatal: not a git repository',);
            expect(linesOf({ refresh, },),).toContain('this start loads the files that are there',);
            expect(refresh.current,).toBe(false,);
            expect(refresh.head,).toBeUndefined();
            expect(buildCountOf({ fixture, },),).toBe(0,);
          },
        },),
        it({
          name: 'finds and builds a plugin outside the folder of plugin packages, because a settings entry may name one there',
          fn: async () => {
            await using fixture = await makeFixture();
            /**
             The folder of a second plugin, outside `package/pi-plugin`, which carries its own meta package above it.
             */
            const elsewhereFolder = join(
              fixture.mainCheckout,
              'package',
              'search-fetch',
              'pi-plugin',
            );
            await mkdir(elsewhereFolder, { recursive: true, },);
            await writeFile(join(elsewhereFolder, 'package.json',), MANIFEST, 'utf8',);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(refresh.rebuilt,).toStrictEqual([
              'package/pi-plugin/stand-in-plugin',
              'package/search-fetch/pi-plugin',
            ],);
            expect(buildCountOf({ fixture, },),).toBe(2,);
          },
        },),
        it({
          name: 'builds a file that changed behind the record at the commit the record names',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, },);
            await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);
            /**
             The built file, which a person's hand rebuild or a deletion leaves different from what the record says.
             */
            const builtFile = join(
              fixture.mainCheckout,
              'package',
              'pi-plugin',
              PLUGIN_FOLDER_NAME,
              'dist',
              'final',
              'node',
              'index.mjs',
            );
            await writeFile(builtFile, 'stand-in-version: built-by-hand\n', 'utf8',);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);

            expect(refresh.rebuilt,).toStrictEqual([PLUGIN_NAME,],);
            expect(linesOf({ refresh, },),).toContain('1 of 1',);
            expect(buildCountOf({ fixture, },),).toBe(2,);
            /**
             What the file holds now, which the record names so the start after this one builds nothing.
             */
            expect(await readFile(builtFile, 'utf8',),).toBe(BUILT_TEXT,);
          },
        },),
        it({
          name: 'builds nothing and says that the working tree holds changes no commit covers',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.changedInTheWorkingTree = [' M package/pi-plugin/stand-in-plugin/src/index.ts',];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(linesOf({ refresh, },),).toContain('working tree',);
            expect(linesOf({ refresh, },),).toContain('1 changed path(s)',);
            expect(linesOf({ refresh, },),).toContain('this start loads the files built for no commit this refresh knows',);
            expect(refresh.current,).toBe(false,);
            expect(buildCountOf({ fixture, },),).toBe(0,);
            /**
             The record, which a build that did not happen must not advance.
             */
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'builds nothing and says that the installed dependencies are not the checkout lock file',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeFile(
              join(fixture.mainCheckout, 'pnpm-lock.yaml',),
              'lockfileVersion: 9.0\n',
              'utf8',
            );
            await mkdir(
              join(
                fixture.mainCheckout,
                'node_modules',
                '.pnpm',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                fixture.mainCheckout,
                'node_modules',
                '.pnpm',
                'lock.yaml',
              ),
              'lockfileVersion: 9.0\nimporters: {}\n',
              'utf8',
            );

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(linesOf({ refresh, },),).toContain('were not installed from',);
            expect(refresh.current,).toBe(false,);
            expect(buildCountOf({ fixture, },),).toBe(0,);
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'names a build that exited 0 and left no file, because Pi drops a plugin whose file is not there',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.buildLeavesNoFile = true;

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            expect(refresh.failed,).toStrictEqual([PLUGIN_NAME,],);
            expect(linesOf({ refresh, },),).toContain('left no file at',);
            expect(refresh.current,).toBe(false,);
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp,).toBeUndefined();
          },
        },),
        it({
          name: 'builds the merge that landed between two checks, which is the second check a start makes',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, },);
            await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);
            // A merge lands after the first check and before Pi starts, which is the window the launcher asks the second question in.
            fixture.head = SECOND_HEAD;
            fixture.changed = ['package/pi-plugin/stand-in-plugin/src/index.ts',];

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({ mainCheckout: fixture.mainCheckout, run, },);

            expect(refresh.head,).toBe(SECOND_HEAD,);
            // The stand-in build writes the same bytes every time, so the line that names rebuilt files is rightly absent; what says
            // the second check did its work is the build it ran and the record it left at the commit that landed between the checks.
            expect(buildCountOf({ fixture, },),).toBe(2,);
            const record = await stampIn({ mainCheckout: fixture.mainCheckout, },);
            expect(record.stamp?.head,).toBe(SECOND_HEAD,);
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
          name: 'says nothing and builds nothing in a checkout whose folder of packages names no plugin',
          fn: async () => {
            await using fixture = await makeFixture({
              holdsAPluginFolder: false,
              holdsAPackageFolderWithoutAPlugin: true,
            },);

            const refresh = await bringTheBuiltFilesOfThePiPluginsUpToDate({
              mainCheckout: fixture.mainCheckout,
              run: runnerFor({ fixture, },),
            },);

            // Nothing is owed, so there is nothing to say: before this case passed, the refresh answered `current: false` with no line,
            // which made the by-hand command print that every file was current and exit 1.
            expect(refresh.lines,).toStrictEqual([],);
            expect(refresh.rebuilt,).toStrictEqual([],);
            expect(refresh.current,).toBe(true,);
            expect(buildCountOf({ fixture, },),).toBe(0,);
            /**
             What the checkout's record says, which a refresh that owed nothing must not have written.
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
            // The folder is given back its mode first, so this test's own removal of the checkout reaches what is inside it.
            await using _theFolderCannotBeRead = await aFolderWhoseModeIsGivenBack({
              folder: packagesFolder,
              mode: 0o000,
            },);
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
