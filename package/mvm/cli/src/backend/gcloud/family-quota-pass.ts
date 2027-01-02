/**
 State of one pass over Google Cloud's priced create options: the
 family-and-region quotas this pass has had refused, and how many later options
 it left out because of them.

 A refusal names one quota metric and one region. Later options of the refused
 option's machine family in that region asking for at least as many processors
 belong to that full quota and are left out for the rest of the pass. A metric
 naming preemptible CPUs covers spot options only; the metric decides that, not
 a table of machine families. A refusal whose limit is zero leaves out every
 option of that family and region whatever its size or model, and stays refused
 across later passes of the same command, because no wait can free it. Every
 other refusal is forgotten after a wait, so a wait asks those options again.

 @module
 */

import type {
  GcloudCreateAttempt,
  GcloudCreateOption,
} from './create-size.ts';
import type { GcloudRegionQuotaRefusal, } from './failure.ts';

//region Types

/**
 One family-and-region quota refused in a pass, with the smallest processor
 count that was refused.
 */
export type GcloudRefusedFamilyQuota = {
  /**
   Lower-cased machine family of the refused option, such as `c3`.
   */
  readonly family: string;
  /**
   Region the refusal named, or the refused option's own region when absent.
   */
  readonly region: string;
  /**
   Whether the refusal named the preemptible quota, covering spot options only.
   */
  readonly spotOnly: boolean;
  /**
   Virtual CPUs the refused option asked for.
   */
  readonly vcpus: number;
  /**
   Whether the region has no external address left, which leaves out every
   option of that region whatever its family and size.
   */
  readonly wholeRegion: boolean;
  /**
   Whether the refusal named a limit of zero, which leaves out every option of
   that family in that region whatever its size or model and lasts for the rest
   of the command, because no wait can free it.
   */
  readonly zeroLimit: boolean;
};

/**
 State a pass keeps across its ordered options.
 */
export type GcloudFamilyQuotaPass = {
  /**
   Family-and-region quotas refused so far in this pass.
   */
  refused: GcloudRefusedFamilyQuota[];
  /**
   Options this pass left out because their family-and-region quota was full.
   */
  leftOut: number;
};

//endregion Types

//region Pass state

/**
 Name of the quota that counts the external addresses in use in one region.
 */
const ADDRESS_QUOTA = 'IN_USE_ADDRESSES';

/**
 Starts one new pass with no refused quota and no left-out option.

 @returns fresh pass state

 @example
 ```ts
 const pass = emptyGcloudFamilyQuotaPass();
 ```
 */
export function emptyGcloudFamilyQuotaPass(): GcloudFamilyQuotaPass {
  return {
    leftOut: 0,
    refused: [],
  };
}

/**
 Reads the machine family from a Google Cloud machine type name.

 @param machineType - predefined or custom machine type name, such as `c3-highcpu-22`

 @returns lower-cased family before the first hyphen, such as `c3`

 @example
 ```ts
 gcloudMachineFamilyOf('c3-highcpu-22'); // 'c3'
 ```
 */
export function gcloudMachineFamilyOf(machineType: string,): string {
  /**
   Position of the first hyphen separating family from size category.
   */
  const separator = machineType.indexOf('-',);
  /**
   Family part of the machine type.
   */
  const family = (separator === (-1))
    ? machineType
    : machineType.slice(
      0,
      separator,
    );
  return family.toLowerCase();
}

/**
 Builds the refused family-and-region quota entry one refusal adds.

 @param attempt - zone and machine type attempt that was refused

 @param quota - quota metric and region the refusal named

 @returns the refused quota entry
 */
function refusedFamilyQuotaOf({
  attempt,
  quota,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly quota: GcloudRegionQuotaRefusal;
},): GcloudRefusedFamilyQuota {
  return {
    family: gcloudMachineFamilyOf(attempt.machineType,),
    region: (quota.region === '') ? attempt.region : quota.region,
    spotOnly: quota.metric
      .toLowerCase()
      .includes('preemptible',),
    vcpus: attempt.vcpus,
    wholeRegion: quota.metric
      .toUpperCase()
      .includes(ADDRESS_QUOTA,),
    zeroLimit: quota.zeroLimit === true,
  };
}

/**
 Records a family-and-region quota refusal against one pass.

 @param attempt - zone and machine type attempt that was refused

 @param pass - state of the current pass

 @param quota - quota metric and region the refusal named

 @example
 ```ts
 recordGcloudFamilyQuotaRefused({ attempt, pass, quota: { metric: 'C3_CPUS', region: 'us-central1' } });
 ```
 */
export function recordGcloudFamilyQuotaRefused({
  attempt,
  pass,
  quota,
}: {
  readonly attempt: GcloudCreateAttempt;
  readonly pass: GcloudFamilyQuotaPass;
  readonly quota: GcloudRegionQuotaRefusal;
},): void {
  pass.refused
    .push(refusedFamilyQuotaOf({
      attempt,
      quota,
    },),);
}

/**
 Whether one option belongs to a refused family-and-region quota and is left
 out for the rest of the pass.

 @param option - later priced option in the same pass

 @param refused - quota refused earlier in the pass

 @returns whether the option asks the same family, region and at least as many
 processors, under the same model scope

 @example
 ```ts
 optionIsLeftOutByGcloudFamilyQuota({ option, refused });
 ```
 */
export function optionIsLeftOutByGcloudFamilyQuota({
  option,
  refused,
}: {
  readonly option: GcloudCreateOption;
  readonly refused: GcloudRefusedFamilyQuota;
},): boolean {
  /**
   Zone and machine type attempt of the later option.
   */
  const { attempt, } = option;
  if (attempt.region !== refused.region)
    return false;
  if (refused.wholeRegion)
    return true;
  if (gcloudMachineFamilyOf(attempt.machineType,) !== refused.family)
    return false;
  if (refused.zeroLimit)
    return true;
  if (attempt.vcpus < refused.vcpus)
    return false;
  if (refused.spotOnly && (option.model !== 'SPOT'))
    return false;
  return true;
}

/**
 Whether any quota refused in this pass leaves one option out.

 @param option - later priced option in the pass

 @param refused - quotas refused so far in the current pass

 @returns whether the option is left out for the rest of the pass

 @example
 ```ts
 gcloudFamilyQuotaLeavesOptionOut({ option, refused });
 ```
 */
export function gcloudFamilyQuotaLeavesOptionOut({
  option,
  refused,
}: {
  readonly option: GcloudCreateOption;
  readonly refused: readonly GcloudRefusedFamilyQuota[];
},): boolean {
  return refused
    .some(function matches(refusedQuota,) {
      return optionIsLeftOutByGcloudFamilyQuota({
        option,
        refused: refusedQuota,
      },);
    },);
}

/**
 Finds the option one pass asks next after a family-and-region quota refusal,
 skipping options that refusal and earlier refusals leave out.

 @param option - option the quota refused

 @param options - ordered options of the pass

 @param pass - state of the current pass

 @param quota - quota metric and region the refusal named

 @returns next option the pass asks, or an empty object when none is left in
 this pass

 @throws Error when the refused option is not in the ordered options

 @example
 ```ts
 const { nextOption, } = nextGcloudOptionAfterFamilyQuotaRefusal({ option, options, pass, quota });
 ```
 */
export function nextGcloudOptionAfterFamilyQuotaRefusal({
  option,
  options,
  pass,
  quota,
}: {
  readonly option: GcloudCreateOption;
  readonly options: readonly GcloudCreateOption[];
  readonly pass: GcloudFamilyQuotaPass;
  readonly quota: GcloudRegionQuotaRefusal;
},): { readonly nextOption?: GcloudCreateOption; } {
  /**
   Position of the refused option in the ordered options.
   */
  const optionIndex = options.indexOf(option,);
  if (optionIndex === (-1))
    throw new Error('the refused option is not in the ordered options of this pass',);
  /**
   Quotas refused in this pass, including this refusal.
   */
  const refused = [
    ...pass.refused,
    refusedFamilyQuotaOf({
      attempt: option.attempt,
      quota,
    },),
  ];
  for (const candidate of options.slice(optionIndex + 1,)) {
    if (!gcloudFamilyQuotaLeavesOptionOut({
      option: candidate,
      refused,
    },)) {
      return { nextOption: candidate, };
    }
  }
  return {};
}

/**
 Clears what a wait may clear from a pass: its left-out count and every refused
 quota whose limit was above zero or could not be read. A quota whose limit is
 zero stays refused for the rest of the command, because no wait can free it.

 @param pass - state of the pass that just ended in a wait

 @example
 ```ts
 clearGcloudFamilyQuotaPassAfterWait(pass);
 ```
 */
export function clearGcloudFamilyQuotaPassAfterWait(pass: GcloudFamilyQuotaPass,): void {
  pass.leftOut = 0;
  pass.refused = pass.refused
    .filter(function zeroLimit(refused,) {
      return refused.zeroLimit;
    },);
}

//endregion Pass state
