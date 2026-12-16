// The pieces both health readers share: what one attempt answered, and how a non-clean or changed reading
// becomes an attested finding.

import type { Finding, } from './types.ts';

/**
 One attempt to read a health source: what it read, or why it could not.
 */
export type Attempt<T> = Readonly<{
  ok: true;
  value: T;
}> | Readonly<{
  ok: false;
  reason: string;
}>;

/**
 Builds one finding that a pool or Btrfs reading is not clean or changed.
 
 @param kind - stable name of the health source
 
 @param source - reader name the log carries
 
 @param message - the reading or change in words
 
 @param reason - why that reading matters
 
 @param at - ISO 8601 time of the pass
 
 @returns the finding, which is hard evidence

 @example
 ```ts
 healthFinding({ kind: 'zfs-pool-health', source: 'pool-health', message, reason, at, },);
 ```
 */
export function healthFinding({
  kind,
  source,
  message,
  reason,
  at,
}: Readonly<{
  kind: string;
  source: string;
  message: string;
  reason: string;
  at: string;
}>): Finding {
  return {
    verdict: 'attested',
    kind,
    at,
    message,
    reason,
    source,
  };
}
