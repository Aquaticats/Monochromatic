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
  if (
    (lower.includes('permission denied (',) && lower.includes('publickey',))
    || lower.includes('no more authentication methods',)
    || lower.includes('too many authentication failures',)
  )
    return 'the key is not taken by the guest';
  if (
    (lower.includes('channel 0: open failed',)
      || lower.includes('connect failed: connection refused',)
      || lower.includes('connection refused',))
    && (!lower.includes('banner exchange',))
  )
    return 'nothing listens on the forwarded port';
  if (
    lower.includes('banner exchange',)
    || lower.includes('connection closed',)
    || lower.includes('connection reset',)
    || lower.includes('kex_exchange_identification',)
    || lower.includes('connection timed out',)
    || lower.includes('operation timed out',)
    || lower.includes('broken pipe',)
  )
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
