#!/usr/bin/env node
/**
 Drive plan step 14's guest arm in a throwaway `mvm` guest: the removal's lineage proof, bookmark rule, intent and
 plan against a real pool.

 The proof reads `/dev/zfs`, so no control on a person's machine may run it against a pool it did not build. This driver
 borrows the ZFS binding's guest recipe for the parts that are not the wrapper's
 (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`): it creates the Ubuntu 24.04 guest and prepares it
 with OpenZFS 2.4.4, the Rust toolchain and `cargo-nextest`, then builds this crate inside it, runs the arm, and destroys
 the guest.

 The arms, as the plan's steps 14 and 15 ask
 (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`, "Step 14" and "Step 15"):
 step 14's:
 - the healthy removal enters, writes its plan and prints the one own snapshot it loses;
 - VM item 11's promote: the proof refuses a promoted clone before the first delete, every protected snapshot and
   bookmark tuple survives, and reverse promotion restores the recorded lineage;
 - VM item 13's bookmarks: a bookmark a live snapshot explains passes, and one whose snapshot went refuses and is named,
   and the force count at a bookmark nothing explains beside a destruction plan that stands, once with no force, once
   with one and once with two;
 - VM item 12's replacement and grants: the decided grant set carries no lineage-changing permission, and a same-name
   replacement clone refuses on its GUID;

 and step 15's, through the library's writing path, because the removal's command path stays cut until step 16:
 - a healthy removal destroys the clone's own snapshots, records every answer and stops before the head destroy;
 - the look inside the entry refuses a mark that is already there, with nothing written;
 - the first check refuses a mark that appears after the look, with no request sent;
 - the owed measurement's second half: the mark appears after the batch and the head check refuses, with the plan
   keeping what the batch destroyed and the Git registration surviving;
 - a replacement clone whose different origin is marked refuses at the entry's own proof, with no request sent.

 Usage: env-local-json exec --keys OVH_ENDPOINT,OVH_APPLICATION_KEY,OVH_APPLICATION_SECRET,OVH_CONSUMER_KEY,MVM_OVH_PROJECT_ID -- node e2e/removal-lineage-proof-guest.ts <create|prepare|run|destroy|all> [--name <guest>] [--log-dir <dir>]
 `create` refuses a name `mvm list` already reports, and `all` destroys only a guest its own `create` returned.

 The evidence of one run is `removal-lineage-arm.log`, pulled back into the log directory, and a run passes only when
 every one of the seven arms printed its own lines and nextest reported no arm as failed, with no `SKIPPED` line, so an
 arm that returned without running fails the run instead of reporting a green suite. A refusal names the arm and what
 nextest reported about it (`removal-lineage-proof-guest-arms-fixture.ts`).
 */
import { mkdir, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  FOLDER_MODE,
} from '../bin/mvm-guest-bounds.ts';
import {
  holdsLineStartingWith,
} from '../bin/mvm-guest-arm-log.ts';
import {
  requireTheArmsLines,
} from './removal-lineage-proof-guest-arms-fixture.ts';
import {
  ARM_LOG,
  SKIP_WORD,
  armScript,
  buildScript,
} from './removal-lineage-proof-guest-arm-scripts.ts';
import {
  GuestDriverError,
  refusalOf,
} from '../bin/mvm-guest-error.ts';
import {
  guestBackend,
} from '../bin/mvm-guest-backend.ts';
import type { GuestFacts, } from '../bin/mvm-guest-guest-facts.ts';
import {
  pushWorktreeSnapshot,
  recipe,
} from '../bin/mvm-guest-host-command.ts';
import {
  type GuestDriverOptions,
  guestDriverOptions,
} from '../bin/mvm-guest-options.ts';
import {
  awaitDetachedGuestScript,
  pullGuestLog,
  startDetachedGuestScript,
} from '../bin/mvm-guest-detached-script.ts';
import {
  runWholeGuestRun,
} from '../bin/mvm-guest-whole-run.ts';

//region Constants

/**
 Milliseconds the guest's build of the library and its tests may take.

 Measured on this host at one job: 24m55s on 2026-11-25T14:45 and 38m16s at 15:33, both while other rounds built on the
 same machine, and a third run was killed at the 40 minutes this bound was. The bound is a stop for a build that hangs,
 not a deadline the machine is expected to meet, so it carries room for a slower build under the load this host's
 rounds make.
 */
const CRATE_BUILD_TIMEOUT_MS = 5_400_000;

/**
 Milliseconds the guest arm may take.

 Sized from this driver's own recorded run at the size this package's guests name: its whole `run`, the build included,
 took 30 min 32 s at b3-8-flex (`e2e/README.md`, "The ZFS removal's guest arms on the merged tree, 2026-11-28"), and the
 arms are that run less its build. Every arm now runs whatever the others did (issue 6710), so the arm phase is longer
 than the record's own, whose nextest run stopped at the destruction arm's failure; 35 minutes is the whole recorded run
 with room, and the bound is a stop for an arm that hangs rather than a figure the guest is expected to meet.
 */
const ARM_TIMEOUT_MS = 2_100_000;

/**
 Milliseconds the host waits past the build's own bound, so the guest can write the status line the host reads.
 */
const BUILD_FINISH_MARGIN_MS = 180_000;

/**
 Milliseconds the host waits past the arm's own bound, so the guest can write the status line the host reads.
 */
const ARM_FINISH_MARGIN_MS = 120_000;

/**
 The guest name a run takes when the command line names none.
 */
const DEFAULT_GUEST_NAME = 'removal-lineage-proof';

/**
 The log directory a run takes when the command line names none: this package's build folder.
 */
const DEFAULT_LOG_DIRECTORY_NAME = 'removal-lineage-guest-logs';

//region Arguments

/**
 The log directory a run keeps its logs in, which this package's build folder holds unless the command line names one.

 @returns the directory this package's build folder holds for this driver's logs

 @example
 ```ts
 defaultLogDirectory(); // <package>/target/removal-lineage-guest-logs
 ```
 */
function defaultLogDirectory(): string {
  return resolve(
    import.meta.dirname,
    '..',
    'target',
    DEFAULT_LOG_DIRECTORY_NAME,
  );
}



//endregion Arguments

//region Steps

/**
 Create the guest, refusing a name another run holds.

 @param chosen - the run's options

 @throws GuestDriverError when the recipe's creation refused

 @example
 ```ts
 await create({ chosen });
 ```
 */
async function create({ chosen, }: { readonly chosen: GuestFacts; },): Promise<void> {
  await recipe({
    chosen,
    step: 'create',
  },);
}

/**
 Install OpenZFS 2.4.4, the Rust toolchain and `cargo-nextest` in the guest.

 @param chosen - the run's options

 @throws GuestDriverError when the recipe's preparation refused

 @example
 ```ts
 await prepare({ chosen });
 ```
 */
async function prepare({ chosen, }: { readonly chosen: GuestFacts; },): Promise<void> {
  await recipe({
    chosen,
    step: 'prepare',
  },);
}



/**
 The refusal the arm step ended with, as a list holding it, empty when the step passed.

 The step is awaited rather than thrown from here, because the driver refuses with the arm the pulled log names and only
 falls back to this refusal when the log says nothing about one.

 @param chosen - the run's options

 @returns one entry holding the step's refusal, or no entry when it passed

 @example
 ```ts
 await theArmsStepRefusals({ chosen });
 ```
 */
async function theArmsStepRefusals({ chosen, }: { readonly chosen: GuestFacts; },): Promise<readonly Error[]> {
  try {
    await awaitDetachedGuestScript({
      chosen,
      log: 'removal-lineage-arm-shell.log',
      finishTimeoutMilliseconds: ARM_TIMEOUT_MS + ARM_FINISH_MARGIN_MS,
    },);
  }
  catch (error) {
    return [refusalOf({ caught: error, },),];
  }
  return [];
}

/**
 Push a repository-shaped snapshot of the wrapper, build it in the guest, and run every arm.

 @param chosen - the run's options

 @throws GuestDriverError naming the step that refused, or the marker the pulled log lacks

 @example
 ```ts
 await run({ chosen });
 ```
 */
async function run({ chosen, }: { readonly chosen: GuestFacts; },): Promise<void> {
  await pushWorktreeSnapshot({ chosen, },);
  await startDetachedGuestScript({
    chosen,
    script: buildScript(),
    log: 'removal-lineage-build.log',
    timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS,
    nameCheck: 'none',
  },);
  await awaitDetachedGuestScript({
    chosen,
    log: 'removal-lineage-build.log',
    finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
  },);
  await startDetachedGuestScript({
    chosen,
    // The arms compare `gethostname()` with the name they are given, and a guest reached over `ssh` answers
    //  `mvm-<name>`, so the backend's own answer for this name is what the script exports.
    script: armScript({
      name: guestBackend()
        .hostnameOf(chosen.name),
    },),
    log: 'removal-lineage-arm-shell.log',
    timeoutMilliseconds: ARM_TIMEOUT_MS,
    nameCheck: 'none',
  },);
  /**
   The arm step's own refusal, which the guest's script writes without naming an arm: the log it wrote is what says
   which arms are red, so that reading is the refusal a person reads first.
   */
  const stepRefusals: readonly Error[] = await theArmsStepRefusals({ chosen, },);
  /**
   The arm's own output, as the host pulled it back.
   */
  const pulled = await pullGuestLog({
    chosen,
    file: ARM_LOG,
    log: 'host-pull-arm.log',
  },);
  // A test binary that returned without running prints the skip word and exits zero, so the log says so before the
  // arm's missing lines are read: an arm that returned is a different defect from one whose lines were lost.
  if (holdsLineStartingWith({
    text: pulled,
    word: SKIP_WORD,
  },)) {
    throw new GuestDriverError('the pulled arm log holds a SKIPPED line, so the arm did not run',);
  }
  // Every arm's own lines are read against what nextest reported about that arm, so a refusal names the arm rather than
  // the first line of a log holding five arms' output.
  requireTheArmsLines({ log: pulled, },);
  /**
   The step's own refusal, when the log's reading found nothing to say about an arm.
   */
  const [stepRefusal,] = stepRefusals;
  if (stepRefusal !== undefined)
    throw stepRefusal;
}

/**
 Destroy the guest and keep the list of what is left.

 @param chosen - the run's options

 @throws GuestDriverError when the recipe's destruction refused

 @example
 ```ts
 await destroy({ chosen });
 ```
 */
async function destroy({ chosen, }: { readonly chosen: GuestFacts; },): Promise<void> {
  await recipe({
    chosen,
    step: 'destroy',
  },);
}

/**
 Create, prepare, run and destroy, in that order, destroying even when a step refused.

 @param chosen - the run's options

 @throws GuestDriverError naming the step that refused, after the guest it created is gone

 @example
 ```ts
 await all({ chosen });
 ```
 */
async function all({ chosen, }: { readonly chosen: GuestDriverOptions; },): Promise<void> {
  await runWholeGuestRun({
    label: 'git-policy removal-lineage guest',
    chosen,
    keepGuest: chosen.keepGuest,
    steps: {
      create,
      prepare,
      work: run,
      destroy,
    },
  },);
}

//endregion Steps

//region The command line

/**
 The steps this driver knows, and nothing else.
 */
const steps: ReadonlyMap<string, (chosen: GuestDriverOptions,) => Promise<void>> = new Map([
  [
    'create',
    async function createStep(chosen: GuestDriverOptions,): Promise<void> {
      await create({ chosen, },);
    },
  ],
  [
    'prepare',
    async function prepareStep(chosen: GuestDriverOptions,): Promise<void> {
      await prepare({ chosen, },);
    },
  ],
  [
    'run',
    async function runStep(chosen: GuestDriverOptions,): Promise<void> {
      await run({ chosen, },);
    },
  ],
  [
    'destroy',
    async function destroyStep(chosen: GuestDriverOptions,): Promise<void> {
      await destroy({ chosen, },);
    },
  ],
  [
    'all',
    async function allStep(chosen: GuestDriverOptions,): Promise<void> {
      await all({ chosen, },);
    },
  ],
],);

/**
 The options this run was given.
 */
const chosen = guestDriverOptions({
  argv: process.argv
    .slice(2,),
  defaultName: DEFAULT_GUEST_NAME,
  defaultLogDir: defaultLogDirectory(),
},);

// The run's own word decides which machine every step drives, so a run that names no backend is refused here rather
// than by the step table, which says only which steps this driver has.
guestBackend();

/**
 The step this run performs.
 */
const step = steps.get(chosen.step,);
if (step === undefined) {
  throw new GuestDriverError(`unknown step '${chosen.step}'; use ${[...steps.keys(),].join(', ',)}`,);
}
await mkdir(
  chosen.logDir,
  {
    recursive: true,
    mode: FOLDER_MODE,
  },
);
await step(chosen,);

//endregion The command line
