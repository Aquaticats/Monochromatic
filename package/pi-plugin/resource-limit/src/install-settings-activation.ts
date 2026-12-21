/**
 Application and failure recovery for an installation transaction.
 */

import { dirname, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { SettingsInstallationError, } from './install-settings-error.ts';
import {
  atomicReplaceSymlink,
  atomicWriteFile,
  cleanupTemporaryFiles,
  ensureDirectory,
} from './install-settings-files-atomic.ts';
import type { SettingsPaths, } from './install-settings-paths.ts';
import type { InstallPlan, } from './install-settings-plan.ts';
import type { RollbackEvidence, } from './install-settings-evidence.ts';
import {
  discardInterruptedEvidence,
  restoreRecordedTransaction,
  writeEvidence,
} from './install-settings-restore.ts';

//region Evidence storage

/**
 Stores the rollback record before mutation, leaving any prior record intact on failure.

 @param paths - resolved target paths

 @param evidence - record to store

 @param hadPriorRecord - whether a previous record already existed

 @throws SettingsInstallationError when storing the record fails

 @example
 ```ts
 await storeEvidence({ paths, evidence, hadPriorRecord: false });
 ```
 */
export async function storeEvidence({
  paths,
  evidence,
  hadPriorRecord,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
  readonly hadPriorRecord: boolean;
},): Promise<void> {
  try {
    await writeEvidence({
      paths,
      evidence,
    },);
  }
  catch (error) {
    if (!hadPriorRecord) {
      await discardEvidenceAfterFailure({
        paths,
        error,
      },);
    }
    throw error;
  }
}

/**
 Discards a newly created partial rollback record after a failed store.

 @param paths - resolved target paths

 @param error - failure from storing

 @throws SettingsInstallationError when cleanup also fails
 */
async function discardEvidenceAfterFailure({
  paths,
  error,
}: {
  readonly paths: SettingsPaths;
  readonly error: unknown;
},): Promise<void> {
  try {
    await discardInterruptedEvidence({ paths, },);
  }
  catch (cleanupError) {
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `Storing the rollback record failed: ${caughtValueText(error,)}; cleaning the private directory also failed: ${caughtValueText(cleanupError,)}.`,
      cause: error,
    },);
  }
}

//endregion Evidence storage

//region Target application

/**
 Names one directory installation creates for a refusal message.

 @param directory - directory being created

 @param paths - resolved target paths

 @returns label naming that directory's role
 */
function directoryLabel({
  directory,
  paths,
}: {
  readonly directory: string;
  readonly paths: SettingsPaths;
},): string {
  if (directory === paths.agentDirectory) {
    return 'Pi agent directory';
  }
  if (directory === dirname(paths.launcherLink,)) {
    return 'launcher directory';
  }
  return 'extensions directory';
}

/**
 Creates only the target directories that were absent before installation.

 @param plan - validated plan

 @param paths - resolved target paths
 */
async function createPlannedDirectories({
  plan,
  paths,
}: {
  readonly plan: InstallPlan;
  readonly paths: SettingsPaths;
},): Promise<void> {
  /**
   Directory creation promises run in parallel.
   */
  const creating = plan.createdDirectories
    .map(function createOne(directory,) {
      return ensureDirectory({
        path: directory,
        label: directoryLabel({
          directory,
          paths,
        }),
      },);
    },);
  await Promise.all(creating,);
}

/**
 Applies all planned mutations after evidence has been stored.

 @param plan - validated plan

 @param paths - resolved target paths

 @throws SettingsInstallationError when a target cannot be published

 @example
 ```ts
 await applyPlan({ plan, paths });
 ```
 */
export async function applyPlan({
  plan,
  paths,
}: {
  readonly plan: InstallPlan;
  readonly paths: SettingsPaths;
},): Promise<void> {
  await cleanupTemporaryFiles({ paths, },);
  await createPlannedDirectories({
    plan,
    paths,
  },);
  if (plan.settings
    .changed) {
    await atomicWriteFile({
      path: paths.settingsFile,
      tempPath: paths.settingsTemp,
      text: plan.settings
        .after
        .text,
      mode: plan.settings
        .after
        .mode,
    },);
  }
  if (plan.processes
    .changed) {
    await atomicWriteFile({
      path: paths.processesFile,
      tempPath: paths.processesTemp,
      text: plan.processes
        .after
        .text,
      mode: plan.processes
        .after
        .mode,
    },);
  }
  if (plan.launcher
    .changed) {
    await atomicReplaceSymlink({
      linkPath: paths.launcherLink,
      tempPath: paths.launcherTemp,
      target: paths.launcherPath,
    },);
  }
}

/**
 Restores every target after a failed activation and rethrows the first failure.

 @param paths - resolved target paths

 @param evidence - stored rollback record

 @param error - first failure to report

 @throws SettingsInstallationError when restoration also fails, or the first failure otherwise

 @example
 ```ts
 await recoverFailedActivation({ paths, evidence, error });
 ```
 */
export async function recoverFailedActivation({
  paths,
  evidence,
  error,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
  readonly error: unknown;
},): Promise<never> {
  try {
    await restoreRecordedTransaction({
      paths,
      evidence,
    },);
  }
  catch (rollbackError) {
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `Activation failed: ${caughtValueText(error,)}; restoring the prior settings also failed: ${caughtValueText(rollbackError,)}.`,
      cause: error,
    },);
  }
  throw error;
}

//endregion Target application
