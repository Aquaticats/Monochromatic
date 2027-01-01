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
  runRecipeChild,
  startRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  prewarmGuestNamesOf,
  PREWARM_GRACE_MS,
} from './prewarming-add-suite-guests.ts';
import {
  rentedSharesOfPlan,
} from './the-add-suite-rented-shares.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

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
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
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
async function waitForFile(path: string, deadline: number,): Promise<boolean> {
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
    return (await readFile(path, 'utf8',))
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line.trim().length > 0;
      },);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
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
  const prewarmWorld = join(folder, 'prewarm-while-building',);
  await mkdir(prewarmWorld, { recursive: true, },);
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
      'run-commit-sleep-ms': String(PREWARM_GRACE_MS * 10,),
    },
  },);
  await writePullLogs({
    state: prewarmSetup.state,
    shares: planShares,
  },);
  /**
   The prewarm world's logs folder.
   */
  const prewarmLogs = join(prewarmWorld, 'logs',);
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
   Whether the suite had already closed when the prewarm event was read.
   */
  let prewarmClosed = false;
  void prewarmChild.closed.then(function closed(): void {
    prewarmClosed = true;
  },);
  /**
   Whether the first predicted guest announced its create while the archive slept.
   */
  const prewarmEvent = await waitForFile(
    join(
      prewarmSetup.state,
      `prewarm-started-${predictedNames[0] ?? ''}`,
    ),
    Date.now() + CHILD_WAIT_MS,
  );
  /**
   The calls the stand-in had recorded while the archive build still ran.
   */
  const midCalls = await linesOf(join(prewarmSetup.state, 'calls.txt',),);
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
          prewarmChild.child.kill('SIGKILL',);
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
  const prewarmCalls = await linesOf(join(prewarmSetup.state, 'calls.txt',),);
  /**
   The guest names the prewarm suite created.
   */
  const prewarmCreates = guestCreateNamesOf(prewarmCalls,);
  /**
   The machines left in the prewarm stand-in's store.
   */
  const prewarmMachines = await linesOf(join(prewarmSetup.state, 'machines.txt',),);
  hold({
    claim: 'the whole suite creates the measured plan guests while the archive build runs, reuses the matching plan shares, and leaves no machine standing',
    holds: prewarmEvent
      && (!prewarmClosed)
      && (!prepareBeforeArchiveEnded)
      && (String(prewarmClosedResult[0],) === '0')
      && predictedNames.every(function createdEarly(name: string,): boolean {
        return prewarmCreates.includes(name,);
      },)
      && planShares.every(function inPlan(share: { readonly name: string },): boolean {
        return prewarmCreates.includes(share.name,);
      },)
      && (prewarmCreates.length === predictedNames.length)
      && (prewarmMachines.length === 0),
  },);
  /**
   The world where the archive fails after the prewarmed guests are asked for.
   */
  const redWorld = join(folder, 'prewarm-archive-red',);
  await mkdir(redWorld, { recursive: true, },);
  /**
   The stand-in world whose archive build sleeps and then fails.
   */
  const redSetup = await makeWorld({
    world: redWorld,
    controls: {
      'create-announces-under-way-in': 'red-started',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '1',
      'run-commit-message': 'stand-in archive build failed',
      'run-commit-pull': 'no',
      'run-commit-sleep-ms': String(PREWARM_GRACE_MS * 10,),
    },
  },);
  /**
   The red archive suite's run.
   */
  const redRun = await runRecipeChild({
    env: redSetup.env,
    state: redSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'suite-red',
      '--log-dir',
      join(redWorld, 'logs',),
    ],
  },);
  /**
   The red archive's remaining machines.
   */
  const redMachines = await linesOf(join(redSetup.state, 'machines.txt',),);
  /**
   The red archive's combined log.
   */
  const redLog = await readFile(
    join(
      redWorld,
      'logs',
      'step10-suite.log',
    ),
    'utf8',
  );
  hold({
    claim: 'an archive that fails after prewarming destroys every prewarmed machine and starts no test',
    holds: (redRun.status !== '0')
      && (guestCreateNamesOf(redRun.calls,).length > 0)
      && (redMachines.length === 0)
      && redLog.includes('no test ran',),
  },);
  /**
   The world where a prewarmed guest cannot be made.
   */
  const badWorld = join(folder, 'prewarm-guest-cannot-be-made',);
  await mkdir(badWorld, { recursive: true, },);
  /**
   The stand-in world whose creates all fail after recording their machine.
   */
  const badSetup = await makeWorld({
    world: badWorld,
    controls: {
      'create-exit': '1',
      'create-message': 'stand-in create failed',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '0',
      'run-commit-list-json': ADD_ONLY_LIST_JSON,
      'run-commit-pull': 'yes',
      'run-commit-sleep-ms': String(PREWARM_GRACE_MS * 5,),
    },
  },);
  /**
   What the failing-guest suite answered.
   */
  const badRun = await runRecipeChild({
    env: badSetup.env,
    state: badSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'suite-bad',
      '--log-dir',
      join(badWorld, 'logs',),
    ],
  },);
  /**
   The failing-guest run's remaining machines.
   */
  const badMachines = await linesOf(join(badSetup.state, 'machines.txt',),);
  hold({
    claim: 'a guest that cannot be made leaves no machine standing after its prewarm and retries',
    holds: (badRun.status !== '0')
      && (badMachines.length === 0),
  },);
  /**
   The world where the suite is interrupted while its prewarmed creates wait.
   */
  const stopWorld = join(folder, 'prewarm-interrupted',);
  await mkdir(stopWorld, { recursive: true, },);
  /**
   The stand-in world whose creates hold after recording their machines.
   */
  const stopSetup = await makeWorld({
    world: stopWorld,
    controls: {
      'create-announces-under-way-in': 'stop-started',
      'create-continues-when': 'let-create-go',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '0',
      'run-commit-pull': 'no',
      'run-commit-sleep-ms': '10000',
    },
  },);
  /**
   The interrupt suite's prewarm names.
   */
  const stopNames = prewarmGuestNamesOf({
    options: { name: 'suite-stop', },
    suiteOnly: '',
  },);
  /**
   The running interrupt suite child.
   */
  const stopChild = startRecipeChild({
    env: stopSetup.env,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'suite-stop',
      '--log-dir',
      join(stopWorld, 'logs',),
    ],
  },);
  /**
   When the wait for every prewarmed create event stops.
   */
  const stopDeadline = Date.now() + CHILD_WAIT_MS;
  /**
   Whether every prewarmed create announced its recorded machine.
   */
  let allStoppedCreatesStarted = stopNames.length > 0;
  for (const name of stopNames) {
    // oxlint-disable-next-line no-await-in-loop -- one event file per prewarmed guest, in a fixed order
    if (!(await waitForFile(
      join(
        stopSetup.state,
        `stop-started-${name}`,
      ),
      stopDeadline,
    )))
      allStoppedCreatesStarted = false;
  }
  stopChild.child.kill('SIGTERM',);
  /**
   What the interrupt child's close event carried.
   */
  const stopClosed = await Promise.race([
    stopChild.closed,
    // oxlint-disable-next-line promise/avoid-new -- bridges a timer without a promise API
    new Promise<readonly unknown[]>(function giveUp(resolve) {
      setTimeout(
        function late() {
          stopChild.child.kill('SIGKILL',);
          resolve(['timed out',],);
        },
        CHILD_WAIT_MS,
      );
    },),
  ],);
  /**
   The interrupt run's remaining machines.
   */
  const stopMachines = await linesOf(join(stopSetup.state, 'machines.txt',),);
  hold({
    claim: 'SIGTERM while prewarmed guests are being made destroys every remembered machine before the suite ends',
    holds: allStoppedCreatesStarted
      && (stopClosed[1] === 'SIGTERM')
      && (stopMachines.length === 0),
  },);
}

//endregion The claims
