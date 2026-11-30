/**
 Backend-neutral ephemeral-run helper.
 
 Creates (or clones) a throwaway VM, runs a command in it, then destroys it,
 guaranteeing teardown on SIGINT/SIGTERM and scope exit. Parameterised over a
 backend's create/clone/destroy/exec so both the libvirt `run` and the
 Hetzner backend share one teardown-correct implementation.
 
 @module
 */

import { randomBytes, } from 'node:crypto';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type {
  CreatedMachine,
  RunOutcome,
  Backend
} from './types.ts';
import {
  describeSizeRequest,
  isEmptySizeRequest,
  NO_NUMBER,
  sizeRequest,
  type SizeRequest,
} from './size-request.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnAClone,
} from '../network-mode.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Number of random bytes used to generate the ephemeral VM name suffix.
 */
const NAME_RANDOM_BYTES = 4;

/**
 Subset of {@link Backend} operations an ephemeral run needs.
 Passing only these avoids a circular import between `run.ts` and the libvirt
 backend object that aggregates `run` itself.
 
 @example
 ```ts
 const ops: EphemeralOps = { clone, create, destroy, exec };
 ```
 */
export type EphemeralOps = Pick<
  Backend,
  'clone' | 'create' | 'destroy' | 'exec'
  >;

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
async function cloneKeepingSourceSize({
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
function generateEphemeralName(): string {
  /**
   Hex-encoded random suffix; keeps collision probability negligible across concurrent ephemeral VMs.
   */
  const suffix = randomBytes(NAME_RANDOM_BYTES,)
    .toString('hex',);
  return `ephemeral-${suffix}`;
}

/**
 Creates an ephemeral VM, executes a command inside it, and destroys the VM.
 When `from` is provided, the VM is cloned from that source; otherwise a fresh
 VM is created. Registers SIGINT/SIGTERM handlers and an `await using` guard so
 the VM is destroyed even on interruption or thrown errors.
 
 @param command - shell command to run inside the VM
 
 @param from - source VM to clone from (fresh VM when omitted)
 
 @param memoryGiB - least memory the fresh VM must have, in gibibytes; a clone
 keeps the source's size, so a floor beside `from` is refused
 
 @param network - whether the guest gets a network device: `user` for QEMU
 user-mode networking, or `none` for a guest with no network device at all; a
 clone's definition takes the user-mode interface every guest got before the
 switch, so `none` beside `from` is refused
 
 @param ops - backend create/clone/destroy/exec used to provision and run
 
 @param vcpus - fewest virtual CPUs the fresh VM must have; a clone keeps the
 source's size, so a floor beside `from` is refused
 
 @returns captured stdout, stderr, and exit code from the command
 
 @throws Error when a floor is asked beside a source machine to clone, which
 boots its source's size, when no network device is asked beside one, or when VM
 creation, command execution, or cleanup fails
 
 @example
 ```ts
 const result = await ephemeralRun({ command: 'uname -a', ops: libvirtOps });
 ```
 */
export async function ephemeralRun(
  {
    command,
    from,
    memoryGiB,
    network,
    ops,
    vcpus,
  }: {
    readonly command: string;
    readonly from?: string;
    readonly memoryGiB?: number;
    readonly network?: NetworkMode;
    readonly ops: EphemeralOps;
    readonly vcpus?: number;
  },
): Promise<RunOutcome> {
  /**
   The floors this call set, empty when it set none.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiB ?? NO_NUMBER,
    vcpus: vcpus ?? NO_NUMBER,
  },);
  if ((from !== undefined) && (!isEmptySizeRequest({ request, },))) {
    // A clone boots its source's own size, so a floor cannot be honoured by one.
    // Dropping it quietly would give the caller a machine smaller than it asked for,
    // which is the failure `mvm create --from` refuses; this path refuses it too.
    throw new Error(
      `a machine cloned from ${from} keeps ${from}'s own size, so ${describeSizeRequest({ request, },)} cannot be honoured with a clone: drop the source machine, or drop the size and clone as the source is`,
    );
  }
  // A clone's definition is built from its source's disk and image and takes the
  // user-mode network device every guest got before the switch existed, so the
  // switch is refused beside `from` rather than dropped, as the floors are.
  if (from !== undefined) {
    refuseNetworkNoneOnAClone({
      ...(network === undefined ? {} : { network, }),
      source: from,
    },);
  }
  /**
   Logger scoped to this run so VM lifecycle steps log under the right name.
   */
  const rl = tagged({
    tag: ephemeralRun.name,
    l,
  },);
  /**
   Ephemeral VM name; unique per invocation so concurrent runs do not collide.
   */
  const name = generateEphemeralName();

  rl.info(
    `ephemeral VM: ${name}${from !== undefined ? ` (cloned from ${from})` : ' (fresh)'}`,
  );

  /**
   Destroys the ephemeral VM, logging but not re-throwing errors.
   */
  async function cleanup(): Promise<void> {
    rl.info(`destroying ephemeral VM ${name}`,);
    try {
      await ops.destroy({ name, },);
    }
    catch (err: unknown) {
      rl.info(
        `cleanup failed for ${name}: ${
          caughtValueText(err,)
        }`,
      );
    }
  }

  /**
   Signal handler that runs cleanup then re-raises the signal.
   
   @param signal - signal name (`SIGINT` or `SIGTERM`)
   */
  function onSignal(signal: NodeJS.Signals,): void {
    rl.info(`received ${signal}, cleaning up...`,);
    void (async function cleanupAndReraise(): Promise<void> {
      try {
        await cleanup();
      }
      catch (error) {
        if (!(Error.isError(error,)))
          throw error;

        // cleanup() already logs errors internally
      }
      process.kill(
        process.pid,
        signal,
      );
    })();
  }

  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );

  /**
   Disposable guard that detaches the signal handlers and destroys the ephemeral VM on scope exit.
   */
  await using _guard = {
    async [Symbol.asyncDispose](): Promise<void> {
      process.removeListener(
        'SIGINT',
        onSignal,
      );
      process.removeListener(
        'SIGTERM',
        onSignal,
      );
      await cleanup();
    },
  };

  /**
   What making the machine answered, which names the size it was made with. A
   clone keeps its source's size and made no size choice of its own, so it names
   none. No override flag is passed either: the command this helper serves is
   `run`, which parses no option that names a size outright, so its refusals name
   only the environment variable.
   */
  const created: CreatedMachine = (from === undefined)
    ? await ops.create({
      name,
      ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
      ...(network === undefined ? {} : { network, }),
      ...((vcpus === undefined) ? {} : { vcpus, }),
    },)
    : await cloneKeepingSourceSize({
      name,
      ops,
      source: from,
    },);

  /**
   Captured stdio and exit code from the guest command; returned to the caller.
   */
  const result = await ops.exec({
    command,
    name,
  },);
  return {
    created,
    result,
  };
}
