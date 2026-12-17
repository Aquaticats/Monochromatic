/**
 The checkout's own secret environment: the sops store this repository keeps its values in, read through the reader that owns the
 store's discovery, its identity rules and its sops call.

 The names are read from the ciphertext, which holds them in clear because sops encrypts values rather than keys, and they are
 what the reader is asked for one by one. The names are not secret; the values are, and they are returned to a caller that masks
 with them and keeps them nowhere.

 @module
 */

import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import { openAnOrdinaryFile, } from './ordinary-file-opened-without-waiting.ts';
import {
  STORE_FILE_NAME,
  parseStore,
  textOfTheStore,
} from './reading-a-checkout-stores-ciphertext.ts';
import { SecretEnvironmentUnreadableError, } from './secret-environment-unreadable-error.ts';
import { ENV_PATH_VARIABLE_NAME, } from '@monochromatic-dev/env-local-json-core/ts/constants.ts';
import {
  NO_STORE_FOUND,
  resolveStorePath,
} from '@monochromatic-dev/env-local-json-core/ts/discovery.ts';
import { readEnvLocalJson, } from '@monochromatic-dev/env-local-json-core/ts';
import { isNonBlank, } from '@monochromatic-dev/env-local-json-core/ts/environment.ts';
import { START_PAUSE_MILLISECONDS, } from './driver-constants.ts';
import { driverLogger, } from './the-logger-a-driver-reports-through.ts';
import {
  isMaskableValue,
  type SecretValue,
} from './secret-value-masking.ts';
import {
  type EnvironmentOfThisMachine,
  plainCauseOf,
} from './secret-values-in-the-files-of-this-machine.ts';

//region Constants

/**
 The metadata key a sops store holds beside its values. It is not a variable, and what it holds encrypts nothing.
 */
const SOPS_METADATA_KEY = 'sops';

/**
 How many times one read of the checkout's store is made when sops gives no answer inside `SOPS_TIMEOUT_MS`.

 Issue 6556's four starts of 2026-11-26 and the suite failure of 2026-12-17 each met one sops timeout: a disk table that
 was busy for a moment is what `doc/troubleshooting/pi-neuralwatt-encrypted-store-timeout.md` walks. One more try after the
 pause a start already gives a condition that passes lets that moment pass, and a store that times out twice still stops the run
 before Pi is started, so no run begins without its values masked.
 */
const STORE_READ_ATTEMPTS = 2;

//endregion Constants

//region Where the store is and what it declares

/**
 The store a checkout declares, or the reason this code cannot learn what it declares.
 */
export type StoreOfTheCheckout =
  | {
    readonly storePath: string;
    readonly names: readonly string[]
  }
    | { readonly absent: true }
    | { readonly cause: string };

/**
 Reads the names a sops store declares, which its ciphertext holds in clear.

 @param checkoutFolder - the checkout whose store is read

 @param environment - the environment naming a store path of its own, when it does

 @param home - home folder bounding discovery

 @returns the store's path and its names, that the checkout has no store, or why the store cannot be read

 @example
 ```ts
 const found = await storeOfTheCheckout({ checkoutFolder: '/repo', environment: process.env, home: '/home/a', },);
 ```
 */
export async function storeOfTheCheckout({
  checkoutFolder,
  environment,
  home,
}: {
  readonly checkoutFolder: string;
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
},): Promise<StoreOfTheCheckout> {
  /**
   The store path the environment names, which wins over discovery, as the reader's own rules say.
   */
  const named = environment[ENV_PATH_VARIABLE_NAME];
  /**
   Whether the environment named a store of its own.
   */
  const explicitlyNamed = ((typeof named) === 'string') && (named !== '');
  /**
   Where discovery looks, which is the checkout this run works in rather than the driver's own folder.
   */
  const discovered = await discoveredStorePath({
    checkoutFolder,
    home,
    ...(explicitlyNamed ? { path: named, } : {}),
    ...(explicitlyNamed ? { namedPath: named, } : {}),
  },);
  if ('cause' in discovered) {
    return { cause: discovered.cause, };
  }
  if ('absent' in discovered) {
    return { absent: true, };
  }
  /**
   The store discovery found.
   */
  const {storePath} = discovered;
  /**
   The store's ciphertext, or why it could not be read.
   */
  const ciphertext = await textOfTheStore({ storePath, },);
  if ('cause' in ciphertext) {
    return { cause: ciphertext.cause, };
  }
  /**
   The store parsed no further than its names, which is all this read wants of it.
   */
  const parsed = parseStore({ ciphertext: ciphertext.text, },);
  if ('cause' in parsed) {
    return { cause: parsed.cause, };
  }
  if (((typeof parsed.parsed) !== 'object') || (parsed.parsed === null)
    || (Array.isArray(parsed.parsed,))) {
    return { cause: `${STORE_FILE_NAME} is not the object a sops store is`, };
  }
  return {
    storePath,
    names: Object.keys(parsed.parsed,)
      .filter(function isNotMetadata(name,) {
        return name !== SOPS_METADATA_KEY;
      },),
  };
}

/**
 Asks this package's discovery where the store is, keeping a failure rather than letting it become "no store".

 @param checkoutFolder - the checkout whose store is looked for

 @param home - home folder bounding discovery

 @param path - the store path the environment named, when it named one

 @returns the store's path, that discovery found none, or why discovery failed
 */
async function askDiscovery({
  checkoutFolder,
  home,
  path,
}: {
  readonly checkoutFolder: string;
  readonly home: string;
  readonly path?: string;
}): Promise<
  | { readonly storePath: string }
    | { readonly absent: true }
    | { readonly cause: string }
  > {
  try {
    /**
     What discovery answered.
     */
    const discovered = await resolveStorePath({
      cwd: checkoutFolder,
      home,
      ...(path === undefined ? {} : { path, }),
    },);
    return (discovered === NO_STORE_FOUND) ? { absent: true, } : { storePath: discovered, };
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    return { cause: plainCauseOf(error,), };
  }
}

/**
 Finds the store a checkout declares, telling "the checkout has none" from "a store is there and cannot be read".

 The discovery this package uses answers one symbol for both a checkout with no store and a store it could not stat, so the checkout's
 own store file is asked about here, through the one place that decides absent from could-not.

 @param checkoutFolder - the checkout whose store is looked for

 @param home - home folder bounding discovery

 @param path - the store path the environment named, when it named one

 @param namedPath - that same path, for the message a failure says

 @returns the store's path, that the checkout has none, or why a store that is there cannot be read
 */
async function discoveredStorePath({
  checkoutFolder,
  home,
  path: namedPathToRead,
  namedPath,
}: {
  readonly checkoutFolder: string;
  readonly home: string;
  readonly path?: string;
  readonly namedPath?: string;
}): Promise<
  | { readonly storePath: string }
    | { readonly absent: true }
    | { readonly cause: string }
  > {
  /**
   What discovery answered, including the failure it turns into "no store".
   */
  const discovery = await askDiscovery({
    checkoutFolder,
    home,
    ...(namedPathToRead === undefined ? {} : { path: namedPathToRead, }),
  },);
  if ('cause' in discovery) {
    if (namedPathToRead === undefined) {
      return { cause: discovery.cause, };
    }
    // An explicit path that cannot be used is a store somebody named and this code cannot read, unless the name is simply not there.
    /**
     Whether the named path can be opened at all.
     */
    const opened = await openAnOrdinaryFile({ path: namedPathToRead, },);
    if ('handle' in opened) {
      await opened.handle
        .close();
      return { storePath: namedPathToRead, };
    }
    return ('absent' in opened)
      ? { absent: true, }
      : { cause: discovery.cause, };
  }
  if ('storePath' in discovery) {
    return { storePath: discovery.storePath, };
  }
  // Discovery found nothing. The checkout's own store file is what decides whether that is "none" or "one that cannot be read": a
  // symlink whose target lies behind a folder that denies the way is a store this code must not treat as absent, and a store the
  // discovery missed is still a store.
  /**
   The checkout's own store file.
   */
  const ownStore = join(
    checkoutFolder,
    STORE_FILE_NAME,
  );
  /**
   Whether that file can be opened, which is the question "is a store there" really asks.
   */
  const opened = await openAnOrdinaryFile({ path: ownStore, },);
  if ('handle' in opened) {
    await opened.handle
      .close();
    return { storePath: ownStore, };
  }
  if ('absent' in opened) {
    return { absent: true, };
  }
  return {
    cause: (namedPath === undefined)
      ? opened.cause
      : `${opened.cause}, so the store ${namedPath} cannot be read`,
  };
}

//endregion Where the store is and what it declares

//region Reading its values

/**
 The values a checkout's store declares.
 */
export type ValuesInTheCheckoutStore =
  | {
    readonly values: readonly SecretValue[];
    // The names the store declares, whatever the environment happens to supply, which is the set every place a value for the name
    // can come from is asked with.
    readonly names: readonly string[];
    readonly storePath: string
  }
    | { readonly absent: true };

/**
 Reads the values of a checkout's secret environment.

 @param checkoutFolder - the checkout whose store is read

 @param environment - the environment naming an identity

 @param home - the home folder the default identity file is in

 @returns the store's values, or that the checkout has no store

 @throws SecretEnvironmentUnreadableError when the store is there and one of the steps it needs failed, because a run would
 otherwise start with the values of the repository's secret environment unmasked

 @example
 ```ts
 const read = await valuesInTheCheckoutStore({ checkoutFolder: '/repo', environment: process.env, home: '/home/a', },);
 ```
 */
export async function valuesInTheCheckoutStore({
  checkoutFolder,
  environment,
  home,
  readTheStoresValues,
  waitForRetry = waitForTheStoreToAnswerAgain,
}: {
  readonly checkoutFolder: string;
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;

  /**
   How the store's values are read, which a test replaces to stage a reader that times out once without waiting out
   `SOPS_TIMEOUT_MS`.
   */
  readonly readTheStoresValues?: () => Promise<StoreValuesRead>;

  /**
   How long to wait before a retry, which a test replaces to record the pause without waiting it out.
   */
  readonly waitForRetry?: (milliseconds: number) => Promise<void>;
},): Promise<ValuesInTheCheckoutStore> {
  /**
   What the store's ciphertext names, and where it is.
   */
  const found = await storeOfTheCheckout({
    checkoutFolder,
    environment,
    home,
  },);
  if ('absent' in found) {
    return { absent: true, };
  }
  if ('cause' in found) {
    throw new SecretEnvironmentUnreadableError({
      source: `the ${STORE_FILE_NAME} of ${checkoutFolder}`,
      cause: found.cause,
    },);
  }
  /**
   The store's path and the names it declares, which the reader is asked for.
   */
  const { storePath, names, } = found;
  /**
   The logger of this module's own lines, tagged with the name of the function that writes them.
   */
  const l = tagged({
    l: driverLogger,
    tag: valuesInTheCheckoutStore.name,
  },);
  /**
   The store's values, read by the reader that owns the store rather than by a second copy of its rules.
   */
  const readOnce = readTheStoresValues ?? readTheStoresValuesOnce;
  /**
   Reads the store's values once through the reader that owns the store.

   @returns the values, or why they could not be read
   */
  function readTheStoresValuesOnce(): Promise<StoreValuesRead> {
    return valuesOfTheStore({
      environment,
      home,
      storePath,
      names,
      checkoutFolder,
    },);
  }
  /**
   The store's values, or why the last attempt could not read them.
   */
  let read = await readOnce();
  /* oxlint-disable eslint/no-await-in-loop -- one read answers before the retry of a timed-out one can begin; see
     doc/lint/sequential-awaits.md */
  for (
    let attempt = 1;
    ('cause' in read) && isATimeoutOfTheStore({ failure: read.failure, }) && (attempt < STORE_READ_ATTEMPTS);
    attempt += 1
  ) {
    l.error(
      `the ${STORE_FILE_NAME} of ${checkoutFolder} could not be read at attempt ${String(attempt,)} of ${String(
        STORE_READ_ATTEMPTS,
      )}: ${read.cause}. No Pi starts unless this store is read, so it is tried again in ${String(
        START_PAUSE_MILLISECONDS,
      )} ms`,
    );
    // The line is on standard error before the wait begins, so a reader of the unit journal meets it as it happens.
    await l.flush();
    await waitForRetry(START_PAUSE_MILLISECONDS,);
    read = await readOnce();
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if ('cause' in read) {
    throw new SecretEnvironmentUnreadableError({
      source: `the ${STORE_FILE_NAME} of ${checkoutFolder}`,
      cause: read.cause,
    },);
  }
  return {
    storePath,
    names,
    values: read.values,
  };
}

/**
 Waits before one more read of a store that timed out.

 @param milliseconds - how long the pause is
 */
async function waitForTheStoreToAnswerAgain(milliseconds: number,): Promise<void> {
  await wait(milliseconds,);
}

/**
 The outcome of one read of a store's values, with the failure kept for telling a timeout from a refusal.
 */
type StoreValuesRead =
  | { readonly values: readonly SecretValue[] }
  | {
    readonly cause: string;
    readonly failure: unknown
  };

/**
 Says whether a store read failed because sops timed out, which is a failure a moment later may answer.

 The reader's error is bundled into this package's build, so an error built through the dependency's source entry is a copy of
 the same class: its name and kind are what the reader builds and what this check reads across that boundary.

 @param failure - the failure the reader threw

 @returns whether it was a sops timeout
 */
function isATimeoutOfTheStore({ failure, }: { readonly failure: unknown },): boolean {
  return Error.isError(failure,)
    && (failure.name === 'EnvLocalJsonDecryptError')
    && ('kind' in failure)
    && (failure.kind === 'timeout');
}

/**
 The environment a store is read with: the caller's own, less the names the store declares and the environment already supplies.

 The reader this code asks keeps the environment's precedence: a name the environment holds is never returned from the store, so the
 store's own value for that name is reachable only by asking with the name absent. Every other variable is passed as it stands, so the
 identity and the sops executable are still found. The pruning is kept to the names the store itself declares, which is what makes that
 ask answer for all of them at once.

 @param environment - the driver's own environment

 @param names - the names the store declares

 @returns the environment to read the store with
 */
function environmentForTheStore({
  environment,
  names,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly names: readonly string[];
},): EnvironmentOfThisMachine {
  /**
   The declared names the environment supplies, which the reader would answer the store's value for only if they were absent.
   */
  const shadowed = names.filter(function isHeld(name,) {
    // The reader this code asks keeps the environment's precedence for any value that is not blank, so a short value shadows the
    // store's long one just as a long value does: pruning only the long ones left the long store value unreadable, and unarmed.
    return isNonBlank(environment[name],);
  },);
  if (shadowed.length === 0) {
    return environment;
  }
  /**
   The environment with those names taken out.
   */
  const pruned: Record<string, string> = {};
  for (const [name, value,] of Object.entries(environment,)) {
    if (((typeof value) === 'string') && (!shadowed.includes(name,))) {
      pruned[name] = value;
    }
  }
  return pruned;
}

/**
 Reads a store's values with the reader that owns it and names why it could not be read.

 @param environment - the environment naming an identity

 @param home - the home folder the default identity file is in

 @param storePath - the store

 @param names - what the store declares

 @param checkoutFolder - the checkout, which is where the reader reads from

 @returns the values, or why the store could not be read
 */
async function valuesOfTheStore({
  environment,
  home,
  storePath,
  names,
  checkoutFolder,
}: {
  readonly environment: EnvironmentOfThisMachine;
  readonly home: string;
  readonly storePath: string;
  readonly names: readonly string[];
  readonly checkoutFolder: string;
},): Promise<StoreValuesRead> {
  try {
    /**
     What the reader answered for the names the store declares.
     */
    const read = await readEnvLocalJson({
      keys: names,
      path: storePath,
      cwd: checkoutFolder,
      env: environmentForTheStore({
        environment,
        names,
      },),
      home,
    },);
    /**
     The values as a list, named as the store names them.
     */
    const values: SecretValue[] = [];
    for (const name of names) {
      /**
       The store's own value for that name, which the reader answers only when the environment does not shadow it.
       */
      const value = read.values[name];
      if ((value === undefined) || (!isMaskableValue(value,))) {
        continue;
      }
      values.push({
        name,
        value,
      },);
    }
    return { values, };
  }
  catch (error) {
    return {
      cause: plainCauseOf(error,),
      failure: error,
    };
  }
}

//endregion Reading its values
