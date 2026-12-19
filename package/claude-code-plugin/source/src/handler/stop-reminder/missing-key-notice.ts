/**
 Warn once per host session when automatic continuation has no Gateway key.
 A notification failure never changes the stop decision or enters the hook's stdout.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import { execFile, } from 'node:child_process';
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
import { promisify, } from 'node:util';
import { GATEWAY_KEY_ENV, } from './situation-judge.ts';

//region Delivery

/**
 Same bound as pi-plugin/agent-settled-notification, where a measured desktop delivery reached 3,060 ms.
 */
const DELIVERY_TIMEOUT_MS = 6_000;

/**
 Only the current user can read or change their notification receipts.
 */
const PRIVATE_FILE = 0o600;

/**
 Node's callback overload returns a ChildProcess. Keep the adapter's return type explicit.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Run without a shell and capture both output streams away from the hook protocol.
 */
const execute = promisifyExecFile(execFile,);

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

 @param env - environment of the desktop client

 @example
 ```ts
 await notifyMissingKey({ host, sessionId, logPath, env });
 ```
 */
export async function notifyMissingKey({
  host,
  sessionId,
  logPath,
  env,
}: {
  readonly host: string;
  readonly sessionId: string;
  readonly logPath: string;
  readonly env: NodeJS.ProcessEnv;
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
      await execute(
        'notify-send',
        [
          '--app-name=Monochromatic',
          `${host} stop check needs an LLM Gateway key for Jev`,
          `Set ${GATEWAY_KEY_ENV} in the hook environment or the encrypted store. Local checks are still active.`,
        ],
        {
          env,
          timeout: DELIVERY_TIMEOUT_MS,
          killSignal: 'SIGKILL',
        },
      );
      /**
       Persist delivery only after a successful process exit.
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
