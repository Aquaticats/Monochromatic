/**
 The key the driver reads Neuralwatt's account limits with, resolved through the same three homes the Neuralwatt plugin resolves
 its own requests' key through, and used in this driver's process alone.

 The plugin's chain (`package/pi-plugin/neuralwatt/src/credential.ts`, `resolveNeuralWattCredential`) is the owner-accepted one of
 `doc/planning/neuralwatt-pi-plugin.md` (`cred-home`, `cold-start`): pi's credential first, then the sops/age-encrypted
 `.env.local.json` store, then the environment. This reads the same three homes in the same order, because the decision that made
 the driver read the endpoint says "the key comes from the Neuralwatt plugin's own credential chain"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "The two Neuralwatt
 flex limits"). The plugin's own code is not called: this package declares no dependency on it, and adding one needs a lockfile
 regeneration no round may run here.

 What this never does with the key: it does not put it on a command line, in a log line, in a unit's properties or in a run folder.
 It is handed to one `fetch` call inside the driver's own process, as the plugin hands it to one request, and the failures this
 reports name a home and never a value.

 Pi's `auth.json` shape is Pi's own: an object of provider ids, each a `{ type, key }` credential
 (`dist/core/auth-storage.js`, `ReadOnlyAuthStorage.load`, installed pi-coding-agent 1.7.0). Only a key written out as its own text
 is read here: a key Pi writes as a `$NAME` or `${NAME}` reference, or as a `!` command, is Pi's own to resolve
 (`dist/core/resolve-config-value.js`), and this home answers nothing for one, so the store and the environment are asked next.

 @module
 */

import {
  ENV_PATH_VARIABLE_NAME,
} from '@monochromatic-dev/env-local-json-core/ts/constants.ts';
import { readEnvLocalJson, } from '@monochromatic-dev/env-local-json-core/ts';
import { isNonBlank, } from '@monochromatic-dev/env-local-json-core/ts/environment.ts';
import { join, } from 'node:path';
import {
  type EnvironmentOfThisMachine,
  plainCauseOf,
  readJSONFile,
} from './secret-values-in-the-files-of-this-machine.ts';

//region Constants

/**
 The name the Neuralwatt key is read from, in the store and in the environment.

 It is the constant the listing package publishes (`NEURALWATT_API_KEY_ENV` in
 `package/agent-harness-shared/neuralwatt-listing/src/constants.ts`), typed here because this package declares no dependency on that
 one: a rename there is a rename here.
 */
export const NEURALWATT_KEY_VARIABLE = 'NEURALWATT_API_KEY';

/**
 The provider id Pi keeps this account's Neuralwatt credential under, which is the provider name the pool table gives the lane.
 */
export const NEURALWATT_PROVIDER = 'neuralwatt';

/**
 The folder Pi keeps its own configuration in, under the home folder.
 */
const PI_AGENT_FOLDER = join(
  '.pi',
  'agent',
);

/**
 Pi's own credential store.
 */
const PI_CREDENTIAL_FILE_NAME = 'auth.json';

/**
 Longest the store's read may take, from the only cold read of this store on record: the Neuralwatt plugin measured the first read in
 a fresh process at 1.1 s, and a warm one at 17.6 to 23.4 ms over eleven reads
 (`package/pi-plugin/neuralwatt/src/constants.ts`, "Credential memory bounds"). Five seconds is four times that cold read, so a
 store whose sops call stalls closes the lane in a few seconds instead of spending the reader's own 15 s bound on every start.

 A launcher is a fresh process at every start, so its store read is always a cold one.
 */
export const NEURALWATT_KEY_READ_MILLISECONDS: number = 5_000;

/**
 The name a `AbortSignal.timeout` rejection carries, which is how a read that reached its bound is told from another failure.
 */
const TIMEOUT_ERROR_NAME = 'TimeoutError';

/**
 The characters that make a credential something Pi resolves rather than a key written out as itself: a reference to an
 environment variable, and a command whose output is the key.
 */
const RESOLVED_BY_PI_PREFIXES: readonly string[] = [
  '$',
  '!',
];

//endregion Constants

//region Types

/**
 Where the key came from, named for a reader: which of the plugin's three homes answered.
 */
export type NeuralwattKeyHome = 'pi-credential' | 'encrypted-store' | 'environment';

/**
 What one resolution answered: the key and the home it came from, or why no home answered.
 */
export type NeuralwattKey =
  | {
    readonly key: string;
    readonly home: NeuralwattKeyHome;
  }
    | {
    /**
     Why no home answered, as a phrase a line on standard error carries.
     */
      readonly absent: string;
    };

/**
 What reading one home answered: the key, that the home holds none, or why the home could not be read.
 */
type ReadOfOneHome =
  | { readonly key: string }
    | { readonly none: true }
    | { readonly cause: string };

//endregion Types

//region Pi's own credential

/**
 Reads one property of an untrusted JSON value, without taking a primitive for a record.

 @param value - the parsed file

 @param key - the property to read

 @returns what the file holds there, or nothing when it holds no such property

 @example
 ```ts
 const entry = field({ value: { neuralwatt: { key: 'sk-a' } }, key: 'neuralwatt', },);
 ```
 */
function field({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string
},): unknown {
  if ((typeof value) !== 'object') {
    return undefined;
  }
  if (value === null) {
    return undefined;
  }
  if (!(key in value)) {
    return undefined;
  }
  return Reflect.get(
    value,
    key,
  );
}

/**
 Reads the key Pi keeps for this provider, from its own credential file.

 @param home - the home folder Pi's agent folder is in

 @returns the key, that Pi holds none, or why the file could not be read

 @example
 ```ts
 const read = await keyInPisCredentialFile({ home: '/home/a', },);
 ```
 */
async function keyInPisCredentialFile({
  home,
}: {
  readonly home: string;
},): Promise<ReadOfOneHome> {
  /**
   What Pi's credential file holds, or why there is nothing to read.
   */
  const read = await readJSONFile({ path: join(
    home,
    PI_AGENT_FOLDER,
    PI_CREDENTIAL_FILE_NAME,
  ), },);
  if ('absent' in read) {
    return { none: true, };
  }
  if ('cause' in read) {
    return { cause: read.cause, };
  }
  /**
   The credential text the provider's entry writes under `key`, which is where an `api_key` credential keeps it.
   */
  const written = field({
    value: field({
      value: read.parsed,
      key: NEURALWATT_PROVIDER,
    },),
    key: 'key',
  },);
  if ((typeof written) !== 'string') {
    return { none: true, };
  }
  if (RESOLVED_BY_PI_PREFIXES.some(function piResolvesIt(prefix,) {
    return written.startsWith(prefix,);
  },)) {
    return { none: true, };
  }
  return isNonBlank(written,) ? { key: written, } : { none: true, };
}

//endregion Pi's own credential

//region The encrypted store

/**
 Reads the key from the checkout's sops/age-encrypted store, through the reader that owns the store's discovery, its identity
 rules and its sops call, bounded.

 The store is asked for this one name, with the name taken out of the environment the reader inspects: the reader answers a name
 the environment already holds from the environment and never from the store, and the chain's order puts the store before the
 environment, so the store's own value is the one this home means.

 @param checkoutFolder - the checkout whose store is read

 @param environment - the environment naming a store path and an identity

 @param home - the home folder bounding discovery

 @param milliseconds - the bound of the store's read

 @returns the key, that the store holds none, or why the store could not be read

 @example
 ```ts
 const read = await keyInTheCheckoutStore({ checkoutFolder: '/repo', environment: process.env, home: '/home/a', },);
 ```
 */
async function keyInTheCheckoutStore({
  checkoutFolder,
  environment,
  home,
  milliseconds = NEURALWATT_KEY_READ_MILLISECONDS,
}: {
  readonly checkoutFolder: string;
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
  readonly milliseconds?: number;
},): Promise<ReadOfOneHome> {
  /**
   The store path the environment names, when it names one.
   */
  const named = environment[ENV_PATH_VARIABLE_NAME];
  /**
   The environment the reader inspects, with this one name taken out so the store answers for it.
   */
  const forTheReader = Object.fromEntries(Object.entries(environment,)
    .filter(function isNotTheKeyName([name,]: readonly [
      string,
      unknown
    ],) {
      return name !== NEURALWATT_KEY_VARIABLE;
    },),);
  try {
    /**
     What the store answered for this name.
     */
    const read = await readEnvLocalJson({
      keys: [NEURALWATT_KEY_VARIABLE,],
      cwd: checkoutFolder,
      home,
      env: forTheReader,
      ...(isNonBlank(named,) ? { path: named, } : {}),
      signal: AbortSignal.timeout(milliseconds,),
    },);
    /**
     The store's own value for the name.
     */
    const value = read.values[NEURALWATT_KEY_VARIABLE];
    return isNonBlank(value,) ? { key: value, } : { none: true, };
  }
  catch (error) {
    // A store that is there and cannot be read is a home this code cannot reach, which is not a store that is not there: the
    // reader's own errors are built for a reader and hold no value, and another failure is named by its class only. A read that
    // reached its bound is named as that, so a stalled sops call is told from a store that cannot be decrypted.
    if ((error instanceof Error) && (error.name === TIMEOUT_ERROR_NAME)) {
      return { cause: `the store did not answer within ${String(milliseconds,)} ms`, };
    }
    return { cause: plainCauseOf(error,), };
  }
}

//endregion The encrypted store

//region The chain

/**
 Resolves the key through the plugin's three homes, in the plugin's order.

 A home that answers with a key ends the walk, as it does in the plugin. A home that could not be read is named in the answer when
 no later home answers: a store that is there and cannot be decrypted and an environment that was never filled are told apart,
 because one is a fault to repair and the other is a home that holds nothing.

 @param environment - the driver's own environment

 @param home - the home folder Pi's credential file is read from

 @param checkoutFolder - the checkout whose store is read

 @param readStore - the store reader, injectable so no test decrypts a store

 @param readPiCredential - Pi's credential file reader, injectable so no test reads this account's file

 @returns the key and its home, or why no home answered

 @example
 ```ts
 const found = await resolveNeuralwattKey({ environment: process.env, home: '/home/a', checkoutFolder: '/repo', },);
 ```
 */
export async function resolveNeuralwattKey({
  environment,
  home,
  checkoutFolder,
  readStore = keyInTheCheckoutStore,
  readPiCredential = keyInPisCredentialFile,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
  readonly checkoutFolder: string;
  readonly readStore?: typeof keyInTheCheckoutStore;
  readonly readPiCredential?: typeof keyInPisCredentialFile;
},): Promise<NeuralwattKey> {
  /**
   What Pi's own credential file answered.
   */
  const fromPi = await readPiCredential({ home, },);
  if ('key' in fromPi) {
    return {
      key: fromPi.key,
      home: 'pi-credential',
    };
  }
  /**
   What the encrypted store answered.
   */
  const fromStore = await readStore({
    checkoutFolder,
    environment,
    home,
  },);
  if ('key' in fromStore) {
    return {
      key: fromStore.key,
      home: 'encrypted-store',
    };
  }
  /**
   What the environment holds under the key's own name.
   */
  const fromEnvironment = environment[NEURALWATT_KEY_VARIABLE];
  if (isNonBlank(fromEnvironment,)) {
    return {
      key: fromEnvironment,
      home: 'environment',
    };
  }
  /**
   Why the homes before the environment answered nothing, in the order they were asked.
   */
  const faults: readonly string[] = [
    ...(('cause' in fromPi) ? [`${PI_CREDENTIAL_FILE_NAME}: ${fromPi.cause}`] : []),
    ...(('cause' in fromStore) ? [`the store: ${fromStore.cause}`] : []),
  ];
  return {
    absent: (faults.length === 0)
      ? `no Pi credential for ${NEURALWATT_PROVIDER}, no ${NEURALWATT_KEY_VARIABLE} in the store, and none in the environment`
      : `no home answered a key, and ${faults.join('; ',)}`,
  };
}

//endregion The chain
