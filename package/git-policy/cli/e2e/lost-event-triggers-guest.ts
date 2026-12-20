#!/usr/bin/env node
/**
 Run plan step 19's lost-event cases in a throwaway `mvm` guest with a real ZED.

 The handler side of the lost-event triggers is a ZED delivery, the event filter that decides on it, and the merge
 device around one pass, so the cases need a real `zfs-zed.service`, a real kernel event queue and a real `/run`.
 Nothing here touches the host: the guest's own file-backed pool holds every dataset, and the guest's own ZED
 delivers every event.

 The installed zedlet is this arm's own: a link to the crate's built test binary whose one test runs per delivery,
 reads the delivery ZED handed it, decides it through the released filter and, when the event passes, runs the
 released merge device around a stand-in pass that files the product's receipt. The stand-in is the pass's work
 alone: it reads the request this driver wrote on disk rather than the clone's intent property, because the sweep
 that reads that property is plan step 8's and is not this round's.

 Usage: pants --no-pantsd export-codegen //package/git-policy/cli:e2e.lost-event-triggers -- <check|create|prepare|arms|judge|destroy|all>
          [--test-archive <trusted tar file>] [--name <guest>] [--log-dir <dir>] [--keep-guest]
 `create` refuses a name `mvm list` already reports, and `all` destroys only a guest its own `create` returned.

 The evidence of one run is `lost-event-arm.log` and `lost-event-judge.log`, pulled back into the log directory,
 and a run passes only when the first carries every `LOST-EVENT` marker and the second carries
 `LOST-EVENTS every case held` and no `SKIPPED` line, so an arm that returned without running fails the run.

 The cases are `e2e/lost-event-arms/zed-arms.ts`: the fixture the pool and the zedlet need, and one shell script
 per case.
 */
import {
  guestBackend,
} from '../bin/mvm-guest-backend.ts';
import {
  mkdir,
  mkdtempDisposable,
} from 'node:fs/promises';
import {
  resolve,
} from 'node:path';

import {
  runArguments,
  type RunArguments,
} from '../bin/mvm-guest-options.ts';
import {
  recipe,
} from '../bin/mvm-guest-host-command.ts';
import { runWholeGuestRun, } from '../bin/mvm-guest-whole-run.ts';
import { recipeStepOf, } from '../bin/mvm-guest-recipe-step.ts';
import type {
  GuestFacts,
} from '../bin/mvm-guest-guest-facts.ts';
import {
  checkGuestTest,
  type GuestTest,
  installGuestTest,
} from './lost-event-arms/prebuilt-guest-test.ts';
import {
  caseScript,
  judgeArguments,
  judgeLog,
  pullArmLog,
} from './lost-event-arms/zed-arms.ts';

/**
 The guest name a run uses when the command line names none.
 */
const defaultGuestName = 'zfs-r9-lost-event-triggers';

/**
 The log folder a run uses when the command line names none, relative to the
 package's own folder.
 */
const defaultLogFolder = 'target/lost-event-guest-logs';

/**
 What one run names: the step, the guest, the log folder and whether `all`
 keeps the guest.
 */
type Options = {
  /**
   The step the command line names.
   */
  readonly step: string;
  /**
   The trusted native test build to check before the run needs a machine.
   */
  readonly archive: string;
  /**
   The guest's `mvm` name.
   */
  readonly name: string;
  /**
   The folder this run writes its logs in.
   */
  readonly logDir: string;
  /**
   Whether `all` keeps the guest for a person to inspect.
   */
  readonly keepGuest: boolean;
};

/**
 The step and the values the command line gave it.

 @param argumentsRead - the words the command line gave, after the script's path

 @returns the step, the guest's name, the log folder and whether the guest is kept

 @example
 ```ts
 options({ argumentsRead: runArguments({ argv: ['arms', '--name', 'zfs-r9-lost'] }) });
 ```
 */
function options({
  argumentsRead,
}: {
  readonly argumentsRead: RunArguments;
},): Options {
  return {
    step: argumentsRead.step,
    archive: argumentsRead.values
      .get('--test-archive',)
      ?? resolve(
        import.meta.dirname,
        '../target/verification/native-tests.tar.zst',
      ),
    name: argumentsRead.values
      .get('--name',)
      ?? defaultGuestName,
    logDir: argumentsRead.values
      .get('--log-dir',)
      ?? resolve(
        import.meta.dirname,
        '..',
        defaultLogFolder,
      ),
    keepGuest: argumentsRead.flags
      .has('--keep-guest',),
  };
}

/**
 Create the guest, refusing a name another run holds.

 @param chosen - the run's options

 @throws Error naming the recipe step and its status

 @example
 ```ts
 await create(chosen);
 ```
 */
async function create(chosen: Options,): Promise<void> {
  await recipe({
    chosen,
    step: 'create',
  },);
}

/**
 Prepare OpenZFS for the checked executable without a guest Rust installation.

 @param chosen - the run's options

 @throws Error naming the recipe step and its status

 @example
 ```ts
 await prepare(chosen);
 ```
 */
async function prepare(chosen: Options,): Promise<void> {
  await recipe({
    chosen,
    step: 'prepare-zfs',
  },);
}

/**
 Destroy the guest.

 @param chosen - the run's options

 @throws Error naming the recipe step and its status

 @example
 ```ts
 await destroy(chosen);
 ```
 */
async function destroy(chosen: Options,): Promise<void> {
  await recipe({
    chosen,
    step: 'destroy',
  },);
}

/**
 Install the verified binary and run the delivery cases.

 @param chosen - the run's guest and log folder

 @param binary - the test target verified before creating the guest

 @throws Error naming the step that refused, or the marker a pulled log lacks

 @example
 ```ts
 await arms({ chosen, binary });
 ```
 */
async function arms({
  chosen,
  binary,
}: {
  readonly chosen: GuestFacts;
  readonly binary: GuestTest;
},): Promise<void> {
  await installGuestTest({
    chosen,
    binary,
  },);
  /**
   The case log the guest wrote, whose markers the pull refused when one was
   missing.
   */
  const pulled: string = await pullArmLog({ chosen, },);
  console.log(`lost-event arm log: ${String(pulled.length,)} bytes`);
}

/**
 Judge every case from the deliveries and the receipts the run left.

 @param chosen - the run's guest and log folder

 @throws Error naming the marker the judge's log lacks

 @example
 ```ts
 await judge(chosen);
 ```
 */
async function judge(chosen: GuestFacts,): Promise<void> {
  /**
   What the judge printed, whose last line reports every case held.
   */
  const printed: string = await caseScript({
    chosen,
    script: judgeArguments(),
    log: judgeLog,
    seconds: 300,
  },);
  if (!printed.includes('LOST-EVENTS every case held')) {
    throw new Error(`the judge did not report every case: see ${chosen.logDir}/${judgeLog}`,);
  }
}

/**
 Inspect the build on the host first, even for a run that will create its own guest.
 Keep the extracted file private to this run until the last transfer has finished.

 @param chosen - the caller's step, guest, log directory and trusted archive

 @throws GuestDriverError when a test, a transfer or a guest step refuses
 */
async function runWithTheCheckedBinary(chosen: Options,): Promise<void> {
  /**
   A fresh directory for one member, removed on success or a refused step.
   */
  await using directory = await mkdtempDisposable(resolve(
    chosen.logDir,
    'zed-test-',
  ),);
  /**
   The one test executable checked before the first chargeable operation.
   */
  const binary = await checkGuestTest({
    chosen,
    archive: chosen.archive,
    directory: directory.path,
  },);
  console.log(`Verified ${chosen.archive} for both ZED tests. Test executable SHA-256 ${binary.digest}`);
  if (chosen.step === 'check')
    return;
  if (chosen.step === 'arms') {
    await arms({
      chosen,
      binary,
    },);
    return;
  }
  await runWholeGuestRun({
    label: 'lost-event triggers guest',
    chosen,
    keepGuest: chosen.keepGuest,
    steps: {
      create: recipeStepOf({ step: 'create', },),
      prepare: recipeStepOf({ step: 'prepare-zfs', },),
      async work(run,) {
        await arms({
          chosen: run.chosen,
          binary,
        },);
        await judge(run.chosen,);
      },
      destroy: recipeStepOf({ step: 'destroy', },),
    },
  },);
}

/**
 The steps this driver knows, and nothing else.
 */
const steps: ReadonlyMap<string, (chosen: Options,) => Promise<unknown>> = new Map([
  [
    'create',
    create,
  ],
  [
    'prepare',
    prepare,
  ],
  [
    'check',
    runWithTheCheckedBinary,
  ],
  [
    'arms',
    runWithTheCheckedBinary,
  ],
  [
    'judge',
    judge,
  ],
  [
    'destroy',
    destroy,
  ],
  [
    'all',
    runWithTheCheckedBinary,
  ],
]);

/**
 Run the step the command line named.

 @param chosen - the run's options

 @throws Error naming the step the driver does not know

 @example
 ```ts
 await runTheStep(chosen);
 ```
 */
async function runTheStep(chosen: Options,): Promise<void> {
  /**
   The step the command line named, or nothing when this driver does not know it.
   */
  const step = steps.get(chosen.step,);
  if (step === undefined)
    throw new Error(`unknown step ${chosen.step}; the steps are ${[...steps.keys(),].join(', ')}`);

  await mkdir(
    chosen.logDir,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await step(chosen,);
  console.log(`lost-event triggers guest: step '${chosen.step}' finished; logs in ${chosen.logDir}`);
}

/**
 The words the command line gave, after the script's path.
 */
const words: readonly string[] = process.argv
  .slice(2);
/**
 The step and the values the command line gave it.
 */
const chosen: Options = options({
  argumentsRead: runArguments({ argv: words, },),
},);
// The run's own word decides which machine every step drives, so a run that names no backend is refused here rather
// than by the step table, which says only which steps this driver has.
if (chosen.step !== 'check')
  guestBackend();
await runTheStep(chosen,);
