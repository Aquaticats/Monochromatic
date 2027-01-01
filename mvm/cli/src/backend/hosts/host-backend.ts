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
   Makes one machine on a host, when this backend implements creating.
   */
  readonly create?: Backend['create'];
  /**
   Ends one machine by its word, when this backend implements destroy.
   */
  readonly destroy?: Backend['destroy'];
  /**
   Ends every machine this backend made, when it implements destroy all.
   */
  readonly destroyAll?: Backend['destroyAll'];
  /**
   Runs a command in a named machine, when this backend implements exec.
   */
  readonly exec?: Backend['exec'];
  /**
   One question per host for the state of every machine its notes name.
   */
  readonly machineStates?: HostAskMachineStates;
  /**
   Ends a machine one ready note names whose identifier the host no longer
   lists, so the listing can remove its note once nothing remains.
   */
  readonly endMachine?: HostEndMachine;
  /**
   Copies a file out of a named machine, when this backend implements pull.
   */
  readonly pullFile?: Backend['pullFile'];
  /**
   Copies a file into a named machine, when this backend implements push.
   */
  readonly pushFile?: Backend['pushFile'];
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
      if (operations.create !== undefined)
        return await operations.create(args,);
      await hostsForBackend({
        backend,
        ...(args.host === undefined ? {} : { host: args.host, }),
      },);
      return refuseHostBackendOperation({
        backend,
        what: 'make a machine',
        ...(args.host === undefined ? {} : { host: args.host, }),
      },);
    },
    destroy: async function destroy(args: DestroyTarget,): Promise<void> {
      if (operations.destroy !== undefined) {
        await operations.destroy(args,);
        return;
      }
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'end a machine',
      },);
    },
    destroyAll: async function destroyAll(): Promise<void> {
      if (operations.destroyAll !== undefined) {
        await operations.destroyAll();
        return;
      }
      await hostsForBackend({ backend, },);
      refuseHostBackendOperation({
        backend,
        what: 'end machines',
      },);
    },
    exec: async function exec(args,): Promise<ExecResult> {
      if (operations.exec !== undefined)
        return await operations.exec(args,);
      await hostsForBackend({ backend, },);
      return refuseHostBackendOperation({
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
        ...(args?.signal === undefined ? {} : { signal: args.signal, }),
      },);
    },
    pullFile: async function pullFile(args,): Promise<Buffer> {
      if (operations.pullFile !== undefined)
        return await operations.pullFile(args,);
      await hostsForBackend({ backend, },);
      return refuseHostBackendOperation({
        backend,
        what: 'copy a file out of a machine',
      },);
    },
    pushFile: async function pushFile(args,): Promise<string> {
      if (operations.pushFile !== undefined)
        return await operations.pushFile(args,);
      await hostsForBackend({ backend, },);
      return refuseHostBackendOperation({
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
