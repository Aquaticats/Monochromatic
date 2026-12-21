/**
 Snapshot comparison and exact file restoration shared by rollback targets.
 */

import { dirname, } from 'node:path';

import {
  atomicWriteFile,
  ensureDirectory,
  removeFileIfExists,
} from './install-settings-files-atomic.ts';
import type { FileSnapshot, } from './install-settings-paths.ts';
import type { RollbackEvidence, } from './install-settings-evidence.ts';

/**
 Says whether a current file snapshot still equals the installed snapshot.

 @param installed - snapshot recorded after installation

 @param current - snapshot read now

 @returns whether both are present with identical text and mode

 @example
 ```ts
 const same = snapshotEqualsInstalled({ installed: evidence.settings.after, current });
 ```
 */
export function snapshotEqualsInstalled({
  installed,
  current,
}: {
  readonly installed: RollbackEvidence['settings']['after'];
  readonly current: FileSnapshot;
},): boolean {
  if ((installed.kind !== 'present') || (current.kind !== 'present')) {
    return false;
  }
  return (installed.text === current.text) && (installed.mode === current.mode);
}

/**
 Says whether two file snapshots carry identical presence, text, and mode.

 @param left - one snapshot

 @param right - another snapshot

 @returns whether both snapshots match

 @example
 ```ts
 const same = snapshotsEqual({ left: current, right: evidence.settings.before });
 ```
 */
export function snapshotsEqual({
  left,
  right,
}: {
  readonly left: FileSnapshot;
  readonly right: FileSnapshot;
},): boolean {
  if ((left.kind === 'absent') || (right.kind === 'absent')) {
    return left.kind === right.kind;
  }
  return (left.text === right.text) && (left.mode === right.mode);
}

/**
 Restores one file to its recorded snapshot.

 @param path - target file path

 @param tempPath - sibling temporary path

 @param snapshot - prior snapshot to restore

 @param label - description used in a refusal

 @throws SettingsInstallationError when restoring fails

 @example
 ```ts
 await applyFileSnapshot({ path, tempPath, snapshot: evidence.settings.before, label: 'Pi settings file' });
 ```
 */
export async function applyFileSnapshot({
  path,
  tempPath,
  snapshot,
  label,
}: {
  readonly path: string;
  readonly tempPath: string;
  readonly snapshot: FileSnapshot;
  readonly label: string;
},): Promise<void> {
  if (snapshot.kind === 'absent') {
    await removeFileIfExists({
      path,
      label,
    },);
    return;
  }
  await ensureDirectory({
    path: dirname(path,),
    label: `${label} directory`,
  },);
  await atomicWriteFile({
    path,
    tempPath,
    text: snapshot.text,
    mode: snapshot.mode,
  },);
}
