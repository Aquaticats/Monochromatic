// Holding the claims that a suite makes no guest before its archive machine stands, asks Google Cloud for the
// delegated account share under `auto`, and names the suite's process in every create.
//
// What:  runs the suite's own commands against the stand-in `mvm`, reads its calls and its machines, checks the
//        backend the account share is given, and runs the stop-signal claims.
// Why a stand-in: a real rented machine bills and takes minutes; no claim about real `mvm` rests on this file.

import {
  mkdir,
  readFile,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  ZFS_ADD_TESTS_ARCHIVE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';

import {
  backendForShareOf,
} from './the-add-suite-guest-share-helpers.ts';
import {
  GUEST_BACKENDS,
} from './guest-backend.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';
import {
  runAOneGuestShareWithStandIn,
} from './running-a-guest-share-against-the-mvm-stand-in.ts';
import {
  holdTheAddSuiteStopSignalClaims,
} from './holding-the-add-suite-stop-signal-claims.ts';
import {
  makeWorld,
  runRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';

/**
 A made-up process number the suite hands its child step in the end-with-process check.
 */
const SUITE_PROCESS_NUMBER = '777777';

//region Claims

/**
 Hold the suite's stand-in claims and the stop-signal claims.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteStopAndBackendClaims({ folder });
 ```
 */
export async function holdTheAddSuiteStopAndBackendClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The backend an `auto` run gives its delegated account share.
   */
  const autoAccount = backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.auto,
      name: 'suite-account',
    },
  },);
  /**
   The backend an `auto` run gives an ordinary share.
   */
  const autoPart = backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.auto,
      name: 'suite-part-1',
    },
  },);
  /**
   The backend a named Beam run gives its delegated account share.
   */
  const beamAccount = backendForShareOf({
    options: {
      backend: GUEST_BACKENDS.beam,
      name: 'suite-account',
    },
  },);
  hold({
    claim: 'under auto the delegated account share is made at Google Cloud and every other share keeps auto; a named backend stays as it is',
    holds: (autoAccount.kind === 'gcloud')
      && (autoPart.kind === 'auto')
      && (beamAccount.kind === 'beam'),
  },);
  /**
   The stand-in share of an `auto` run that names itself as the delegated account share.
   */
  const accountShare = await runAOneGuestShareWithStandIn({
    folder,
    name: 'suite-auto-account',
    ending: 'prepare-fails',
    backendKind: 'auto',
  },);
  hold({
    claim: 'the delegated account share under auto asks Google Cloud through mvm, never auto or Beam',
    holds: accountShare.calls
      .some(function asksGoogle(call: string,): boolean {
        return call.startsWith('--backend gcloud create ',);
      },),
  },);
  /**
   The world of the archive-first run.
   */
  const archiveWorld = join(
    folder,
    'archive-first',
  );
  await mkdir(
    archiveWorld,
    { recursive: true, },
  );
  /**
   The stand-in world that refuses any guest asked for before the archive machine stands.
   */
  const archiveSetup = await makeWorld({
    world: archiveWorld,
    controls: {
      'archive-name': 'archive-suite-archive',
      'create-records-machine': 'yes',
      'create-state': 'active',
      'require-archive-listed': 'yes',
      'run-commit-record-after-listings': '3',
      'run-commit-sleep-ms': '400',
      'run-commit-pull': 'yes',
    },
  },);
  /**
   What the suite command said and asked from the stand-in.
   */
  const suiteRun = await runRecipeChild({
    env: archiveSetup.env,
    state: archiveSetup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      'archive-suite',
      '--log-dir',
      join(
        archiveWorld,
        'logs',
      ),
      '--suite-guests',
      '1',
    ],
  },);
  /**
   Position of the archive run-commit call in the stand-in's log, or -1 when none.
   */
  const runCommitAt = suiteRun.calls
    .findIndex(function isRunCommit(call: string,): boolean {
      return call.includes(' run-commit ');
    },);
  /**
   Position of the first guest create call, or -1 when none.
   */
  const firstCreateAt = suiteRun.calls
    .findIndex(function isCreate(call: string,): boolean {
      return call.includes(' create ') && (!call.includes(' run-commit '));
    },);
  hold({
    claim: 'the suite asks for the archive first and asks for no guest before the archive machine is listed',
    holds: (runCommitAt !== (-1))
      && (firstCreateAt > runCommitAt)
      && (!suiteRun.calls
        .some(function isTooEarly(call: string,): boolean {
          return call.startsWith('guest-asked-for-before-the-archive-machine',);
        },)),
  },);
  /**
   The world of the child create step.
   */
  const childWorld = join(
    folder,
    'child-create',
  );
  await mkdir(
    childWorld,
    { recursive: true, },
  );
  /**
   The stand-in world the child create step asks.
   */
  const childSetup = await makeWorld({
    world: childWorld,
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
    },
  },);
  childSetup.env
    .ZFS_SUITE_OWNER_PID = SUITE_PROCESS_NUMBER;
  /**
   The create step run as a child program of the suite.
   */
  const childRun = await runRecipeChild({
    env: childSetup.env,
    state: childSetup.state,
    args: [
      'create',
      '--backend',
      'gcloud',
      '--name',
      'child-pid-guest',
      '--log-dir',
      join(
        childWorld,
        'logs',
      ),
    ],
  },);
  hold({
    claim: 'a create run as a child step carries the suite\'s process number in --end-with-process',
    holds: childRun.calls
      .some(function namesSuite(call: string,): boolean {
        return call.includes(`--end-with-process ${SUITE_PROCESS_NUMBER} `,);
      },),
  },);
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
   The temporary checkout the archive command runs in, where --pull would write its files.
   */
  const archiveFailureCheckout = join(
    archiveFailureWorld,
    'checkout',
  );
  await mkdir(
    archiveFailureCheckout,
    { recursive: true, },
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
      '--wrapper-repository',
      archiveFailureCheckout,
      '--suite-guests',
      '1',
    ],
  },);
  /**
   The files left in the checkout root after the failed archive command, which must be none.
   */
  const archiveFailureCheckoutFiles = await readdir(archiveFailureCheckout,);
  /**
   The combined log the failed archive suite wrote.
   */
  const archiveFailureCombinedLog = await readFile(
    join(
      archiveFailureLogs,
      'step10-suite.log',
    ),
    'utf8',
  ).catch(function unreadableLog(error: unknown,) {
    throw new Error(`the failed archive suite wrote no step10-suite.log: ${String(error,)}; it said: ${archiveFailureRun.said}`,);
  },);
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
    claim: 'an archive command that fails before any guest ends the suite with no guest create, no test counted failed, and the archive reason first',
    holds: archiveFailureRun.calls
      .every(function noGuestCreate(call: string,): boolean {
        return !(call.includes(' create ') && (!call.includes(' run-commit ')));
      },)
      && archiveFailureCombinedLog.includes('no test ran',)
      && (!archiveFailureCombinedLog.includes('144 failed',))
      && archiveFailureRun.said
        .includes('Error: the add suite archive build failed: mvm run-commit exited 1: mvm: the worktree has changes that are not committed',)
      && (archiveFailureCheckoutFiles.length === 0)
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
  const statusThreeCheckout = join(
    statusThreeWorld,
    'checkout',
  );
  await mkdir(
    statusThreeCheckout,
    { recursive: true, },
  );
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
      '--wrapper-repository',
      statusThreeCheckout,
      '--suite-guests',
      '1',
    ],
  },);
  /**
   The one line naming the archive machine and its ending command.
   */
  const statusThreeStandingLine = `machine '${statusThreeMachine}' still stands on backend 'gcloud'; end it with: mvm --backend gcloud destroy ${statusThreeMachine}`;
  /**
   How many times the suite printed that standing line.
   */
  const statusThreeMentions = statusThreeRun.said
    .split(statusThreeStandingLine,)
    .length - 1;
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
        .some(function destroysArchive(call: string,): boolean {
          return call === `--backend gcloud destroy ${statusThreeMachine}`;
        },),
  },);
  await holdTheAddSuiteStopSignalClaims({ folder, },);
}

//endregion Claims
