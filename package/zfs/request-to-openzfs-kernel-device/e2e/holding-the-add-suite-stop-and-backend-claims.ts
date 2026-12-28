// Holding the claims that a suite makes no guest before its archive machine stands, asks Google Cloud for the
// delegated account share under `auto`, and names the suite's process in every create.
//
// What:  runs the suite's own commands against the stand-in `mvm`, reads its calls and its machines, checks the
//        backend the account share is given, and runs the stop-signal claims.
// Why a stand-in: a real rented machine bills and takes minutes; no claim about real `mvm` rests on this file.

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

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
  holdTheAddSuiteArchiveClaims,
} from './holding-the-add-suite-archive-claims.ts';
import {
  holdTheAddSuiteFailedArchiveClaims,
} from './holding-the-add-suite-failed-archive-claims.ts';
import {
  holdTheAddSuiteSignalAndCreateClaims,
} from './holding-the-add-suite-signal-and-create-claims.ts';
import {
  holdTheStandInStoreClaims,
} from './holding-the-stand-in-store-claims.ts';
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
  /**
   Whether a guest was asked for before the archive machine was listed.
   */
  const tooEarlyCall = suiteRun.calls
    .some(function isTooEarly(call: string,): boolean {
      return call.startsWith('guest-asked-for-before-the-archive-machine',);
    },);
  /**
   Whether every part of this claim held.
   */
  const archiveFirstHolds = (runCommitAt !== (-1))
    && (firstCreateAt > runCommitAt)
    && (!tooEarlyCall);
  hold({
    claim: archiveFirstHolds
      ? 'the suite asks for the archive first and asks for no guest before the archive machine is listed'
      : `the suite asks for the archive first and asks for no guest before the archive machine is listed: runCommitAt=${String(runCommitAt,)}, firstCreateAt=${String(firstCreateAt,)}, tooEarly=${String(tooEarlyCall,)}, calls=${JSON.stringify(suiteRun.calls,)}, said=${JSON.stringify(suiteRun.said,)}`,
    holds: archiveFirstHolds,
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
  await holdTheAddSuiteArchiveClaims({ folder, },);
  await holdTheAddSuiteFailedArchiveClaims({ folder, },);
  await holdTheAddSuiteSignalAndCreateClaims({ folder, },);
  await holdTheStandInStoreClaims({ folder, },);
  await holdTheAddSuiteStopSignalClaims({ folder, },);
}

//endregion Claims
