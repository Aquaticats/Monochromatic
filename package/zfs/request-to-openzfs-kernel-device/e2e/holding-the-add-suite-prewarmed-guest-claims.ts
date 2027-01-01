// Holding the add-suite claims for the archive machine's own size and for guests made while the archive builds.

import {
  access,
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  ARCHIVE_MACHINE_MEMORY_GIB,
  ARCHIVE_MACHINE_VCPUS,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  ADD_ONLY_LIST_JSON,
  guestCreateNamesOf,
  rentedPlanOf,
  runSuiteInStandIn,
  SAMPLE_LIST_JSON,
  writePullLogs,
} from './fixture.the-rented-add-suite-world.ts';
import {
  makeWorld,
  startRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  prewarmGuestNamesOf,
} from './prewarming-add-suite-guests.ts';
import {
  rentedSharesOfPlan,
} from './the-add-suite-rented-shares.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';
import {
  holdTheAddSuitePrewarmFailureClaims,
} from './holding-the-add-suite-prewarm-failure-claims.ts';

//region Constants

/**
 The kernel release the stand-in guest answers with.
 */
const STAND_IN_KERNEL_RELEASE = '6.8.0-147-generic';

/**
 Milliseconds a scenario's suite child may take before the check ends it.
 */
const CHILD_WAIT_MS = 20_000;

/**
 Milliseconds between two looks for a stand-in event file.
 */
const EVENT_POLL_MS = 50;

/**
 The guest size the size claim names, unlike the archive machine's own size.
 */
const GUEST_VCPUS = '4';

/**
 The guest memory the size claim names, unlike the archive machine's own size.
 */
const GUEST_MEMORY_GIB = '12';

/**
 Milliseconds the stand-in archive build sleeps, longer than the three-second listing poll in
 `waiting-for-the-archive-machine.ts` so the suite lists the archive machine before the build ends.
 */
const LONG_ENOUGH_ARCHIVE_SLEEP_MS = 10_000;

//endregion Constants

//region Waiting and reading

/**
 Whether a file exists, reading the operating system's answer.

 @param path - file to look for

 @returns whether the file is there
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if ((Error.isError(error,) && ('code' in error))
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Wait until a file appears before a deadline.

 @param path - file to wait for

 @param deadline - when to stop waiting, in milliseconds since the epoch

 @returns whether the file appeared
 */
async function waitForFile({
  path,
  deadline,
}: {
  readonly path: string;
  readonly deadline: number;
},): Promise<boolean> {
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at the file per pause
    if (await fileExists(path,))
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one pause between two looks at the file
    await delay(EVENT_POLL_MS,);
  }
  return false;
}

/**
 Read the non-empty lines of a stand-in state file.

 @param path - file to read

 @returns the lines
 */
async function linesOf(path: string,): Promise<readonly string[]> {
  try {
    return (await readFile(
      path,
      'utf8',
    ))
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        /**
         This line without surrounding spaces.
         */
        const trimmed = line.trim();
        return trimmed.length > 0;
      },);
  }
  catch (error: unknown) {
    if ((Error.isError(error,) && ('code' in error))
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

//endregion Waiting and reading

//region The claims

/**
 Hold the claims that the archive machine has its own size and that guests are created while the archive builds.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuitePrewarmedGuestClaims({ folder });
 ```
 */
export async function holdTheAddSuitePrewarmedGuestClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   A whole-suite run whose command names a guest size and whose archive ends at once.
   */
  const sizeRun = await runSuiteInStandIn({
    folder,
    name: 'suite-size-world',
    listJson: ADD_ONLY_LIST_JSON,
    vcpus: GUEST_VCPUS,
    memoryGiB: GUEST_MEMORY_GIB,
  },);
  /**
   The archive run-commit call.
   */
  const archiveCall = sizeRun.calls
    .find(function isRunCommit(call: string,): boolean {
      return call.includes(' run-commit ',);
    },);
  /**
   A guest create call.
   */
  const guestCreateCall = sizeRun.calls
    .find(function isCreate(call: string,): boolean {
      return call.includes(' create ') && (!call.includes(' run-commit '));
    },);
  hold({
    claim: 'the archive machine is asked for at its own measured size while every guest keeps the command line size',
    holds: (archiveCall !== undefined)
      && archiveCall.includes(`--vcpus ${ARCHIVE_MACHINE_VCPUS} --memory ${ARCHIVE_MACHINE_MEMORY_GIB}`,)
      && (guestCreateCall !== undefined)
      && guestCreateCall.includes(`--vcpus ${GUEST_VCPUS} --memory ${GUEST_MEMORY_GIB}`,),
  },);
  /**
   The prewarm claim's world name.
   */
  const prewarmName = 'suite-prewarm';
  /**
   The names the measured plan predicts before the list arrives.
   */
  const predictedNames = prewarmGuestNamesOf({
    options: { name: prewarmName, },
    suiteOnly: '',
  },);
  /**
   The shares the sample list really gives.
   */
  const planShares = rentedSharesOfPlan({
    options: { name: prewarmName, },
    plan: rentedPlanOf({
      listJson: SAMPLE_LIST_JSON,
      suiteOnly: '',
    },),
  },);
  /**
   The world where the archive sleeps after its machine is listed.
   */
  const prewarmWorld = join(
    folder,
    'prewarm-while-building',
  );
  await mkdir(
    prewarmWorld,
    { recursive: true, },
  );
  /**
   The stand-in world whose archive build sleeps while guest creates run.
   */
  const prewarmSetup = await makeWorld({
    world: prewarmWorld,
    controls: {
      'create-announces-under-way-in': 'prewarm-started',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'exec-stdout': STAND_IN_KERNEL_RELEASE,
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '0',
      'run-commit-list-json': SAMPLE_LIST_JSON,
      'run-commit-pull': 'yes',
      'run-commit-sleep-ms': String(LONG_ENOUGH_ARCHIVE_SLEEP_MS,),
    },
  },);
  await writePullLogs({
    state: prewarmSetup.state,
    shares: planShares,
  },);
  /**
   The prewarm world's logs folder.
   */
  const prewarmLogs = join(
    prewarmWorld,
    'logs',
  );
  /**
   The running suite child.
   */
  const prewarmChild = startRecipeChild({
    env: prewarmSetup.env,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      prewarmName,
      '--log-dir',
      prewarmLogs,
    ],
  },);
  /**
   Whether the first predicted guest announced its create while the archive slept.
   */
  const prewarmEvent = await waitForFile({
    path: join(
      prewarmSetup.state,
      `prewarm-started-${predictedNames[0] ?? ''}`,
    ),
    deadline: Date.now() + CHILD_WAIT_MS,
  },);
  /**
   Whether the suite was still running when the prewarm event appeared, read before awaiting its close.
   */
  /**
   The child process the suite runs in.
   */
  const prewarmChildProcess = prewarmChild.child;
  /**
   Whether the suite was still running when the prewarm event appeared.
   */
  const prewarmStillRunning = (prewarmChildProcess.exitCode === null)
    && (prewarmChildProcess.signalCode === null);
  /**
   The calls the stand-in had recorded while the archive build still ran.
   */
  const midCalls = await linesOf(join(
    prewarmSetup.state,
    'calls.txt',
  ),);
  /**
   Whether a guest's prepare exec had already run while the archive build still ran.
   */
  const prepareBeforeArchiveEnded = midCalls
    .some(function prepares(call: string,): boolean {
      return call.includes(' exec ') && call.includes('zfs-build.log');
    },);
  /**
   What the prewarm child's close event carried.
   */
  const prewarmClosedResult = await Promise.race([
    prewarmChild.closed,
    // oxlint-disable-next-line promise/avoid-new -- bridges a timer without a promise API
    new Promise<readonly unknown[]>(function giveUp(resolve) {
      setTimeout(
        function late() {
          prewarmChildProcess.kill('SIGKILL',);
          resolve(['timed out',],);
        },
        CHILD_WAIT_MS,
      );
    },),
  ],);
  /**
   What the prewarm suite wrote on standard error.
   */
  const prewarmSaid = await prewarmChild.said;
  /**
   Every call the prewarm suite's stand-in answered.
   */
  const prewarmCalls = await linesOf(join(
    prewarmSetup.state,
    'calls.txt',
  ),);
  /**
   The guest names the prewarm suite created.
   */
  const prewarmCreates = guestCreateNamesOf(prewarmCalls,);
  /**
   The machines left in the prewarm stand-in's store, without the stand-in archive machine its run-commit never deletes.
   */
  const prewarmMachines = (await linesOf(join(
    prewarmSetup.state,
    'machines.txt',
  ),))
    .filter(function notArchive(line: string,): boolean {
      return !line.startsWith(`${prewarmName}-archive `,);
    },);
  /**
   Whether every part of the prewarm claim held.
   */
  const prewarmHolds = prewarmEvent
    && prewarmStillRunning
    && (!prepareBeforeArchiveEnded)
    && (String(prewarmClosedResult[0],) === '0')
    && predictedNames.every(function createdEarly(name: string,): boolean {
      return prewarmCreates.includes(name,);
    },)
    && planShares.every(function inPlan(share: { readonly name: string },): boolean {
      return prewarmCreates.includes(share.name,);
    },)
    && (prewarmCreates.length === predictedNames.length)
    && (prewarmMachines.length === 0);
  hold({
    claim: prewarmHolds
      ? 'the whole suite creates the measured plan guests while the archive build runs, reuses the matching plan shares, and leaves no machine standing'
      : `the whole suite creates the measured plan guests while the archive build runs, reuses the matching plan shares, and leaves no machine standing: event=${String(prewarmEvent,)}, runningAtEvent=${String(prewarmStillRunning,)}, prepareEarly=${String(prepareBeforeArchiveEnded,)}, status=${String(prewarmClosedResult[0],)}, creates=${JSON.stringify(prewarmCreates,)}, expected=${JSON.stringify(predictedNames,)}, machines=${JSON.stringify(prewarmMachines,)}, said=${JSON.stringify(prewarmSaid,)}`,
    holds: prewarmHolds,
  },);
  await holdTheAddSuitePrewarmFailureClaims({ folder, },);
}

//endregion The claims
