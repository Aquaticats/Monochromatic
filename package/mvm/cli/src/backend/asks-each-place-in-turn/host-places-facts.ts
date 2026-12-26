/**
 Names, labels, bounds and the shared bounded question of the host places
 `auto` asks.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

import type { HostBackendKind, } from '../hosts/config.ts';

//region Constants

/**
 Milliseconds a host may take to answer whether it is there and has room,
 before `auto` passes it over. A create is not bounded by this: making a
 machine takes longer than this bound.
 */
export const AUTO_HOST_BOUND_MS = 5_000;

//endregion Constants

//region Names

/**
 Human label of one host place, carrying its SSH alias and backend word.

 @param alias - SSH alias of the host

 @param backend - host backend kind

 @returns the label

 @example
 ```ts
 machineNameOfHost({ alias: 'x13-win', backend: 'hyper-v' });
 // 'host x13-win (hyper-v)'
 ```
 */
export function machineNameOfHost({
  alias,
  backend,
}: {
  readonly alias: string;
  readonly backend: HostBackendKind;
},): string {
  return `host ${alias} (${backend})`;
}

//endregion Names

//region Bounded question

/**
 Answers the marker when the work takes longer than its bound.

 @param ms - bound in milliseconds

 @param marker - value answered on timeout

 @param work - promise to wait for

 @returns the work's value or the marker

 @example
 ```ts
 await boundedQuestion({ marker: 0, ms: 10, work: async () => 1 });
 ```
 */
export async function boundedQuestion<T, TMarker>({
  marker,
  ms,
  work,
}: {
  readonly ms: number;
  readonly marker: TMarker;
  readonly work: () => Promise<T>;
},): Promise<T | TMarker> {
  /**
   Cancels the timer when the work answers first.
   */
  const controller = new AbortController();
  /**
   Aborts the timer at scope exit.
   */
  using _abort = {
    [Symbol.dispose](): void {
      controller.abort();
    },
  };
  return await Promise.race([
    work(),
    (async function waitOut(): Promise<TMarker> {
      try {
        return await delay(
          ms,
          marker,
          { signal: controller.signal, },
        );
      }
      catch (error: unknown) {
        // An aborted timer means the work answered first; the race already took its answer.
        if (!Error.isError(error,))
          throw error;
        return marker;
      }
    })(),
  ],);
}

//endregion Bounded question

export type {
  HostPlace,
  HostPlaceReason,
  HostPlaces,
  HostPlacesAnswer,
} from './host-places-types.ts';
