/**
 Creating a Beam machine, and creating a machine where it asks for spot first.

 A create asks for spot first, then shared, then performance. A capacity refusal
 on spot or shared tries the next tier; Beam's refusal of the asked size on
 shared tries performance, while any other refusal is reported with Beam's masked
 words and asks for no dearer tier. An account processor quota refusal
 (`concurrency_limit_reached`) waits for room and retries the same request on
 the same tier until Beam accepts it or the caller's deadline passes; it prints
 one line naming the account's processors and the request's when the wait
 starts and one line when Beam accepts the request, and a signal ends the wait
 as it ends a create. Every
 machine is made to pause with its memory
 after the idle limit and to resume when a command, push or pull reaches it, so an
 idle machine costs no compute and the next command wakes it. A create handles
 SIGINT and SIGTERM while Beam is making the machine. Every create that fails,
 is refused, ends in an error state, is interrupted or prints an answer this
 code cannot read removes the machine of the requested name when Beam's listing
 holds one, except a refusal saying that name already exists, whose machine is
 another caller's. When that removal itself fails, the error says so and names
 the commands that list and end the machine by hand.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { NetworkMode, } from '../../network-mode.ts';
import type { CreatedMachine, } from '../types.ts';
import type { BeamTier, } from './config.ts';
import { prepareBeamCreate, } from './create-setup.ts';
import {
  beamCreateStoredTemplateOf,
} from './create-stored-template.ts';
import {
  type BeamCreateRunState,
  finishInterruptedBeamCreate,
} from './create-interruption.ts';
import {
  acceptedMachineFromCreateAnswer,
  accountQuotaRefusalText,
  beamNewArgs,
  createMayStandSentence,
  discardFailedCreate,
} from './create-failure.ts';
import {
  beamCreateReason,
  beamSizeLineOf,
  throwNoTierFailure,
} from './create-failure-messages.ts';
import {
  BeamCreateFailureError,
  beamFailureText,
  classifyBeamAnswer,
  isAccountQuotaRefusal,
  isCapacityRefusal,
  isNameTakenRefusal,
  isSharedSizeRefusal,
} from './failure.ts';
import {
  accountQuotaAcceptedLine,
  type AccountQuotaWaitState,
  beamQuotaRetryIntervalMs,
  handleAccountQuotaRefusal,
} from './quota-wait.ts';
import { readyLine, } from '../../ready-line.ts';
import { beamPriceUsd, } from '../price-lists/beam-price-list.ts';
import { NO_PRICE_RATE, } from '../price-lists/price-list-types.ts';
import { runBeam, } from './runner.ts';
import { beamTiersToTry, } from './size.ts';
import {
  fallBackFromRefusedBeamTemplate,
} from './stored-image-fallback.ts';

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

 @param createTimeoutMs - milliseconds one `beam vm new` may take before mvm stops it, defaulting to {@link CREATE_TIMEOUT_MS}

 @param quotaRetryDelayMs - milliseconds between two tries at a full account, defaulting to {@link QUOTA_RETRY_INTERVAL_MS}

 @param quotaWaitSeconds - longest this create waits for room under the account processor quota, in seconds, or omitted to wait until Beam accepts the request or a signal arrives

 @param cpuTier - capacity tier to pin when the virtual provider asks for one, or omitted to try every tier in Beam's order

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
  cpuTier,
  createTimeoutMs = CREATE_TIMEOUT_MS,
  image,
  location,
  memoryGiB,
  name,
  network,
  overrideFlag,
  quotaRetryDelayMs = beamQuotaRetryIntervalMs(),
  quotaWaitSeconds,
  serverType,
  template,
  vcpus,
}: {
  readonly name: string;
  readonly cpuTier?: BeamTier;
  readonly createTimeoutMs?: number;
  readonly image?: string;
  readonly location?: string;
  readonly memoryGiB?: number;
  readonly network?: NetworkMode;
  readonly overrideFlag?: string;
  readonly quotaRetryDelayMs?: number;
  readonly quotaWaitSeconds?: number;
  readonly serverType?: string;
  readonly template?: string;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  /**
   Prepared facts this create runs with: allocation, floors, full name, image and price list.
   */
  const {
    allocation,
    beamImage,
    floors,
    fullName,
    prices,
  } = await prepareBeamCreate({
    ...((image === undefined) ? {} : { image, }),
    ...((location === undefined) ? {} : { location, }),
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    name,
    ...((network === undefined) ? {} : { network, }),
    ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
    ...((serverType === undefined) ? {} : { serverType, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  /**
   Logger scoped to this create so its steps are namespaced.
   */
  const rl = tagged({
    tag: beamCreate.name,
    l,
  },);
  /**
   Stored-template choice this create runs with, including whether a bake was
   started beside it.
   */
  const bootTemplateState = await beamCreateStoredTemplateOf({
    ...((image === undefined) ? {} : { image, }),
    rl,
    ...((template === undefined) ? {} : { template, }),
  },);
  /**
   What this create has done so far.
   */
  const state: BeamCreateRunState = { refusals: [], };
  /**
   What the account processor quota wait has done so far: when it began, when
   its caller's deadline passes, and whether it printed its one waiting line.
   */
  const quotaWait: AccountQuotaWaitState = { told: false, };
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
  for (const tier of (cpuTier === undefined) ? beamTiersToTry() : [cpuTier,]) {
    if (state.interrupted !== undefined)
      break;
    rl.info(
      `creating ${fullName} on Beam's ${tier} tier (${String(allocation.vcpus,)} vCPUs, ${String(
        allocation.memoryGiB,
      )} GiB of memory)`,
    );
    /**
     Whether this tier's attempts fell through to the next tier.
     */
    let tryNextTier = false;
    for (;;) {
      if (state.interrupted !== undefined)
        break;
      /**
       What this attempt's create answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one attempt at a time, so a quota refusal waits and retries the same tier
      const answer = await runBeam({
        args: beamNewArgs({
          allocation,
          ...((beamImage === undefined) ? {} : { beamImage, }),
          fullName,
          template: template ?? bootTemplateState.template,
          tier,
        },),
        deadlineMs: createTimeoutMs,
        signal: abort.signal,
      },);
      if (state.interrupted !== undefined)
        break;
      if ((!answer.timedOut) && (answer.status === 0)) {
        /**
         The machine this readable answer named and did not report in error.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded read and removal check of this create answer
        state.made = await acceptedMachineFromCreateAnswer({
          answer,
          beforeFailure: detachSignals,
          fullName,
          name,
          rl,
        },);
        if (quotaWait.told) {
          rl.info(accountQuotaAcceptedLine({
            fullName,
            tier,
          },),);
        }
        state.madeTier = tier;
        break;
      }
      // oxlint-disable-next-line no-await-in-loop -- one bounded fallback check before retrying the same tier on the plain image
      if (await fallBackFromRefusedBeamTemplate({
        answer,
        fullName,
        name,
        rl,
        state: bootTemplateState,
      },))
        continue;
      if ((!answer.timedOut) && isAccountQuotaRefusal(answer,)) {
        /**
         Whether this refusal retries the same request or ends on a signal.
         */
        // oxlint-disable-next-line no-await-in-loop -- one refusal waits for room before the same request is tried again
        const next = await handleAccountQuotaRefusal({
          answer,
          fullName,
          name,
          quotaRetryDelayMs,
          quotaWait,
          ...((quotaWaitSeconds === undefined) ? {} : { quotaWaitSeconds, }),
          requestVcpus: allocation.vcpus,
          rl,
          signal: abort.signal,
          tier,
        },);
        if (next === 'interrupted')
          break;
        continue;
      }
      if ((!answer.timedOut) && isCapacityRefusal(answer,)) {
        /**
         What became of any machine this refusal left.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded removal before trying the next tier
        const removed = await discardFailedCreate({
          fullName,
          name,
          rl,
        },);
        state.refusals
          .push(`${tier}: ${beamFailureText(answer,)}${removed}`,);
        rl.info(`${tier} is unavailable for ${fullName}; trying the next tier that cannot be interrupted`,);
        tryNextTier = true;
        break;
      }
      if (
        (!answer.timedOut)
          && (tier === 'shared')
          && isSharedSizeRefusal(answer,)
      ) {
        /**
         What became of any machine this refusal left.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded removal before trying performance
        const removed = await discardFailedCreate({
          fullName,
          name,
          rl,
        },);
        state.refusals
          .push(`${tier}: ${beamFailureText(answer,)}${removed}`,);
        if (cpuTier === undefined) {
          rl.info(`shared cannot take ${fullName} at this size; trying performance`,);
          tryNextTier = true;
          break;
        }
        detachSignals();
        throw new BeamCreateFailureError({
          answer,
          kind: 'shared-size',
          message: `creating ${name} failed on Beam's ${tier} tier: ${beamFailureText(answer,)}.${removed}`,
        },);
      }
      /**
       Why this create failed, masked.
       */
      const reason = beamCreateReason(beamFailureText(answer,),);
      /**
       Whether the refusal says another machine already holds this name.
       */
      const nameTaken = (!answer.timedOut) && isNameTakenRefusal(answer,);
      detachSignals();
      /**
       What became of any machine this refusal left.
       */
      let removed = '';
      if (nameTaken) {
        removed = ` ${createMayStandSentence({ name, },)}`;
      }
      else {
        /**
         What removing the machine came to.
         */
        // oxlint-disable-next-line no-await-in-loop -- one bounded removal of the machine this refusal may have left
        const discarded = await discardFailedCreate({
          fullName,
          name,
          rl,
        },);
        removed = discarded;
      }
      throw new BeamCreateFailureError({
        answer,
        kind: (nameTaken) ? 'name-taken' : classifyBeamAnswer(answer,),
        message: `creating ${name} failed on Beam's ${tier} tier: ${reason}.${removed}`,
      },);
    }
    if (tryNextTier)
      continue;
    if ((state.interrupted !== undefined) || (state.madeTier !== undefined))
      break;
  }
  if (state.interrupted !== undefined) {
    /**
     The signal that interrupted this create.
     */
    const signal = state.interrupted;
    detachSignals();
    await finishInterruptedBeamCreate({
      fullName,
      name,
      rl,
      signal,
    },);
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
    throwNoTierFailure({
      allocation,
      name,
      refusals: state.refusals,
    },);
  }
  /**
   The size line naming the tier the machine got and what an hour costs.
   */
  const sizeLine = beamSizeLineOf({
    allocation,
    floors,
    made,
    madeTier,
    prices,
  },);
  rl.info(sizeLine,);
  rl.info(readyLine({
    backend: 'beam',
    cloud: 'Beam',
    name,
    tier: made.tier ?? madeTier,
  },),);
  /**
   Virtual CPUs and memory the machine answer carried, falling back to the allocation.
   */
  const madeVcpus = made.vcpus > 0 ? made.vcpus : allocation.vcpus;
  const madeMemoryGiB = made.memoryGiB > 0 ? made.memoryGiB : allocation.memoryGiB;
  /**
   Hourly price the size line priced at this tier.
   */
  const hour = beamPriceUsd({
    memoryGiB: madeMemoryGiB,
    prices,
    tier: made.tier ?? madeTier,
    vcpus: madeVcpus,
  },);
  return {
    machineKind: 'virtual-machine',
    osFamily: 'linux',
    provider: 'beam',
    providerName: fullName,
    size: {
      ...(hour === NO_PRICE_RATE ? {} : { hourlyPrice: { amount: hour, currency: 'USD', }, }),
      memoryGiB: madeMemoryGiB,
      name: made.tier ?? madeTier,
      vcpus: madeVcpus,
    },
    sizeLine,
  };
}

//endregion Create
