/**
 Controls for one pass over Google Cloud's priced create options: a refused
 family-and-region quota leaves out later options of that family and region
 asking at least as many processors, keeps smaller sizes and other families and
 regions, and a preemptible quota leaves out spot options only.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  emptyGcloudFamilyQuotaPass,
  gcloudFamilyQuotaLeavesOptionOut,
  gcloudFamilyQuotaLeftOutLine,
  gcloudMachineFamilyOf,
  nextGcloudOptionAfterFamilyQuotaRefusal,
  optionIsLeftOutByGcloudFamilyQuota,
  recordGcloudFamilyQuotaRefused,
  type GcloudCreateOption,
  type GcloudProvisioningModel,
} from '../../../dist/final/node/index.mjs';

//region Helpers

/**
 Builds one priced option for a pass fixture.

 @param machineType - machine type of the option

 @param memoryGiB - memory of the option in gibibytes

 @param model - provisioning model of the option

 @param region - region of the option

 @param vcpus - virtual CPUs of the option

 @param zone - zone of the option

 @returns the priced option
 */
function optionOf({
  machineType,
  memoryGiB,
  model,
  region,
  vcpus,
  zone,
}: {
  readonly machineType: string;
  readonly memoryGiB: number;
  readonly model: GcloudProvisioningModel;
  readonly region: string;
  readonly vcpus: number;
  readonly zone: string;
},): GcloudCreateOption {
  return {
    attempt: {
      bootDiskType: 'pd-balanced',
      machineType,
      memoryGiB,
      priceList: {
        readOn: '2026-12-19',
        status: 'current',
      },
      region,
      vcpus,
      zone,
    },
    model,
  };
}

//endregion Helpers

await describe({
  name: 'Google Cloud family quota pass',
  children: [
    it({
      name: 'reads the machine family before the first hyphen of a machine type',
      fn: async () => {
        expect(gcloudMachineFamilyOf('c3-highcpu-22',),).toBe('c3',);
        expect(gcloudMachineFamilyOf('e2-custom-4-4096',),).toBe('e2',);
      },
    },),
    it({
      name: 'leaves out larger or equal options of the refused family and region and keeps a smaller size asked',
      fn: async () => {
        /**
         Pass state after C3_CPUS refused one 22-vCPU c3 option in us-central1.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        /**
         The option the quota refused.
         */
        const refusedOption = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-a',
        },);
        recordGcloudFamilyQuotaRefused({
          attempt: refusedOption.attempt,
          pass,
          quota: {
            metric: 'C3_CPUS',
            region: 'us-central1',
          },
        },);
        /**
         Another zone and size of the same family in the same region.
         */
        const sameSizeElsewhere = optionOf({
          machineType: 'c3-standard-22',
          memoryGiB: 88,
          model: 'STANDARD',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-b',
        },);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: sameSizeElsewhere,
          refused: pass.refused,
        },),).toBe(true,);
        /**
         A smaller size of the same family in the same region.
         */
        const smaller = optionOf({
          machineType: 'c3-highcpu-8',
          memoryGiB: 16,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 8,
          zone: 'us-central1-a',
        },);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: smaller,
          refused: pass.refused,
        },),).toBe(false,);
        /**
         The same family in another region.
         */
        const otherRegion = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'europe-west1',
          vcpus: 22,
          zone: 'europe-west1-a',
        },);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: otherRegion,
          refused: pass.refused,
        },),).toBe(false,);
        /**
         Another family in the same region.
         */
        const otherFamily = optionOf({
          machineType: 'e2-standard-22',
          memoryGiB: 88,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-a',
        },);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: otherFamily,
          refused: pass.refused,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'leaves out every option of a region without a free external address, whatever its family and size',
      fn: async () => {
        /**
         Pass state after the address quota of us-central1 refused one option.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        /**
         The option the quota refused.
         */
        const refusedOption = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-a',
        },);
        /**
         A smaller machine of another family in the same region.
         */
        const sameRegion = optionOf({
          machineType: 'e2-standard-4',
          memoryGiB: 16,
          model: 'STANDARD',
          region: 'us-central1',
          vcpus: 4,
          zone: 'us-central1-b',
        },);
        /**
         The refused type in the next region.
         */
        const nextRegion = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-west4',
          vcpus: 22,
          zone: 'us-west4-a',
        },);
        expect(nextGcloudOptionAfterFamilyQuotaRefusal({
          option: refusedOption,
          options: [refusedOption, sameRegion, nextRegion,],
          pass,
          quota: {
            metric: 'IN_USE_ADDRESSES',
            region: 'us-central1',
          },
        },),).toEqual({ nextOption: nextRegion, },);
      },
    },),
    it({
      name: 'leaves out spot options only when the refusal named the preemptible quota',
      fn: async () => {
        /**
         Pass state after PREEMPTIBLE_CPUS refused one 22-vCPU spot c3 option.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        recordGcloudFamilyQuotaRefused({
          attempt: optionOf({
            machineType: 'c3-highcpu-22',
            memoryGiB: 44,
            model: 'SPOT',
            region: 'us-central1',
            vcpus: 22,
            zone: 'us-central1-a',
          },).attempt,
          pass,
          quota: {
            metric: 'PREEMPTIBLE_CPUS',
            region: 'us-central1',
          },
        },);
        /**
         Refused family and region quota entry.
         */
        const { refused, } = pass;
        expect(refused,).toHaveLength(1,);
        /**
         Refused entry read from the pass.
         */
        const refusedEntry = refused.at(0,);
        if (refusedEntry === undefined)
          throw new Error('the refusal was not recorded in the pass',);
        /**
         Another spot option of that family and region at the same size.
         */
        const spot = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-b',
        },);
        /**
         A standard option of that family and region at the same size.
         */
        const standard = optionOf({
          machineType: 'c3-standard-22',
          memoryGiB: 88,
          model: 'STANDARD',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-b',
        },);
        expect(optionIsLeftOutByGcloudFamilyQuota({
          option: spot,
          refused: refusedEntry,
        },),).toBe(true,);
        expect(gcloudFamilyQuotaLeavesOptionOut({
          option: standard,
          refused: pass.refused,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'returns the later option of another region after skipping options this refusal and earlier refusals leave out',
      fn: async () => {
        /**
         Pass state holding an earlier refusal of the e2 family in us-central1.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        recordGcloudFamilyQuotaRefused({
          attempt: optionOf({
            machineType: 'e2-standard-22',
            memoryGiB: 88,
            model: 'SPOT',
            region: 'us-central1',
            vcpus: 22,
            zone: 'us-central1-a',
          },).attempt,
          pass,
          quota: {
            metric: 'E2_CPUS',
            region: 'us-central1',
          },
        },);
        /**
         The option the new C3_CPUS refusal stands for.
         */
        const refusedOption = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-a',
        },);
        /**
         Later options: one of the newly refused family, one of the earlier
         refused family, then one in another region.
         */
        const options = [
          refusedOption,
          optionOf({
            machineType: 'c3-standard-22',
            memoryGiB: 88,
            model: 'SPOT',
            region: 'us-central1',
            vcpus: 22,
            zone: 'us-central1-b',
          },),
          optionOf({
            machineType: 'e2-standard-22',
            memoryGiB: 88,
            model: 'SPOT',
            region: 'us-central1',
            vcpus: 22,
            zone: 'us-central1-b',
          },),
          optionOf({
            machineType: 'c3-highcpu-22',
            memoryGiB: 44,
            model: 'SPOT',
            region: 'europe-west1',
            vcpus: 22,
            zone: 'europe-west1-a',
          },),
        ];
        expect(nextGcloudOptionAfterFamilyQuotaRefusal({
          option: refusedOption,
          options,
          pass,
          quota: {
            metric: 'C3_CPUS',
            region: 'us-central1',
          },
        },).nextOption,).toBe(options.at(3,),);
        expect(pass.refused,).toHaveLength(1,);
      },
    },),
    it({
      name: 'returns no next option when every later option is left out or none follows',
      fn: async () => {
        /**
         Pass with no earlier refusal.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        /**
         The option the C3_CPUS refusal stands for.
         */
        const refusedOption = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-a',
        },);
        /**
         Another option the same refusal leaves out.
         */
        const leftOut = optionOf({
          machineType: 'c3-standard-22',
          memoryGiB: 88,
          model: 'STANDARD',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-b',
        },);
        expect(nextGcloudOptionAfterFamilyQuotaRefusal({
          option: refusedOption,
          options: [refusedOption, leftOut,],
          pass,
          quota: {
            metric: 'C3_CPUS',
            region: 'us-central1',
          },
        },).nextOption,).toBeUndefined();
        expect(nextGcloudOptionAfterFamilyQuotaRefusal({
          option: refusedOption,
          options: [refusedOption,],
          pass,
          quota: {
            metric: 'C3_CPUS',
            region: 'us-central1',
          },
        },).nextOption,).toBeUndefined();
      },
    },),
    it({
      name: 'throws when the refused option is not in the ordered options',
      fn: async () => {
        /**
         Pass with no earlier refusal.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        /**
         Option absent from the ordered list.
         */
        const absent = optionOf({
          machineType: 'c3-highcpu-22',
          memoryGiB: 44,
          model: 'SPOT',
          region: 'us-central1',
          vcpus: 22,
          zone: 'us-central1-a',
        },);
        expect(() => nextGcloudOptionAfterFamilyQuotaRefusal({
          option: absent,
          options: [optionOf({
            machineType: 'c3-highcpu-22',
            memoryGiB: 44,
            model: 'SPOT',
            region: 'us-central1',
            vcpus: 22,
            zone: 'us-central1-b',
          },),],
          pass,
          quota: {
            metric: 'C3_CPUS',
            region: 'us-central1',
          },
        },),).toThrow('the refused option is not in the ordered options of this pass',);
      },
    },),
    it({
      name: 'records the refused option region when the refusal names none and names the left-out count in one line',
      fn: async () => {
        /**
         Pass state whose refusal names no region.
         */
        const pass = emptyGcloudFamilyQuotaPass();
        recordGcloudFamilyQuotaRefused({
          attempt: optionOf({
            machineType: 'c3-highcpu-22',
            memoryGiB: 44,
            model: 'SPOT',
            region: 'us-central1',
            vcpus: 22,
            zone: 'us-central1-a',
          },).attempt,
          pass,
          quota: {
            metric: 'C3_CPUS',
            region: '',
          },
        },);
        expect(pass.refused.at(0,)?.region,).toBe('us-central1',);
        expect(emptyGcloudFamilyQuotaPass().leftOut,).toBe(0,);
        expect(gcloudFamilyQuotaLeftOutLine({ count: 1, },),).toContain('1 other option',);
        expect(gcloudFamilyQuotaLeftOutLine({ count: 3, },),).toContain('3 other options',);
      },
    },),
  ],
},);
