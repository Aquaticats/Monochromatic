/**
 The three backends that make machines on a host computer: `windows-sandbox`,
 `hyper-v` and `utm`.

 Each reads `~/.config/mvm/hosts.jsonc`, asks its hosts for `list` and
 `leftovers`, and refuses every operation that would make or change a machine
 until the backends for those machines are built.

 @module
 */

import type {
  Backend,
  CreatedMachine,
  DestroyTarget,
  Leftover,
  RunOutcome,
  SizesAnswer,
  SizesRequest,
} from '../types.ts';
import type { VmInfo, } from '../../list.ts';
import type { ExecResult, } from '../../exec.ts';
import {
  hostsForBackend,
  type HostBackendKind,
} from './config.ts';
import {
  leftoversOnHosts,
  listOnHosts,
} from './host-list.ts';
import type {
  HostAskMachineStates,
  HostEndMachine,
} from './host-machine.ts';

//region Refusals

/**
 Refuses an operation these backends do not build yet, naming the backend.

 @param backend - host backend asked

 @param what - operation asked

 @param host - host alias the call named, when any

 @throws Error always
 
 @example
 ```ts
 refuseHostBackendOperation({ backend: 'utm', what: 'make a machine' });
 ```
 */
export function refuseHostBackendOperation({
  backend,
  what,
  host,
}: {
  readonly backend: HostBackendKind;
  readonly what: string;
  readonly host?: string;
},): never {
  throw new Error(`the ${backend} backend does not ${what} yet${host === undefined ? '' : ` on host ${host}`}: hosts, their kept connection, notes, holds, list and leftovers stand ready first`,);
}

//endregion Refusals

//region Backend assembly

/**
 Operations one host backend gives the shared host code.
 */
export type HostBackendOperations = {
  /**
   One question per host for the state of every machine its notes name.
   */
  readonly machineStates?: HostAskMachineStates;
  /**
   Ends a machine one ready note names whose identifier the host no longer
   lists, so the listing can remove its note once nothing remains.
   */
  readonly endMachine?: HostEndMachine;
};

/**
 Builds the backend for one host backend kind.

 @param backend - which host backend

 @param operations - backend functions the shared host code asks

 @returns the backend

 @example
 ```ts
 const hyperV = hostBackend('hyper-v', { machineStates });
 ```
 */
export function hostBackend({
  backend,
  operations = {},
}: {
  readonly backend: HostBackendKind;
  readonly operations?: HostBackendOperations;
},): Backend {
  return {
    clone: async function clone(_args,): Promise<void> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'clone a machine',
      },);
    },
    create: async function create(args,): Promise<CreatedMachine> {
      await hostsForBackend({
        backend,
        ...(args.host === undefined ? {} : { host: args.host, }),
      },);
      refuseHostBackendOperation({
        backend,
        what: 'make a machine',
        ...(args.host === undefined ? {} : { host: args.host, }),
      },);
    },
    destroy: async function destroy(_args: DestroyTarget,): Promise<void> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'end a machine',
      },);
    },
    destroyAll: async function destroyAll(): Promise<void> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'end machines',
      },);
    },
    exec: async function exec(_args,): Promise<ExecResult> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'run a command in a machine',
      },);
    },
    leftovers: async function leftovers(args,): Promise<readonly Leftover[]> {
      return await leftoversOnHosts({
        backend,
        ...(args?.host === undefined ? {} : { host: args.host, }),
      },);
    },
    list: async function list(args,): Promise<readonly VmInfo[]> {
      return await listOnHosts({
        backend,
        ...(operations.machineStates === undefined ? {} : { askStates: operations.machineStates, }),
        ...(operations.endMachine === undefined ? {} : { endMachine: operations.endMachine, }),
        ...(args?.host === undefined ? {} : { host: args.host, }),
      },);
    },
    pullFile: async function pullFile(_args,): Promise<Buffer> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'copy a file out of a machine',
      },);
    },
    pushFile: async function pushFile(_args,): Promise<string> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'copy a file into a machine',
      },);
    },
    run: async function run(_args,): Promise<RunOutcome> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'run a command in a fresh machine',
      },);
    },
    shell: async function shell(_args,): Promise<void> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'open a shell in a machine',
      },);
    },
    sizes: async function sizes(_args: SizesRequest,): Promise<SizesAnswer> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'print machine sizes',
      },);
    },
    update: async function update(): Promise<void> {
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'update images',
      },);
    },
  };
}

//endregion Backend assembly
