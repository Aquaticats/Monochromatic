/**
 Reading the credential names a rented backend needs from the repository's
 sops/age-encrypted `.env.local.json` when the process environment lacks them.

 The environment keeps precedence, as it does in every other reader of the
 store. Values read from the store stay in this module and are never written
 into `process.env`, so a child process the task spawns does not inherit them.

 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  AUTO_BACKEND_KIND,
  type BackendKind,
} from './types.ts';

//region Constants

/**
 Marker returned when neither the environment nor the stored fill-ins hold a
 non-blank value under the requested name.
 */
export const NO_CREDENTIAL_VALUE: unique symbol = Symbol('NO_CREDENTIAL_VALUE: neither environment nor encrypted store holds a non-blank string',);

/**
 Marker returned when the last store read for a backend did not fail.
 */
export const NO_CREDENTIAL_STORE_FAILURE: unique symbol = Symbol('NO_CREDENTIAL_STORE_FAILURE: the backend recorded no failed encrypted-store read',);

/**
 Credential names each rented backend reads.
 */
export const CREDENTIAL_NAMES_BY_BACKEND: Readonly<Record<BackendKind, readonly string[]>> = Object.freeze({
  beam: [],
  'beam-container': [],
  gcloud: [],
  'gcloud-run': [],
  aws: [],
  hetzner: ['HCLOUD_TOKEN',],
  'hyper-v': [],
  libvirt: [],
  [AUTO_BACKEND_KIND]: [],
  podman: [],
  utm: [],
  'windows-sandbox': [],
  ovh: [
    'OVH_ENDPOINT',
    'OVH_APPLICATION_KEY',
    'OVH_APPLICATION_SECRET',
    'OVH_CONSUMER_KEY',
    'MVM_OVH_PROJECT_ID',
  ],
},);

//endregion Constants

//region Stored values

/**
 Reader seam, injectable so tests never read the repository's real store.
 */
export type CredentialStoreReader = (options: {
  readonly keys: readonly string[];
  readonly cwd?: string;
  readonly env?: Readonly<NodeJS.ProcessEnv>;
},) => Promise<{ readonly values: Readonly<Record<string, string>>; }>;

/**
 Fill-in values loaded from the encrypted store for this process.
 */
const storedValues = new Map<string, string>();

/**
 Why the last store read for one backend failed, when it did; never holds a
 secret value.
 */
const storeFailures = new Map<BackendKind, string>();

/**
 Clears every value this module loaded from the store.

 Tests call this after a case that injects a reader, so no case sees another
 case's fill-ins.

 @example
 ```ts
 forgetStoredCredentials();
 ```
 */
export function forgetStoredCredentials(): void {
  storedValues.clear();
  storeFailures.clear();
}

/**
 Why the last store read for one backend failed, when it did.

 A caller reporting a missing credential includes this sentence so a person sees
 that the encrypted store was tried and why it could not supply the name.

 @param kind - backend whose last store read is asked about

 @returns the failure text, or {@link NO_CREDENTIAL_STORE_FAILURE} when the last
 read did not fail

 @example
 ```ts
 const failure = credentialStoreFailureText({ kind: 'hetzner' });
 ```
 */
export function credentialStoreFailureText({
  kind,
}: {
  readonly kind: BackendKind;
},): string | typeof NO_CREDENTIAL_STORE_FAILURE {
  return storeFailures.get(kind,) ?? NO_CREDENTIAL_STORE_FAILURE;
}

/**
 Reads credentials from the encrypted store through the workspace reader.

 @param keys - credential names to ask the store for

 @param cwd - folder the store discovery starts from

 @param env - environment consulted before the store

 @returns values the store holds for the requested names
 */
async function readStoredCredentials({
  keys,
  cwd,
  env,
}: Parameters<CredentialStoreReader>[0],): Promise<{ readonly values: Readonly<Record<string, string>>; }> {
  /**
   Reader of the encrypted store, loaded only when a backend asks for stored fill-ins.
   */
  const { readEnvLocalJson, } = await import('@monochromatic-dev/env-local-json-core/ts');
  return await readEnvLocalJson({
    keys,
    ...((cwd === undefined) ? {} : { cwd, }),
    ...((env === undefined) ? {} : { env, }),
  },);
}

/**
 Reads the credential names one backend needs from the encrypted store, filling
 only the names the process environment lacks or leaves blank.

 @param kind - backend whose credential names are requested

 @param cwd - directory the store discovery starts from

 @param env - environment consulted first; defaults to `process.env`

 @param readStore - encrypted store reader seam, injectable for tests

 @throws Error when the store exists and cannot be read or decrypted

 @example
 ```ts
 await loadBackendCredentials({ kind: 'hetzner' });
 ```
 */
export async function loadBackendCredentials({
  kind,
  cwd = import.meta.dirname,
  env = process.env,
  readStore,
}: {
  readonly kind: BackendKind;
  readonly cwd?: string;
  readonly env?: Readonly<NodeJS.ProcessEnv>;
  readonly readStore?: CredentialStoreReader;
},): Promise<void> {
  /**
   Credential names this backend reads.
   */
  const keys = CREDENTIAL_NAMES_BY_BACKEND[kind];
  storeFailures.delete(kind,);
  for (const key of keys) {
    storedValues.delete(key,);
  }
  if (keys.length === 0) {
    return;
  }
  /**
   Names the process environment does not supply non-blank.
   */
  const missing = keys.filter(function lacksInEnvironment(key: string,): boolean {
    return ((env[key] ?? '') === '');
  },);
  if (missing.length === 0) {
    return;
  }
  try {
    /**
     Reader of the encrypted store, loaded only when a backend asks for stored fill-ins.
     */
    const read: CredentialStoreReader = readStore ?? readStoredCredentials;
    /**
     Fill-ins the store answered for the missing names.
     */
    const { values, } = await read({
      keys: missing,
      cwd,
      env,
    },);
    for (const [key, value] of Object.entries(values,)) {
      if (value !== '') {
        storedValues.set(
          key,
          value,
        );
      }
    }
  }
  catch (error: unknown) {
    storeFailures.set(
      kind,
      caughtValueText(error,),
    );
  }
}

/**
 Reads one name with environment precedence, then the values loaded from the
 encrypted store.

 @param name - credential or tunable name to read

 @param env - environment consulted first; defaults to `process.env`

 @returns the non-blank value, or {@link NO_CREDENTIAL_VALUE} when neither home
 supplies one

 @example
 ```ts
 const token = credentialValueOf({ name: 'HCLOUD_TOKEN' });
 ```
 */
export function credentialValueOf({
  name,
  env = process.env,
}: {
  readonly name: string;
  readonly env?: Readonly<NodeJS.ProcessEnv>;
},): string | typeof NO_CREDENTIAL_VALUE {
  /**
   Non-blank value the process environment holds, when it holds one.
   */
  const fromEnvironment = env[name];
  if ((fromEnvironment !== undefined) && (fromEnvironment !== '')) {
    return fromEnvironment;
  }
  /**
   Value loaded from the encrypted store, when one was loaded under this name.
   */
  const fromStore = storedValues.get(name,);
  if ((fromStore === undefined) || (fromStore === '')) {
    return NO_CREDENTIAL_VALUE;
  }
  return fromStore;
}

//endregion Stored values
