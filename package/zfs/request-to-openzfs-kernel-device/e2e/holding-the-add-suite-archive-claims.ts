// Holding the add-suite claims for an archive that failed or a machine whose cleanup did not confirm gone.

import {
  mkdir,
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  PULLED_ADD_TESTS_FILE_NAMES,
} from './moving-the-fetched-add-tests-files.ts';
import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  makeWorld,
  runRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region The archive claims

/**
 Hold the archive-failure and status-three claims against the stand-in mvm.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteArchiveClaims({ folder });
 ```
 */
export async function holdTheAddSuiteArchiveClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The world of a suite whose archive command refuses before any machine exists.
   */
  const archiveFailureWorld = join(
    folder,
    'archive-failure',
  );
  await mkdir(
    archiveFailureWorld,
    { recursive: true, },
  );
  /**
   The wrapper checkout the archive command runs in, where --pull writes its files before the suite moves them.
   */
  const wrapperCheckout = resolve(
    import.meta.dirname,
    '../../../..',
  );
  /**
   The stand-in world that makes the archive command write its pulled files and then fail.
   */
  const archiveFailureSetup = await makeWorld({
    world: archiveFailureWorld,
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'no',
      'run-commit-pull': 'yes',
      'run-commit-exit': '1',
      'run-commit-message': 'mvm: the worktree has changes that are not committed, so this run refuses before it creates a machine',
    },
  },);
  /**
   The logs the failed archive suite writes.
   */
  const archiveFailureLogs = join(
    archiveFailureWorld,
    'logs',
  );
  /**
   The failed archive suite's run.
   */
  const archiveFailureRun = await runRecipeChild({
    env: archiveFailureSetup.env,
    state: archiveFailureSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'archive-failed',
      '--log-dir',
      archiveFailureLogs,
    ],
  },);
  /**
   Every entry in the checkout root after the failed archive command.
   */
  const checkoutEntries = await readdir(wrapperCheckout,);
  /**
   Whether any fetched file was left in the checkout root, which must be none.
   */
  const archiveFailureLeftFetchedFiles = PULLED_ADD_TESTS_FILE_NAMES
    .filter(function leftInCheckout(name: string,): boolean {
      return checkoutEntries.includes(name,);
    },);
  /**
   Read the combined log the failed archive suite wrote.

   @returns the combined log text

   @throws Error naming what the suite said when the log is absent
   */
  async function readCombinedLog(): Promise<string> {
    try {
      return await readFile(
        join(
          archiveFailureLogs,
          'step10-suite.log',
        ),
        'utf8',
      );
    }
    catch (error: unknown) {
      throw new Error(
        `the failed archive suite wrote no step10-suite.log: ${String(error,)}; it said: ${archiveFailureRun.said}`,
        { cause: error, },
      );
    }
  }
  /**
   The combined log the failed archive suite wrote.
   */
  const archiveFailureCombinedLog = await readCombinedLog();
  /**
   The archive file moved into the suite's build folder.
   */
  const movedArchive = await readFile(
    join(
      archiveFailureLogs,
      'add-tests-build',
      ZFS_ADD_TESTS_ARCHIVE_NAME,
    ),
    'utf8',
  );
  hold({
    claim: 'an archive command that fails before any guest ends the suite with no test counted failed and the archive reason first',
    holds: archiveFailureCombinedLog.includes('no test ran',)
      && (!archiveFailureCombinedLog.includes('144 failed',))
      && archiveFailureRun.said
        .includes('Error: the add suite archive build failed: mvm run-commit exited 1: mvm: the worktree has changes that are not committed',),
  },);
  hold({
    claim: 'no guest is created after the archive failed',
    holds: archiveFailureRun.calls
      .every(function noGuestCreate(call: string,): boolean {
        return !(call.includes(' create ') && (!call.includes(' run-commit ')));
      },),
  },);
  hold({
    claim: 'fetched files are moved out of the checkout and into the build folder when the archive command fails',
    holds: (archiveFailureLeftFetchedFiles.length === 0)
      && movedArchive.includes('stand-in nextest archive bytes',),
  },);
  /**
   The world of a suite whose archive command succeeded with status 3 and the cleanup sentence, while its destroy
   refusals stay.
   */
  const statusThreeWorld = join(
    folder,
    'status-three-archive',
  );
  await mkdir(
    statusThreeWorld,
    { recursive: true, },
  );
  /**
   The machine name the suite gives its archive machine.
   */
  const statusThreeMachine = 'status-three-archive';
  /**
   The cleanup sentence produced by package/mvm/cli/src/machine-may-still-stand.ts:75, built with this stand-in's
   machine and backend words.
   */
  const statusThreeSentence = `mvm: the destroy of mvm-${statusThreeMachine} did not confirm it gone, so the machine may still stand, and still bill if it was rented; run \`mvm --backend gcloud list\` to see the machines this backend holds, and \`mvm --backend gcloud destroy ${statusThreeMachine}\` to end it`;
  /**
   The stand-in world that answers run-commit with status 3 and the cleanup sentence, pulling a whole build.
   */
  const statusThreeSetup = await makeWorld({
    world: statusThreeWorld,
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'destroy-refusal': 'provider refused the delete',
      'exec-stdout': '6.8.0-147-generic',
      'run-commit-exit': '3',
      'run-commit-message': statusThreeSentence,
      'run-commit-pull': 'yes',
    },
  },);
  /**
   The logs the status-three suite writes.
   */
  const statusThreeLogs = join(
    statusThreeWorld,
    'logs',
  );
  /**
   The status-three suite's run.
   */
  const statusThreeRun = await runRecipeChild({
    env: statusThreeSetup.env,
    state: statusThreeSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'status-three',
      '--log-dir',
      statusThreeLogs,
    ],
  },);
  /**
   The one line naming the archive machine and its ending command.
   */
  const statusThreeStandingLine = `machine '${statusThreeMachine}' still stands on backend 'gcloud'; end it with: mvm --backend gcloud destroy ${statusThreeMachine}`;
  /**
   The pieces of the suite's error text around that standing line.
   */
  const statusThreeTextPieces = statusThreeRun
    .said
    .split(statusThreeStandingLine,);
  /**
   How many times the suite printed that standing line.
   */
  const statusThreeMentions = statusThreeTextPieces.length - 1;
  /**
   The combined log the status-three suite wrote after its tests ran.
   */
  const statusThreeCombinedLog = await readFile(
    join(
      statusThreeLogs,
      'step10-suite.log',
    ),
    'utf8',
  );
  hold({
    claim: 'status 3 with the cleanup sentence and a whole archive goes on with the tests, says the standing machine at that moment and at the end, and keeps it for the ending once more',
    holds: (statusThreeMentions === 2)
      && statusThreeCombinedLog.includes('1 passed',)
      && (!statusThreeCombinedLog.includes('no test ran',))
      && statusThreeRun.calls
        .includes(`--backend gcloud destroy ${statusThreeMachine}`,),
  },);
  /**
   The world of a suite whose archive machine is taken away and started again under a suffixed name.
   */
  const takenWorld = join(
    folder,
    'taken-archive',
  );
  await mkdir(
    takenWorld,
    { recursive: true, },
  );
  /**
   The stand-in world that takes the first archive machine away, refuses a guest asked for before the restarted
   archive machine stands, and keeps that machine standing while the archive build sleeps.
   */
  const takenSetup = await makeWorld({
    world: takenWorld,
    controls: {
      'archive-name': 'taken-archive-e0123abcd',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'exec-stdout': '6.8.0-147-generic',
      'require-archive-listed': 'yes',
      'run-commit-pull': 'yes',
      'run-commit-sleep-ms': '9000',
      'run-commit-taken-away-once': 'yes',
    },
  },);
  /**
   The logs the taken-away archive suite writes.
   */
  const takenLogs = join(
    takenWorld,
    'logs',
  );
  /**
   The taken-away archive suite's run.
   */
  const takenRun = await runRecipeChild({
    env: takenSetup.env,
    state: takenSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'taken',
      '--log-dir',
      takenLogs,
    ],
  },);
  /**
   The combined log the taken-away archive suite wrote after its tests ran.
   */
  const takenCombinedLog = await readFile(
    join(
      takenLogs,
      'step10-suite.log',
    ),
    'utf8',
  );
  hold({
    claim: 'the archive machine, whose name holds the run, leaves no stored disk behind',
    holds: takenRun.calls
      .some(function keepsNoDisk(call: string,): boolean {
        return call.includes(' run-commit ')
          && call.includes('--keep-no-disk',);
      },),
  },);
  hold({
    claim: 'when the provider takes the archive machine away, the suite passes --again-when-taken-away, waits on the restarted suffixed machine, makes no guest before it stands, and the tests pass',
    holds: takenRun.calls
      .some(function carriesTheOption(call: string,): boolean {
        return call.includes(' run-commit ')
          && call.includes('--again-when-taken-away',);
      },)
      && (!takenRun.calls
        .some(function askedEarly(call: string,): boolean {
          return call.includes('guest-asked-for-before-the-archive-machine',);
        },))
      && takenCombinedLog.includes('1 passed',)
      && (!takenCombinedLog.includes('no test ran',)),
  },);
}

//endregion The archive claims
