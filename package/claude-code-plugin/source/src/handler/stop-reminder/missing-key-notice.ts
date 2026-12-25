/**
 Warn once per host session when automatic continuation has no Gateway key.
 A notification failure never changes the stop decision or enters the hook's stdout.

 @module
 */

import { withTimeout, } from '@monochromatic-dev/async-time-core/ts';
import type {
  NotificationChannel,
  postNotification,
} from '@monochromatic-dev/desktop-notification-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  open,
  stat,
  unlink,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { GATEWAY_KEY_ENV, } from './situation-judge.ts';

//region Delivery

/**
 Channel of the notice, so the person can set it apart from other notifications in System Settings. It pops up.
 */
const MISSING_KEY_CHANNEL: NotificationChannel = {
  name: 'monochromatic-stop-check-needs-a-key',
  title: 'Stop check needs a key',
  description: 'The stop check has no key for its model',
  icon: '',
  startsWithoutPopUp: false,
};

/**
 Longest a stop waits for the desktop. The notification package bounds each step on the bus, and one post takes
 several steps. A measured desktop delivery reached 3,060 ms (`pi-plugin/agent-settled-notification`).
 */
export const DELIVERY_TIMEOUT_MS = 6_000;

/**
 Only the current user can read or change their notification receipts.
 */
const PRIVATE_FILE = 0o600;

/**
 Only a successful send leaves a nonempty receipt. An interrupted process may leave an empty reservation.

 @param path - private file for this host and session

 @returns whether this invocation owns the delivery attempt
 */
async function claimReceipt(path: string,): Promise<boolean> {
  try {
    /**
     An exclusive creation keeps overlapping stops from duplicating a notification.
     */
    await using reservation = await open(
      path,
      'wx',
      PRIVATE_FILE,
    );
    return true;
  }
  catch (error) {
    if (!hasErrorCode({
      error,
      code: 'EEXIST',
    },))
      throw error;
    /**
     A completed delivery has content. A recent empty file is still owned by another invocation.
     */
    const {
      size,
      mtimeMs,
    } = await stat(path,);
    if ((size !== 0) || ((Date.now() - mtimeMs) <= DELIVERY_TIMEOUT_MS))
      return false;
    // A killed sender cannot clear its own reservation. Reclaim it under the same exclusive-create rule.
    await unlink(path,);
    /**
     Exclusive creation still decides if another invocation has already recovered the session.
     */
    await using reservation = await open(
      path,
      'wx',
      PRIVATE_FILE,
    );
    return true;
  }
}

/**
 Report missing configuration without placing a reply, a working directory or the session ID on the desktop.

 @param host - host named in the notification

 @param sessionId - session to notify only once

 @param logPath - locates the receipt directory

 @param post - posts the notification, and resolves once the desktop has taken it

 @param libraryFile - notification library to load, for a caller from which it is not found by package name

 @example
 ```ts
 await notifyMissingKey({ host, sessionId, logPath, post: postNotification, });
 ```
 */
export async function notifyMissingKey({
  host,
  sessionId,
  logPath,
  post,
  libraryFile,
}: {
  readonly host: string;
  readonly sessionId: string;
  readonly logPath: string;
  readonly post: typeof postNotification;
  readonly libraryFile?: string;
},): Promise<void> {
  /**
   Delivery errors are diagnostics for the hook log, never its decision.
   */
  const l = tagged({ tag: notifyMissingKey.name, },);
  /**
   Storing receipts by the verdict log keeps a disposable session fully isolated.
   */
  const directory = join(
    dirname(logPath,),
    'missing-key-notices',
  );
  /**
   Paths never incorporate a session identifier supplied by either host.
   */
  const hash = createHash('sha256',)
    .update(JSON.stringify([
      host,
      sessionId,
    ],),)
    .digest('hex',);
  /**
   One private file for the session, independent of log rotation.
   */
  const path = join(
    directory,
    hash,
  );
  try {
    await mkdir(
      directory,
      {
        recursive: true,
        mode: 0o700,
      },
    );
    if (!(await claimReceipt(path,))) {
      l.debug('Missing-key notice was sent or is in progress',);
      return;
    }
    try {
      await withTimeout({
        promise: post({
          appName: 'Monochromatic',
          title: `${host} stop check needs an LLM Gateway key for Jev`,
          body: `Set ${GATEWAY_KEY_ENV} in the hook environment or the encrypted store. Local checks are still active.`,
          channel: MISSING_KEY_CHANNEL,
          ...(libraryFile === undefined ? {} : { libraryFile, }),
        },),
        ms: DELIVERY_TIMEOUT_MS,
        label: 'the missing-key notice',
      },);
      /**
       Persist delivery only once the desktop has taken the notice.
       */
      await using receipt = await open(
        path,
        'r+',
      );
      await receipt.writeFile('sent',);
      l.debug('Desktop accepted the missing-key notice',);
    }
    catch (error) {
      await unlink(path,);
      throw error;
    }
  }
  catch (error) {
    l.warn(`Missing-key notice could not be delivered or recorded: ${String(error,)}`,);
  }
}

//endregion Delivery
