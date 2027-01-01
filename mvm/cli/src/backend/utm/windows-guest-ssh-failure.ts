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
/**
 Whether the lower-case text contains any phrase.

 @param lower - lower-case text

 @param phrases - phrases to look for

 @returns whether any phrase appears
 */
function includesAny({
  lower,
  phrases,
}: {
  readonly lower: string;
  readonly phrases: readonly string[];
},): boolean {
  for (const phrase of phrases) {
    if (lower
      .includes(phrase,))
      return true;
  }
  return false;
}

/**
 Names what one failed SSH attempt got from its lower-case text.

 @param lower - lower-case combined stderr and stdout of the attempt

 @returns one verdict phrase
 */
function windowsGuestSshVerdict(lower: string,): string {
  /**
   Whether the guest denied the key with publickey.
   */
  const keyDenied = includesAny({
    lower,
    phrases: ['permission denied (',],
  },)
    && includesAny({
      lower,
      phrases: ['publickey',],
    },);
  /**
   Whether the guest gave another key refusal.
   */
  const otherKeyRefusal = includesAny({
    lower,
    phrases: [
      'no more authentication methods',
      'too many authentication failures',
    ],
  },);
  if (keyDenied || otherKeyRefusal)
    return 'the key is not taken by the guest';
  /**
   Whether the forwarded port refused the connection.
   */
  const portRefused = includesAny({
    lower,
    phrases: [
      'channel 0: open failed',
      'connect failed: connection refused',
      'connection refused',
    ],
  },);
  /**
   Whether the text says banner exchange.
   */
  const banner = includesAny({
    lower,
    phrases: ['banner exchange',],
  },);
  if (portRefused && (!banner))
    return 'nothing listens on the forwarded port';
  /**
   Whether the text says the connection closed or reset.
   */
  const beforeAnswer = includesAny({
    lower,
    phrases: [
      'banner exchange',
      'connection closed',
      'connection reset',
      'kex_exchange_identification',
      'connection timed out',
      'operation timed out',
      'broken pipe',
    ],
  },);
  if (beforeAnswer)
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
