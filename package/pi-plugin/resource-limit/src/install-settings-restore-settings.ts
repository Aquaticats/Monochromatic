/**
 Restoration of the Pi settings file during rollback.
 */

import { SettingsInstallationError, } from './install-settings-error.ts';
import {
  atomicWriteFile,
  removeFileIfExists,
} from './install-settings-files-atomic.ts';
import { readFileSnapshot, } from './install-settings-files.ts';
import type {
  FileSnapshot,
  SettingsPaths
} from './install-settings-paths.ts';
import type { RollbackEvidence, } from './install-settings-evidence.ts';
import {
  jsonFormatOf,
  jsonTextOf,
  parseJsonObject,
} from './install-settings-json.ts';
import {
  isOwnedPackageEntry,
  omitProperty,
} from './install-settings-json-settings.ts';
import {
  applyFileSnapshot,
  snapshotEqualsInstalled,
  snapshotsEqual,
} from './install-settings-restore-files.ts';

//region Settings restoration

/**
 Restores the settings file to its prior snapshot or removes this package's entry.

 @param paths - resolved target paths

 @param evidence - rollback record

 @throws SettingsInstallationError when the current file has an unexpected shape or cannot be written

 @example
 ```ts
 await restoreSettingsTarget({ paths, evidence });
 ```
 */
export async function restoreSettingsTarget({
  paths,
  evidence,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
},): Promise<void> {
  /**
   Current settings file snapshot.
   */
  const current = await readFileSnapshot({
    path: paths.settingsFile,
    label: 'Pi settings file',
  },);
  if (current.kind === 'absent') {
    return;
  }
  if (snapshotEqualsInstalled({
    installed: evidence.settings
      .after,
    current,
  },)) {
    if (!snapshotsEqual({
      left: current,
      right: evidence.settings
        .before,
    },)) {
      await applyFileSnapshot({
        path: paths.settingsFile,
        tempPath: paths.settingsTemp,
        snapshot: evidence.settings
          .before,
        label: 'Pi settings file',
      },);
    }
    return;
  }
  await removeOwnedPackagesKeepingOtherEdits({
    paths,
    evidence,
    current,
  },);
}

/**
 Removes this package's package entries from a settings file edited after installation.

 @param paths - resolved target paths

 @param evidence - rollback record

 @param current - current settings file snapshot

 @throws SettingsInstallationError when the current settings file cannot be parsed or written
 */
async function removeOwnedPackagesKeepingOtherEdits({
  paths,
  evidence,
  current,
}: {
  readonly paths: SettingsPaths;
  readonly evidence: RollbackEvidence;
  readonly current: FileSnapshot & { readonly kind: 'present' };
},): Promise<void> {
  /**
   Parsed current settings object.
   */
  const settings = parseJsonObject({
    text: current.text,
    path: paths.settingsFile,
    label: 'Pi settings file',
  },);
  if (!Object.hasOwn(
    settings,
    'packages',
  )) {
    return;
  }
  /**
   Existing packages value to validate.
   */
  const {packages} = settings;
  if (!Array.isArray(packages,)) {
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `The Pi settings file ${paths.settingsFile} has a packages value that is not an array; nothing was changed.`,
    },);
  }
  /**
   Package entries unrelated to this package.
   */
  const kept: readonly unknown[] = Array.from(
    packages,
    function keepEntry(entry: unknown,): unknown {
      return entry;
    },
  )
    .filter(function isUnrelated(entry,): boolean {
      return !isOwnedPackageEntry({
        entry,
        agentDirectory: paths.agentDirectory,
        packageDirectory: paths.packageDirectory,
      },);
    },);
  /**
   Prior owned package entries to restore.
   */
  const priorOwned = priorOwnedPackages({
    evidence,
    paths,
  },);
  /**
   Package list after owned entries are adjusted.
   */
  const nextPackages = [
    ...kept,
    ...priorOwned,
  ];
  /**
   Settings object after owned entries are removed.
   */
  const nextSettings: Readonly<Record<string, unknown>> = (
    (priorOwned.length === 0)
      && (nextPackages.length === 0)
      && (!beforeHadPackages({
        evidence,
        paths,
      },))
  )
    ? omitProperty({
      object: settings,
      key: 'packages',
    },)
    : {
      ...settings,
      packages: nextPackages,
    };
  if ((Object.keys(nextSettings,)
    .length
    === 0)
    && (evidence.settings
      .before
      .kind
      === 'absent')) {
    await removeFileIfExists({
      path: paths.settingsFile,
      label: 'Pi settings file',
    },);
    return;
  }
  if (JSON.stringify(nextSettings,) === JSON.stringify(settings,)) {
    return;
  }
  /**
   Serialized next settings text.
   */
  const text = jsonTextOf({
    value: nextSettings,
    format: jsonFormatOf({ text: current.text, },),
  },);
  await atomicWriteFile({
    path: paths.settingsFile,
    tempPath: paths.settingsTemp,
    text,
    mode: current.mode,
  },);
}

/**
 Finds package entries owned by this package in the recorded prior settings.

 @param evidence - rollback record

 @param paths - resolved target paths

 @returns prior owned package entries to restore
 */
function priorOwnedPackages({
  evidence,
  paths,
}: {
  readonly evidence: RollbackEvidence;
  readonly paths: SettingsPaths;
},): readonly unknown[] {
  /**
   Recorded settings snapshot before installation.
   */
  const {before} = evidence.settings;
  if (before.kind !== 'present') {
    return [];
  }
  /**
   Parsed recorded settings object.
   */
  const settings = parseJsonObject({
    text: before.text,
    path: `${paths.stateFile} (recorded settings snapshot)`,
    label: 'recorded Pi settings snapshot',
  },);
  /**
   Recorded packages value to validate.
   */
  const {packages} = settings;
  if (!Array.isArray(packages,)) {
    return [];
  }
  return packages.filter(function isOwned(entry,): boolean {
    return isOwnedPackageEntry({
      entry,
      agentDirectory: paths.agentDirectory,
      packageDirectory: paths.packageDirectory,
    },);
  },);
}

/**
 Says whether the recorded prior settings carried a packages key.

 @param evidence - rollback record

 @param paths - resolved target paths

 @returns whether the prior settings had a packages key
 */
function beforeHadPackages({
  evidence,
  paths,
}: {
  readonly evidence: RollbackEvidence;
  readonly paths: SettingsPaths;
},): boolean {
  /**
   Recorded settings snapshot before installation.
   */
  const {before} = evidence.settings;
  if (before.kind !== 'present') {
    return false;
  }
  /**
   Parsed recorded settings object.
   */
  const settings = parseJsonObject({
    text: before.text,
    path: `${paths.stateFile} (recorded settings snapshot)`,
    label: 'recorded Pi settings snapshot',
  },);
  return Object.hasOwn(
    settings,
    'packages',
  );
}

//endregion Settings restoration
