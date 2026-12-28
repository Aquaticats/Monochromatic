// Holding the add-suite claims for a status 3 without the cleanup sentence and for a missing or cut archive.

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  makeWorld,
  runRecipeChild,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region One failed archive world

/**
 What one archive suite run in a stand-in world answered.

 */
type FailedArchiveAnswer = {
  readonly said: string;
  readonly calls: readonly string[];
  readonly combinedLog: string;
};

/**
 Run a suite whose archive command answers with the given controls.

 @param folder - the check's own home folder

 @param name - world folder and suite name

 @param controls - stand-in controls for this world

 @returns what the suite said, its calls and its combined log
 */
async function runFailedArchiveSuite({
  folder,
  name,
  controls,
}: {
  readonly folder: string;
  readonly name: string;
  readonly controls: Readonly<Record<string, string>>;
},): Promise<FailedArchiveAnswer> {
  /**
   The world folder this scenario works in.
   */
  const world = join(
    folder,
    name,
  );
  await mkdir(
    world,
    { recursive: true, },
  );
  /**
   The stand-in world with these controls.
   */
  const setup = await makeWorld({
    world,
    controls,
  },);
  /**
   The logs this suite writes.
   */
  const logs = join(
    world,
    'logs',
  );
  /**
   The suite run.
   */
  const run = await runRecipeChild({
    env: setup.env,
    state: setup.state,
    args: [
      'zfs-add-suite',
      '--backend',
      'gcloud',
      '--name',
      name,
      '--log-dir',
      logs,
      '--suite-guests',
      '1',
    ],
  },);
  return {
    said: run.said,
    calls: run.calls,
    combinedLog: await readFile(
      join(
        logs,
        'step10-suite.log',
      ),
      'utf8',
    ),
  };
}

/**
 Whether a call list names no guest create.

 @param calls - every stand-in call

 @returns whether every call is something other than a guest create
 */
function noGuestCreate(calls: readonly string[],): boolean {
  return calls.every(function isNotGuestCreate(call: string,): boolean {
    return !(call.includes(' create ') && (!call.includes(' run-commit ')));
  },);
}

//endregion One failed archive world

//region The failed archive claims

/**
 Hold the status-3-without-sentence, missing-archive and cut-archive claims.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteFailedArchiveClaims({ folder });
 ```
 */
export async function holdTheAddSuiteFailedArchiveClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   A suite whose run-commit ends 3 without the cleanup sentence, so the command itself exited 3 and the machine is
   confirmed gone, while the pulled archive is whole.
   */
  const statusThreeFailed = await runFailedArchiveSuite({
    folder,
    name: 'status-three-failure',
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'no',
      'run-commit-exit': '3',
      'run-commit-pull': 'yes',
    },
  },);
  /**
   The status-three failure's combined log.
   */
  const statusThreeFailedLog = statusThreeFailed.combinedLog;
  hold({
    claim: 'status 3 without the cleanup sentence stays an archive failure and starts no guest',
    holds: noGuestCreate(statusThreeFailed.calls,)
      && statusThreeFailedLog.includes('no test ran',)
      && statusThreeFailed.said
        .includes('Error: the add suite archive build failed: mvm run-commit exited 3',),
  },);
  /**
   A suite whose run-commit pulls the runner, manifest, config and test list but leaves the archive file out.
   */
  const missingArchive = await runFailedArchiveSuite({
    folder,
    name: 'missing-archive',
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'no',
      'run-commit-exit': '0',
      'run-commit-omit-archive': 'yes',
      'run-commit-pull': 'yes',
    },
  },);
  /**
   The missing-archive run's combined log.
   */
  const missingArchiveLog = missingArchive.combinedLog;
  /**
   The missing-archive run's error text.
   */
  const missingArchiveSaid = missingArchive.said;
  hold({
    claim: 'a missing archive ends the suite with no guest and no test counted failed',
    holds: noGuestCreate(missingArchive.calls,)
      && missingArchiveLog.includes('no test ran',)
      && missingArchiveSaid.includes('the add suite archive build failed:',)
      && missingArchiveSaid.includes('add-tests.tar.zst',),
  },);
  /**
   A suite whose run-commit pulls an archive file with no bytes.
   */
  const cutArchive = await runFailedArchiveSuite({
    folder,
    name: 'cut-archive',
    controls: {
      'create-records-machine': 'yes',
      'create-state': 'active',
      'run-commit-creates-machine': 'no',
      'run-commit-empty-archive': 'yes',
      'run-commit-exit': '0',
      'run-commit-pull': 'yes',
    },
  },);
  /**
   The cut-archive run's combined log.
   */
  const cutArchiveLog = cutArchive.combinedLog;
  /**
   The cut-archive run's error text.
   */
  const cutArchiveSaid = cutArchive.said;
  hold({
    claim: 'a cut empty archive ends the suite with no guest and no test counted failed',
    holds: noGuestCreate(cutArchive.calls,)
      && cutArchiveLog.includes('no test ran',)
      && cutArchiveSaid.includes('the add suite archive build failed:',)
      && cutArchiveSaid.includes('is empty',),
  },);
}

//endregion The failed archive claims
