/**
 Launcher symlink replacement helpers that refuse to overwrite a changed entry.

 Replacement moves the old owned link aside under a fresh name, verifies what was moved,
 and publishes the new symlink through an exclusive hard link.
 */

import {
  link,
  readlink,
  rename,
  symlink,
  unlink,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  currentUserId,
  isErrorCode,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  freshTemporarySibling,
  ownedTemporaryCleanup,
  removeFileIfExists,
} from './install-settings-files-atomic.ts';
import { readLinkObservation, } from './install-settings-files.ts';
import type {
  LinkObservation,
  LinkSnapshot,
} from './install-settings-paths.ts';

//region Link matching

/**
 Says whether a link observation still matches the snapshot a write expects.

 @param observation - current link observation

 @param expected - snapshot observed before planning

 @returns whether publication may proceed

 @example
 ```ts
 const matches = linkMatchesSnapshot({ observation, expected });
 ```
 */
export function linkMatchesSnapshot({
  observation,
  expected,
}: {
  readonly observation: LinkObservation;
  readonly expected: LinkSnapshot;
},): boolean {
  if (expected.kind === 'absent') {
    return observation.kind === 'absent';
  }
  return (observation.kind === 'symlink')
    && (observation.target === expected.target)
    && (observation.userId === currentUserId());
}

/**
 Refuses launcher publication when the current link no longer matches its planned state.

 @param linkPath - launcher link path

 @param expected - snapshot observed before planning

 @throws SettingsInstallationError when an unrelated entry now occupies the path

 @example
 ```ts
 await assertExpectedLink({ linkPath: '/fixture/user/.pi/agent/bin/pi', expected });
 ```
 */
export async function assertExpectedLink({
  linkPath,
  expected,
}: {
  readonly linkPath: string;
  readonly expected: LinkSnapshot;
},): Promise<void> {
  /**
   Current observation of the launcher link path.
   */
  const observation = await readLinkObservation({
    path: linkPath,
    label: 'launcher link',
  },);
  if (!linkMatchesSnapshot({
    observation,
    expected,
  },)) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} changed after it was inspected; refusing to overwrite it.`,
    },);
  }
}

//endregion Link matching

//region Moved-aside entries

/**
 Reads the target text of a moved-aside launcher entry after verifying it is a symlink.

 @param asidePath - path the launcher entry was moved to

 @param linkPath - original launcher path named in a refusal

 @returns the moved symlink target text

 @throws SettingsInstallationError when the moved entry cannot be read as a symlink

 @example
 ```ts
 const movedTarget = await readMovedLinkTarget({ asidePath, linkPath });
 ```
 */
export async function readMovedLinkTarget({
  asidePath,
  linkPath,
}: {
  readonly asidePath: string;
  readonly linkPath: string;
},): Promise<string> {
  try {
    return await readlink(asidePath,);
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be inspected while replacing it: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Puts a moved-aside entry back at an absent launcher path without overwriting a new entry.

 @param asidePath - path the entry was moved to

 @param linkPath - original launcher path

 @throws SettingsInstallationError when the path is occupied or the restored entry cannot be linked

 @example
 ```ts
 await restoreMovedAsideLink({ asidePath, linkPath });
 ```
 */
export async function restoreMovedAsideLink({
  asidePath,
  linkPath,
}: {
  readonly asidePath: string;
  readonly linkPath: string;
},): Promise<void> {
  try {
    await link(
      asidePath,
      linkPath,
    );
    await unlink(asidePath,);
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be restored from ${asidePath}: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Resolves a moved-aside owned link after a failed replacement attempt.

 @param asidePath - path the old owned symlink was moved to

 @param linkPath - original launcher path
 */
async function settleOwnedAside({
  asidePath,
  linkPath,
}: {
  readonly asidePath: string;
  readonly linkPath: string;
},): Promise<void> {
  try {
    await link(
      asidePath,
      linkPath,
    );
    await removeFileIfExists({
      path: asidePath,
      label: 'old launcher link',
    },);
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'EEXIST',
    },)) {
      await removeFileIfExists({
        path: asidePath,
        label: 'old launcher link',
      },);
      return;
    }
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be restored after a failed publication: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

//endregion Moved-aside entries

//region Owned replacement

/**
 Replaces an owned launcher symlink without overwriting a newly appeared entry.

 @param linkPath - final launcher link path

 @param target - symlink target text to publish

 @param expectedTarget - target text of the owned symlink being replaced

 @throws SettingsInstallationError when publication or cleanup fails

 @example
 ```ts
 await replaceOwnedSymlink({ linkPath: '/fixture/user/.pi/agent/bin/pi', target: '/repo/launcher', expectedTarget: '/repo/old' });
 ```
 */
export async function replaceOwnedSymlink({
  linkPath,
  target,
  expectedTarget,
}: {
  readonly linkPath: string;
  readonly target: string;
  readonly expectedTarget: string;
},): Promise<void> {
  /**
   Fresh temporary sibling holding the new symlink until publication.
   */
  const tempPath = freshTemporarySibling({
    path: linkPath,
    kind: 'link',
  },);
  try {
    await symlink(
      target,
      tempPath,
    );
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be published: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
  /**
   Guard that removes this call's temporary symlink on exit.
   */
  await using _cleanup = ownedTemporaryCleanup({ tempPath, },);
  /**
   Fresh sibling path receiving the old owned launcher link.
   */
  const asidePath = freshTemporarySibling({
    path: linkPath,
    kind: 'old',
  },);
  try {
    await rename(
      linkPath,
      asidePath,
    );
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be published: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
  /**
   Target text of the link actually moved aside.
   */
  const movedTarget = await readMovedLinkTarget({
    asidePath,
    linkPath,
  },);
  if (movedTarget !== expectedTarget) {
    await restoreMovedAsideLink({
      asidePath,
      linkPath,
    },);
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} changed after it was inspected; refusing to overwrite it.`,
    },);
  }
  try {
    await link(
      tempPath,
      linkPath,
    );
  }
  catch (error) {
    await settleOwnedAside({
      asidePath,
      linkPath,
    },);
    if (isErrorCode({
      error,
      code: 'EEXIST',
    },)) {
      throw new SettingsInstallationError({
        operation: 'write',
        message: `The launcher link ${linkPath} changed after it was inspected; refusing to overwrite it.`,
        cause: error,
      },);
    }
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be published: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
  await removeFileIfExists({
    path: asidePath,
    label: 'old launcher link',
  },);
}

//endregion Owned replacement
