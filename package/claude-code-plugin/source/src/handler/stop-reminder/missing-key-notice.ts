/**
 Warn once per host session when automatic continuation has no Luna key.
 A notification failure never changes the stop decision or enters the hook's stdout.
 
 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { execFile, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import { mkdir, open, stat, unlink, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import { LUNA_KEY_ENV, } from './luna-situation.ts';

//region Delivery

/** Same bound as pi-plugin/agent-settled-notification, where a measured desktop delivery reached 3,060 ms. */
const DELIVERY_TIMEOUT_MS = 6_000;

/** Run without a shell and capture both output streams away from the hook protocol. */
const execute = promisify(execFile,);

/** Only a successful send leaves a nonempty receipt. An interrupted process may leave an empty reservation. */
async function claimReceipt(path: string,): Promise<boolean> {
  try {
    await using file = await open(path, 'wx', 0o600,);
    return true;
  }
  catch (error) {
    if (!(Error.isError(error,) && ('code' in error) && (error.code === 'EEXIST')))
      throw error;
    const { size, mtimeMs, } = await stat(path,);
    if ((size !== 0) || ((Date.now() - mtimeMs) <= DELIVERY_TIMEOUT_MS))
      return false;
    // A killed sender cannot clear its own reservation. Reclaim it under the same exclusive-create rule.
    await unlink(path,);
    await using file = await open(path, 'wx', 0o600,);
    return true;
  }
}

/** Report missing configuration without placing a reply, a working directory or the session ID on the desktop. */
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
  const l = tagged({ tag: notifyMissingKey.name, },);
  const directory = join(dirname(logPath,), 'missing-key-notices',);
  const hash = createHash('sha256',).update(JSON.stringify([host, sessionId,],),).digest('hex',);
  const path = join(directory, hash,);
  try {
    await mkdir(directory, { recursive: true, mode: 0o700, },);
    if (!(await claimReceipt(path,))) {
      l.debug('Missing-key notice was sent or is in progress',);
      return;
    }
    try {
      await execute('notify-send', [
        '--app-name=Monochromatic',
        `${host} stop check cannot reach Luna`,
        `Set ${LUNA_KEY_ENV} in the hook environment or mise. Local checks are still active.`,
      ], {
        env,
        timeout: DELIVERY_TIMEOUT_MS,
        killSignal: 'SIGKILL',
      },);
      await using receipt = await open(path, 'r+',);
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
