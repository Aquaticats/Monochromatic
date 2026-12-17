/**
 Creating a Beam machine, and creating a machine where it asks for spot first.

 A create asks for spot first, then shared, then performance. A capacity refusal
 on spot or shared tries the next tier; Beam's refusal of the asked size on
 shared tries performance, while any other refusal is reported with Beam's masked
 words and asks for no dearer tier. An account processor quota refusal
 (`concurrency_limit_reached`) names the account's full processors, counts
 running machines under the caller's prefix, and asks for no other tier. Every
 machine is made to pause with its memory
 after the idle limit and to resume when a command, push or pull reaches it, so an
 idle machine costs no compute and the next command wakes it. A create handles
 SIGINT and SIGTERM while Beam is making the machine, but it removes no machine
 when its own call failed, was interrupted, or printed an answer it could not
 read: a refusal or a missing answer does not prove the machine is its own, so
 the machine stays and the message names the commands that list and remove it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import {
  floorsInEffect,
  memoryGiBArgument,
  sizeRequest,
  vcpusArgument,
  type SizeRequest,
} from '../size-request.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  beamTtlSeconds,
  validateBeamName,
  type BeamTier,
} from './config.ts';
import {
  accountQuotaRefusalMessage,
  beamFailureText,
  isAccountQuotaRefusal,
  isCapacityRefusal,
  isSharedSizeRefusal,
  locationRefusal,
  namedSizeRefusal,
} from './failure.ts';
import {
  listBeamMachines,
} from './machine-presence.ts';
import {
  machineFromCreateAnswer,
  type BeamMachine,
} from './records.ts';
import { runBeam, } from './runner.ts';
import {
  beamAllocation,
  beamTiersToTry,
  describeBeamMachine,
} from './size.ts';

/**
 The caller's machine-name prefix: the leading part up to and including its
 first hyphen, or the whole name when it holds none.

 @param name - requested machine name without mvm's prefix

 @returns the prefix its sibling machines share

 @example
 ```ts
 callerPrefixOf('yd-03'); // 'yd-'
 callerPrefixOf('dev'); // 'dev'
 ```
 */
function callerPrefixOf(name: string,): string {
  /**
   Position of the first hyphen in the name.
   */
  const at = name.indexOf('-',);
  return (at === (-1)) ? name : name.slice(
    0,
    at + 1,
  );
}

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one `beam vm new` may take before mvm stops it and removes what it may
 have made.

 Issue 6977 measured a create at 1.8 s on 2026-12-15; five minutes is far above
 any slow create and short enough that a stuck command is reported. It matches the
 create bound the repository's guest recipe uses (`CREATE_BOUNDS.createMs`,
 300,000 ms).
 */
const CREATE_TIMEOUT_MS = 300_000;

/**
 Mebibytes in one gibibyte, the factor between the memory asked for in GiB and
 Beam's `--memory` in MiB.
 */
const MEBIBYTES_PER_GIBIBYTE = 1_024;

//endregion Constants

//region Create

/**
 Creates and starts a Beam machine, asking for spot and falling back to shared
 or performance when spot is unavailable.

 @param image - registry image passed to Beam's own `--image`, or omitted for
 Beam's default Ubuntu 24.04

 @param location - location named by the caller, which Beam refuses because
 Beam's own scheduling places every machine

 @param memoryGiB - least memory requested, in gibibytes, or omitted

 @param name - VM name without the mvm- prefix

 @param network - whether the guest gets a network device; a Beam machine is a
 machine the provider starts with a network interface, so `none` is refused here

 @param overrideFlag - option the calling command parses to name a size, which
 Beam refuses because it has no named sizes

 @param serverType - size named outright, which Beam refuses

 @param template - saved VM root to boot from, or omitted for Beam's base image

 @param vcpus - fewest virtual CPUs requested, or omitted

 @returns the line naming the size and tier the machine was made with

 @throws Error on an invalid name, a named size, a guest with no network device,
 no tier that can take the size, or a create that failed, with what became of the
 machine it may have made

 @example
 ```ts
 await beamCreate({ name: 'dev-01' });
 await beamCreate({ memoryGiB: 8, name: 'build', vcpus: 4 });
 ```
 */
export async function beamCreate({
  image,
  location,
  memoryGiB,
  name,
  network,
  overrideFlag,
  serverType,
  template,
  vcpus,
}: {
  readonly name: string;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly overrideFlag?: string;
  readonly serverType?: string;
  readonly template?: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'beam',
    ...(network === undefined ? {} : { network, }),
  },);
  if ((serverType !== undefined) && (serverType !== '')) {
    throw new Error(namedSizeRefusal({
      ...(overrideFlag === undefined ? {} : { overrideFlag, }),
      serverType,
    },),);
  }
  if ((location !== undefined) && (location !== '')) {
    throw new Error(locationRefusal({ location, },),);
  }
  validateBeamName(name,);
  /**
   Logger scoped to this create so its steps are namespaced.
   */
  const rl = tagged({
    tag: beamCreate.name,
    l,
  },);
  /**
   The floors this create wrote, empty when it wrote neither number.
   */
  const request: SizeRequest = sizeRequest({
    memoryGiB: memoryGiBArgument(memoryGiB,),
    vcpus: vcpusArgument(vcpus,),
  },);
  /**
   The floors in effect, naming whether the default set both numbers.
   */
  const floors = floorsInEffect({
    named: false,
    request,
  },);
  /**
   The numbers the machine is made at.
   */
  const allocation = beamAllocation({ request: floors.request, },);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = `${VM_PREFIX}${name}`;
  /**
   Tiers to try, spot first, then shared and performance.
   */
  const tiers = beamTiersToTry();
  /**
   Image word passed to Beam, omitting the `ubuntu` shorthand so Beam's own
   pinned Ubuntu 24.04 image is used.
   */
  const beamImage = ((image === undefined) || (image === 'ubuntu')) ? undefined : image;
  /**
   What this create has done so far.
   */
  const state: {
    readonly refusals: string[];
    made?: BeamMachine;
    madeTier?: BeamTier;
    interrupted?: NodeJS.Signals;
  } = { refusals: [], };
  /**
   Signal handed to the running command so an interruption kills it.
   */
  const abort = new AbortController();
  /**
   Handler for both signals an interruption arrives as.

   @param signal - the signal that arrived
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (state.interrupted !== undefined)
      return;
    state.interrupted = signal;
    abort.abort();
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
   Removes the two signal handlers once this create is done with them.
   */
  function detachSignals(): void {
    process.removeListener(
      'SIGINT',
      onSignal,
    );
    process.removeListener(
      'SIGTERM',
      onSignal,
    );
  }
  for (const tier of tiers) {
    if (state.interrupted !== undefined)
      break;
    rl.info(
      `creating ${fullName} on Beam's ${tier} tier (${String(allocation.vcpus,)} vCPUs, ${String(
        allocation.memoryGiB,
      )} GiB of memory)`,
    );
    /**
     What this tier's create answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one tier at a time, so a capacity refusal falls to the next
    const answer = await runBeam({
      args: [
        'vm',
        'new',
        '--cpu',
        String(allocation.vcpus,),
        '--memory',
        String(allocation.memoryGiB * MEBIBYTES_PER_GIBIBYTE,),
        '--cpu-tier',
        tier,
        '--no-desktop',
        '--no-ssh',
        '--ttl',
        String(beamTtlSeconds(),),
        '--idle-action',
        'pause',
        '--auto-resume',
        ...((template === undefined) ? [] : [
          '--template',
          template,
        ]),
        ...((beamImage === undefined) ? [] : [
          '--image',
          beamImage,
        ]),
        fullName,
      ],
      deadlineMs: CREATE_TIMEOUT_MS,
      signal: abort.signal,
    },);
    if (state.interrupted !== undefined)
      break;
    if ((!answer.timedOut) && (answer.status === 0)) {
      try {
        state.made = machineFromCreateAnswer({
          answer,
          fullName,
        },);
      }
      catch (error: unknown) {
        /**
         What the answer said, masked.
         */
        const reason = beamFailureText(answer,);
        detachSignals();
        throw new Error(
          `creating ${name} failed after Beam answered with an answer this code could not read: ${
            caughtValueText(error,)
          } (${reason}). ${createMayStandSentence({
            name,
          },)}`,
          { cause: error, },
        );
      }
      state.madeTier = tier;
      break;
    }
    if ((!answer.timedOut) && isAccountQuotaRefusal(answer,)) {
      /**
       Beam's masked refusal words.
       */
      const reason = beamFailureText(answer,);
      /**
       The caller's own machine-name prefix.
       */
      const prefix = callerPrefixOf(name,);
      /**
       Running mvm machines Beam's listing holds, or empty when it cannot be read.
       */
      let machines: readonly BeamMachine[] = [];
      /**
       Why the listing could not be read, empty when it could.
       */
      let listingFailure = '';
      try {
        // oxlint-disable-next-line no-await-in-loop -- one bounded listing read to count the account's standing machines
        machines = await listBeamMachines();
      }
      catch (error: unknown) {
        listingFailure = `the machines could not be counted: ${caughtValueText(error,)}`;
      }
      /**
       Running machines in the account, which are the ones holding processors.
       */
      const running = machines.filter(function isRunning(machine,) {
        return machine.status === 'running';
      },);
      /**
       Running machines whose name begins the caller's prefix.
       */
      const underCallerPrefix = running.filter(function underPrefix(machine,) {
        return machine.fullName
          .slice(VM_PREFIX.length,)
          .startsWith(prefix,);
      },);
      detachSignals();
      throw new Error(
        accountQuotaRefusalMessage({
          count: underCallerPrefix.length,
          name,
          prefix,
          reason: (listingFailure === '') ? reason : `${reason}; ${listingFailure}`,
          total: running.length,
        },),
      );
    }
    if ((!answer.timedOut) && isCapacityRefusal(answer,)) {
      state.refusals
        .push(`${tier}: ${beamFailureText(answer,)}`,);
      rl.info(`${tier} is unavailable for ${fullName}; trying the next tier that cannot be interrupted`,);
      continue;
    }
    if (
      (!answer.timedOut)
        && (tier === 'shared')
        && isSharedSizeRefusal(answer,)
    ) {
      state.refusals
        .push(`${tier}: ${beamFailureText(answer,)}`,);
      rl.info(`shared cannot take ${fullName} at this size; trying performance`,);
      continue;
    }
    /**
     Why this create failed, masked.
     */
    const reason = beamFailureText(answer,);
    detachSignals();
    throw new Error(
      `creating ${name} failed on Beam's ${tier} tier: ${reason}. ${createMayStandSentence({
        name,
      },)}`,
    );
  }
  if (state.interrupted !== undefined) {
    /**
     The signal that interrupted this create.
     */
    const signal = state.interrupted;
    rl.info(`received ${signal} while creating ${fullName}; leaving any machine of that name standing`,);
    process.stderr
      .write(`mvm: the create of ${fullName} was interrupted by ${signal}, and no machine was removed because this call cannot know whether the machine is its own; run \`mvm --backend beam list\` to see the machines this backend holds, and \`mvm --backend beam destroy ${name}\` to end it if it is yours\n`,);
    detachSignals();
    process.kill(
      process.pid,
      signal,
    );
    return { sizeLine: '', };
  }
  detachSignals();
  /**
   The machine this create made and the tier it was made on, once one tier took
   the request.
   */
  const {
    made,
    madeTier,
  } = state;
  if ((made === undefined) || (madeTier === undefined)) {
    throw new Error(
      `creating ${name} failed: no Beam tier could take a machine of ${String(
        allocation.vcpus,
      )} vCPUs and ${String(allocation.memoryGiB,)} GiB of memory: ${
        state.refusals
          .length
          === 0 ? 'no tier answered' : state.refusals
            .join('; ',)
      }`,
    );
  }
  /**
   The size line naming the tier the machine got and what an hour costs.
   */
  const sizeLine = describeBeamMachine({
    allocation: {
      memoryGiB: made.memoryGiB > 0 ? made.memoryGiB : allocation.memoryGiB,
      vcpus: made.vcpus > 0 ? made.vcpus : allocation.vcpus,
    },
    floors,
    requestedTier: 'spot',
    tier: made.tier ?? madeTier,
  },);
  rl.info(sizeLine,);
  rl.info(`VM ${name} is ready on Beam's ${made.tier ?? madeTier} tier. Connect with: mvm --backend beam shell ${name}`,);
  return { sizeLine, };
}

/**
 The sentence a failed or interrupted create prints when it leaves any machine
 of the requested name standing.

 @param name - name without mvm's prefix, for the destroy command

 @returns one sentence naming both commands a person acts with

 @example
 ```ts
 createMayStandSentence({ name: 'dev-01' });
 ```
 */
export function createMayStandSentence({ name, }: { readonly name: string; },): string {
  return `This create removed no machine because it cannot know whether a machine of that name is its own: run \`mvm --backend beam list\` to see the machines this backend holds, and \`mvm --backend beam destroy ${name}\` to end it if it is yours.`;
}

//endregion Create
