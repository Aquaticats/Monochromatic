/**
 Types of the host places `auto` asks.

 @module
 */

import type {
  HostProviderName,
  ProviderRecord,
} from '../provider-records.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import type {
  Backend,
  CreatedMachine,
} from '../types.ts';

//region Types

/**
 Why a host may take one job: what only a host offers, or overflow.
 */
export type HostPlaceReason = 'macOS' | 'Arm' | 'a Windows screen' | 'overflow';

/**
 One host place `auto` may ask.
 */
export type HostPlace = {
  readonly alias: string;
  readonly backend: HostProviderName;
};

/**
 What trying the host places came to.
 */
export type HostPlacesAnswer =
  | {
    readonly kind: 'made';
    readonly made: CreatedMachine;
    readonly record: ProviderRecord;
  }
    | {
      readonly kind: 'refused';
      readonly refusals: readonly string[];
    };

/**
 The host places seam: the default reads the hosts file and the real host
 backends, tests inject a stand-in.
 */
export type HostPlaces = {
  /**
   Reads the host places the hosts file names, or none when no file stands or
   it cannot be read, never throwing.
   */
  readonly places: () => Promise<readonly HostPlace[]>;
  /**
   Memory programs could have on one host.
   */
  readonly availableMemory: (
    place: HostPlace,
    signal?: AbortSignal,
  ) => Promise<number>;
  /**
   Notes standing on one host whose machine has this name.

   @param place - host place to ask

   @param name - machine name without mvm's prefix

   @param signal - abort signal ending the host call when its bound passes

   @returns notes naming that machine
   */
  readonly notesNamed: (
    place: HostPlace,
    name: string,
    signal?: AbortSignal,
  ) => Promise<readonly HostNote[]>;
  /**
   Makes one machine on one host.
   */
  readonly create: (
    place: HostPlace,
    args: Parameters<Backend['create']>[0],
  ) => Promise<CreatedMachine>;
  /**
   Milliseconds a host may take to answer the question before a create, or
   the default when absent. Tests hand in a short bound.
   */
  readonly questionBoundMs?: number;
};

//endregion Types
