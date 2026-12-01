/**
 What a package declares it runs before it bundles, read out of the task graph mise answers, and the running of those steps through
 mise before the refresh calls the bundler itself (issue 6792).

 Every case here gives the reader a command runner that answers instead of asking mise, so what is checked is which task of which
 package is read and which step is run, not what mise does with it.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BUILD_TASK_NAME,
  BUNDLING_TASK_NAME,
  MISE_PROGRAM,
  type PiPluginBuiltFile,
  runTheStepsDeclaredBeforeTheBundle,
  stepsDeclaredBeforeTheBundle,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 The package whose declaration every case reads, which is the folder the refresh builds and never asks about a manifest.
 */
const PLUGIN: PiPluginBuiltFile = {
  name: 'package/pi-plugin/stand-in-plugin',
  folder: '/repo/package/pi-plugin/stand-in-plugin',
  builtFile: '/repo/package/pi-plugin/stand-in-plugin/dist/final/node/index.mjs',
};

/**
 The file the package declares its tasks in, which a listing names as an entry's source.
 */
const TASK_FILE = `${PLUGIN.folder}/mise.toml`;

/**
 The file another package of the same checkout declares its tasks in, which no case may read its steps from.
 */
const ANOTHER_PACKAGE_TASK_FILE = '/repo/package/pi-plugin/another-plugin/mise.toml';

/**
 The step that writes the module the package's bundle imports.
 */
const STEP_THAT_WRITES_THE_MODULE = 'generate:stand-in-facts';

/**
 The step a package declares in the `depends` of its whole build task.
 */
const STEP_OF_THE_WHOLE_BUILD = 'generate:stand-in-limits';

/**
 The step of another package, which a package may declare and which is run by the name it declared.
 */
const STEP_OF_ANOTHER_PACKAGE = '//package/agent-harness-shared/stand-in-listing:generate:listing-recording';

/**
 What a failing step says, in the shape a generator's own throw takes.
 */
const STEP_COMPLAINT = 'Error: the listing answered 503\n';

/**
 One entry of a task listing, as mise prints it.

 @param name - what mise calls the task

 @param depends - what mise runs before it

 @param source - the configuration file that declared it, which defaults to this package's own

 @param other - fields a case adds, such as a `depends` that is not a list of names

 @returns the entry as a value, which the listing text is made from

 @example
 ```ts
 const entry = listedTask({ name: 'build', depends: [] },);
 ```
 */
function listedTask({
  name,
  depends,
  source = TASK_FILE,
  other = {},
}: {
  readonly name: string;
  readonly depends?: unknown;
  readonly source?: string;
  readonly other?: Readonly<Record<string, unknown>>;
},): Readonly<Record<string, unknown>> {
  return {
    name,
    source,
    ...(depends === undefined ? {} : { depends, }),
    ...other,
  };
}

/**
 The listing mise prints for this package, with the tasks a case declares.

 @param build - what the package's `build` task depends on

 @param bundle - what the package's bundling task depends on

 @param extra - entries a case adds beside those two

 @returns the listing as one text, which is what `mise tasks --hidden --json` prints

 @example
 ```ts
 const listing = listingText({ build: [], bundle: [STEP_THAT_WRITES_THE_MODULE] },);
 ```
 */
function listingText({
  build = [],
  bundle = [],
  extra = [],
}: {
  readonly build?: readonly unknown[];
  readonly bundle?: readonly unknown[];
  readonly extra?: readonly Readonly<Record<string, unknown>>[];
}): string {
  return JSON.stringify([
    listedTask({
      name: `//${PLUGIN.name}:${BUILD_TASK_NAME}`,
      depends: build,
    },),
    listedTask({
      name: `//${PLUGIN.name}:${BUNDLING_TASK_NAME}`,
      depends: bundle,
    },),
    ...extra,
  ],);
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
   How long it was given, which a case may read but does not compare.
   */
  readonly timeoutMilliseconds?: number;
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
 A runner that answers the task listing and every step from the case, and keeps what it was asked for.

 @param taskAnswer - what `mise tasks` answers

 @param stepAnswer - what `mise run` answers, which every step of every package is given

 @returns the runner, and the commands it was asked for in order

 @example
 ```ts
 const { run, asked } = runnerOf({ taskAnswer: { status: 0, stdout: listingText({}), stderr: '' }, stepAnswer: { status: 0, stdout: '', stderr: '' }, });
 ```
 */
function runnerOf({
  taskAnswer,
  stepAnswer,
}: {
  readonly taskAnswer: Answer;
  readonly stepAnswer: Answer;
},): { readonly run: (asked: Asked) => Promise<Answer>; readonly asked: Asked[] } {
  /**
   The commands the runner was asked for, which a case reads to say what ran and in what order.
   */
  const asked: Asked[] = [];
  return {
    asked,
    run: async function answer(request: Asked,): Promise<Answer> {
      // Only the words, the program and the folder are kept: a bound is the refresh's own, and a case says nothing about it.
      asked.push({
        command: request.command,
        words: request.words,
        ...(request.folder === undefined ? {} : { folder: request.folder, }),
      },);
      return request.words.at(0,) === 'tasks' ? taskAnswer : stepAnswer;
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
          name: `answers no step for a package whose ${BUNDLING_TASK_NAME} and ${BUILD_TASK_NAME} declare none`,
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({},),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({ steps: [], },);
          },
        },),
        it({
          name: `asks ${MISE_PROGRAM} in the package's own folder, because that is the configuration the package declares its tasks in`,
          fn: async () => {
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({},),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(asked,).toStrictEqual([{
              command: MISE_PROGRAM,
              words: ['tasks', '--hidden', '--json',],
              folder: PLUGIN.folder,
            },],);
          },
        },),
        it({
          name: 'reads what the whole build declares before what the bundling task declares, because mise runs them in that order',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({
                  build: [STEP_OF_THE_WHOLE_BUILD,],
                  bundle: [STEP_THAT_WRITES_THE_MODULE, STEP_OF_ANOTHER_PACKAGE,],
                },),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({
              steps: [
                STEP_OF_THE_WHOLE_BUILD,
                STEP_THAT_WRITES_THE_MODULE,
                STEP_OF_ANOTHER_PACKAGE,
              ],
            },);
          },
        },),
        it({
          name: 'names a step once when both tasks declare it, so a package that hangs one step in both places runs it once',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({
                  build: [STEP_THAT_WRITES_THE_MODULE,],
                  bundle: [STEP_THAT_WRITES_THE_MODULE,],
                },),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({ steps: [STEP_THAT_WRITES_THE_MODULE,], },);
          },
        },),
        it({
          name: 'reads no step from a task of that name another package or a template declared',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({
                  extra: [
                    listedTask({
                      name: BUNDLING_TASK_NAME,
                      depends: [STEP_OF_ANOTHER_PACKAGE,],
                      source: ANOTHER_PACKAGE_TASK_FILE,
                    },),
                  ],
                },),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            // A declaration is one package's own: a task of the same name from a template, or one another package declared, is a
            // different task, and running its steps for this package would run work nobody declared here.
            expect(declared,).toStrictEqual({ steps: [], },);
          },
        },),
        it({
          name: 'names a step it cannot hand to mise, rather than dropping it and bundling without it',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({
                  bundle: [{ task: STEP_THAT_WRITES_THE_MODULE, args: ['--now',], },],
                },),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({
              problem: `the ${BUNDLING_TASK_NAME} task of ${PLUGIN.name} declares a step this refresh cannot run:`
                + ` {"task":"${STEP_THAT_WRITES_THE_MODULE}","args":["--now"]}`,
            },);
          },
        },),
        it({
          name: 'names what mise said when it refused to answer, rather than reading that as a package with no steps',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 2,
                stdout: '',
                stderr: 'mise ERROR Task build extends template build which was not found\n',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({
              problem: `could not ask ${MISE_PROGRAM} what ${PLUGIN.name} runs before it bundles:`
                + ' 2: mise ERROR Task build extends template build which was not found',
            },);
          },
        },),
        it({
          name: 'names that mise could not be run at all, which is a checkout whose PATH has no mise',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: -1,
                stdout: '',
                stderr: '',
                problem: 'spawn mise ENOENT',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({
              problem: `could not ask ${MISE_PROGRAM} what ${PLUGIN.name} runs before it bundles: spawn mise ENOENT`,
            },);
          },
        },),
        it({
          name: 'names a task listing that is not JSON, which is a listing it cannot read the steps out of',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: 'no tasks here\n',
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toHaveProperty('problem',);
          },
        },),
        it({
          name: 'names a task listing that is JSON but no list of tasks',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: '{"tasks":[]}\n',
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const declared = await stepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(declared,).toStrictEqual({
              problem: `could not read the tasks ${MISE_PROGRAM} listed for ${PLUGIN.name}: what it printed is not a list of tasks`,
            },);
          },
        },),
      ],
    },),
    describe({
      name: runTheStepsDeclaredBeforeTheBundle.name,
      children: [
        it({
          name: 'runs every step a package declares, in the order the package declared them',
          fn: async () => {
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({
                  build: [STEP_OF_THE_WHOLE_BUILD,],
                  bundle: [STEP_THAT_WRITES_THE_MODULE, STEP_OF_ANOTHER_PACKAGE,],
                },),
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(reason,).toBe('',);
            expect(asked.slice(1,),).toStrictEqual([
              { command: MISE_PROGRAM, words: ['run', '--raw', '--quiet', STEP_OF_THE_WHOLE_BUILD,], folder: PLUGIN.folder, },
              { command: MISE_PROGRAM, words: ['run', '--raw', '--quiet', STEP_THAT_WRITES_THE_MODULE,], folder: PLUGIN.folder, },
              { command: MISE_PROGRAM, words: ['run', '--raw', '--quiet', STEP_OF_ANOTHER_PACKAGE,], folder: PLUGIN.folder, },
            ],);
          },
        },),
        it({
          name: 'names the step that failed and what it said, and runs no step after it',
          fn: async () => {
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({
                  bundle: [STEP_THAT_WRITES_THE_MODULE, STEP_OF_ANOTHER_PACKAGE,],
                },),
                stderr: '',
              },
              stepAnswer: {
                status: 1,
                stdout: '',
                stderr: STEP_COMPLAINT,
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(reason,).toBe(`the step "${STEP_THAT_WRITES_THE_MODULE}" of ${PLUGIN.name} failed: 1: Error: the listing answered 503`,);
            // A later step reads what an earlier one wrote, so a step that failed stops the ones after it rather than running them
            // against what the failed step did not write.
            expect(asked,).toHaveLength(2,);
          },
        },),
        it({
          name: 'names a step that ran past its bound and was stopped',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({ bundle: [STEP_THAT_WRITES_THE_MODULE,], },),
                stderr: '',
              },
              stepAnswer: {
                status: -1,
                stdout: '',
                stderr: '',
                killedByItsOwnBound: true,
                problem: 'Command failed: mise run generate:stand-in-facts',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(reason,).toBe(`the step "${STEP_THAT_WRITES_THE_MODULE}" of ${PLUGIN.name} did not end within 120 s, so it was stopped`,);
          },
        },),
        it({
          name: 'names a step that could not be started at all',
          fn: async () => {
            const { run, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: listingText({ bundle: [STEP_THAT_WRITES_THE_MODULE,], },),
                stderr: '',
              },
              stepAnswer: {
                status: -1,
                stdout: '',
                stderr: '',
                problem: 'spawn mise ENOENT',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(reason,).toBe(`the step "${STEP_THAT_WRITES_THE_MODULE}" of ${PLUGIN.name} could not be run: spawn mise ENOENT`,);
          },
        },),
        it({
          name: 'names what the task listing said when it could not be read, and runs no step',
          fn: async () => {
            /** The runner and the commands it was asked for. */
            const { run, asked, } = runnerOf({
              taskAnswer: {
                status: 0,
                stdout: 'no tasks here\n',
                stderr: '',
              },
              stepAnswer: {
                status: 0,
                stdout: '',
                stderr: '',
              },
            },);

            const reason = await runTheStepsDeclaredBeforeTheBundle({ run, plugin: PLUGIN, },);

            expect(reason,).toContain('could not read the tasks',);
            expect(asked,).toHaveLength(1,);
          },
        },),
      ],
    },),
  ],
},);
