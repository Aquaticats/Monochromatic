/**
 Launcher restoration, rollback record publication, and transaction cleanup.
 */

import { dirname, } from 'node:path';

import {
  currentUserId,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  atomicWriteFile,
  ensureDirectory,
  removeEmptyDirectory,
  removeFileIfExists,
} from './install-settings-files-atomic.ts';
import {
  atomicReplaceSymlink,
  removeSymlinkIfTargetMatches,
} from './install-settings-links-atomic.ts';
import {
  readLinkObservation,
} from './install-settings-files.ts';
import {
  PRIVATE_FILE_MODE,
  resolvedLinkTarget,
  type SettingsPaths,
} from './install-settings-paths.ts';
import {
  evidenceTextOf,
  type RollbackEvidence,
} from './install-settings-evidence.ts';
import { DEFAULT_JSON_FORMAT, } from './install-settings-json.ts';
import { restoreSettingsTarget, } from './install-settings-restore-settings.ts';
import { restoreProcessesTarget, } from './install-settings-restore-processes.ts';

//region Launcher restoration

/**
 Restores the launcher link only when it still points at this package's launcher.

 @param paths - resolved target paths

 @param evidence - rollback record

 @throws SettingsInstallationError when the recorded prior link cannot be republished

 @example
 ```ts
 await restoreLauncherTarget({ paths, evidence });
 ```
 */
export async function restoreLauncherTarget({
  paths,
  evidence,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
},): Promise<void> {
  /**
   Current launcher link observation.
   */
  const observation = await readLinkObservation({
    path: paths.launcherLink,
    label: 'launcher link',
  },);
  if (observation.kind !== 'symlink') {
    return;
  }
  if (observation.userId !== currentUserId()) {
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `The launcher link ${paths.launcherLink} is not owned by the current user; nothing was changed.`,
    },);
  }
  /**
   Absolute target path the link names.
   */
  const target = resolvedLinkTarget({
    linkPath: paths.launcherLink,
    target: observation.target,
  },);
  if (target
    !== evidence.launcher
      .afterTarget) {
    return;
  }
  /**
   Recorded launcher snapshot before installation.
   */
  const {before} = evidence.launcher;
  if (before.kind === 'absent') {
    await removeSymlinkIfTargetMatches({
      linkPath: paths.launcherLink,
      target: observation.target,
    },);
    return;
  }
  if (observation.target === before.target) {
    return;
  }
  await ensureDirectory({
    path: dirname(paths.launcherLink,),
    label: 'launcher directory',
  },);
  await atomicReplaceSymlink({
    linkPath: paths.launcherLink,
    target: before.target,
    expected: {
      kind: 'symlink',
      target: observation.target,
    },
  },);
}

//endregion Launcher restoration

//region Evidence and cleanup

/**
 Writes the private rollback record before any target changes.

 @param paths - resolved target paths

 @param evidence - rollback record to store

 @throws SettingsInstallationError when the record cannot be written

 @example
 ```ts
 await writeEvidence({ paths, evidence });
 ```
 */
export async function writeEvidence({
  paths,
  evidence,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
},): Promise<void> {
  await ensureDirectory({
    path: paths.stateDirectory,
    label: 'rollback directory',
  },);
  /**
   Encoded record text ending in a newline.
   */
  const text = `${evidenceTextOf({
    evidence,
    indent: DEFAULT_JSON_FORMAT.indent,
  },)}\n`;
  await atomicWriteFile({
    path: paths.stateFile,
    text,
    mode: PRIVATE_FILE_MODE,
  },);
}

/**
 Restores every recorded target, removes temporary files and the private record, and removes directories installation created when they are empty.

 @param paths - resolved target paths

 @param evidence - rollback record

 @throws SettingsInstallationError when any restoration step fails; the record remains for a retry

 @example
 ```ts
 await restoreRecordedTransaction({ paths, evidence });
 ```
 */
export async function restoreRecordedTransaction({
  paths,
  evidence,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
},): Promise<void> {
  await restoreSettingsTarget({
    paths,
    evidence,
  },);
  await restoreProcessesTarget({
    paths,
    evidence,
  },);
  await restoreLauncherTarget({
    paths,
    evidence,
  },);
  /**
   Child directories created during installation, deepest first.
   */
  const childDirectories = evidence.createdDirectories
    .filter(function isBelowAgent(directory,): boolean {
      return directory !== paths.agentDirectory;
    },);
  await Promise.all(childDirectories.map(function removeCreated(directory,) {
    return removeEmptyDirectory({
      path: directory,
      label: 'directory created during installation',
    },);
  },),);
  await removeFileIfExists({
    path: paths.stateFile,
    label: 'rollback record',
  },);
  await removeEmptyDirectory({
    path: paths.stateDirectory,
    label: 'rollback directory',
  },);
  /**
   Whether installation created the Pi agent directory itself.
   */
  const agentWasCreated = evidence.createdDirectories
    .includes(paths.agentDirectory,);
  if (agentWasCreated) {
    await removeEmptyDirectory({
      path: paths.agentDirectory,
      label: 'Pi agent directory',
    },);
  }
}

/**
 Removes only a private rollback record and its directory when no record was written.

 @param paths - resolved target paths

 @throws SettingsInstallationError when a temporary file cannot be removed

 @example
 ```ts
 await discardInterruptedEvidence({ paths });
 ```
 */
export async function discardInterruptedEvidence({
  paths,
}: { readonly paths: SettingsPaths; },): Promise<void> {
  await removeFileIfExists({
    path: paths.stateFile,
    label: 'rollback record',
  },);
  await removeEmptyDirectory({
    path: paths.stateDirectory,
    label: 'rollback directory',
  },);
}

//endregion Evidence and cleanup
