/**
 Constants and types of the Google Cloud create plan: the custom machine
 series and premium, the provisioning models, one zone and type attempt, one
 priced option, and the ordered plan.

 @module
 */

import type { SizeFloors, } from '../size-request.ts';
import type { GcloudPriceRow, } from './config.ts';
import type { GcloudPriceListInfo, } from './price-rows.ts';

//region Constants

/**
 Custom machine series this backend makes: E2, whose standard catalog rate is
 the cheapest average family offered, and which `gcloud compute instances create
 --help` of 596.0.1 names among the accepted `--custom-vm-type` series.

 The 5% on-demand premium over predefined types is the published custom-machine
 rule recorded in `doc/planning/google-cloud-in-place-of-beam.md`
 ("Machine types and sizes"), read on 2026-12-19.
 */
export const GCLOUD_CUSTOM_VM_TYPE: string = 'e2';

/**
 Custom-machine price premium over the predefined on-demand rate, as a fraction,
 from the published custom-machine rule of 2026-12-19
 (`doc/planning/google-cloud-in-place-of-beam.md`, "Machine types and sizes").
 */
export const GCLOUD_CUSTOM_MACHINE_PREMIUM: number = 0.05;

/**
 Outstanding provisioning models, in the order a create tries them when prices
 are equal or unreadable.
 */
export type GcloudProvisioningModel = 'SPOT' | 'STANDARD';

/**
 Mebibytes in one gibibyte, for the custom machine type's name and memory flag.
 */
export const GCLOUD_MEBIBYTES_PER_GIBIBYTE: number = 1_024;

/**
 The provisioning models a create tries, spot first and standard next.
 */
export const MODELS_TO_TRY: readonly GcloudProvisioningModel[] = [
  'SPOT',
  'STANDARD',
];

//endregion Constants

//region Types

/**
 The custom machine type one create attempt asks for, or absent for a predefined
 type.

 @example
 ```ts
 const custom: GcloudCustomType = { memoryGiB: 32, vcpus: 4, vmType: 'e2' };
 ```
 */
export type GcloudCustomType = {
  /**
   Base series named to `--custom-vm-type`.
   */
  readonly vmType: string;
  /**
   Virtual CPUs the custom type has.
   */
  readonly vcpus: number;
  /**
   Memory the custom type has, in gibibytes.
   */
  readonly memoryGiB: number;
};

/**
 One zone and machine type attempt, with the price row the Google Cloud price
 list gives its region and the price-list facts for unpriced lines.

 @example
 ```ts
 const attempt: GcloudCreateAttempt = { ... };
 ```
 */
export type GcloudCreateAttempt = {
  /**
   Zone this attempt creates in.
   */
  readonly zone: string;
  /**
   Region the zone belongs to.
   */
  readonly region: string;
  /**
   Machine type name shown on the line; for a custom type the custom name.
   */
  readonly machineType: string;
  /**
   Architecture the machine type needs, such as `X86_64` or `ARM64`.
   */
  readonly architecture?: string;
  /**
   Custom machine type dimensions, or absent for a predefined type.
   */
  readonly custom?: GcloudCustomType;
  /**
   Virtual CPUs the machine has.
   */
  readonly vcpus: number;
  /**
   Memory the machine has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Boot disk type the machine type accepts.
   */
  readonly bootDiskType: 'hyperdisk-balanced' | 'pd-balanced';
  /**
   Price row for this machine type and region, or absent when the list prices neither model.
   */
  readonly priceRow?: GcloudPriceRow;
  /**
   Facts about the price list this attempt's line names.
   */
  readonly priceList: GcloudPriceListInfo;
  /**
   Whether the machine is asked to let a virtual machine run inside it, which
   gives its guest a `/dev/kvm`; absent for a job that does not need one.
   */
  readonly nestedVirtualization?: true;
  /**
   Graphics card attached to the machine, absent for a job that needs none.
   */
  readonly graphicsCard?: {
    readonly type: string;
    readonly count: number;
    readonly spotUsdPerHour?: number;
    readonly standardUsdPerHour?: number;
  };
};

/**
 One priced create option: a zone and machine type attempt on one provisioning
 model.

 @example
 ```ts
 const option: GcloudCreateOption = { attempt, model: 'SPOT', priceUsdPerHour: 0.02964 };
 ```
 */
export type GcloudCreateOption = {
  /**
   Zone and machine type attempt.
   */
  readonly attempt: GcloudCreateAttempt;
  /**
   Provisioning model the option asks Google Cloud for.
   */
  readonly model: GcloudProvisioningModel;
  /**
   Hourly rate the price list gives this option (machine plus any graphics
   card), or absent when unpriced.
   */
  readonly priceUsdPerHour?: number;
  /**
   Hourly rate of the graphics card alone for this option's model, when the job
   needs one and the list prices it.
   */
  readonly graphicsCardUsdPerHour?: number;
};

/**
 The ordered create plan for one request: its floors and every priced option in
 the order a create tries them.

 @example
 ```ts
 const plan = await chooseGcloudCreatePlan({ ... });
 ```
 */
export type GcloudCreatePlan = {
  /**
   Boot disk size in gibibytes the create asks Google Cloud for.
   */
  readonly bootDiskGb: number;
  /**
   Floors in effect, saying whether the default set them.
   */
  readonly floors: SizeFloors;
  /**
   Whether the caller named a machine type outright.
   */
  readonly named: boolean;
  /**
   Ordered create options, never empty.
   */
  readonly options: readonly GcloudCreateOption[];
};

//endregion Types
