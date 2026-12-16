/**
 The control for a merged change to this package being what the next batch runs: a pass that starts a batch against a checkout whose
 driver sources are newer than the built files it starts them from builds the driver first, records the commit the build was made at,
 and only then starts the launcher.

 The checkout here is a fixture under this account's scratch folder, never the `dist` of the checkout this test runs in, and the
 command runner answers instead of asking the machine: git's three questions, mise's task listing for the package, and the bundler,
 which writes the fixture's built files the way a real build replaces them. The real build is measured in the round's own two-arm
 check, and no claim about git, mise or rolldown rests on this file's stand-ins.

 The fixture states the shape a merge leaves and a by-hand build is what used to be needed for: the built files are dated an hour before
 the sources beside them, and the checkout holds no record of any build, so nothing on disk says they are the ones the sources produce.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  utimes,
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
  type ClaimHolder,
  type CommandOutput,
  type HeldBatch,
  type HeldBatchesOfOnePass,
  type RunCommand,
  startedTheHeldBatchesOfOnePass,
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
const CHECKOUT_FOLDER_PREFIX = 'a-batch-started-after-a-merge-builds-the-driver-first-';

/**
 The folder this package sits in below the checkout, which is the folder the build is asked of.
 */
const DRIVER_FOLDER = join(
  'package',
  'pi-shared',
  'subagent-driver',
);

/**
 The file this package declares its tasks in, which a checkout of this repository holds beside the sources.
 */
const MISE_FILE_NAME = 'mise.toml';

/**
 The name of the launcher a pass hands its batches to, which is a file a build writes.
 */
const BUILT_LAUNCHER_NAME = 'start-batches-in-turn-and-say-which-rounds-did-not-start.mjs';

/**
 The name of the entry a build writes for the package's own library, which is the file the module reads to tell one build from another.
 */
const BUILT_ENTRY_NAME = 'index.mjs';

/**
 The text a fixture's built file holds before any build of it, which is the build of the commit before the merge.
 */
const BUILT_TEXT_BEFORE = 'stand-in-build: before the merge\n';

/**
 The text the stand-in bundler writes, which is the build a merge owes.
 */
const BUILT_TEXT_AFTER = 'stand-in-build: after the merge\n';

/**
 The source of the package after the merge, which no built file was made from.
 */
const SOURCE_TEXT = 'export const standIn: string = \'after the merge\';\n';

/**
 The commit the fixture's checkout stands at, which is the commit a merge landed.
 */
const HEAD = 'c'.repeat(40,);

/**
 How far in the past the fixture's built files are written, in seconds, so the source written now is newer than every one of them.
 */
const BUILT_FILE_AGE_SECONDS = 3_600;

/**
 The words of a bundler's command line, which is what tells the stand-in runner it is being asked for a build.
 */
const BUNDLER_WORD = '--config';

/**
 What the test's launcher start is recorded as, in the one order the pass's commands are read from.
 */
const LAUNCHER_START = 'the launcher of the batch';

/**
 The fixture's name of the batch its held file names.
 */
const BATCH_NAME = 'a-round';

/**
 The fixture's name of the held file, whose content names the batch.
 */
const HELD_FILE_NAME = '98-a-round';

/**
 The order the held file's name gives it, which the pass starts its batches in.
 */
const HELD_FILE_ORDER = 98;

/**
 How long the held file has waited, which no case here reads and a pass prints.
 */
const HELD_FILE_WAITED_SECONDS = 600;

/**
 The line the gate's answer ends with, which a pass prints beside the batch it starts.
 */
const GATES_REASON = 'the stand-in gate says yes';

//endregion Constants

//region The option this control hands the loop

/**
 The option the loop is given: the checkout a batch's launcher and its rounds are started from, and how a command is run there.

 This test states that shape rather than taking it from the built module: at the commit this control is written for, the built
 `HeldBatchesOfOnePass` has no field for it, and a control that failed to compile would have measured nothing. The intersection is the
 same type once the loop carries the field.
 */
type OptionsWithTheDriverBuild = HeldBatchesOfOnePass & {
  /**
   The checkout whose driver a batch runs, and how a command is run there.
   */
  readonly driverBuild: {
    readonly checkoutFolder: string;
    readonly run: RunCommand;
  };
};

//endregion The option this control hands the loop

//region The fixture

/**
 One fixture checkout, its queue, and every command the pass ran, in the order it ran them.
 */
type Fixture = {
  /**
   The checkout the pass reads the driver from and builds in.
   */
  readonly checkout: string;

  /**
   The folder of held batches.
   */
  readonly waiting: string;

  /**
   The folder a started batch's file moves to.
   */
  readonly started: string;

  /**
   Every command of the pass, in the order it ran them, with the launcher's own start among them.
   */
  readonly commands: string[];
};

/**
 Makes a fixture checkout whose driver sources are newer than the built files a pass starts its batches from, and a queue holding one
 batch.

 @returns the fixture, whose folder is removed when the test's scope ends

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<Fixture & AsyncDisposable> {
  await mkdir(SCRATCH_ROOT, { recursive: true, },);
  /**
   The folder this case reads and writes, made fresh so no earlier case's record or claim reaches it.
   */
  const made = await mkdtempDisposable(join(SCRATCH_ROOT, CHECKOUT_FOLDER_PREFIX,),);
  /**
   The folder this package sits in, which holds the sources as a merge left them.
   */
  const driverFolder = join(
    made.path,
    DRIVER_FOLDER,
  );
  /**
   The folder a build writes its files into.
   */
  const builtFolder = join(
    driverFolder,
    'dist',
    'final',
    'node',
  );
  await mkdir(
    join(
      driverFolder,
      'src',
    ),
    { recursive: true, },
  );
  await mkdir(builtFolder, { recursive: true, },);
  await writeFile(
    join(driverFolder, 'package.json',),
    JSON.stringify({ name: '@monochromatic-dev/pi-shared-subagent-driver', },),
    'utf8',
  );
  await writeFile(
    join(builtFolder, BUILT_ENTRY_NAME,),
    BUILT_TEXT_BEFORE,
    'utf8',
  );
  await writeFile(
    join(builtFolder, BUILT_LAUNCHER_NAME,),
    BUILT_TEXT_BEFORE,
    'utf8',
  );
  // The built files are the ones the commit before the merge left: they were written an hour before the sources beside them, so
  // nothing on disk says the sources are the ones they come from.
  /**
   The instant the built files are dated to, which is an hour before now.
   */
  const anHourAgo = (Date.now() / 1_000) - BUILT_FILE_AGE_SECONDS;
  await utimes(join(builtFolder, BUILT_ENTRY_NAME,), anHourAgo, anHourAgo,);
  await utimes(join(builtFolder, BUILT_LAUNCHER_NAME,), anHourAgo, anHourAgo,);
  await writeFile(
    join(
      driverFolder,
      'src',
      'index.ts',
    ),
    SOURCE_TEXT,
    'utf8',
  );
  await writeFile(
    join(driverFolder, MISE_FILE_NAME,),
    '[tasks.build]\nextends = "build"\n',
    'utf8',
  );
  /**
   The folder of held batches, holding one file whose content names the batch.
   */
  const waiting = join(
    made.path,
    'queue',
    'waiting',
  );
  /**
   The folder a started batch's file moves to.
   */
  const started = join(
    made.path,
    'queue',
    'started',
  );
  await mkdir(waiting, { recursive: true, },);
  await mkdir(started, { recursive: true, },);
  await writeFile(join(waiting, HELD_FILE_NAME,), `${BATCH_NAME}\n`, 'utf8',);
  return {
    checkout: made.path,
    waiting,
    started,
    commands: [],
    [Symbol.asyncDispose]: async function removeTheFixture(): Promise<void> {
      await made[Symbol.asyncDispose]();
    },
  };
}

/**
 The command runner a case gives the pass: git's questions answered from the fixture, mise's task listing answered with no declared
 step, and the bundler writing the fixture's built files, which is what a build of this package writes.

 None of these commands is run, and no claim about a real git, mise or rolldown rests on what they answer.

 @param fixture - the checkout the answers come from

 @returns a runner that asks the machine nothing

 @example
 ```ts
 const run = runnerFor({ fixture, });
 ```
 */
function runnerFor({ fixture, }: { readonly fixture: Fixture },): RunCommand {
  return async function runOneCommand(request,): Promise<CommandOutput> {
    fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
    if ((request.command === 'git') && (request.words.at(0,) === 'rev-parse')) {
      return {
        status: 0,
        stdout: `${HEAD}\n`,
        stderr: '',
      };
    }
    if ((request.command === 'git') && ((request.words.at(0,) === 'diff') || (request.words.at(0,) === 'status'))) {
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    }
    if ((request.command === 'mise') && (request.words.at(0,) === 'tasks')) {
      // The package declares no step before its bundle, which is the listing mise answers for it: no task of its own `mise.toml`
      // names a dependency.
      return {
        status: 0,
        stdout: '[]',
        stderr: '',
      };
    }
    if (request.words.some(function isTheBundlersWord(word: string,): boolean {
      return word === BUNDLER_WORD;
    },)) {
      /**
       The folder the stand-in bundler writes into, which is the checkout's own built folder.
       */
      const builtFolder = join(
        fixture.checkout,
        DRIVER_FOLDER,
        'dist',
        'final',
        'node',
      );
      await writeFile(
        join(builtFolder, BUILT_ENTRY_NAME,),
        BUILT_TEXT_AFTER,
        'utf8',
      );
      await writeFile(
        join(builtFolder, BUILT_LAUNCHER_NAME,),
        BUILT_TEXT_AFTER,
        'utf8',
      );
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    }
    throw new Error(`the pass asked for a command this fixture does not answer: ${request.command} ${request.words.join(' ',)}`,);
  };
}

/**
 One pass as it starts, with the held file the fixture made and one line per answer collected.

 @param fixture - the checkout and queue the pass works on

 @param lines - the lines the pass adds its own to

 @returns how many batches the pass took

 @example
 ```ts
 const taken = await onePass({ fixture, lines, });
 ```
 */
async function onePass({ fixture, lines, }: {
  readonly fixture: Fixture
  readonly lines: string[]
},): Promise<number> {
  /**
   The held file as a pass that listed the queue holds it.
   */
  const held: HeldBatch = {
    file: HELD_FILE_NAME,
    batch: BATCH_NAME,
    order: HELD_FILE_ORDER,
    waitedSeconds: HELD_FILE_WAITED_SECONDS,
  };
  /**
   This test as a claim's holder, which the queue's own claim names.
   */
  const holder: ClaimHolder = {
    pid: process.pid,
    started: 1,
  };
  /**
   The options the pass is given, which are this control's own statement of the shape.
   */
  const options: OptionsWithTheDriverBuild = {
    held: [held,],
    most: 1,
    waitingFolder: fixture.waiting,
    startedFolder: fixture.started,
    holder,
    why: GATES_REASON,
    launcherSeconds: 60,
    startOneBatch: async function startOneBatch(): Promise<CommandOutput> {
      fixture.commands.push(LAUNCHER_START,);
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    },
    say: function say(line: string,): void {
      lines.push(line,);
    },
    driverBuild: {
      checkoutFolder: fixture.checkout,
      run: runnerFor({ fixture, },),
    },
  };
  return await startedTheHeldBatchesOfOnePass(options,);
}

/**
 The position of the command of the pass that was a build, which is the one whose words name the bundler's configuration.

 @param commands - every command of the pass, in the order it ran them

 @returns the position of the build's command, or the position a search that found none answers with

 @example
 ```ts
 const build = buildIndexIn({ commands: fixture.commands, });
 ```
 */
function buildIndexIn({ commands, }: { readonly commands: readonly string[] },): number {
  return commands.findIndex(function isABuild(command: string,): boolean {
    return command.includes(BUNDLER_WORD,);
  },);
}

/**
 The position of the launcher's start among the pass's commands.

 @param commands - every command of the pass, in the order it ran them

 @returns the position of the launcher's start

 @example
 ```ts
 const launcher = launcherIndexIn({ commands: fixture.commands, });
 ```
 */
function launcherIndexIn({ commands, }: { readonly commands: readonly string[] },): number {
  return commands.indexOf(LAUNCHER_START,);
}

//endregion The fixture

await describe({
  name: 'the driver is built before the batch that would run it',
  children: [
    it({
      name: 'runs the driver\'s build before it starts the launcher of the batch',
      fn: async function theBuildComesFirst(): Promise<void> {
        await using fixture = await makeFixture();
        /**
         The lines the pass printed.
         */
        const lines: string[] = [];
        await onePass({
          fixture,
          lines,
        },);
        /**
         The position of the build among the pass's commands.
         */
        const build = buildIndexIn({ commands: fixture.commands, },);
        /**
         The position of the launcher's start among them.
         */
        const launcher = launcherIndexIn({ commands: fixture.commands, },);
        // A merged change is invisible to every batch after it until something rebuilds these files, which is what a person did by
        // hand on 2026-12-06. So the pass builds them itself, and does so before the launcher of the batch that needs them starts.
        expect(launcher,).toBeGreaterThan(-1,);
        expect(build,).toBeGreaterThan(-1,);
        expect(build,).toBeLessThan(launcher,);
      },
    },),
    it({
      name: 'records the commit the driver\'s build was made at',
      fn: async function theBuildIsRecorded(): Promise<void> {
        await using fixture = await makeFixture();
        /**
         The lines the pass printed.
         */
        const lines: string[] = [];
        await onePass({
          fixture,
          lines,
        },);
        /**
         What the checkout's record of the driver's build holds.
         */
        const record = JSON.parse(await readFile(
          join(
            fixture.checkout,
            '.cache',
            'pi-shared-subagent-driver-built-files.json',
          ),
          'utf8',
        ),) as { readonly head?: string };
        // The record is what the start after this one reads instead of building again, so a build that is not recorded is one every
        // pass repeats.
        expect(record.head,).toBe(HEAD,);
      },
    },),
    it({
      name: 'says in one line that the batch it starts runs the rebuilt driver',
      fn: async function theLineNamesTheBuild(): Promise<void> {
        await using fixture = await makeFixture();
        /**
         The lines the pass printed.
         */
        const lines: string[] = [];
        await onePass({
          fixture,
          lines,
        },);
        expect(lines.join('\n',),).toContain('the driver\'s build',);
      },
    },),
  ],
},);
