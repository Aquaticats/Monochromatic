/**
 What one failed Windows guest SSH attempt got, in words a person can act on:
 nothing listening on the forwarded port, a connection refused or closed before
 SSH answered, or the guest's SSH refusing the key.

 @module
 */

import type { ReadonlyDeep, } from 'type-fest';

import type { ExecResult, } from '../../exec.ts';

//region Describing a failed attempt

/**
 Names what one failed SSH attempt got from its lower-case text.

 @param lower - lower-case combined stderr and stdout of the attempt

 @returns one verdict phrase
 */
function windowsGuestSshVerdict(lower: string,): string {
  /**
   Whether the guest denied the key.
   */
  const permissionDenied = lower.includes('permission denied (',);
  /**
   Whether the guest named publickey authentication.
   */
  const publickey = lower.includes('publickey',);
  /**
   Whether the guest refused every method.
   */
  const noMethods = lower.includes('no more authentication methods',);
  /**
   Whether the guest counted too many failures.
   */
  const tooMany = lower.includes('too many authentication failures',);
  if ((permissionDenied && publickey) || noMethods || tooMany)
    return 'the key is not taken by the guest';
  /**
   Whether the forwarded port refused the connection.
   */
  const channelOpen = lower.includes('channel 0: open failed',);
  /**
   Whether the connection refused.
   */
  const connectRefused = lower.includes('connect failed: connection refused',);
  /**
   Whether the text says connection refused.
   */
  const refused = lower.includes('connection refused',);
  /**
   Whether the text says banner exchange.
   */
  const banner = lower.includes('banner exchange',);
  if ((channelOpen || connectRefused || refused) && (!banner))
    return 'nothing listens on the forwarded port';
  /**
   Whether the text says the connection closed or reset.
   */
  const closed = lower.includes('connection closed',);
  /**
   Whether the text says the connection reset.
   */
  const reset = lower.includes('connection reset',);
  /**
   Whether the text says key exchange failed.
   */
  const kex = lower.includes('kex_exchange_identification',);
  /**
   Whether the text says the connection timed out.
   */
  const timedOut = lower.includes('connection timed out',);
  /**
   Whether the text says the operation timed out.
   */
  const operationTimedOut = lower.includes('operation timed out',);
  /**
   Whether the text says broken pipe.
   */
  const broken = lower.includes('broken pipe',);
  if (banner || closed || reset || kex || timedOut || operationTimedOut || broken)
    return 'the connection was refused before SSH answered';
  return 'the SSH attempt got no answer';
}

/**
 Describes the last SSH attempt to a Windows guest: whether nothing listens on
 the forwarded port, the connection was refused before SSH answered, or the key
 is not taken, with the attempt's own status and text. When a picture was taken
 at that moment, its path on the Mac is named too.

 @param result - last SSH attempt's exit status and streams

 @param screenshotPath - picture path on the Mac, when one was taken

 @returns one sentence naming the verdict, status, text and picture

 @example
 ```ts
 describeWindowsGuestSshFailure({ result: { exitCode: 255, stderr: 'Permission denied (publickey).', stdout: '' } });
 ```
 */
export function describeWindowsGuestSshFailure({
  result,
  screenshotPath,
}: {
  readonly result: ReadonlyDeep<ExecResult>;
  readonly screenshotPath?: string;
},): string {
  /**
   Both streams joined, trimmed.
   */
  const text = `${result.stderr}\n${result.stdout}`.trim();
  /**
   Lower-case text for classification only; the answer carries the original.
   */
  const lower = text.toLowerCase();
  /**
   Verdict phrase naming what the attempt got.
   */
  const verdict = windowsGuestSshVerdict(lower,);
  /**
   Picture sentence, when a picture was taken.
   */
  const picture = (screenshotPath === undefined)
    ? ''
    : `; picture taken at ${screenshotPath}`;
  return `${verdict} (exit ${String(result.exitCode,)}): ${text || 'no output'}${picture}`;
}

//endregion Describing a failed attempt
