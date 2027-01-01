/**
 Whether one local create failure is a lack of local capacity, which moves the
 work to another provider, rather than a request reason, which does not.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { ExecutableNotFoundError, } from '../spawn-errors.ts';

//region Local failures

/**
 Whether one local create failure is a lack of local capacity, which moves the
 create to the next provider, rather than a request reason, which does not.

 @param error - what libvirt create threw

 @returns whether the failure names a local allocation problem

 @example
 ```ts
 isLocalCapacityFailure(new Error('/dev/kvm is not usable')); // true
 ```
 */
export function isLocalCapacityFailure(error: unknown,): boolean {
  if (error instanceof ExecutableNotFoundError)
    return true;
  /**
   Lower-cased message and cause.
   */
  const message = `${
    Error.isError(error,) ? caughtValueText(error,) : caughtValueText(error,)
  } ${
    (Error.isError(error,) && ('cause' in error)
      && (error.cause !== undefined))
      ? caughtValueText(error.cause,)
      : ''
  }`.toLowerCase();
  /**
   Allocation failures that mean this machine cannot take the work now.
   */
  const capacityWords = [
    '/dev/kvm',
    'kvm',
    'session daemon',
    'failed to connect to the hypervisor',
    'could not connect to libvirt',
    'no space left',
    'enospc',
    'disk full',
    'full disk',
    'cannot allocate memory',
    'enomem',
    'out of memory',
    'memory allocation',
  ];
  for (const word of capacityWords) {
    if (message.includes(word,))
      return true;
  }
  return false;
}

//endregion Local failures
