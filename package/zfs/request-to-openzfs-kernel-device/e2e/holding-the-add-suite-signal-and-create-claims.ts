// Holding the add-suite claims that a signal moves fetched files and that a create under way ends with its suite.

import {
  access,
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  makeWorld,
  runStandInMvm,
  startRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  PULLED_ADD_TESTS_FILE_NAMES,
} from './moving-the-fetched-add-tests-files.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 Milliseconds between two looks for fetched files in the checkout.
 */
const FETCHED_FILE_POLL_MS = 50;

/**
 The longest a check waits for the fetched files to appear in the checkout.
 */
const FETCHED_FILE_WAIT_MS = 10_000;

/**
 The longest the create-under-way check waits for the event file a stand-in step writes.
 */
const CREATE_EVENT_WAIT_MS = 30_000;

//endregion Constants

//region Waiting

/**
 Whether a file exists, reading the operating system's own answer.

 @param path - the file to look for

 @returns whether the file is there
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    )
      return false;
    throw error;
  }
}

/**
 Wait until every fetched archive file stands in the checkout root.

 @param wrapperCheckout - the checkout the archive command runs in

 @returns whether every file appeared before the deadline
 */
async function waitForFetchedFiles(wrapperCheckout: string,): Promise<boolean> {
  /**
   When this wait stops.
   */
  const deadline = Date.now() + FETCHED_FILE_WAIT_MS;
  while (Date.now() < deadline) {
    /**
     Which fetched files are present now.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at the fetched files per pause
    const present = await Promise.all(PULLED_ADD_TESTS_FILE_NAMES.map(async function isThere(name: string,): Promise<boolean> {
      return await fileExists(join(
        wrapperCheckout,
        name,
      ),);
    },),);
    if (present.every(function allThere(here: boolean,): boolean {
      return here;
    },))
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one look at a time for the fetched files
    await delay(FETCHED_FILE_POLL_MS,);
  }
  return false;
}

/**
 Wait until a stand-in event file this claim's scenario names exists.

 @param path - the event file path

 @returns whether the file appeared before the bound
 */
async function waitForNamedEventFile(path: string,): Promise<boolean> {
  /**
   When this wait stops.
   */
  const deadline = Date.now() + CREATE_EVENT_WAIT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at the event file per pause
    if (await fileExists(path,))
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one pause between two looks at the event file
    await delay(FETCHED_FILE_POLL_MS,);
  }
  return false;
}

//endregion Waiting

//region The signal and create claims

/**
 Hold the claims that a signal moves fetched files and that a create under way ends by its suite record.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteSignalAndCreateClaims({ folder });
 ```
 */
export async function holdTheAddSuiteSignalAndCreateClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The checkout the archive command runs in, where --pull writes before a signal moves the files.
   */
  const wrapperCheckout = resolve(
    import.meta.dirname,
    '../../../..',
  );
  /**
   The world of the signal claim.
   */
  const signalWorld = join(
    folder,
    'signal-fetched-files',
  );
  await mkdir(
    signalWorld,
    { recursive: true, },
  );
  /**
   The stand-in world whose run-commit writes all fetched files and then waits for a signal.
   */
  const signalSetup = await makeWorld({
    world: signalWorld,
    controls: {
      'run-commit-creates-machine': 'no',
      'run-commit-pull': 'yes',
      'run-commit-sleep-ms': '10000',
    },
  },);
  /**
   The logs the signalled suite writes.
   */
  const signalLogs = join(
    signalWorld,
    'logs',
  );
  /**
   The suite process the signal stops.
   */
  const signalSuite = startRecipeChild({
    env: signalSetup.env,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'signal-fetched',
      '--log-dir',
      signalLogs,
      '--suite-guests',
      '1',
    ],
  },);
  /**
   Whether every fetched file appeared before the signal was sent.
   */
  const fetchedBeforeSignal = await waitForFetchedFiles(wrapperCheckout,);
  /**
   The suite child process the signal stops.
   */
  const signalChild = signalSuite.child;
  signalChild.kill('SIGTERM',);
  /**
   What the signal suite's close event carried.
   */
  const signalClosed = await signalSuite.closed;
  /**
   What the signalled suite wrote to standard error.
   */
  const signalSaid = await signalSuite.said;
  /**
   Every entry left in the checkout root after the signal.
   */
  const signalCheckoutEntries = await readdir(wrapperCheckout,);
  /**
   Fetched file names still left in the checkout root.
   */
  const signalLeftFetchedFiles = PULLED_ADD_TESTS_FILE_NAMES.filter(function leftInCheckout(name: string,): boolean {
    return signalCheckoutEntries.includes(name,);
  },);
  /**
   Every entry moved into the suite's build folder.
   */
  const signalBuildEntries = await readdir(
    join(
      signalLogs,
      'add-tests-build',
    ),
  );
  /**
   Whether every fetched file reached the build folder and left the checkout, ending the suite by SIGTERM.
   */
  const signalClaimHolds = fetchedBeforeSignal
    && (signalLeftFetchedFiles.length === 0)
    && PULLED_ADD_TESTS_FILE_NAMES.every(function movedOne(name: string,): boolean {
      return signalBuildEntries.includes(name,);
    },)
    && (signalClosed[1] === 'SIGTERM');
  hold({
    claim: signalClaimHolds
      ? 'a signal moves every fetched archive file out of the checkout into the build folder'
      : `a signal moves every fetched archive file out of the checkout into the build folder: fetched=${String(fetchedBeforeSignal,)}, left=${JSON.stringify(signalLeftFetchedFiles,)}, build=${JSON.stringify(signalBuildEntries,)}, closed=${JSON.stringify(signalClosed,)}, said=${JSON.stringify(signalSaid,)}`,
    holds: fetchedBeforeSignal
      && (signalLeftFetchedFiles.length === 0)
      && PULLED_ADD_TESTS_FILE_NAMES.every(function movedOne(name: string,): boolean {
        return signalBuildEntries.includes(name,);
      },)
      && (signalClosed[1] === 'SIGTERM'),
  },);
  /**
   The world of the create-under-way claim.
   */
  const createWorld = join(
    folder,
    'create-under-way',
  );
  await mkdir(
    createWorld,
    { recursive: true, },
  );
  /**
   The stand-in world whose archive fails while a guest create is still waiting for its machine.
   */
  const createSetup = await makeWorld({
    world: createWorld,
    controls: {
      'create-announces-under-way-in': 'create-under-way-started',
      'create-continues-when': 'create-may-go-on',
      'create-recorded-in': 'create-machine-recorded',
      'create-records-after-sleep': 'yes',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'yes',
      'run-commit-exit': '1',
      'run-commit-fails-when': 'create-under-way-started-create-under-way-part-1',
      'run-commit-message': 'mvm: the archive command failed while a guest create was under way',
      'run-commit-pull': 'no',
    },
  },);
  /**
   The logs the create-under-way suite writes.
   */
  const createLogs = join(
    createWorld,
    'logs',
  );
  /**
   The suite process whose guest create is under way when its archive fails.
   */
  const createSuite = startRecipeChild({
    env: createSetup.env,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'create-under-way',
      '--log-dir',
      createLogs,
      '--suite-guests',
      '1',
    ],
  },);
  await createSuite.closed;
  /**
   What the create-under-way suite said on standard error.
   */
  const createSaid = await createSuite.said;
  /**
   The guest machine name the suite creates for its one share.
   */
  const guestMachineName = 'create-under-way-part-1';
  /**
   The file the stopped create waits for before it goes on.
   */
  await writeFile(
    join(
      createSetup.state,
      'create-may-go-on',
    ),
    'yes\n',
  );
  /**
   Whether the delayed machine was recorded after the suite was already gone.
   */
  const machineAppeared = await waitForNamedEventFile(join(
    createSetup.state,
    `create-machine-recorded-${guestMachineName}`,
  ),);
  /**
   Whether the delegated account guest was also recorded, so no create of this world writes after the listing.
   */
  const accountAppeared = await waitForNamedEventFile(join(
    createSetup.state,
    'create-machine-recorded-create-under-way-account',
  ),);
  /**
   A listing after the suite is gone, which sweeps a machine recorded with the suite's process.
   */
  const listAfterSuite = await runStandInMvm({
    env: createSetup.env,
    args: [
      '--backend',
      'gcloud',
      'list',
    ],
  },);
  /**
   Every call the create-under-way stand-in answered.
   */
  const createCalls = (await readFile(
    join(
      createSetup.state,
      'calls.txt',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  /**
   The create-under-way suite child process.
   */
  const createSuiteChild = createSuite.child;
  /**
   The process number of the create-under-way suite.
   */
  const suiteProcessNumber = createSuiteChild.pid;
  /**
   The guest create call with the suite's process number.
   */
  const guestCreateCall = createCalls
    .find(function isGuestCreate(call: string,): boolean {
      return call.includes(' create ')
        && (!call.includes(' run-commit '))
        && call.includes(`--end-with-process ${String(suiteProcessNumber,)} `);
    },);
  /**
   The stand-in machine store text after the listing.
   */
  const storeText = await readFile(
    join(
      createSetup.state,
      'machines.txt',
    ),
    'utf8',
  );
  /**
   Whether the guest machine still stands in the store after the listing.
   */
  const guestStillStored = storeText
    .split('\n',)
    .some(function isGuestMachine(line: string,): boolean {
      return line.startsWith(`${guestMachineName} `,);
    },);
  /**
   The archive failure words the suite said.
   */
  const archiveFailureSaid = createSaid.includes('the add suite archive build failed:',);
  /**
   The later listing's error text.
   */
  const listAfterSuiteSaid = listAfterSuite.said;
  /**
   Whether the later listing swept the machine by its dead owner.
   */
  const sweptByOwner = listAfterSuiteSaid.includes(`ended ${guestMachineName} `,)
    && listAfterSuiteSaid.includes('whose asking process is gone',);
  /**
   Whether every part of this claim held.
   */
  const claimHolds = machineAppeared
    && accountAppeared
    && (guestCreateCall !== undefined)
    && archiveFailureSaid
    && sweptByOwner
    && (!guestStillStored);
  /**
   The base words of this claim.
   */
  const claimBase = 'a guest machine whose create was killed with its suite ends by the record naming the suite process on the next mvm command';
  hold({
    claim: claimHolds
      ? claimBase
      : `${claimBase}: machine appeared=${String(machineAppeared,)}, account appeared=${String(accountAppeared,)}, guest create call=${guestCreateCall ?? '(none)'}, archive failure said=${String(archiveFailureSaid,)}, listing=${JSON.stringify(listAfterSuiteSaid,)}, store=${JSON.stringify(storeText,)}`,
    holds: claimHolds,
  },);
}

//endregion The signal and create claims
