/**
 Backend-neutral ephemeral-run helper.
 
 Creates (or clones) a throwaway VM, runs a command in it, then destroys it,
 guaranteeing teardown on SIGINT/SIGTERM and scope exit. Parameterised over a
 backend's create/clone/destroy/exec so both the libvirt `run` and the
 Hetzner backend share one teardown-correct implementation.

 A teardown that cannot confirm the machine gone says so on standard error, in a
 sentence naming the machine and the two commands that end it, and its caller is
 told the machine may still stand rather than a status that reads as success.
 
 @module
 */

import { randomBytes, } from 'node:crypto';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { isoWithOffset, } from './asks-each-place-in-turn/chain-records.ts';
import {
  createProviderRecordStore,
  isRecordProviderName,
  PROVIDER_RECORD_VERSION,
  type ProviderRecord,
  type ProviderRecordStore,
} from './provider-records.ts';
import { machineMayStillStandSentence, } from '../machine-may-still-stand.ts';
import { VM_PREFIX, } from '../config.ts';
import type {
  Backend,
  BackendKind,
  CreatedMachine,
  RunOutcome,
} from './types.ts';
import {
  machineKindForNeeds,
  type VirtualMachineNeed,
} from './machine-kind.ts';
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
import {
  refuseScreenOnAClone,
  type ScreenMode,
} from '../screen-mode.ts';
import { execWithGuestMetrics, } from './run-report/measured-exec.ts';
import { chooseSizeForJobFromRunRecords, } from './run-report/recorded-size-choice.ts';
import { jobOfRun, } from './run-report/job.ts';
import type { ProviderSize, } from './run-report/run-size-choice-types.ts';
import {
  NO_GUEST_METRICS,
  parseGuestMetrics,
  runUsageFromGuestMetrics,
} from './run-report/run-usage.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds in one second, the unit host create timings are measured in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Number of random bytes used to generate the ephemeral VM name suffix.
 */
const NAME_RANDOM_BYTES = 4;

/**
 Subset of {@link Backend} operations an ephemeral run needs, together with the
 kind of backend they reach.
 Passing only these avoids a circular import between `run.ts` and the libvirt
 backend object that aggregates `run` itself.
 
 @example
 ```ts
 const ops: EphemeralOps = { kind: 'libvirt', clone, create, destroy, exec };
 ```
 */
export type EphemeralOps = Pick<
  Backend,
  'clone' | 'create' | 'destroy' | 'exec'
  > & {
    /**
     Backend the operations reach, which a sentence naming a command a person can
     type needs: `mvm` refuses a command that names no backend.
     */
    readonly kind: BackendKind;
  };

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
function generateEphemeralName(): string {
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
 */
function detachSignals(listener: (signal: NodeJS.Signals,) => void,): void {
  process.removeListener(
    'SIGINT',
    listener,
  );
  process.removeListener(
    'SIGTERM',
    listener,
  );
}

/**
 Creates an ephemeral VM, executes a command inside it, and destroys the VM.
 When `from` is provided, the VM is cloned from that source; otherwise a fresh
 VM is created. Registers SIGINT/SIGTERM handlers and an `await using` guard so
 the VM is destroyed even on interruption or thrown errors.

 An interruption destroys the VM once and then ends the process the way the
 signal asks: the handlers are gone before the signal is re-raised, so the
 process keeps the signal's default action instead of re-entering its own
 listener.
 
 @param from - source VM to clone from (fresh VM when omitted)
 
 @param image - image the fresh VM is made from, or omitted for the backend's
 default; a clone is a copy of its source, so an image beside `from` is refused
 
 @param memoryGiB - least memory the fresh VM must have, in gibibytes; a clone
 keeps the source's size, so a floor beside `from` is refused
 
 @param network - whether the guest gets a network device: `user` for QEMU
 user-mode networking, or `none` for a guest with no network device at all; a
 clone's definition takes the user-mode interface every guest got before the
 switch, so `none` beside `from` is refused

 @param quotaWaitSeconds - longest a Beam create waits for room under the
 account processor quota, in seconds, or omitted for no deadline
 
 @param ops - backend create/clone/destroy/exec used to provision and run
 
 @param screen - whether the fresh VM gets a video card; a clone keeps its source's
 setting, so a setting beside `from` is refused
 
 @param vcpus - fewest virtual CPUs the fresh VM must have; a clone keeps the
 source's size, so a floor beside `from` is refused

 @param words - words the caller gave, which become the line the guest's shell reads
 
 @returns captured stdout, stderr, and exit code from the command, and whether the
 machine it ran in is confirmed gone

 @throws Error when a floor is asked beside a source machine to clone, which
 boots its source's size, when no network device, an image or a screen setting
 is asked beside one, or when VM creation or the command's execution fails
 
 @example
 ```ts
 const result = await ephemeralRun({ words: ['uname -a'], ops: libvirtOps });
 ```
 */
export async function ephemeralRun(
  {
    from,
    image,
    memoryGiB,
    needs,
    network,
    measure,
    ops,
    providerSizesOf,
    quotaWaitSeconds,
    screen,
    vcpus,
    words,
  }: {
    readonly from?: string;
    readonly image?: string;
    readonly measure?: boolean;
    readonly memoryGiB?: number;
    readonly needs?: readonly VirtualMachineNeed[];
    readonly network?: NetworkMode;
    readonly ops: EphemeralOps;
    readonly providerSizesOf?: () => Promise<readonly ProviderSize[]>;
    readonly quotaWaitSeconds?: number;
    readonly screen?: ScreenMode;
    readonly vcpus?: number;
    readonly words: readonly string[];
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
    refuseScreenOnAClone({
      ...(screen === undefined ? {} : { screen, }),
      source: from,
    },);
    if (image !== undefined) {
      throw new Error(
        `a machine cloned from ${from} is a copy of ${from}'s own disk, so the image ${image} cannot be honoured with a clone: drop the source machine to run in a fresh ${image} machine, or drop the image and clone as the source is`,
      );
    }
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
  /**
   Record store and record of a run-owned machine, when this provider keeps one.
   */
  const owned: {
    record?: ProviderRecord;
    store?: ProviderRecordStore;
  } = {};

  rl.info(
    `ephemeral VM: ${name}${from !== undefined ? ` (cloned from ${from})` : ' (fresh)'}`,
  );

  /**
   The one teardown of this run, kept in an object so the guard, the signal
   handler and the run's own answer reach the same promise, and so that answer can
   say whether the machine is confirmed gone. `started` is absent until a caller
   asks, and `failure` is absent until a destroy failed.
   */
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};

  /**
   Destroys the ephemeral VM, saying on standard error when it could not confirm
   the machine gone, and never re-throwing.

   The machine may still stand after a destroy that failed, and a rented one that
   stands still bills, so the sentence names the label the provider knows and the
   two commands that end the machine. It goes to standard error rather than to the
   log, because a caller may be reading the guest's own output on standard output,
   and the guard's teardown, the signal handler's teardown and the run's own one
   all reach this same call.
   */
  async function cleanup(): Promise<void> {
    rl.info(`destroying ephemeral VM ${name}`,);
    try {
      await ops.destroy({ word: name, },);
      if ((owned.store !== undefined) && (owned.record !== undefined)) {
        try {
          await owned
            .store
            .remove(name,);
        }
        catch (error: unknown) {
          rl.info(`could not remove the provider record of ${name}: ${caughtValueText(error,)}`,);
        }
      }
    }
    catch (err: unknown) {
      rl.info(
        `cleanup failed for ${name}: ${
          caughtValueText(err,)
        }`,
      );
      // Exact terminal output: a machine that may still stand is what a person has
      // to act on, and the exit status below is what a script reads.
      process.stderr
        .write(`${
          machineMayStillStandSentence({
            kind: ops.kind,
            name,
          },)
        }\n`,);
      teardown.failure = err;
    }
  }

  /**
   Starts this run's one teardown, or answers the one already running.

   An interrupted run takes its machine down twice unless both callers share one
   teardown: the signal handler starts it while `ephemeralRun` is still pending,
   and the guard's `asyncDispose` runs it again on the way out.
   */
  function teardownOnce(): Promise<void> {
    teardown.started ??= cleanup();
    return teardown.started;
  }

  /**
   Signal handler that takes this run's machine down and ends the process.

   The listeners go before the teardown, and both of them: this run is the only
   thing in the process that speaks for SIGINT and SIGTERM, so with them gone
   the re-raised signal keeps the default action and ends the process, which is
   the status a shell and a manager read as an interrupted program. A handler
   that re-raised with these listeners still attached re-entered itself, ran the
   teardown again, and never let the process die.

   A second signal during the teardown needs no handler at all: with none left
   attached it ends the process at once, which is what a person pressing Ctrl+C
   twice is asking for, and it leaves the destroy already asked for in flight.

   @param signal - signal name (`SIGINT` or `SIGTERM`)
   */
  function onSignal(signal: NodeJS.Signals,): void {
    rl.info(`received ${signal}, cleaning up...`,);
    detachSignals(onSignal,);
    void (async function cleanUpThenReraise(): Promise<void> {
      // `cleanup` logs its own failures and never rejects, so this wait ends with
      // the machine's fate settled either way, and the signal is re-raised after it.
      await teardownOnce();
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
      detachSignals(onSignal,);
      await teardownOnce();
    },
  };

  /**
   What making the machine answered, which names the size it was made with. A
   clone keeps its source's size and made no size choice of its own, so it names
   none. No override flag is passed either: the command this helper serves is
   `run`, which parses no option that names a size outright, so its refusals name
   only the environment variable.
   */
  /**
   Whether this kind rents a virtual machine whose size may come from records:
   containers and local machines keep their defaults, and an auto run that
   declares no virtual-machine need runs in a container.
   */
  const rented = (ops.kind === 'beam') || (ops.kind === 'gcloud')
    || (ops.kind === 'hetzner') || (ops.kind === 'ovh') || (ops.kind === 'aws')
    || ((ops.kind === 'auto')
      && (machineKindForNeeds(needs ?? [],) === 'virtual-machine'));
  /**
   Size chosen from records when the caller named neither number and the run
   rents a virtual machine, absent otherwise.
   */
  const recordedChoice = (rented && (from === undefined)
    && isEmptySizeRequest({ request, },))
    ? await (async function sizeFromRecords() {
      /**
       Job identity the records are keyed by, absent when naming it failed.
       */
      const job = await jobOfRun({
        cwd: process.cwd(),
        words,
      },)
        .catch(function noJob(error: unknown,) {
          rl.debug(`could not name the job for a size choice: ${caughtValueText(error,)}`,);
          return undefined;
        },);
      /**
       Chosen size and its line.
       */
      const choice = await chooseSizeForJobFromRunRecords({
        ...((job === undefined) ? {} : { job, }),
        ...((providerSizesOf === undefined) ? {} : { providerSizesOf, }),
      },);
      process.stderr.write(`${choice.line}\n`,);
      return {
        memoryGiB: choice.memoryGiB,
        vcpus: choice.vcpus,
      };
    })()
    : undefined;
  /**
   Processors the create asks for: the recorded choice, or the caller's number.
   */
  const effectiveVcpus = recordedChoice?.vcpus ?? vcpus;
  /**
   Memory the create asks for: the recorded choice, or the caller's number.
   */
  const effectiveMemoryGiB = recordedChoice?.memoryGiB ?? memoryGiB;
  /**
   Start of the host's machine-create measurement, when the run measures.
   */
  const createStartedAt = performance.now();
  /**
   Machine the run made or cloned from.
   */
  const created: CreatedMachine = await (async function makeMachine(): Promise<CreatedMachine> {
    /**
     Backend kind this run makes its machine on.
     */
    const { kind, } = ops;
    if ((kind !== 'auto') && isRecordProviderName(kind,)) {
      /**
       Record store this run's machine records into.
       */
      const store = createProviderRecordStore();
      /**
       This process's identity, including its start time.
       */
      const identity = await store.identity();
      /**
       Record written before the machine is made.
       */
      const record: ProviderRecord = {
        attempt: name,
        ...(identity.computer === undefined ? {} : { computer: identity.computer, }),
        createdAt: isoWithOffset(new Date(),),
        name,
        owner: 'run',
        pid: identity.pid,
        processStart: identity.processStart,
        provider: kind,
        providerName: `${VM_PREFIX}${name}`,
        state: 'creating',
        version: PROVIDER_RECORD_VERSION,
      };
      await store.writeCreating(record,);
      owned.record = record;
      owned.store = store;
    }
    // A failed create or clone may have left a machine behind, so the record
    // stays for the sweep of a later command of this provider.
    /**
     What the create or clone of the ephemeral machine answered.
     */
    const made: CreatedMachine = (from === undefined)
      ? await ops.create({
        forOneCommand: true,
        name,
        ...((image === undefined) ? {} : { image, }),
        ...((effectiveMemoryGiB === undefined) ? {} : { memoryGiB: effectiveMemoryGiB, }),
        ...((needs === undefined) ? {} : { needs, }),
        ...(network === undefined ? {} : { network, }),
        ...((screen === undefined) ? {} : { screen, }),
        ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
        ...((effectiveVcpus === undefined) ? {} : { vcpus: effectiveVcpus, }),
      },)
      : await cloneKeepingSourceSize({
        name,
        ops,
        source: from,
      },);
    if ((owned.store !== undefined) && (owned.record !== undefined)) {
      owned.record = {
        ...owned.record,
        state: 'ready',
      };
      await owned
        .store
        .writeReplacing(owned.record,);
    }
    return made;
  })();

  /**
   Milliseconds the host spent making the machine, when the run measures.
   */
  const machineCreateMilliseconds = measure === true
    ? performance.now() - createStartedAt
    : undefined;
  /**
   Whether the guest can run the Linux measurement wrapper.
   */
  const canMeasure = (measure === true)
    && ((created.osFamily === undefined) || (created.osFamily === 'linux'));
  /**
   Captured stdio and exit code from the guest command; returned to the caller.
   */
  const measured = canMeasure
    ? await execWithGuestMetrics({
      execute: ops.exec,
      name,
      words,
    },)
    : {
      result: await ops.exec({
        name,
        words,
      },),
    };
  /**
   Command result the caller receives.
   */
  const { result, } = measured;
  /**
   Guest metrics the wrapper left, when the run measured and it was readable.
   */
  const reading = (measured.metricsText === undefined)
    ? NO_GUEST_METRICS
    : parseGuestMetrics(measured.metricsText,);
  /**
   Measured usage, combining the guest reading and the host create time.
   */
  const usage = (reading === NO_GUEST_METRICS) || (machineCreateMilliseconds === undefined)
    ? undefined
    : runUsageFromGuestMetrics({
      machineCreateSeconds: machineCreateMilliseconds / MILLISECONDS_PER_SECOND,
      reading,
    },);
  // The teardown runs here rather than only at scope exit, so this answer can say
  // whether the machine is confirmed gone. The guard's disposal answers the same
  // promise, so the machine is destroyed once and the sentence is said once.
  await teardownOnce();
  return {
    created,
    machineGone: teardown.failure === undefined,
    ...(machineCreateMilliseconds === undefined ? {} : { machineCreateMilliseconds, }),
    result,
    ...(usage === undefined ? {} : { usage, }),
  };
}
