/**
 Credential lookup for the Jev situation check.

 The credential lives in the sops/age-encrypted `.env.local.json` store and
 reaches this hook through `@monochromatic-dev/env-local-json-core` when the
 process environment lacks it. This module reads the environment first and,
 only when the key is absent, reads the encrypted store once in the session
 directory. The reader shells out to `sops` with the same age identity chain
 mise uses, so the lookup does not depend on mise.

 @module
 */

import {
  readEnvLocalJson,
  type EnvLocalJsonEnvironment,
} from '@monochromatic-dev/env-local-json-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  GATEWAY_KEY_ENV,
  GatewayKeyMissingError,
} from './situation-judge.ts';

/**
 Module logger for credential lookup; never receives a credential value.
 */
const logger = tagged({ tag: 'stop-reminder-gateway-key', },);

/**
 Encrypted store reader seam: reads requested keys from the sops/age-encrypted
 `.env.local.json` store without mutating the environment.
 */
type EncryptedStoreReader = (options: {
  readonly keys: readonly string[];
  readonly cwd: string;
  readonly env: EnvLocalJsonEnvironment;
},) => Promise<{ readonly values: Readonly<Record<string, unknown>>; }>;

/**
 Returns the Gateway credential from the environment, else from one encrypted store read.

 @param env - process environment, injected for tests

 @param cwd - session directory for store discovery

 @param readStore - encrypted store reader, injected so tests never decrypt

 @returns the credential; never logged

 @throws GatewayKeyMissingError when neither source supplies a non-empty key

 @example
 ```ts
 const key = await readGatewayKey({ env: process.env, cwd });
 ```
 */
async function readGatewayKey(
  {
    env,
    cwd,
    readStore = readEnvLocalJson,
  }: {
    readonly env: EnvLocalJsonEnvironment;
    readonly cwd: string;
    readonly readStore?: EncryptedStoreReader;
  },
): Promise<string> {
  /**
   Function-scoped logger so every line names this call.
   */
  const l = tagged({
    tag: readGatewayKey.name,
    l: logger,
  },);
  /**
   Credential already present in this process.
   */
  const fromEnv = env[GATEWAY_KEY_ENV];
  if ((fromEnv !== undefined) && (fromEnv !== '')) {
    l.debug('using the credential from the process environment',);
    return fromEnv;
  }
  // Debug, not info: console.info writes to stdout, which a hook reserves for its JSON output.
  l.debug('credential absent from the environment; reading it through the encrypted env store',);
  try {
    /**
     Values returned by the encrypted store read.
     */
    const { values, } = await readStore({
      keys: [GATEWAY_KEY_ENV,],
      cwd,
      env,
    },);
    /**
     Credential from the one encrypted store read.
     */
    const fromStore: unknown = values[GATEWAY_KEY_ENV];
    if (((typeof fromStore) !== 'string') || (fromStore === '')) {
      throw new GatewayKeyMissingError(`${GATEWAY_KEY_ENV} is not provided by the encrypted env store`,);
    }
    return fromStore;
  }
  catch (error) {
    if (error instanceof GatewayKeyMissingError) {
      throw error;
    }
    l.warn(`encrypted env store fallback failed: ${String(error,)}`,);
    throw new GatewayKeyMissingError(
      `${GATEWAY_KEY_ENV} is unavailable and the encrypted env store could not be read`,
      { cause: error, },
    );
  }
}

export { readGatewayKey, };
