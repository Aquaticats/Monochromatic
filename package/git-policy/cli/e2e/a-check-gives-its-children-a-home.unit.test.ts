/**
 Holds that a host-side check of this folder hands the driver it starts a home of the check's own, so nothing a driver's
 children make lands in the account's `mvm` store.

 What:
  Each driver the folder's listing check starts is started the same way, as the driver's own `create` step with the
  stand-in `mvm` first on its `PATH`, and with three folders of this control's own:
  the folder the run names in `CHECK_HOME`, the home the check starts the driver with, and one more for the arm that
  proves the reading can see a write. Each arm runs the driver's `create` once and reads one thing.

 Why:
  `AGENTS.md` says a state-mutating verification uses disposable fixtures, including a temporary `HOME`, never real or
  shared state (rule `THR`), and that environment-sensitive tests inject disposable homes (rule `HOM`). A local
  `mvm create` makes the machine's folder and the folder its share is mounted from under `homedir()`
  (`package/mvm/cli/src/create.ts:170` `mkdir(vmDir)` and `:257` `mkdir(sharedDir)`), which is what issue 6716 records:
  six `stand-in-…` folders under the account's real store, each holding one empty `shared` folder. The drivers that made
  them were started by a round's script with the account's home, and a check that starts one must hand it a home of its
  own instead.

  The arm that proves a write is only meaningful once a home is handed over: without the injection the write lands in
  the home the check started the driver with, so the reading here can see a write and its absence means something.

  No guest, no machine and no provider is reached: `create` is the first step of each driver and it reaches two commands,
  the backend's listing, which the stand-in answers from a fixture, and the recipe's own `create`, which is the stand-in
  this file writes. That stand-in makes the two folders a real local `mvm create` makes, under the `HOME` it inherits,
  and records that `HOME` and the words it was given; no claim about real `mvm` output rests on it.
 */
import {
  mkdir,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GUEST_BACKEND_ENV_VAR,
  GUEST_BACKENDS,
  type GuestBackend,
} from '../bin/mvm-guest-backend.ts';
import { runGateCommand, } from '../bin/native-gate-run.ts';
import { createGateScratchDirectory, } from '../bin/stand-in-gate-programs-for-tests.ts';
import {
  createMvmStandIn,
  type StandInAnswer,
} from '../bin/stand-in-mvm-for-tests.ts';
import { writeStandInNodePrograms, } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  type GuestDriver,
  THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS,
} from './the-guest-drivers-a-host-side-check-starts-fixture.ts';

//region The one answer and the one subject of every arm

/**
 The guest each arm names, which no provider is ever asked about.
 */
const GUEST_NAME = 'zh-r1';

/**
 Another guest a fixture's listing names, so the listing is read and names none of this call's.

 A create whose listing was read and names no guest of its own asks the recipe for the guest, which is the step that
 makes a machine's folders.
 */
const ANOTHER_GUEST = 'zh-r2';

/**
 The listing a read machine gives when it names another guest and none of this call's, in the shape `mvm list` writes it:
 the name padded to a column, then the guest's state.
 */
const LISTING_HOLDING_ANOTHER_GUEST: StandInAnswer = {
  status: 0,
  stdout: `${ANOTHER_GUEST}   active\n`,
};

/**
 The backend every arm gives the driver, which is the one whose `create` keeps its machines under a home.

 A cloud backend keeps its instances at the provider and makes no machine folder under a home
 (`package/mvm/cli/src/backend/ovh/ssh-key.ts`), so the arms drive the local one. The record is the module's own
 (`bin/mvm-guest-backend.ts`), which is where every guest step of this package takes its backend from: an arm that needs
 one machine kind names the module's record for it rather than a word of its own.
 */
const THE_LOCAL_BACKEND: GuestBackend = GUEST_BACKENDS.libvirt;

/**
 The variable the stand-in for the recipe's `create` step reads the backend word it may accept from.

 The word is handed in rather than written into the stand-in's text, so this file spells no backend at all and the guard
 `bin/mvm-guest-backend.unit.test.ts` holds for that file keeps its meaning.
 */
const THE_BACKEND_THE_SUBJECT_MUST_DRIVE = 'MVM_STAND_IN_LOCAL_CREATE_BACKEND';

/**
 Milliseconds one driver's `create` may run before the runner stops it, which is the bound the folder's listing check
 gives the same step.
 */
const ONE_CREATE_MILLISECONDS = 60_000;

/**
 The variable this control's stand-in for the recipe's `create` step records the `HOME` and the words it was given in.

 The variable is the control's own; nothing else reads it.
 */
const THE_RECORD_OF_THE_RECIPE_STEP = 'MVM_STAND_IN_LOCAL_CREATE_RECORD';

/**
 The stand-in for the recipe's `create` step, written as the `<programs>/node` a driver finds first on its `PATH`.

 It stands for the step's one effect a check can read: a real local `mvm create` makes the machine's folder and then the
 folder its share is mounted from (`package/mvm/cli/src/create.ts:170`, `mkdir(vmDir)`, and `:257`,
 `mkdir(sharedDir)`), and the recipe's `create` step reaches `mvm create`. It makes those two folders under the `HOME` it
 inherits, records that `HOME` and its words, and answers zero; it refuses a backend word that is not the local one,
 because only a local create makes folders under a home.
 */
const standInLocalCreateProgram = `
const fs = require('node:fs')
const path = require('node:path')

const words = process.argv.slice(2)
const record = process.env.${THE_RECORD_OF_THE_RECIPE_STEP}
if (!record) {
  console.error('stand-in local create: ${THE_RECORD_OF_THE_RECIPE_STEP} names no file')
  process.exit(64)
}
const backendAt = words.indexOf('--backend')
const backend = backendAt === -1 ? '' : words[backendAt + 1]
const accepted = process.env.${THE_BACKEND_THE_SUBJECT_MUST_DRIVE}
if (backend !== accepted) {
  console.error('stand-in local create: this stands for a create on ' + accepted + ', and the words name ' + backend)
  process.exit(64)
}
const nameAt = words.indexOf('--name')
const name = nameAt === -1 ? '' : words[nameAt + 1]
const home = process.env.HOME ?? ''
const store = path.join(home, '.local', 'share', 'mvm', 'vms')
fs.mkdirSync(path.join(store, name, 'shared'), { recursive: true })
fs.appendFileSync(record, JSON.stringify({ home, words }) + String.fromCharCode(10))
`;

//endregion The one answer and the one subject of every arm

//region Reading the machine store under a home

/**
 The folder `mvm` keeps its machines in, under a home (`DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts`).
 */
const MACHINE_STORE_FROM_A_HOME: readonly string[] = [
  '.local',
  'share',
  'mvm',
  'vms',
];

/**
 The machine store under one home, whether or not it is there.

 @param home - the home whose store is named

 @returns the store's own path under that home

 @example
 ```ts
 machineStoreUnder({ home: '/a/home' }); // '/a/home/.local/share/mvm/vms'
 ```
 */
function machineStoreUnder({ home, }: { readonly home: string },): string {
  return join(
    home,
    ...MACHINE_STORE_FROM_A_HOME,
  );
}

/**
 Every path under a folder, itself excluded, and none when the folder is not there at all.

 A store a subject never wrote is a folder that does not exist, and that is an answer rather than a refusal: an arm
 that reads it as an error could never hold that nothing was written.

 @param folder - the folder to read

 @returns every path under it, in order, and none when it is not there

 @example
 ```ts
 pathsUnder({ folder: '/a/home/.local/share/mvm/vms' }); // ['zh-r1', 'zh-r1/shared']
 ```
 */
async function pathsUnder({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  try {
    return (await readdir(
      folder,
      {
        encoding: 'utf8',
        recursive: true,
      },
    )).toSorted();
  }
  catch (caught) {
    // A store no subject has written is not there, which is the reading every arm that holds nothing was written makes.
    if ((Error.isError(caught,)) && ('code' in caught) && (caught.code === 'ENOENT'))
      return [];
    throw caught;
  }
}

/**
 The record the stand-in for the recipe's step wrote, or empty text when it wrote none.

 A create that refused before the recipe's step is a case this reads as "no step ran", not as a failure of the reading.

 @param record - the file the stand-in appends one line to per recipe step

 @returns every line it wrote, and empty text when it wrote none

 @example
 ```ts
 await recordedSteps({ record: '/a/fixture/recipe-steps.jsonl' });
 ```
 */
async function recordedSteps({ record, }: { readonly record: string },): Promise<string> {
  try {
    return await readFile(
      record,
      'utf8',
    );
  }
  catch (caught) {
    // A record no step wrote is a file that is not there, which this arm reads as no step rather than as a failure.
    if ((Error.isError(caught,)) && ('code' in caught) && (caught.code === 'ENOENT'))
      return '';
    throw caught;
  }
}

//endregion Reading the machine store under a home

//region The three folders each arm gives one run

/**
 The folders one arm works in: the check home the run is given, the home the driver is started with, and the folder that
 stands for the account's own home when no check home is handed over.
 */
type TheFoldersOfOneArm = {
  /**
   The folder the run names in `CHECK_HOME`, which is the whole of what a driver's children may write to.

   Nothing here makes the folders inside it: the driver does, from the variable, which is what an arm holds.
   */
  readonly checkHome: string;
  /**
   The home this control starts the driver with, which stands in for the account's home so no arm writes that.
   */
  readonly startedWith: string;
  /**
   The home the arm that proves the reading can see a write gives the driver, with no check home named.
   */
  readonly withoutACheckHome: string;
};

/**
 Make the three folders one arm works in, inside the arm's own scratch folder.

 Each arm works in a scratch folder of its own, so two arms of this file never read each other's store.

 @param scratch - the arm's own scratch folder

 @returns the three folders, none of them made by this call beyond the scratch folder itself

 @example
 ```ts
 theFoldersOfOneArm({ scratch: '/a/scratch/folder' });
 ```
 */
async function theFoldersOfOneArm({ scratch, }: { readonly scratch: string },): Promise<TheFoldersOfOneArm> {
  /**
   The three folders, named rather than made: the driver makes the folders inside the check home, and the two homes the
   control starts a driver with are made by this call because a driver writes into them as it stands.
   */
  const folders: TheFoldersOfOneArm = {
    checkHome: join(
      scratch,
      'the-folder-the-run-names',
    ),
    startedWith: join(
      scratch,
      'the-home-the-check-starts-it-with',
    ),
    withoutACheckHome: join(
      scratch,
      'the-home-of-the-arm-with-no-check-home',
    ),
  };
  await Promise.all([folders.startedWith, folders.withoutACheckHome,].map(async function oneHome(home: string) {
    await mkdir(
      home,
      { recursive: true, },
    );
  },));
  return folders;
}

//endregion The three folders each arm gives one run

//region Starting one driver's `create` step

/**
 What one arm read after the driver it started ended: how that ended, the `HOME` every run of the recipe's step was
 given, and the words of those runs.
 */
type TheRunOfOneArm = {
  /**
   The status the driver exited with.
   */
  readonly status: number;
  /**
   Everything the driver wrote on standard error, which a refusal is read from.
   */
  readonly stderr: string;
  /**
   The `HOME` each recipe step was given, in the order the steps ran, and none when no step ran.
   */
  readonly homesSeen: readonly string[];
};

/**
 Start one driver's `create` step as the folder's listing check starts it, with the folders one arm gives it.

 The child is the driver's own file, run by this process's Node, so the arm drives the shipped entry point and never a
 copy of it: the step word, the flags, the error a person reads and the exit status are the driver's own. The stand-in
 `mvm` answers the listing and the stand-in written above is the `node` on that child's `PATH`, so the recipe's `create`
 step is the control's own subject rather than the recipe.

 The environment is a record this arm builds and hands the child, never this process's own environment: `AGENTS.md` and
 the package's guide say a test changes neither the environment nor anything else process-wide, and gives the record to
 the child it starts instead (`doc/how-to-write-this-packages-code-and-tests.md`, "Nothing a test changes may be
 process-wide").

 @param driver - the driver to start, from this file's own folder

 @param folders - the three folders this arm works in

 @param checkHome - the folder to name in `CHECK_HOME`, or nothing for the arm that hands over no check home

 @returns how the driver ended, and the `HOME` each recipe step it started was given

 @example
 ```ts
 await runCreate({ driver: THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS[0], folders, checkHome: folders.checkHome });
 ```
 */
async function runCreate({
  driver,
  folders,
  checkHome,
}: {
  readonly driver: GuestDriver;
  readonly folders: TheFoldersOfOneArm;
  readonly checkHome?: string;
},): Promise<TheRunOfOneArm> {
  await using standIn = await createMvmStandIn({
    answers: { list: [LISTING_HOLDING_ANOTHER_GUEST,], },
  },);
  await using scratch = await createGateScratchDirectory({ prefix: 'a-check-gives-its-children-a-home-', },);
  /**
   The folder the stand-in for the recipe's `create` step is written into, which goes first on the child's `PATH`.
   */
  const programs = join(
    scratch.path,
    'path',
  );
  await writeStandInNodePrograms({
    folder: programs,
    programs: { node: standInLocalCreateProgram },
  });
  /**
   The file the stand-in records the `HOME` and the words of every recipe step in.
   */
  const record = join(
    scratch.path,
    'recipe-steps.jsonl',
  );
  /**
   The driver's own words, which are the folder's listing check's words: the step every driver names first, then the
   guest and the folder its logs go in.
   */
  const outcome = await runGateCommand({
    program: process.execPath,
    args: [
      join(import.meta.dirname, driver.file,),
      'create',
      '--name',
      GUEST_NAME,
      '--log-dir',
      join(scratch.path, 'logs',),
    ],
    deadlineMilliseconds: ONE_CREATE_MILLISECONDS,
    environment: {
      ...standIn.environment,
      PATH: `${programs}:${standIn.environment.PATH}`,
      [GUEST_BACKEND_ENV_VAR]: THE_LOCAL_BACKEND.kind,
      [THE_BACKEND_THE_SUBJECT_MUST_DRIVE]: THE_LOCAL_BACKEND.kind,
      HOME: (checkHome === undefined) ? folders.withoutACheckHome : folders.startedWith,
      [THE_RECORD_OF_THE_RECIPE_STEP]: record,
      // The arm that hands no check home must hand none: the stand-in's environment is this process's own, which a run of
      // `test.unit` under a named `CHECK_HOME` would hand on, and a driver given one hands its own step that folder
      // rather than the home it was started with, so the arm that proves the reading can see a write would read the
      // wrong store. A value that is undefined is left out of a child's environment.
      CHECK_HOME: checkHome,
    } as NodeJS.ProcessEnv,
    workingDirectory: scratch.path,
  },);
  /**
   The record the stand-in wrote, one line per recipe step, or empty text when no step ran.
   */
  const recorded = await recordedSteps({ record, },);
  return {
    status: outcome.status,
    stderr: outcome.stderr,
    homesSeen: recorded.split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },)
      .map(function homeOfTheStep(line: string,): string {
        return (JSON.parse(line,) as { readonly home: string; }).home;
      },),
  };
}

//endregion Starting one driver's `create` step

await describe({
  name: '',
  children: THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS.map(function armsOfOneDriver(driver: GuestDriver,) {
    return describe({
      name: driver.file,
      children: [
        //region A driver handed a home of the check's own

        it({
          name: 'gives the recipe step it starts the home the run named, inside the folder it names',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'a-check-gives-its-children-a-home-', },);
            const folders = await theFoldersOfOneArm({ scratch: scratch.path, },);
            const run = await runCreate({
              driver,
              folders,
              checkHome: folders.checkHome,
            },);
            expect(run.status,).toBe(0,);
            // The one step the driver's create asks for, given the home the run named rather than the one it was started
            // with.
            expect(run.homesSeen,).toEqual([join(
              folders.checkHome,
              'home',
            ),],);
          },
        },),

        it({
          name: 'has a subject it starts make the machine store inside that home, and nothing outside it',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'a-check-gives-its-children-a-home-', },);
            const folders = await theFoldersOfOneArm({ scratch: scratch.path, },);
            /**
             Every path the store under the home this driver is started with held before the run.
             */
            const theStartedWithStoreBefore = await pathsUnder({ folder: machineStoreUnder({ home: folders.startedWith, },), },);
            const run = await runCreate({
              driver,
              folders,
              checkHome: folders.checkHome,
            },);
            expect(run.status,).toBe(0,);
            // The machine's folder and the folder its share is mounted from, which a local create makes, under the home
            // the run named.
            expect(await pathsUnder({ folder: machineStoreUnder({
              home: join(
                folders.checkHome,
                'home',
              ),
            },), },),).toEqual([
              GUEST_NAME,
              join(
                GUEST_NAME,
                'shared',
              ),
            ],);
            // And nothing of it under the home the check started the driver with.
            expect(await pathsUnder({ folder: machineStoreUnder({ home: folders.startedWith, },), },),).toEqual(theStartedWithStoreBefore,);
          },
        },),

        //endregion A driver handed a home of the check's own

        //region The arm that proves the reading can see a write

        it({
          name: 'reads a store a subject makes under the home it is started with, so a reading of no write means one',
          fn: async () => {
            await using scratch = await createGateScratchDirectory({ prefix: 'a-check-gives-its-children-a-home-', },);
            const folders = await theFoldersOfOneArm({ scratch: scratch.path, },);
            /**
             Every path the store under that home held before the run, which no home of this arm has written.
             */
            const theStoreBefore = await pathsUnder({ folder: machineStoreUnder({ home: folders.withoutACheckHome, },), },);
            const run = await runCreate({
              driver,
              folders,
            },);
            expect(run.status,).toBe(0,);
            expect(theStoreBefore,).toEqual([],);
            // A create no check home was handed over to makes the same two folders under the home it was started with,
            // so the reading the arms above make is one that can see a write.
            expect(await pathsUnder({ folder: machineStoreUnder({ home: folders.withoutACheckHome, },), },),).toEqual([
              GUEST_NAME,
              join(
                GUEST_NAME,
                'shared',
              ),
            ],);
          },
        },),

        //endregion The arm that proves the reading can see a write
      ],
    },);
  },),
},);
