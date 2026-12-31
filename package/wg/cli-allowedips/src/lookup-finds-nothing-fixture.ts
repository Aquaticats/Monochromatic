/**
 Preload that makes every Node name lookup fail as `ENOTFOUND`.

 Loaded through `NODE_OPTIONS=--import=...` by the built-command test so the
 command reports a missing domain without asking any resolver.

 @module
 */

import dnsPromises from 'node:dns/promises';
import { syncBuiltinESMExports, } from 'node:module';

/**
 Fails every host name lookup with Node's `ENOTFOUND` error.

 @param hostname - Host name the caller asked for.

 @returns Never, because the lookup always fails.

 @throws Error carrying Node's `ENOTFOUND` code.
 */
async function lookupNothing(hostname: string,): Promise<never> {
  /**
   Error matching Node's resolver failure shape.
   */
  const error: Error & { code?: string; } = new Error(`getaddrinfo ENOTFOUND ${hostname}`,);
  error.code = 'ENOTFOUND';
  throw error;
}

dnsPromises.lookup = lookupNothing as typeof dnsPromises.lookup;
syncBuiltinESMExports();
