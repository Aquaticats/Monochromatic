/**
 Atomic launcher symlink publication and removal for settings transactions.

 Publication refuses a path that changed after planning; creation at an absent path uses an
 exclusive `symlink` call, and replacement verifies the moved owned link before publishing.
 */

import {
  rename,
  symlink,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isErrorCode,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  freshTemporarySibling,
  removeFileIfExists,
} from './install-settings-files-atomic.ts';
import {
  assertExpectedLink,
  readMovedLinkTarget,
  replaceOwnedSymlink,
  restoreMovedAsideLink,
} from './install-settings-links-replace.ts';
import type { LinkSnapshot, } from './install-settings-paths.ts';

//region Public link operations

/**
 Publishes a launcher symlink only when the path still matches the planned snapshot.

 When the planned snapshot is absent, an exclusive `symlink` call creates the link and never
 replaces an entry that appeared in the meantime.

 @param linkPath - final launcher link path

 @param target - symlink target text

 @param expected - snapshot observed when planning the publication

 @throws SettingsInstallationError when publication fails or the path changed

 @example
 ```ts
 await atomicReplaceSymlink({
   linkPath: '/fixture/user/.pi/agent/bin/pi',
   target: '/repo/launcher',
   expected: { kind: 'absent' },
 });
 ```
 */
export async function atomicReplaceSymlink({
  linkPath,
  target,
  expected,
}: {
  readonly linkPath: string;
  readonly target: string;
  readonly expected: LinkSnapshot;
},): Promise<void> {
  await assertExpectedLink({
    linkPath,
    expected,
  },);
  if (expected.kind === 'absent') {
    try {
      await symlink(
        target,
        linkPath,
      );
    }
    catch (error) {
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
    return;
  }
  await replaceOwnedSymlink({
    linkPath,
    target,
    expectedTarget: expected.target,
  },);
}

/**
 Removes an owned launcher symlink only when its target still matches.

 @param linkPath - launcher link path to remove

 @param target - raw symlink target text expected at the path

 @returns whether the matching link was removed

 @throws SettingsInstallationError when moving or removing the link fails

 @example
 ```ts
 const removed = await removeSymlinkIfTargetMatches({
   linkPath: '/fixture/user/.pi/agent/bin/pi',
   target: '/repo/launcher',
 });
 ```
 */
export async function removeSymlinkIfTargetMatches({
  linkPath,
  target,
}: {
  readonly linkPath: string;
  readonly target: string;
},): Promise<boolean> {
  /**
   Fresh sibling path receiving the managed launcher link.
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
    if (isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      return false;
    }
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `The launcher link ${linkPath} could not be removed: ${caughtValueText(error,)}.`,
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
  if (movedTarget !== target) {
    await restoreMovedAsideLink({
      asidePath,
      linkPath,
    },);
    return false;
  }
  await removeFileIfExists({
    path: asidePath,
    label: 'managed launcher link',
  },);
  return true;
}

//endregion Public link operations
