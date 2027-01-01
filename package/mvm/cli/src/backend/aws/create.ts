/**
 Making an AWS machine: the offers in the order of price, one fleet request at a
 time until one makes a machine, its end set inside it and at Amazon's
 scheduler, and a first answer from it over Session Manager. Whatever a create
 that fails had made is ended before the failure is told.

 @module
 */

import { randomBytes, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  type NetworkMode,
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import { NO_RECIPE_DIGEST, } from '../stored-cloud-images/index.ts';
import type { RentalKind, } from '../rental-kind.ts';
import { readyLine, } from '../../ready-line.ts';
import { keepCleaningUpThroughSignals, } from '../run-commit/keep-cleaning-up-through-signals.ts';
import type { CreatedMachine, } from '../types.ts';
import { readAwsCreateOffers, } from './create-offers.ts';
import {
  askForOne,
  type Progress,
} from './create-ask-for-one.ts';
import {
  mayStand,
  removeTemplates,
  scheduleTheEnd,
} from './create-ending-what-was-made.ts';
import { claimName, } from './create-name.ts';
import { awsImageRefusal, } from './image-refusal.ts';
import {
  AwsSignInError,
} from './failure.ts';
import {
  readAwsPublicKey,
  removeAwsRecord,
  writeAwsRecord,
} from './kept-on-this-computer.ts';
import {
  awsUserData,
  deleteEndSchedule,
  durationSeconds,
} from './machine-end.ts';
import { validateAwsName, } from './machine-name.ts';
import {
  AWS_DEFAULT_DELETE_AFTER,
  awsDiskGiB,
} from './machine-settings.ts';
import { terminateAwsMachines, } from './machines-found.ts';
import { AwsCreateFailureError, } from './refusal-kinds.ts';
import {
  reachAwsMachine,
} from './ssh-through-session.ts';
import type { AwsMarket, } from './sizes-candidates.ts';
import { requireSessionPlugin, } from './session-manager-connection.ts';
import { awsUbuntuDevToolsDigestOf, } from './stored-image-choice.ts';
import { startAwsDevToolsImageBake, } from './start-stored-image-bake.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Bytes of the word that marks what one create asked for.
 */
const REQUEST_WORD_BYTES = 4;

/**
 Milliseconds in one second of a duration.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Says a later signal arrived while the create is still ending what it made.

 @param signal - signal that arrived
 */
function sayStillEnding(signal: NodeJS.Signals,): void {
  l.warn(`${signal}: still ending what this create made`,);
}

/**
 Makes an AWS machine and returns once it answers and its two ends are set.

 @param deleteAfter - how long the machine lives, such as `2h`, or omitted for
 {@link AWS_DEFAULT_DELETE_AFTER}

 @param image - image, only the default Ubuntu

 @param location - regions to search, or omitted for every enabled one

 @param lostPlace - zone or region of the machine last taken away, to try last

 @param memoryGiB - least memory, or omitted

 @param name - machine name without the mvm- prefix

 @param needs - what the job needs of its virtual machine, or omitted

 @param network - network mode; `none` is refused

 @param overrideFlag - option the calling command parses to name a type

 @param serverType - instance type named outright, or omitted

 @param vcpus - fewest virtual CPUs, or omitted

 @returns the line naming the machine's type, market, zone, price and end

 @throws {@link AwsCreateFailureError} when no machine could be had, {@link AwsSignInError}
 when nobody is signed in

 @example
 ```ts
 await awsCreate({ location: 'us-east-1', name: 'dev-01', vcpus: 4 });
 ```
 */
export async function awsCreate({
  awsMarket,
  deleteAfter,
  diskGiB,
  image,
  location,
  lostPlace,
  memoryGiB,
  name,
  needs,
  network,
  overrideFlag,
  rental,
  serverType,
  storedDevToolsImage,
  vcpus,
  onStoredImageChoice,
}: {
  readonly awsMarket?: AwsMarket;
  readonly rental?: RentalKind;
  readonly name: string;
  readonly deleteAfter?: string;
  readonly diskGiB?: number;
  readonly image?: string;
  readonly location?: string;
  readonly lostPlace?: string;
  readonly memoryGiB?: number;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly network?: NetworkMode;
  readonly overrideFlag?: string;
  readonly serverType?: string;
  readonly storedDevToolsImage?: boolean;
  readonly vcpus?: number;
  readonly onStoredImageChoice?: (choice: {
    readonly startBake: boolean;
    readonly used: boolean;
    readonly region: string
  }) => void;
},): Promise<CreatedMachine> {
  refuseNetworkNoneOnRentedMachine({
    backend: 'aws',
    ...((network === undefined) ? {} : { network, }),
  },);
  validateAwsName(name,);
  /**
   Why the named image cannot be booted, empty when it can.
   */
  const imageRefusal = awsImageRefusal({ image: image ?? '', },);
  if (imageRefusal !== '')
    throw new Error(imageRefusal,);
  /**
   Disk size this create asks Amazon for, in gibibytes.
   */
  const diskSizeGb = awsDiskGiB(diskGiB,);
  /**
   Seconds the machine lives.
   */
  const afterSeconds = durationSeconds(deleteAfter ?? AWS_DEFAULT_DELETE_AFTER,);
  // A machine nothing can reach is not rented.
  await requireSessionPlugin();
  /**
   When the machine ends.
   */
  const endsAt = new Date(Date.now() + (afterSeconds * MILLISECONDS_PER_SECOND),).toISOString();
  /**
   What the create carries, starting with its claim on the name.
   */
  const progress: Progress = {
    mayStand: false,
    record: await claimName({
      endsAt,
      name,
    },),
  };
  /**
   Whether a signal asked the create to stop.
   */
  const stop = { asked: false, };
  /**
   Keeps the process alive through signals until what it made is kept or ended.
   */
  using _signals = keepCleaningUpThroughSignals({
    onFirst: function askToStop(signal,) {
      stop.asked = true;
      l.warn(`${signal}: ending what this create made`,);
    },
    onLater: sayStillEnding,
  },);
  /**
   Whether a signal has asked to stop.

   @returns whether it has
   */
  function interrupted(): boolean {
    return stop.asked;
  }
  /**
   Launch templates made, by region, removed however the create ends.
   */
  const templates = new Map<string, string>();
  /**
   Removes the launch templates made, however this create ends.
   */
  await using _cleanupTemplates = {
    async [Symbol.asyncDispose](): Promise<void> {
      await removeTemplates(templates,);
    },
  };
  /**
   Market asked for: a pinned one, else the one the rental kind asks for.
   */
  const market = awsMarket ?? (rental === undefined ? undefined : (rental === 'spot' ? 'spot' as const : 'on-demand' as const));
  /**
   Region and whether the stored dev-tools image choice booted one, as the
   region's launch template reported it.
   */
  const storedChoice: { region?: string; startBake?: boolean; used?: boolean } = {};

  /**
   Records which image one region's launch template booted and tells a caller
   that watches the choice.

   @param choice - region prepared and whether it booted a stored image
   */
  function rememberStoredChoice(choice: {
    readonly startBake: boolean;
    readonly used: boolean;
    readonly region: string;
  },): void {
    storedChoice.region = choice.region;
    storedChoice.startBake = choice.startBake;
    storedChoice.used = choice.used;
    onStoredImageChoice?.(choice,);
  }
  try {
    /**
     The offers, the key and the recipe digest, read at once.
     */
    const [
      { offers, },
      publicKey,
      storedDevToolsDigest,
    ] = await Promise.all([
      readAwsCreateOffers({
        ...((market === undefined) ? {} : { awsMarket: market, }),
        ...(diskGiB === undefined ? {} : { diskGiB, }),
        ...((image === undefined) ? {} : { image, }),
        ...((location === undefined) ? {} : { location, }),
        ...((lostPlace === undefined) ? {} : { lostPlace, }),
        ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
        ...((needs === undefined) ? {} : { needs, }),
        ...((overrideFlag === undefined) ? {} : { overrideFlag, }),
        ...((serverType === undefined) ? {} : { serverType, }),
        ...((vcpus === undefined) ? {} : { vcpus, }),
      },),
      readAwsPublicKey(),
      (storedDevToolsImage === true)
        ? awsUbuntuDevToolsDigestOf({ rl: l, },)
        : Promise.resolve(NO_RECIPE_DIGEST,),
    ],);
    /**
     The machine a fleet request made.
     */
    const {
      instanceId,
      offer,
      roles,
    } = await askForOne({
      afterSeconds,
      diskSizeGb,
      endsAt,
      interrupted,
      kvm: needs?.includes('kvm',) === true,
      name,
      offers,
      progress,
      publicKey,
      requestWord: randomBytes(REQUEST_WORD_BYTES,)
        .toString('hex',),
      ...((storedDevToolsDigest === NO_RECIPE_DIGEST) ? {} : { storedDevToolsDigest, }),
      ...((storedDevToolsImage === undefined) ? {} : { storedDevToolsImage, }),
      templates,
      onStoredImageChoice: rememberStoredChoice,
    },);
    /**
     Region the machine stands in.
     */
    const { region, } = offer;
    progress.record = {
      ...progress.record,
      instanceId,
      memoryGiB: offer.memoryGiB,
    };
    try {
      await writeAwsRecord(progress.record,);
      progress.record = {
        ...progress.record,
        scheduleName: await scheduleTheEnd({
          endsAt,
          instanceId,
          name,
          region,
          roleArn: roles.schedulerRoleArn,
        },),
      };
      await writeAwsRecord(progress.record,);
      if (interrupted())
        throw new AwsCreateFailureError({
          kind: 'interrupted',
          message: 'the create was interrupted after Amazon made the machine: run the create again when you are ready',
        },);
      /**
       Zone the machine says it is in.
       */
      const zone = await reachAwsMachine({
        instanceId,
        interrupted,
        name,
        region,
      },);
      progress.record = {
        endsAt,
        instanceId,
        memoryGiB: offer.memoryGiB,
        name,
        region,
        ...((progress.record
          .scheduleName
          === undefined) ? {} : { scheduleName: progress.record
            .scheduleName, }),
        zone,
      };
      await writeAwsRecord(progress.record,);
      /**
       The machine's type, market, zone, price and end, in one line.
       */
      const sizeLine = `${offer.name} ${offer.market} in ${(zone === '') ? region : zone} (${String(offer.vcpus,)} vCPUs, ${String(offer.memoryGiB,)} GiB), ${
        (offer.usdPerHour === undefined)
          ? 'no price read for it'
          : `${String(offer.usdPerHour,)} USD per hour by the price read at this create`
      }, set to end itself at ${endsAt}`;
      l.info(`made ${VM_PREFIX}${name} as ${sizeLine}`,);
      l.info(readyLine({
        backend: 'aws',
        cloud: 'AWS',
        machineType: offer.name,
        name,
        notes: [offer.market,],
        rental: (offer.market === 'spot') ? 'spot' : 'on-demand',
        zone: (zone === '') ? region : zone,
      },),);
      if ((storedChoice.startBake === true)
        && (storedChoice.region !== undefined)) {
        await startAwsDevToolsImageBake({
          region: storedChoice.region,
          rl: l,
        },);
      }
      return {
        machineKind: 'virtual-machine',
        osFamily: 'linux',
        provider: 'aws',
        providerName: `${VM_PREFIX}${name}`,
        rental: (offer.market === 'spot') ? 'spot' : 'on-demand',
        size: {
          ...((offer.usdPerHour === undefined) ? {} : { hourlyPrice: {
            amount: offer.usdPerHour,
            currency: 'USD',
          }, }),
          memoryGiB: offer.memoryGiB,
          name: offer.name,
          vcpus: offer.vcpus,
        },
        sizeLine,
        zone,
      };
    }
    catch (error: unknown) {
      l.warn(`ending ${VM_PREFIX}${name}, whose create failed: ${caughtValueText(error,)}`,);
      try {
        await terminateAwsMachines({
          ids: [instanceId,],
          region,
        },);
        if (progress.record
          .scheduleName
          !== undefined) {
          await deleteEndSchedule({
            region,
            schedule: progress.record
              .scheduleName,
          },);
        }
        progress.mayStand = false;
      }
      catch (endingError: unknown) {
        throw new AwsCreateFailureError({
          cause: error,
          kind: interrupted() ? 'interrupted' : 'outage',
          message: mayStand({
            endsAt,
            name,
            why: endingError,
          },),
        },);
      }
      throw new AwsCreateFailureError({
        cause: error,
        kind: interrupted() ? 'interrupted' : 'outage',
        message: `creating ${VM_PREFIX}${name} at AWS failed and the machine was ended: ${caughtValueText(error,)}`,
      },);
    }
  }
  catch (error: unknown) {
    if (!progress.mayStand)
      await removeAwsRecord(name,);
    else {
      /**
       The record without its maker, which keeps the region for a destroy.
       */
      const {
        makerProcess: _ended,
        ...kept
      } = progress.record;
      await writeAwsRecord(kept,);
    }
    throw error;
  }
}

//endregion Create
