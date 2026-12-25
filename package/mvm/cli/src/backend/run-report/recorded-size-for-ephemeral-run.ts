/**
 Choosing the size of a rented ephemeral `run` from the job's records: deciding
 whether this run rents a virtual machine, naming the job defensively, and
 printing the one plain line.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  machineKindForNeeds,
  type VirtualMachineNeed,
} from '../machine-kind.ts';
import type { BackendKind, } from '../types.ts';
import {
  jobOfRun,
  type RunJob,
} from './job.ts';
import { chooseSizeForJobFromRunRecords, } from './recorded-size-choice.ts';
import type { ProviderSize, } from './run-size-choice-types.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 One size chosen from records for an ephemeral run.
 */
export type RecordedEphemeralSize = {
  /**
   Virtual CPUs to ask the provider for.
   */
  readonly vcpus: number;
  /**
   Memory to ask the provider for, in gibibytes.
   */
  readonly memoryGiB: number;
};

//endregion Shapes

//region Choice

/**
 Names the job of one ephemeral run, treating a failure as an absent job so the
 size choice falls back to defaults.

 @param words - command words the run carries

 @returns the job identity when named, absent otherwise
 */
async function jobForSizeChoice({
  words,
}: {
  readonly words: readonly string[];
},): Promise<{ readonly job?: RunJob }> {
  try {
    return {
      job: await jobOfRun({
        cwd: process.cwd(),
        words,
      },),
    };
  }
  catch (error: unknown) {
    tagged({
      tag: jobForSizeChoice.name,
      l,
    },)
      .debug(`could not name the job for a size choice: ${caughtValueText(error,)}`,);
    return {};
  }
}

/**
 Chooses the size a rented ephemeral run asks for from its job's records and
 writes the choice's one line on standard error.

 Containers and local machines keep their defaults, and an auto run that names
 no virtual-machine need runs in a container, so neither reaches the records.

 @param kind - backend kind running the ephemeral run

 @param needs - virtual-machine needs the job declared

 @param providerSizesOf - reads the provider's offered sizes, absent when it has no fixed list

 @param words - command words the run carries

 @returns the chosen size when the run rents a virtual machine, absent otherwise

 @example
 ```ts
 const { size } = await recordedSizeForEphemeralRun({ kind: 'beam', words: ['true'] });
 ```
 */
export async function recordedSizeForEphemeralRun({
  kind,
  needs,
  providerSizesOf,
  words,
}: {
  readonly kind: BackendKind;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly providerSizesOf?: () => Promise<readonly ProviderSize[]>;
  readonly words: readonly string[];
},): Promise<{ readonly size?: RecordedEphemeralSize }> {
  /**
   Whether this kind rents a virtual machine whose size may come from records.
   */
  const rented = (kind === 'beam')
    || (kind === 'gcloud')
    || (kind === 'hetzner')
    || (kind === 'ovh')
    || (kind === 'aws')
    || ((kind === 'auto')
      && (machineKindForNeeds(needs ?? [],) === 'virtual-machine'));
  if (!rented)
    return {};
  /**
   Job identity the records are keyed by, absent when naming it failed.
   */
  const { job, } = await jobForSizeChoice({ words, },);
  /**
   Chosen size and its line.
   */
  const choice = await chooseSizeForJobFromRunRecords({
    ...((job === undefined) ? {} : { job, }),
    ...((providerSizesOf === undefined) ? {} : { providerSizesOf, }),
  },);
  process.stderr
    .write(`${choice.line}\n`,);
  return {
    size: {
      memoryGiB: choice.memoryGiB,
      vcpus: choice.vcpus,
    },
  };
}

//endregion Choice
