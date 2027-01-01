/**
 The failure and value rules of a secret value's source: how one is named without holding a value, whether a missing path is no
 source at all, and which values a run keeps.

 `secret-values-in-the-files-of-this-machine.ts` re-exports these at the path callers knew.

 @module
 */

import {
  carriesCredentialName,
  VARIABLES_KEPT_DESPITE_CREDENTIAL_NAME,
} from './environment-without-credentials.ts';
import { errorCodeOf, } from './error-code-of.ts';
import type { SecretValue, } from './secret-value-masking.ts';

/**
 The name every error of the environment store reader starts with. Those are built for a reader and never hold a value, so their
 message is what a run's own message says when one of them stops the run.
 */
const SAFE_SECRET_SOURCE_ERROR_NAME_PREFIX = 'EnvLocalJson';


//region Failures

/**
 Why a source failed, in words that never hold a value.

 The environment store reader's own errors are built for a reader and hold none, so their message is used as it stands. Any other
 error may hold a fragment of the file it was reading, so only its name is used.

 @param error - what the read threw

 @returns the cause, for a message or a feed line

 @example
 ```ts
 const cause = plainCauseOf(new SyntaxError('...'),);
 ```
 */
export function plainCauseOf(error: unknown,): string {
  if (!Error.isError(error,)) {
    return 'the read failed with something that is not an error';
  }
  return error.name
    .startsWith(SAFE_SECRET_SOURCE_ERROR_NAME_PREFIX,)
    ? error.message
    : `the read failed with ${error.name}`;
}

/**
 Says whether a failure is a path that is not there, which is not a source that could not be read.

 @param error - what the read threw

 @returns whether the operating system was asked for a path it does not have

 @example
 ```ts
 const missing = isMissingPathFailure({ error, },);
 ```
 */
export function isMissingPathFailure({ error, }: { readonly error: unknown },): boolean {
  return errorCodeOf(error,) === 'ENOENT';
}

//endregion Failures

//region Value rules

/**
 Says whether a variable's name is one the credential rule keeps on purpose, so the rule that takes a name from Pi's environment
 does not make this code mask a value that was judged worth keeping. The allow list holds no name today.

 @param name - the variable's name

 @returns whether the allow list holds it

 @example
 ```ts
 const kept = isKeptDespiteItsName('SSH_AUTH_SOCK',);
 ```
 */
export function isKeptDespiteItsName(name: string,): boolean {
  return VARIABLES_KEPT_DESPITE_CREDENTIAL_NAME.some(function isThisOne(kept,) {
    return kept.name === name;
  },);
}

/**
 Keeps the first of two values that are the same, so a marker names the source that is most use to an agent reading it.

 @param values - every value read, in source order

 @returns the values, each once

 @example
 ```ts
 const once = withoutRepeatedValues([{ name: 'A', value: 'x', }, { name: 'B', value: 'x', },],);
 ```
 */
export function withoutRepeatedValues(values: readonly SecretValue[],): readonly SecretValue[] {
  /**
   The values already kept.
   */
  const kept = new Set<string>();
  return values.filter(function isNew(value,) {
    if (kept.has(value.value,)) {
      return false;
    }
    kept.add(value.value,);
    return true;
  },);
}

//endregion Value rules
