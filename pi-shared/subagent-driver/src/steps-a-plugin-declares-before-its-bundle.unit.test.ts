/**
 What a package declares it runs before it bundles, read out of the execution dependencies of the Pants bundling target in its
 committed `BUILD` file, and the running of those steps through Pants before the refresh calls the bundler itself (issue 6792).

 Every case makes a package folder of its own with a BUILD file, and gives the reader a command runner that answers instead of
 asking Pants, so what is checked is which target of which package is read and which step is run.
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  BUNDLING_TARGET_NAME,
  PANTS_PROGRAM,
  type PiPluginBuiltFile,
  runTheStepsDeclaredBeforeTheBundle,
  stepsDeclaredBeforeTheBundle,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The package's folder below its checkout, which names it in a line and in every target address.
 */
const PLUGIN_NAME = 'package/pi-plugin/stand-in-plugin';

/**
 The step that writes the module the package's bundle imports.
 */
const STEP_THAT_WRITES_THE_MODULE = 'generate.pi-stand-in-facts';

/**
 The step of another package, which a package may declare and which is run by the address it declared.
 */
const STEP_OF_ANOTHER_PACKAGE = '//package/agent-harness-shared/stand-in-listing:generate.listing-recording';

/**
 What a failing step says, in the shape a generator's own throw takes.
 */
const STEP_COMPLAINT = 'Error: the listing answered 503\n';

/**
 One package folder of a test, removed when the test ends.
 */
type APluginFolder = {
  /**
   The package as the refresh reads one.
   */
  readonly plugin: PiPluginBuiltFile;

  /**
   The checkout the package lies in, which is where the refresh finds Pants.
   */
  readonly mainCheckout: string;

  /**
   The package's folder.
   */
  readonly folder: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a plugin folder of this test, optionally holding a BUILD file of its own.

 @param buildText - what the package's BUILD file holds, absent when the package holds none

 @returns the plugin, its folder and how to remove the folder

 @example
 ```ts
 await using made = await makePluginFolder({ buildText: 'adhoc_tool(...)' });
 ```
 */
async function makePluginFolder({
  buildText,
}: {
  readonly buildText?: string;
} = {},): Promise<APluginFolder> {
  /**
   The checkout this test's package lies in.
   */
  const mainCheckout = await mkdtemp(join(scratchRoot(), 'steps-a-plugin-declares-',),);
  /**
   The folder of this test's package.
   */
  const folder = join(
    mainCheckout,
    'package',
    'pi-plugin',
    'stand-in-plugin',
  );
  await mkdir(folder, { recursive: true, },);
  if (buildText !== undefined) {
    await writeFile(
      join(folder, 'BUILD',),
      buildText,
      'utf8',
    );
  }
  return {
    plugin: {
      name: PLUGIN_NAME,
      folder,
      builtFile: join(folder, 'dist/final/node/index.mjs',),
    },
    mainCheckout,
    folder,
    async [Symbol.asyncDispose]() {
      await rm(mainCheckout, { recursive: true, force: true, },);
    },
  };
}

/**
 The folders below a checkout that hold the tools its chromapm install made.
 */
const CHECKOUT_TOOLCHAIN_FOLDER_PARTS: readonly string[] = [
  '.cache',
  'chromapm-bin',
];

/**
 Gives a fixture checkout its own executable Pants, the way this repository's `.cache/chromapm-bin` holds one.

 @param mainCheckout - the fixture checkout

 @returns the path the checkout's Pants is written at

 @example
 ```ts
 const pants = await giveCheckoutItsPants({ mainCheckout: '/repo', });
 ```
 */
async function giveCheckoutItsPants({ mainCheckout, }: { readonly mainCheckout: string },): Promise<string> {
  /**
   The folder of the checkout's installed tools.
   */
  const toolchainFolder = join(mainCheckout, ...CHECKOUT_TOOLCHAIN_FOLDER_PARTS,);
  await mkdir(toolchainFolder, { recursive: true, },);
  /**
   The path the checkout's Pants stands at.
   */
  const pants = join(toolchainFolder, PANTS_PROGRAM,);
  await writeFile(pants, '#!/bin/sh\nexit 0\n', 'utf8',);
  await chmod(pants, 0o755,);
  return pants;
}

/**
 The search path a step of a fixture checkout is given: its own toolchain folder first, then the inherited path.

 @param mainCheckout - the fixture checkout

 @returns the search path

 @example
 ```ts
 const path = stepSearchPathOf({ mainCheckout: '/repo', });
 ```
 */
function stepSearchPathOf({ mainCheckout, }: { readonly mainCheckout: string },): string {
  /**
   The folder of the checkout's installed tools.
   */
  const toolchainFolder = join(mainCheckout, ...CHECKOUT_TOOLCHAIN_FOLDER_PARTS,);
  /**
   The path this process inherits.
   */
  const inherited = process.env.PATH;
  return ((inherited === undefined) || (inherited.length === 0))
    ? toolchainFolder
    : `${toolchainFolder}${delimiter}${inherited}`;
}

/**
 One target block of a BUILD file, as this repository's generator writes one.

 @param name - the target's name

 @param dependencies - its execution dependency addresses

 @returns the target's Starlark block

 @example
 ```ts
 const block = targetBlockOf({ name: 'build.js.node', dependencies: [':sources'], });
 ```
 */
function targetBlockOf({
  name,
  dependencies,
}: {
  readonly name: string;
  readonly dependencies: readonly string[];
}): string {
  return `adhoc_tool(\n`
    + `    name="${name}",\n`
    + `    runnable="//:node",\n`
    + `    args=[],\n`
    + `    execution_dependencies=[${dependencies.map(function quoted(dependency,) {
      return JSON.stringify(dependency,);
    },).join(', ',)}],\n`
    + '    workdir=".",\n'
    + ')\n';
}

/**
 A BUILD file holding the bundling target with the dependencies given, and optionally a `build` target declaring dependencies of
 its own.

 @param dependencies - the dependencies of the `build.js.node` target

 @returns the BUILD file's text

 @example
 ```ts
 const text = buildTextWithBundleDependencies({ dependencies: [':sources'], });
 ```
 */
function buildTextWithBundleDependencies({
  dependencies,
}: {
  readonly dependencies: readonly string[];
}): string {
  return targetBlockOf({
    name: 'build',
    dependencies: [':sources', ':build.js', ':generate.from-the-whole-build',],
  },)
    + targetBlockOf({
      name: BUNDLING_TARGET_NAME,
      dependencies,
    },);
}

/**
 One command a case's runner was asked to run.
 */
type Asked = {
  /**
   The program the runner was asked for.
   */
  readonly command: string;

  /**
   What it was given.
   */
  readonly words: readonly string[];

  /**
   The folder it was asked to run in, absent when the caller named none.
   */
  readonly folder?: string;

  /**
   Variables the runner was given to add to its environment, absent when it was given none.
   */
  readonly environment?: Readonly<Record<string, string>>;
};

/**
 The answer a case's runner gives for one command.
 */
type Answer = {
  /**
   The status the command exited with, which is minus one for a command that never ran to an exit.
   */
  readonly status: number;

  /**
   What the command printed on its standard output.
   */
  readonly stdout: string;

  /**
   What the command printed on its standard error.
   */
  readonly stderr: string;

  /**
   Why the command never ran to an exit, when it never did.
   */
  readonly problem?: string;

  /**
   Whether the bound the caller set is what ended the command.
   */
  readonly killedByItsOwnBound?: boolean;
};

/**
 A runner that answers every step from the case, and keeps what it was asked for.

 @param stepAnswer - what Pants answers for a step

 @returns the runner, and the commands it was asked for in order

 @example
 ```ts
 const { run, asked } = runnerOf({ stepAnswer: { status: 0, stdout: '', stderr: '' }, });
 ```
 */
function runnerOf({
  stepAnswer,
}: {
  readonly stepAnswer: Answer;
},): { readonly run: (asked: Asked) => Promise<Answer>; readonly asked: Asked[] } {
  /**
   The commands the runner was asked for, which a case reads to say what ran and in what order.
   */
  const asked: Asked[] = [];
  return {
    asked,
    run: async function answer(request: Asked,): Promise<Answer> {
      // Only the words, the program, the folder and the environment are kept: a bound is the refresh's own, and a case says nothing about it.
      asked.push({
        command: request.command,
        words: request.words,
        ...(request.folder === undefined ? {} : { folder: request.folder, }),
        ...(request.environment === undefined ? {} : { environment: request.environment, }),
      },);
      return stepAnswer;
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: stepsDeclaredBeforeTheBundle.name,
      children: [
        it({
          name: `answers no step for a package whose ${BUNDLING_TARGET_NAME} declares none`,
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({ dependencies: [':sources', '//:gitignore',], },),
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ plugin: made.plugin, },);

            expect(declared,).toStrictEqual({ steps: [], },);
          },
        },),
        it({
          name: 'answers no step for a package with no committed BUILD file',
          fn: async () => {
            await using made = await makePluginFolder();

            const declared = await stepsDeclaredBeforeTheBundle({ plugin: made.plugin, },);

            expect(declared,).toStrictEqual({ steps: [], },);
          },
        },),
        it({
          name: 'reads the steps the bundling target names, local and of another package, and leaves out file sets and other targets of the whole build',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({
                dependencies: [
                  ':sources',
                  '//:gitignore',
                  `:${STEP_THAT_WRITES_THE_MODULE}`,
                  STEP_OF_ANOTHER_PACKAGE,
                  `:${STEP_THAT_WRITES_THE_MODULE}`,
                ],
              },),
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ plugin: made.plugin, },);

            expect(declared,).toStrictEqual({
              steps: [
                `//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}`,
                STEP_OF_ANOTHER_PACKAGE,
              ],
            },);
          },
        },),
        it({
          name: 'names the BUILD file it could not read rather than bundling without the step the package declares',
          fn: async () => {
            await using made = await makePluginFolder();
            await mkdir(join(made.folder, 'BUILD',),);

            const declared = await stepsDeclaredBeforeTheBundle({ plugin: made.plugin, },);

            expect(declared,).toHaveProperty('problem',);
            expect('problem' in declared ? declared.problem : '',).toContain('could not read the Pants targets');
          },
        },),
      ],
    },),
    describe({
      name: runTheStepsDeclaredBeforeTheBundle.name,
      children: [
        it({
          name: 'runs every step a package declares, in the order the bundling target names them',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({
                dependencies: [
                  `:${STEP_THAT_WRITES_THE_MODULE}`,
                  STEP_OF_ANOTHER_PACKAGE,
                ],
              },),
            },);
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(reason,).toBe('',);
            expect(asked,).toStrictEqual([
              {
                command: PANTS_PROGRAM,
                words: ['--no-pantsd', 'export-codegen', `//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}`,],
                folder: made.folder,
                environment: { PATH: stepSearchPathOf({ mainCheckout: made.mainCheckout, }), },
              },
              {
                command: PANTS_PROGRAM,
                words: ['--no-pantsd', 'export-codegen', STEP_OF_ANOTHER_PACKAGE,],
                folder: made.folder,
                environment: { PATH: stepSearchPathOf({ mainCheckout: made.mainCheckout, }), },
              },
            ],);
          },
        },),
        it({
          name: 'runs Pants from the checkout\'s own .cache/chromapm-bin when PATH names no Pants',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({ dependencies: [`:${STEP_THAT_WRITES_THE_MODULE}`,], },),
            },);
            /**
             The Pants the fixture checkout installed for itself.
             */
            const pants = await giveCheckoutItsPants({ mainCheckout: made.mainCheckout, },);
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(reason,).toBe('',);
            expect(asked[0]?.command,).toBe(pants,);
          },
        },),
        it({
          name: 'gives Pants a search path whose first folder is the checkout\'s own toolchain',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({ dependencies: [`:${STEP_THAT_WRITES_THE_MODULE}`,], },),
            },);
            await giveCheckoutItsPants({ mainCheckout: made.mainCheckout, },);
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(asked[0]?.environment?.PATH,).toBe(stepSearchPathOf({ mainCheckout: made.mainCheckout, }),);
          },
        },),
        it({
          name: 'names the step that failed and what it said, and runs no step after it',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({
                dependencies: [
                  `:${STEP_THAT_WRITES_THE_MODULE}`,
                  STEP_OF_ANOTHER_PACKAGE,
                ],
              },),
            },);
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              stepAnswer: {
                status: 1,
                stdout: '',
                stderr: STEP_COMPLAINT,
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(reason,).toBe(`the step "//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}" of ${PLUGIN_NAME} failed: 1: ${STEP_COMPLAINT.trim()}`,);
            // A later step reads what an earlier one wrote, so a step that failed stops the ones after it rather than running them
            // against what the failed step did not write.
            expect(asked,).toHaveLength(1,);
          },
        },),
        it({
          name: 'names a step that ran past its bound and was stopped',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({ dependencies: [`:${STEP_THAT_WRITES_THE_MODULE}`,], },),
            },);
            const { run, } = runnerOf({
              stepAnswer: {
                status: -1,
                stdout: '',
                stderr: '',
                killedByItsOwnBound: true,
                problem: `Command failed: ${PANTS_PROGRAM} export-codegen`,
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(reason,).toBe(`the step "//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}" of ${PLUGIN_NAME} did not end within 120 s, so it was stopped`,);
          },
        },),
        it({
          name: 'names a step that could not be started at all',
          fn: async () => {
            await using made = await makePluginFolder({
              buildText: buildTextWithBundleDependencies({ dependencies: [`:${STEP_THAT_WRITES_THE_MODULE}`,], },),
            },);
            const { run, } = runnerOf({
              stepAnswer: {
                status: -1,
                stdout: '',
                stderr: '',
                problem: `spawn ${PANTS_PROGRAM} ENOENT`,
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(reason,).toBe(`the step "//${PLUGIN_NAME}:${STEP_THAT_WRITES_THE_MODULE}" of ${PLUGIN_NAME} could not be run: spawn ${PANTS_PROGRAM} ENOENT`,);
          },
        },),
        it({
          name: 'names what the BUILD file said when it could not be read, and runs no step',
          fn: async () => {
            await using made = await makePluginFolder();
            await mkdir(join(made.folder, 'BUILD',),);
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ mainCheckout: made.mainCheckout, run, plugin: made.plugin, },);

            expect(reason,).toContain('could not read the Pants targets',);
            expect(asked,).toHaveLength(0,);
          },
        },),
      ],
    },),
  ],
},);
