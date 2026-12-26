/**
 Names, labels and bounds of the host places `auto` asks.

 @module
 */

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
