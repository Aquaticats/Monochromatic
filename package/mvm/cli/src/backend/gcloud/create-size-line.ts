/**
 Writing the line a Google Cloud create prints about the machine type,
 provisioning model, zone, pinned rate read date and hourly price, and telling
 whether a custom type needs the extended ratio flag.

 @module
 */

import {
  describeFloors,
  type SizeFloors,
} from '../size-request.ts';
import {
  GCLOUD_CUSTOM_MACHINE_PREMIUM,
  GCLOUD_MEBIBYTES_PER_GIBIBYTE,
  type GcloudCreateAttempt,
  type GcloudCustomType,
  type GcloudProvisioningModel,
} from './create-size.ts';
import { gcloudPriceListClause, } from './price-rows.ts';

//region Constants

/**
 Widest memory-to-vCPU ratio a custom type holds without `--custom-extensions`,
 in gibibytes per virtual CPU, from `--custom-extensions` in `gcloud compute
 instances create --help` of 596.0.1, which describes extended custom types as
 allowing the ratio to exceed the standard limitations.
 */
const MAX_STANDARD_CUSTOM_MEMORY_PER_VCPU = 8;

/**
 Narrowest memory-to-vCPU ratio a custom type holds without `--custom-extensions`,
 in gibibytes per virtual CPU, from the same help text.
 */
const MIN_STANDARD_CUSTOM_MEMORY_PER_VCPU = 0.5;

//endregion Constants

//region Custom type

/**
 Builds the custom machine type's displayed name from its series and dimensions.

 @param custom - custom dimensions and series

 @returns Compute Engine's custom machine type name, as `<series>-custom-<vcpus>-<memoryMb>`

 @example
 ```ts
 customMachineTypeName({ memoryGiB: 8, vcpus: 4, vmType: 'e2' }); // 'e2-custom-4-8192'
 ```
 */
export function customMachineTypeName(custom: GcloudCustomType,): string {
  /**
   Memory in mebibytes, which the custom machine type name carries.
   */
  const memoryMiB = custom.memoryGiB * GCLOUD_MEBIBYTES_PER_GIBIBYTE;
  return `${custom.vmType}-custom-${String(custom.vcpus,)}-${String(memoryMiB,)}`;
}

/**
 Whether a custom type needs `--custom-extensions` because its memory-to-vCPU
 ratio lies outside the standard range.

 @param custom - custom dimensions and series

 @returns whether the ratio exceeds the standard limits

 @example
 ```ts
 customNeedsExtensions({ memoryGiB: 64, vcpus: 4, vmType: 'e2' }); // true
 ```
 */
export function customNeedsExtensions(custom: GcloudCustomType,): boolean {
  /**
   Gibibytes per virtual CPU the custom type asks for.
   */
  const ratio = custom.memoryGiB / custom.vcpus;
  return (ratio > MAX_STANDARD_CUSTOM_MEMORY_PER_VCPU)
    || (ratio < MIN_STANDARD_CUSTOM_MEMORY_PER_VCPU);
}

//endregion Custom type

//region Size line

/**
 The price clause one create line prints for an attempt and provisioning model.

 @param attempt - the attempt being made

 @param model - provisioning model the create asked for

 @returns the price clause, including the pinned read date

 @example
 ```ts
 const clause = gcloudPriceClause({ attempt, model: 'SPOT' });
 ```
 */
function gcloudPriceClause({
  attempt,
  model,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly model: GcloudProvisioningModel;
},): string {
  /**
   Clause naming the price list and its read date or fallback.
   */
  const listClause = gcloudPriceListClause(attempt.priceList,);
  /**
   The machine and card clauses together, saying what an hour costs.
   */
  const cardClause = (function graphicsCardPrice(): string {
    /**
     Card attached to the machine, when the job needs one.
     */
    const card = attempt.graphicsCard;
    if (card === undefined)
      return '';
    /**
     Hourly price of one card for this option's model.
     */
    const cardUsd = (model === 'SPOT') ? card.spotUsdPerHour : card.standardUsdPerHour;
    /**
     Hourly price of the machine alone for this option's model.
     */
    const machineUsd = (model === 'SPOT')
      ? attempt.priceRow
        ?.spotUsdPerHour
      : attempt.priceRow
        ?.standardUsdPerHour;
    /**
     Word the price list uses for the model.
     */
    const modelWord = (model === 'SPOT') ? 'spot' : 'standard';
    if (cardUsd === undefined) {
      return ` plus ${String(card.count,)} ${card.type} graphics card${(card.count === 1) ? '' : 's'} whose ${modelWord} price is not in the ${listClause}`;
    }
    /**
     Hourly price of all cards attached to the machine.
     */
    const cardTotal = cardUsd * card.count;
    /**
     Sentence adding the machine-and-card total, empty when the machine is unpriced.
     */
    const totalClause = (machineUsd === undefined)
      ? ''
      : `, ${String(machineUsd + cardTotal,)} USD per hour for the machine and card together`;
    return ` plus ${String(card.count,)} ${card.type} graphics card${(card.count === 1) ? '' : 's'} at ${String(cardUsd,)} USD per hour each (${modelWord}), ${String(cardTotal,)} USD per hour for the card${totalClause}`;
  })();
  if (attempt.custom !== undefined) {
    return `custom machine types carry a ${String(GCLOUD_CUSTOM_MACHINE_PREMIUM * 100,)}% premium over the predefined on-demand rate for the family (published custom-machine formula read on 2026-12-19); ${listClause} carries no custom hourly figure, and its read date is named there, excluding tax${cardClause}`;
  }
  if (attempt.priceRow === undefined) {
    return `the price was not read for this machine type in ${attempt.region} in the ${listClause}, excluding tax${cardClause}`;
  }
  /**
   Stale-list clause, empty when the row came from a current list.
   */
  const staleClause = (attempt.priceRow
    .priceStatus
    === 'stale')
    ? ` (stale copy used: ${attempt.priceRow
      .priceReason
      ?? 'refresh failed'})`
    : '';
  if (model === 'SPOT') {
    if (attempt.priceRow
      .spotUsdPerHour
      === undefined) {
      return `the spot price is not in the ${listClause}, excluding tax${cardClause}`;
    }
    return `${String(attempt.priceRow
      .spotUsdPerHour,)} USD per hour at the spot rate read on ${attempt.priceRow
        .readOn} from the ${listClause}${staleClause}${cardClause}, excluding tax`;
  }
  if (attempt.priceRow
    .standardUsdPerHour
    === undefined) {
    return `the standard price is not in the ${listClause}, excluding tax${cardClause}`;
  }
  return `${String(attempt.priceRow
    .standardUsdPerHour,)} USD per hour at the standard rate read on ${attempt.priceRow
      .readOn} from the ${listClause}${staleClause}${cardClause}, excluding tax`;
}

/**
 Builds the one line a create logs for the machine it is making: the type, the
 provisioning model, the zone and region, the pinned rate read date and the
 hourly figure when one is pinned.

 @param attempt - zone and type attempt being made

 @param floors - floors in effect, or empty for a named type

 @param fullName - full machine name with mvm's prefix

 @param model - provisioning model being asked for

 @returns the size line

 @example
 ```ts
 describeGcloudCreate({ attempt, floors: plan.floors, fullName: 'mvm-dev', model: 'SPOT' });
 ```
 */
export function describeGcloudCreate({
  attempt,
  floors,
  fullName,
  model,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly floors: SizeFloors;
  readonly fullName: string;
  readonly model: GcloudProvisioningModel;
},): string {
  /**
   The floors clause, present only when the floors chose the type.
   */
  const floorsClause = (((floors.request
    .vcpus
    === undefined) && (floors.request
      .memoryGiB
      === undefined))
    ? ''
    : ` for ${describeFloors(floors,)}`);
  return `creating ${fullName} on Google Cloud as ${attempt.machineType} (${String(attempt.vcpus,)} vCPUs, ${
    String(attempt.memoryGiB,)
  } GiB) in ${attempt.zone} (${attempt.region}) with provisioning model ${model}${floorsClause}: ${
    gcloudPriceClause({
      attempt,
      model,
    },)
  }`;
}

//endregion Size line
