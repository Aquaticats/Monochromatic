/**
 Choosing the machine type, zone and provisioning model options a Google Cloud
 create tries, ordered by hourly price from Google Cloud's own price list.

 A named machine type is used exactly as typed in each selected zone that offers
 it. A create with floors takes every fitting predefined type in every selected
 zone, and expands each into its spot and standard options, sorted cheapest
 first by the rate the Google Cloud price list gives; spot comes before standard
 where spot is cheaper. Unpriced options follow every priced one, in the
 fallback order: smallest fitting type and zone first, then spot before standard.
 When no predefined type meets the floors, a custom E type is made at the floors
 (the cheapest measured average family), with the published 5% custom-machine
 premium named on the line. An option in a region whose router and public NAT
 pair already stands comes first when its price is within the measured hourly
 cost of keeping a new pair.

 @module
 */

import type {
  GcloudPriceListRead,
} from '../price-lists/gcloud-price-list.ts';
import type { VirtualMachineNeed, } from '../machine-kind.ts';
import {
  floorsInEffect,
  type SizeRequest,
} from '../size-request.ts';
import { GCLOUD_BOOT_DISK_SIZE_GB, } from './config.ts';
import {
  MODELS_TO_TRY,
  type GcloudCreateAttempt,
  type GcloudCreateOption,
  type GcloudCreatePlan,
  type GcloudProvisioningModel,
} from './create-size-types.ts';
import {
  compareGcloudAttemptsBySize,
  floorAttempts,
  gcloudTypesByZone,
  namedTypeAttempts,
} from './create-attempt-builders.ts';
import { gcloudMachineTypes, } from './kept-machine-types.ts';
import {
  attemptsThatMeetTheNeeds,
  machineTypesThatMeetTheNeeds,
} from './machine-types-with-nested-virtualization.ts';
import type { GcloudProject, } from './runner.ts';
import type { GcloudMachineType, } from './types.ts';

export {
  GCLOUD_CUSTOM_MACHINE_PREMIUM,
  GCLOUD_CUSTOM_VM_TYPE,
  GCLOUD_MEBIBYTES_PER_GIBIBYTE,
  MODELS_TO_TRY,
  type GcloudCreateAttempt,
  type GcloudCreateOption,
  type GcloudCreatePlan,
  type GcloudCustomType,
  type GcloudProvisioningModel,
} from './create-size-types.ts';

//region Constants

/**
 Cloud NAT gateway published price per hour for one VM assigned, from
 `package/mvm/cli/doc/what-the-google-cloud-probe-measured.md` (Billed life,
 "Cloud NAT Public NAT prices").
 */
const GCLOUD_NAT_GATEWAY_USD_PER_HOUR_PER_VM = 0.0014;

/**
 Published price per hour of the external IP a public Cloud NAT gateway uses,
 from `package/mvm/cli/doc/what-the-google-cloud-probe-measured.md` (Billed
 life, "Cloud NAT Public NAT prices").
 */
const GCLOUD_NAT_EXTERNAL_ADDRESS_USD_PER_HOUR = 0.005;

/**
 Published hourly price of keeping one public Cloud NAT gateway and its
 external IP, the extra cost an option in a region without a standing pair pays.
 */
export const GCLOUD_NAT_PAIR_HOURLY_USD: number = GCLOUD_NAT_GATEWAY_USD_PER_HOUR_PER_VM
  + GCLOUD_NAT_EXTERNAL_ADDRESS_USD_PER_HOUR;

//endregion Constants

//region Candidate ordering

/**
 Orders two options cheapest first, with unpriced options after every priced one
 in their fallback sequence order and spot before standard on a tie.

 @returns comparator for `toSorted`

 @example
 ```ts
 const ordered = entries.toSorted(compareGcloudOptions).map(optionOf);
 ```
 */
function compareGcloudOptions({
  left,
  right,
}: {
  readonly left: GcloudOrderedOption;
  readonly right: GcloudOrderedOption;
},): number {
  if ((left.option
    .priceUsdPerHour
    !== undefined) && (right.option
      .priceUsdPerHour
      !== undefined)) {
    if (left.option
      .priceUsdPerHour
      !== right.option
        .priceUsdPerHour)
      return left.option
        .priceUsdPerHour
        - right.option
          .priceUsdPerHour;
    if (left.option
      .model
      !== right.option
        .model)
      return (left.option
        .model
        === 'SPOT') ? -1 : 1;
    return compareGcloudAttemptsBySize({
      left: left.option
        .attempt,
      right: right.option
        .attempt,
    },);
  }
  if (left.option
    .priceUsdPerHour
    !== undefined)
    return -1;
  if (right.option
    .priceUsdPerHour
    !== undefined)
    return 1;
  return left.order - right.order;
}

/**
 One create option paired with its fallback sequence number.
 */
type GcloudOrderedOption = {
  readonly option: GcloudCreateOption;
  readonly order: number;
};

//endregion Candidate ordering

//region Options and plan

/**
 Expands ordered attempts into the priced options of every model, sorted cheapest
 first.

 @param attempts - attempts in fallback order

 @param model - pinned provisioning model, or undefined to try both models

 @returns ordered options

 @example
 ```ts
 const options = gcloudOptionsOfAttempts({ attempts });
 ```
 */
export function gcloudOptionsOfAttempts({
  attempts,
  model,
}: {
  readonly attempts: readonly GcloudCreateAttempt[];
  readonly model?: GcloudProvisioningModel;
},): readonly GcloudCreateOption[] {
  /**
   Models that may be asked for, in fallback order.
   */
  const models = (model === undefined) ? MODELS_TO_TRY : [model,];
  /**
   Options paired with their fallback sequence number.
   */
  const entries: GcloudOrderedOption[] = [];
  for (const attempt of attempts) {
    for (const candidateModel of models) {
      /**
       Hourly rate of this model from the attempt's price row, when present.
       */
      const machineUsdPerHour = (candidateModel === 'SPOT')
        ? attempt.priceRow
          ?.spotUsdPerHour
        : attempt.priceRow
          ?.standardUsdPerHour;
      /**
       Hourly rate of the attempt's graphics card for this model, when one is
       attached and the price list carries its rate.
       */
      const graphicsCardUsdPerHour = attempt.graphicsCard === undefined
        ? undefined
        : ((candidateModel === 'SPOT')
          ? attempt.graphicsCard
            .spotUsdPerHour
          : attempt.graphicsCard
            .standardUsdPerHour);
      /**
       Hourly rate of the whole offer: machine plus any card, absent when either
       part is unpriced.
       */
      const priceUsdPerHour = ((machineUsdPerHour === undefined)
        || ((attempt.graphicsCard !== undefined) && (graphicsCardUsdPerHour === undefined)))
        ? undefined
        : machineUsdPerHour + (attempt.graphicsCard === undefined
          ? 0
          : (graphicsCardUsdPerHour ?? 0)
            * attempt.graphicsCard
              .count);
      entries.push({
        option: {
          attempt,
          model: candidateModel,
          ...((graphicsCardUsdPerHour === undefined) ? {} : { graphicsCardUsdPerHour, }),
          ...((priceUsdPerHour === undefined) ? {} : { priceUsdPerHour, }),
        },
        order: entries.length,
      },);
    }
  }
  return entries
    .toSorted(function compare(
      left,
      right,
    ) {
      return compareGcloudOptions({
        left,
        right,
      },);
    },)
    .map(function optionOf(entry,) {
      return entry.option;
    },);
}

/**
 Orders priced options by their hourly price plus the hourly cost of making a
 Cloud NAT pair when the region has none standing, keeping every unpriced option
 after the priced ones in its existing order. Options in a region that already
 has the pair therefore come first when their price is close enough.

 @param options - already price-ordered options

 @param standingPairRegions - regions with a standing pair, or undefined when
 this route needs no pair

 @returns options in effective hourly cost order

 @example
 ```ts
 const ordered = orderGcloudOptionsByStandingNatPairs({ options, standingPairRegions: new Set(['us-central1']) });
 ```
 */
export function orderGcloudOptionsByStandingNatPairs({
  options,
  standingPairRegions,
}: {
  readonly options: readonly GcloudCreateOption[];
  readonly standingPairRegions?: ReadonlySet<string>;
},): readonly GcloudCreateOption[] {
  if (standingPairRegions === undefined)
    return options;
  return options.toSorted(function compareWithPairCost(
    left,
    right,
  ) {
    /**
     Hourly price of the left option, when priced.
     */
    const leftPrice = left.priceUsdPerHour;
    /**
     Hourly price of the right option, when priced.
     */
    const rightPrice = right.priceUsdPerHour;
    if ((leftPrice === undefined) && (rightPrice === undefined))
      return 0;
    if (leftPrice === undefined)
      return 1;
    if (rightPrice === undefined)
      return -1;
    /**
     Attempt of the left option.
     */
    const { attempt: leftAttempt, } = left;
    /**
     Region of the left option.
     */
    const { region: leftRegion, } = leftAttempt;
    /**
     Attempt of the right option.
     */
    const { attempt: rightAttempt, } = right;
    /**
     Region of the right option.
     */
    const { region: rightRegion, } = rightAttempt;
    /**
     Whether the left option's region already has a standing pair.
     */
    const leftHasPair = standingPairRegions.has(leftRegion,);
    /**
     Whether the right option's region already has a standing pair.
     */
    const rightHasPair = standingPairRegions.has(rightRegion,);
    /**
     Extra hourly pair cost of the left option, zero when its region has one.
     */
    const leftPairCost = leftHasPair
      ? 0
      : GCLOUD_NAT_PAIR_HOURLY_USD;
    /**
     Extra hourly pair cost of the right option, zero when its region has one.
     */
    const rightPairCost = rightHasPair
      ? 0
      : GCLOUD_NAT_PAIR_HOURLY_USD;
    return (leftPrice + leftPairCost) - (rightPrice + rightPairCost);
  },);
}

/**
 Moves the options in a lost machine's zone or region behind every other
 option, so the next start asks another place first.

 @param lostPlace - zone or region of the machine taken away, when known

 @param options - options in their order

 @returns options with those of the lost place last

 @example
 ```ts
 const ordered = optionsWithLostPlaceLast({ lostPlace: 'us-central1-a', options });
 ```
 */
export function optionsWithLostPlaceLast({
  lostPlace,
  options,
}: {
  readonly lostPlace?: string;
  readonly options: readonly GcloudCreateOption[];
},): readonly GcloudCreateOption[] {
  if ((lostPlace === undefined) || (lostPlace === ''))
    return options;
  /**
   Options outside the lost place.
   */
  const elsewhere: GcloudCreateOption[] = [];
  /**
   Options inside the lost place.
   */
  const here: GcloudCreateOption[] = [];
  for (const option of options) {
    /**
     Zone and region this option asks in.
     */
    const {
      attempt: {
        region,
        zone,
      },
    } = option;
    if ((zone === lostPlace) || (region === lostPlace))
      here.push(option,);
    else
      elsewhere.push(option,);
  }
  return [
    ...elsewhere,
    ...here,
  ];
}

/**
 Resolves which zone, machine type and model options one Google Cloud create
 tries, reading the machine types offered in the selected zones.

 @param named - machine type the caller named, or `''` to choose by floors

 @param needs - needs the job declared; one for `kvm` leaves out every machine
 type whose guest has no `/dev/kvm` and asks for nested virtualization

 @param overrideOptions - how a caller names a type outright, for the refusal

 @param prices - Google Cloud price list answer read at the choice

 @param project - project the commands run in

 @param request - floors the caller wrote

 @param model - pinned provisioning model, or omitted to try spot then standard

 @param types - offered machine types, from the kept answer or gcloud when
 omitted

 @param zones - ordered selected zone names

 @returns the ordered plan

 @throws Error when a named type is offered in no selected zone, or no type
 that fits meets the needs

 @example
 ```ts
 const plan = await chooseGcloudCreatePlan({ named: '', overrideOptions: '--server-type or MVM_GCLOUD_MACHINE_TYPE', prices, project, request: {}, zones });
 ```
 */
export async function chooseGcloudCreatePlan({
  architecture,
  model,
  named,
  needs = [],
  overrideOptions,
  prices,
  project,
  request,
  types,
  zones,
}: {
  readonly architecture?: string;
  readonly named: string;
  readonly overrideOptions: string;
  readonly prices: GcloudPriceListRead;
  readonly project: GcloudProject;
  readonly request: SizeRequest;
  readonly model?: GcloudProvisioningModel;
  readonly needs?: readonly VirtualMachineNeed[];
  readonly types?: readonly GcloudMachineType[];
  readonly zones: readonly string[];
},): Promise<GcloudCreatePlan> {
  /**
   Machine types offered in the selected zones, or the caller's stand-in list,
   without those that cannot meet a declared need.
   */
  const offered = machineTypesThatMeetTheNeeds({
    named,
    needs,
    types: types ?? (await gcloudMachineTypes({
      wanted: (named === '') ? [] : [{ name: named, },],
      project,
      zones,
    },)),
  },);
  /**
   Types grouped by the zone offering them.
   */
  const grouped = gcloudTypesByZone(offered,);
  if (named !== '') {
    /**
     Attempts in zones offering the named type.
     */
    const attempts = namedTypeAttempts({
      grouped,
      named,
      prices,
      zones,
    },);
    if (attempts.length === 0) {
      throw new Error(
        `no Google Cloud machine type is named "${named}" in ${zones.join(', ',)}; name another type with ${overrideOptions} or drop it and let the floors choose`,
      );
    }
    return {
      bootDiskGb: GCLOUD_BOOT_DISK_SIZE_GB,
      floors: {
        fromDefault: false,
        request: {},
      },
      named: true,
      options: gcloudOptionsOfAttempts({
        attempts: attemptsThatMeetTheNeeds({
          attempts,
          needs,
          prices,
        },),
        ...((model === undefined) ? {} : { model, }),
      },),
    };
  }
  /**
   Floors in effect, the default's 4 vCPUs and 8 GiB when the caller wrote
   neither number.
   */
  const floors = floorsInEffect({
    named: false,
    request,
  },);
  /**
   Least disk asked for, or the backend default when none was asked.
   */
  const { diskGiB = GCLOUD_BOOT_DISK_SIZE_GB, } = floors.request;
  return {
    bootDiskGb: Math.max(
      diskGiB,
      GCLOUD_BOOT_DISK_SIZE_GB,
    ),
    floors,
    named: false,
    options: gcloudOptionsOfAttempts({
      attempts: attemptsThatMeetTheNeeds({
        attempts: floorAttempts({
          ...(architecture === undefined ? {} : { architecture, }),
          floors,
          grouped,
          prices,
          zones,
        },),
        needs,
        prices,
      },),
      ...((model === undefined) ? {} : { model, }),
    },),
  };
}

//endregion Options and plan
