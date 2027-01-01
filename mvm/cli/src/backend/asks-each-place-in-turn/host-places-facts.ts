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
  readonly work: (signal: AbortSignal,) => Promise<T>;
},): Promise<T | TMarker> {
  /**
   Cancels the timer when the work answers first.
   */
  const timerController = new AbortController();
  /**
   Aborts the work when the timer runs out, so its program ends too.
   */
  const workController = new AbortController();
  /**
   Whether the work already answered.
   */
  const settled = { work: false, };
  /**
   Aborts the timer at scope exit.
   */
  using _abort = {
    [Symbol.dispose](): void {
      timerController.abort();
    },
  };
  /**
   The work, recording that its answer arrived first.
   */
  const answer = (async function answeredWork(): Promise<T> {
    /**
     What the work answered.
     */
    const result = await work(workController.signal,);
    settled.work = true;
    return result;
  })();
  /**
   The marker when the bound runs out, aborting the work first.
   */
  const timedOut = (async function waitOut(): Promise<TMarker> {
    try {
      /**
       Marker answered when the timer passes.
       */
      const value = await delay(
        ms,
        marker,
        { signal: timerController.signal, },
      );
      if (!settled.work)
        workController.abort();
      return value;
    }
    catch (error: unknown) {
      // An aborted timer means the work answered first; the race already took its answer.
      if (!Error.isError(error,))
        throw error;
      return marker;
    }
  })();
  return await Promise.race([
    answer,
    timedOut,
  ],);
}

//endregion Bounded question

export type {
  HostPlace,
  HostPlaceReason,
  HostPlaces,
  HostPlacesAnswer,
} from './host-places-types.ts';
