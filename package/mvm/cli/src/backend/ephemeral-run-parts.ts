/**
 Small helpers of the backend-neutral ephemeral-run helper: clone keeping its
 source's size, generated ephemeral names and signal-listener detachment.

 @module
 */

import { randomBytes, } from 'node:crypto';

import type { CreatedMachine, } from './types.ts';
import type { EphemeralOps, } from './ephemeral-run.ts';

/**
 Number of random bytes used to generate the ephemeral VM name suffix.
 */
const NAME_RANDOM_BYTES = 4;

//region Helpers

/**
 Clones the source machine and answers with no size line, because a clone keeps
 its source's own size and made no size choice of its own.

 @param name - name the clone is given

 @param ops - backend operations the clone runs through

 @param source - machine to clone

 @returns the size line of a clone, which is empty

 @example
 ```ts
 const created = await cloneKeepingSourceSize({ name: 'ephemeral-1', ops, source: 'base-01' });
 ```
 */
export async function cloneKeepingSourceSize({
  name,
  ops,
  source,
}: {
  readonly name: string;
  readonly ops: Pick<EphemeralOps, 'clone'>;
  readonly source: string;
},): Promise<CreatedMachine> {
  await ops.clone({
    destination: name,
    forOneCommand: true,
    source,
  },);
  return { sizeLine: '', };
}

/**
 Generates a unique ephemeral VM name using a random hex suffix.

 @returns name in the format `ephemeral-<hex>`

 @example
 ```ts
 generateEphemeralName(); // => "ephemeral-a1b2c3d4"
 ```
 */
export function generateEphemeralName(): string {
  /**
   Hex-encoded random suffix; keeps collision probability negligible across concurrent ephemeral VMs.
   */
  const suffix = randomBytes(NAME_RANDOM_BYTES,)
    .toString('hex',);
  return `ephemeral-${suffix}`;
}

/**
 Removes the listeners an ephemeral run registered for the two signals an
 interruption arrives as.

 It stands at module level because it closes over nothing: the listener it
 removes is the caller's.

 @param listener - handler one run registered for both signals

 @example
 ```ts
 detachSignals(listener);
 ```
 */
export function detachSignals(listener: (signal: NodeJS.Signals,) => void,): void {
  process.removeListener(
    'SIGINT',
    listener,
  );
  process.removeListener(
    'SIGTERM',
    listener,
  );
}

//endregion Helpers
