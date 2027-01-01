// Holding the add-suite claims for a prewarmed suite whose archive fails, a guest cannot be made, or a signal stops it.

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
  ADD_ONLY_LIST_JSON,
  guestCreateNamesOf,
} from './fixture.the-rented-add-suite-world.ts';
import {
  makeWorld,
  runRecipeChild,
  startRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  prewarmGuestNamesOf,
} from './prewarming-add-suite-guests.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 Milliseconds a scenario's suite child may take before the check ends it.
 */
const CHILD_WAIT_MS = 20_000;

/**
 Milliseconds between two looks for a stand-in event file.
 */
const EVENT_POLL_MS = 50;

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

//region The failure claims

/**
 Hold the claims that a failed archive, a guest that cannot be made, and a signal leave no prewarmed machine standing.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuitePrewarmFailureClaims({ folder });
 ```
 */
export async function holdTheAddSuitePrewarmFailureClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The world where the archive fails after the prewarmed guests are asked for.
   */
  const redWorld = join(
    folder,
    'prewarm-archive-red',
  );
  await mkdir(
    redWorld,
    { recursive: true, },
  );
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
      'run-commit-sleep-ms': String(LONG_ENOUGH_ARCHIVE_SLEEP_MS,),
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
      join(
        redWorld,
        'logs',
      ),
    ],
  },);
  /**
   The red archive's remaining machines, without the stand-in archive machine its run-commit never deletes.
   */
  const redMachines = (await linesOf(join(
    redSetup.state,
    'machines.txt',
  ),))
    .filter(function notArchive(line: string,): boolean {
      return !line.startsWith('suite-red-archive ',);
    },);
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
  /**
   Whether the red-archive claim held.
   */
  /**
   The guest creates this red run asked for.
   */
  const redCreates = guestCreateNamesOf(redRun.calls,);
  /**
   Whether the red-archive claim held.
   */
  const redHolds = (redRun.status !== '0')
    && (redCreates.length > 0)
    && (redMachines.length === 0)
    && redLog.includes('no test ran',);
  hold({
    claim: redHolds
      ? 'an archive that fails after prewarming destroys every prewarmed machine and starts no test'
      : `an archive that fails after prewarming destroys every prewarmed machine and starts no test: status=${redRun.status}, creates=${JSON.stringify(guestCreateNamesOf(redRun.calls,),)}, machines=${JSON.stringify(redMachines,)}, said=${JSON.stringify(redRun.said,)}`,
    holds: redHolds,
  },);
  /**
   The world where a prewarmed guest cannot be made.
   */
  const badWorld = join(
    folder,
    'prewarm-guest-cannot-be-made',
  );
  await mkdir(
    badWorld,
    { recursive: true, },
  );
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
      'run-commit-sleep-ms': String(LONG_ENOUGH_ARCHIVE_SLEEP_MS,),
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
      join(
        badWorld,
        'logs',
      ),
    ],
  },);
  /**
   The failing-guest run's remaining machines, without the stand-in archive machine its run-commit never deletes.
   */
  const badMachines = (await linesOf(join(
    badSetup.state,
    'machines.txt',
  ),))
    .filter(function notArchive(line: string,): boolean {
      return !line.startsWith('suite-bad-archive ',);
    },);
  /**
   Whether the failing-guest claim held.
   */
  const badHolds = (badRun.status !== '0')
    && (badMachines.length === 0);
  hold({
    claim: badHolds
      ? 'a guest that cannot be made leaves no machine standing after its prewarm and retries'
      : `a guest that cannot be made leaves no machine standing after its prewarm and retries: status=${badRun.status}, machines=${JSON.stringify(badMachines,)}, said=${JSON.stringify(badRun.said,)}`,
    holds: badHolds,
  },);
  /**
   The world where the suite is interrupted while its prewarmed creates wait.
   */
  const stopWorld = join(
    folder,
    'prewarm-interrupted',
  );
  await mkdir(
    stopWorld,
    { recursive: true, },
  );
  /**
   The stand-in world whose creates hold after recording their machines.
   */
  const stopSetup = await makeWorld({
    world: stopWorld,
    controls: {
      'create-announces-under-way-in': 'stop-started',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '0',
      'run-commit-pull': 'no',
      'run-commit-sleep-ms': String(LONG_ENOUGH_ARCHIVE_SLEEP_MS * 2,),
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
      join(
        stopWorld,
        'logs',
      ),
    ],
  },);
  /**
   When the wait for every prewarmed create event stops.
   */
  const stopDeadline = Date.now() + CHILD_WAIT_MS;
  /**
   One look per prewarmed guest for its recorded-machine event, all within the same deadline.
   */
  const stoppedCreateEvents = await Promise.all(stopNames.map(async function eventOf(name: string,): Promise<boolean> {
    return await waitForFile({
      path: join(
        stopSetup.state,
        `stop-started-${name}`,
      ),
      deadline: stopDeadline,
    },);
  },),);
  /**
   Whether every prewarmed create announced its recorded machine.
   */
  const allStoppedCreatesStarted = (stopNames.length > 0)
    && stoppedCreateEvents.every(function announced(went: boolean,): boolean {
      return went;
    },);
  /**
   The child process the suite runs in.
   */
  const stopChildProcess = stopChild.child;
  stopChildProcess.kill('SIGTERM',);
  /**
   What the interrupt child's close event carried.
   */
  const stopClosed = await Promise.race([
    stopChild.closed,
    // oxlint-disable-next-line promise/avoid-new -- bridges a timer without a promise API
    new Promise<readonly unknown[]>(function giveUp(resolve) {
      setTimeout(
        function late() {
          stopChildProcess.kill('SIGKILL',);
          resolve(['timed out',],);
        },
        CHILD_WAIT_MS,
      );
    },),
  ],);
  /**
   The interrupt run's remaining machines.
   */
  const stopMachines = await linesOf(join(
    stopSetup.state,
    'machines.txt',
  ),);
  /**
   Whether the interrupt claim held.
   */
  const stopHolds = allStoppedCreatesStarted
    && (stopClosed[1] === 'SIGTERM')
    && (stopMachines.length === 0);
  hold({
    claim: stopHolds
      ? 'SIGTERM while prewarmed guests are being made destroys every remembered machine before the suite ends'
      : `SIGTERM while prewarmed guests are being made destroys every remembered machine before the suite ends: started=${String(allStoppedCreatesStarted,)}, endedBy=${String(stopClosed[1],)}, machines=${JSON.stringify(stopMachines,)}`,
    holds: stopHolds,
  },);
}

//endregion The failure claims
