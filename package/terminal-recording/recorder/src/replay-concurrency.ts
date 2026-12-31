/**
 How many recordings one `replay` run checks at the same time.

 The default comes from Node's own processor answer, `os.availableParallelism()`,
 doubled. It reports the CPUs this process may run on (the affinity mask, and the
 cgroup quota on Node versions that honor it). A caller can override it with
 `--concurrency <count>`; the count must be a positive whole number.
 */

import {
  availableParallelism,
} from 'node:os';

import {
  CliUsageError,
} from './errors.ts';

/**
 Recordings replayed at once for each processor. A replay types at reading
 speed and mostly waits, and a processor has room for a second one meanwhile.
 */
export const REPLAYS_PER_PROCESSOR = 2;

/**
 Default number of recordings replayed at once.

 `availableParallelism()` answers at least one, and the maximum keeps a
 hypothetical zero from stalling every replay.

 @returns positive whole number of recordings to replay at once

 @example
 ```ts
 const concurrency = defaultReplayConcurrency();
 ```
 */
export function defaultReplayConcurrency(): number {
  return Math.max(
    1,
    availableParallelism() * REPLAYS_PER_PROCESSOR,
  );
}

/**
 Usage error for a `--concurrency` text that is not a positive whole number.

 @param value - rejected argument text

 @returns the usage error to throw
 */
function concurrencyUsageError(value: string,): CliUsageError {
  return new CliUsageError(
    `--concurrency needs a positive whole number, got ${JSON.stringify(value,)}`,
  );
}

/**
 Parses the text after `--concurrency` into a positive whole number.

 @param value - argument text after the flag

 @returns positive whole number of recordings to replay at once

 @throws CliUsageError when the text is not a positive whole number

 @example
 ```ts
 const count = parseReplayConcurrencyText('4');
 ```
 */
export function parseReplayConcurrencyText(value: string,): number {
  /**
   Whether every character is a decimal digit.
   */
  let digitsOnly = value.length > 0;
  for (const character of value) {
    if ((character < '0') || (character > '9')) {
      digitsOnly = false;
      break;
    }
  }
  /**
   Parsed number, rejected unless it is a safe positive integer.
   */
  const count = Number(value,);
  if (!digitsOnly)
    throw concurrencyUsageError(value,);
  if (!Number.isSafeInteger(count,))
    throw concurrencyUsageError(value,);
  if (count < 1)
    throw concurrencyUsageError(value,);
  return count;
}

/**
 Checks a concurrency value passed to the replay API.

 @param count - requested number of recordings replayed at once

 @returns the checked count

 @throws CliUsageError when the count is not a positive whole number

 @example
 ```ts
 const checked = validateReplayConcurrency(2);
 ```
 */
export function validateReplayConcurrency(count: number,): number {
  if (!Number.isSafeInteger(count,))
    throw new CliUsageError(
      `replay concurrency must be a positive whole number, got ${String(count,)}`,
    );
  if (count < 1)
    throw new CliUsageError(
      `replay concurrency must be a positive whole number, got ${String(count,)}`,
    );
  return count;
}
