/**
 Child environment construction for `env-local-json exec`.

 The child inherits the caller's environment and receives only the requested
 keys that the encrypted store supplies. Environment values already present
 take precedence, matching the reader. Resolved values of requested keys are
 returned as redaction arms so child output and diagnostics hide them.

 @module
 */

import { isNonBlank, } from './environment.ts';
import { readEnvLocalJson, } from './read-env-local-json.ts';
import type { SecretToRedact, } from './redaction.ts';
import type { EnvLocalJsonEnvironment, } from './types.ts';

//region Types

/**
 Resolved child environment and the secret values to redact from its output.
 */
export type ExecEnvironment = {
  /**
   Environment passed to the child process, including only parent entries and
   requested store fill-ins.
   */
  readonly env: Readonly<Record<string, string>>;

  /**
   Resolved non-blank value for every requested key that has one.
   */
  readonly secrets: readonly SecretToRedact[];
};

//endregion Types

//region Resolution

/**
 Resolves requested keys and builds the child environment.

 The reader's environment precedence is preserved: a requested key already
 non-blank in `env` is not overridden by the store, and the store adds only the
 requested keys that are absent or blank in `env`. The parent environment is
 never mutated.

 @param keys - environment variable names requested by the caller

 @param env - parent environment to inherit and consult for precedence

 @param home - home directory for store discovery and identity resolution

 @returns child environment and redaction arms for resolved requested keys

 @throws EnvLocalJsonPathError when an explicit store path is missing or unreadable

 @throws EnvLocalJsonReadError when a discovered store cannot be read

 @throws EnvLocalJsonPlaintextError when the store is not sops-encrypted

 @throws EnvLocalJsonMissingIdentityError when no identity candidate exists

 @throws EnvLocalJsonSopsMissingError when sops is not on the curated PATH

 @throws EnvLocalJsonDecryptError when sops cannot decrypt the store

 @throws EnvLocalJsonShapeError when decrypted content has the wrong shape

 @example
 ```ts
 const resolved = await resolveExecEnvironment({
   keys: ['EXA_API_KEY'],
   env: process.env,
   home: os.homedir(),
 });
 ```
 */
export async function resolveExecEnvironment({
  keys,
  env,
  home,
}: {
  readonly keys: readonly string[];
  readonly env: EnvLocalJsonEnvironment;
  readonly home: string;
},): Promise<ExecEnvironment> {
  /**
   Reader result carrying only store fill-ins for requested keys.
   */
  const result = await readEnvLocalJson({
    env,
    home,
    keys,
  },);

  /**
   Child environment starting with every non-undefined parent entry.
   */
  const childEnv: Record<string, string> = {};
  for (const [name, value,] of Object.entries(env,)) {
    if ((typeof value) === 'string') {
      childEnv[name] = value;
    }
  }

  /**
   Resolved values of requested keys, in request order.
   */
  const secrets: SecretToRedact[] = [];
  for (const key of keys) {
    /**
     Parent value for this requested key.
     */
    const fromEnvironment = env[key];
    /**
     Store fill-in for this requested key, when the store supplied one.
     */
    const fromStore = result.values[key];
    /**
     Effective value the child will inherit or receive.
     */
    const resolved = isNonBlank(fromEnvironment,)
      ? fromEnvironment
      : fromStore;
    if (isNonBlank(resolved,)) {
      secrets.push({
        key,
        value: resolved,
      },);
    }
    if (isNonBlank(fromStore,)) {
      childEnv[key] = fromStore;
    }
  }
  return {
    env: childEnv,
    secrets,
  };
}

//endregion Resolution
