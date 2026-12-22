/**
 Transactional installation and rollback of the global Pi resource-limit settings.

 Installation edits only the package entry in `settings.json`, `execution.shellPath` in
 `extensions/processes.json`, and the launcher link `bin/pi` under one agent directory. Every
 unrelated JSON property, file mode, and unrelated launcher target is preserved. Rollback evidence
 is stored privately before any mutation and restored after an interruption.
 */

import {
  applyPlan,
  recoverFailedActivation,
  storeEvidence,
} from './install-settings-activation.ts';
import {
  assertEvidenceMatches,
  parseEvidence,
} from './install-settings-evidence-parse.ts';
import {
  directoryExistsOrAbsent,
  readFileSnapshot,
} from './install-settings-files.ts';
import {
  settingsPathsOf,
  type SettingsInstallOptions,
  type SettingsPaths,
} from './install-settings-paths.ts';
import {
  preflight,
  type ExistingEvidence,
} from './install-settings-plan.ts';
import {
  discardInterruptedEvidence,
  restoreRecordedTransaction,
} from './install-settings-restore.ts';
import { withSettingsTransactionLock, } from './install-settings-transaction-lock.ts';

//region Helpers

/**
 Says whether a value is a stored rollback record rather than the no-evidence sentinel.

 @param value - existing-evidence value from a plan

 @returns whether the value is a rollback record
 */
function hasStoredEvidence(value: ExistingEvidence,): value is Exclude<ExistingEvidence, symbol> {
  return (typeof value) !== 'symbol';
}

//endregion Helpers

//region Public interface

/**
 Installs the global Pi resource-limit settings transactionally.

 @param options - absolute agent directory, package directory, launcher, and process shell paths

 @throws SettingsInstallationError when validation fails or activation is rolled back

 @example
 ```ts
 await installSettings({
   agentDirectory: '/fixture/home/.pi/agent',
   packageDirectory: '/fixture/repo/package/pi-plugin/resource-limit',
   launcherPath: '/fixture/repo/package/pi-plugin/resource-limit/bin/pi',
   processShellPath: '/fixture/repo/package/pi-plugin/resource-limit/bin/pi-resource-process-shell',
 });
 ```
 */
export async function installSettings(options: SettingsInstallOptions,): Promise<void> {
  /**
   Normalized target paths.
   */
  const paths = settingsPathsOf(options,);
  await withSettingsTransactionLock({
    paths,
    run: async function installUnderLock(): Promise<void> {
      await installTransaction({ paths, },);
    },
  },);
}

/**
 Stores evidence and applies one installation while the transaction lock is held.

 @param paths - resolved target paths

 @throws SettingsInstallationError when validation fails or activation is rolled back
 */
async function installTransaction({ paths, }: { readonly paths: SettingsPaths; },): Promise<void> {
  /**
   Validated installation plan and rollback record.
   */
  const prepared = await preflight({ paths, },);
  /**
   Prior rollback record when one exists.
   */
  const prior = prepared.plan
    .existingEvidence;
  /**
   Whether a rollback record already existed.
   */
  const hadPrior = hasStoredEvidence(prior,);
  /**
   Whether stored evidence already equals the new record.
   */
  const evidenceUnchanged = hadPrior
    && (JSON.stringify(prior,) === JSON.stringify(prepared.evidence,));
  if (!evidenceUnchanged) {
    await storeEvidence({
      paths,
      evidence: prepared.evidence,
      hadPriorRecord: hadPrior,
    },);
  }
  try {
    await applyPlan({
      plan: prepared.plan,
      paths,
    },);
  }
  catch (error) {
    await recoverFailedActivation({
      paths,
      evidence: evidenceUnchanged && hasStoredEvidence(prior,)
        ? prior
        : prepared.evidence,
      error,
    },);
  }
}

/**
 Removes this package's global Pi settings and launcher link, restoring prior values.

 When no rollback record exists, this function changes nothing. When a record exists, every target
 is restored idempotently, so repeating after an interruption is safe.

 @param options - absolute agent directory, package directory, launcher, and process shell paths

 @throws SettingsInstallationError when validation fails or a target cannot be restored safely

 @example
 ```ts
 await rollbackSettings({
   agentDirectory: '/fixture/home/.pi/agent',
   packageDirectory: '/fixture/repo/package/pi-plugin/resource-limit',
   launcherPath: '/fixture/repo/package/pi-plugin/resource-limit/bin/pi',
   processShellPath: '/fixture/repo/package/pi-plugin/resource-limit/bin/pi-resource-process-shell',
 });
 ```
 */
export async function rollbackSettings(options: SettingsInstallOptions,): Promise<void> {
  /**
   Normalized target paths.
   */
  const paths = settingsPathsOf(options,);
  /**
   Whether the agent directory exists.
   */
  const agentExists = await directoryExistsOrAbsent({
    path: paths.agentDirectory,
    label: 'Pi agent directory',
  },);
  if (!agentExists) {
    return;
  }
  await withSettingsTransactionLock({
    paths,
    run: async function rollbackUnderLock(): Promise<void> {
      await rollbackTransaction({ paths, },);
    },
  },);
}

/**
 Restores one recorded transaction while the transaction lock is held.

 @param paths - resolved target paths

 @throws SettingsInstallationError when evidence is unsafe or restoration fails
 */
async function rollbackTransaction({ paths, }: { readonly paths: SettingsPaths; },): Promise<void> {
  /**
   Whether the agent directory still exists.
   */
  const agentExists = await directoryExistsOrAbsent({
    path: paths.agentDirectory,
    label: 'Pi agent directory',
  },);
  if (!agentExists) {
    return;
  }
  /**
   Whether the private rollback directory exists.
   */
  const stateDirectoryExists = await directoryExistsOrAbsent({
    path: paths.stateDirectory,
    label: 'rollback directory',
  },);
  if (!stateDirectoryExists) {
    return;
  }
  /**
   Current rollback record snapshot.
   */
  const snapshot = await readFileSnapshot({
    path: paths.stateFile,
    label: 'rollback record',
  },);
  if (snapshot.kind === 'absent') {
    await discardInterruptedEvidence({ paths, },);
    return;
  }
  /**
   Validated rollback record.
   */
  const evidence = parseEvidence({
    text: snapshot.text,
    path: paths.stateFile,
  },);
  assertEvidenceMatches({
    evidence,
    paths,
    path: paths.stateFile,
  },);
  await restoreRecordedTransaction({
    paths,
    evidence,
  },);
}

//endregion Public interface
