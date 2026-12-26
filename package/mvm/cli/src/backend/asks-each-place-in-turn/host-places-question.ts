/**
 One host's bounded question of `auto`: whether it already holds the name and
 has memory for the machine.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  describeGiB,
} from '../hosts/host-memory.ts';
import type { VirtualCreateRequest, } from './create-attempt.ts';
import { boundedQuestion, } from './host-places-facts.ts';
import type {
  HostPlace,
  HostPlaces,
} from './host-places-types.ts';

//region Constants

/**
 Bytes in one gibibyte.
 */
const BYTES_PER_GIB = 1_073_741_824;

//endregion Constants

//region One host's question

/**
 Answer of one host's bounded question whether it has room and lacks the name.

 Either the host takes the job, or it is passed over with the line saying why.
 */
export type HostQuestionAnswer =
  | {
    readonly kind: 'room';
  }
    | {
      readonly kind: 'passed';
      readonly line: string;
    };

/**
 Asks one host, within the bound and with its abort signal, whether it lacks
 the name and has memory; a timeout or a failed question passes the host over
 with its line.

 @param args - create request

 @param place - host place to ask

 @param questionBoundMs - milliseconds the question may take

 @param seam - host places seam

 @returns whether the host has room, or the line saying why it was passed over

 @example
 ```ts
 await questionForHost({ args, place, questionBoundMs: AUTO_HOST_BOUND_MS, seam });
 ```
 */
export async function questionForHost({
  args,
  place,
  questionBoundMs,
  seam,
}: {
  readonly args: VirtualCreateRequest;
  readonly place: HostPlace;
  readonly questionBoundMs: number;
  readonly seam: HostPlaces;
},): Promise<HostQuestionAnswer> {
  /**
   Size requested in gibibytes.
   */
  const memoryGiB = args.memoryGiB ?? 2;
  try {
    /**
     Answer of the bounded question, or its timeout marker.
     */
    const question = await boundedQuestion({
      marker: 'timed-out' as const,
      ms: questionBoundMs,
      work: async function askRoom(signal,): Promise<HostQuestionAnswer> {
        /**
         Notes standing on the host under this machine name.
         */
        const notes = await seam.notesNamed(
          place,
          args.name,
          signal,
        );
        if (notes.length > 0) {
          return {
            kind: 'passed',
            line: `host ${place.alias} was passed over for ${args.name}: it already lists ${VM_PREFIX}${args.name}`,
          };
        }
        /**
         Memory programs could have on the host.
         */
        const availableBytes = await seam.availableMemory(
          place,
          signal,
        );
        /**
         Bytes this machine would take.
         */
        const requestedBytes = memoryGiB * BYTES_PER_GIB;
        if (requestedBytes > (availableBytes / 2)) {
          return {
            kind: 'passed',
            line: `host ${place.alias} was passed over for ${args.name}: it has ${describeGiB(availableBytes,)} of memory programs could have, and a machine asking for ${describeGiB(requestedBytes,)} would take more than half of it`,
          };
        }
        return { kind: 'room', };
      },
    },);
    if (question === 'timed-out') {
      return {
        kind: 'passed',
        line: `host ${place.alias} did not answer within ${String(questionBoundMs,)} ms, so it was passed over for ${args.name}`,
      };
    }
    return question;
  }
  catch (error: unknown) {
    return {
      kind: 'passed',
      line: `host ${place.alias} was passed over for ${args.name}: it could not be asked: ${caughtValueText(error,)}`,
    };
  }
}

//endregion One host's question
