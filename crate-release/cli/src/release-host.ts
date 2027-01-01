/**
 Reading where a release runs from the `--host` option.

 @module
 */

import {
  defaultReleaseHost,
  releaseHosts,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  type RawArguments,
  valueOr,
} from './option-parsing.ts';

/**
 Where a release runs; see `releaseHosts`.
 */
export type ReleaseHost = (typeof releaseHosts)[number];

/**
 Read the release host.

 @param raw - split command line

 @returns the host named by `--host`, or the default

 @throws CrateReleaseError listing the hosts when the value is none of them

 @example
 ```ts
 parseReleaseHost(raw);
 ```
 */
export function parseReleaseHost(raw: RawArguments): ReleaseHost {
  /**
   The value as given, or the default.
   */
  const value = valueOr({
    raw,
    name: 'host',
    fallback: defaultReleaseHost
  });
  /**
   The host the value names, when it names one.
   */
  const host = releaseHosts.find(function isNamed(candidate) {
    return candidate === value;
  });
  if (host === undefined)
    throw new CrateReleaseError(`--host must be one of ${releaseHosts.join(', ')}, got ${JSON.stringify(value)}.`);
  return host;
}
