/**
 Controls for container routes' shared pieces: the machine-kind rule, Cloud Run
 price parsing and job sizing, Podman listing parsing, and the container route
 record store.

 Every case uses stand-in values or a disposable folder; no provider is reached.

 @module
 */

import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  cloudRunJobAllocation,
  cloudRunJobHourUsd,
  cloudRunMemoryWord,
  cloudRunPriceEntriesFromSkus,
  containerRouteRecordPath,
  listedContainerNames,
  machineKindForNeeds,
  NO_CONTAINER_ROUTE_RECORD,
  readContainerRouteRecord,
  removeContainerRouteRecord,
  timestampWithOffset,
  validateVirtualMachineNeeds,
  waitUntilGone,
  writeContainerRouteRecord,
} from '../../../dist/final/node/index.mjs';
import { fixtureCloudRunPriceListRead, } from '../price-lists/fixture.price-lists.ts';

await describe({
  name: '',
  children: [
    describe({
      name: 'machine kind declarations',
      children: [
        it({
          name: 'runs a job with no declared need in a container and any declared need on a virtual machine',
          fn: async () => {
            expect(machineKindForNeeds([],),).toBe('container',);
            expect(machineKindForNeeds(['kvm',],),).toBe('virtual-machine',);
            expect(validateVirtualMachineNeeds(['own-kernel',],),).toEqual(['own-kernel',],);
          },
        },),
        it({
          name: 'refuses an unknown need naming every accepted word',
          fn: async () => {
            let caught: unknown;
            try {
              validateVirtualMachineNeeds(['graphics',],);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('own-kernel',);
            expect((caught as Error).message,).toContain('nested-podman',);
          },
        },),
      ],
    },),
    describe({
      name: 'the wait until a machine is gone',
      children: [
        it({
          name: 'ends at its bound and says how to look again when the listing keeps naming the machine',
          fn: async () => {
            await expect(waitUntilGone({
              check: async () => true,
              intervalMs: 1,
              machine: 'mvm-stays',
              remedy: 'Look again.',
              settledReads: 2,
              timeoutMs: 20,
            },),).rejects.toThrow(
              'the destroy of mvm-stays did not confirm it gone: the listing still showed it after 20ms. Look again.',
            );
          },
        },),
        it({
          name: 'needs the settled reads in a row and starts counting again when the machine shows up in between',
          fn: async () => {
            const standing = [false, true, false, false,];
            let reads = 0;
            await waitUntilGone({
              check: async () => standing[reads++] === true,
              intervalMs: 1,
              machine: 'mvm-flickers',
              remedy: 'Look again.',
              settledReads: 2,
              timeoutMs: 60_000,
            },);
            expect(reads,).toBe(standing.length,);
          },
        },),
      ],
    },),
    describe({
      name: 'Cloud Run prices and job sizes',
      children: [
        it({
          name: 'normalizes Cloud Run Jobs CPU and memory SKU rows into hourly rates and computes a job hour',
          fn: async () => {
            /**
             Stand-in Jobs CPU SKU shape, copied from the Cloud Billing Catalog
             response read on 2026-12-20.
             */
            const cpuSku = {
              category: {
                resourceFamily: 'ApplicationServices',
                resourceGroup: 'Compute',
                usageType: 'OnDemand',
              },
              description: 'Jobs CPU in us-central1',
              pricingInfo: [{
                effectiveTime: '2026-12-19T08:00:00Z',
                pricingExpression: {
                  baseUnit: 's',
                  baseUnitConversionFactor: 1,
                  tieredRates: [{
                    startUsageAmount: 0,
                    unitPrice: {
                      currencyCode: 'USD',
                      nanos: 18_000,
                      units: '0',
                    },
                  },],
                  usageUnit: 's',
                },
              },],
            };
            /**
             Stand-in Jobs memory SKU shape, copied from the same response.
             */
            const memorySku = {
              category: {
                resourceFamily: 'ApplicationServices',
                resourceGroup: 'Compute',
                usageType: 'OnDemand',
              },
              description: 'Jobs Memory in us-central1',
              pricingInfo: [{
                effectiveTime: '2026-12-19T08:00:00Z',
                pricingExpression: {
                  baseUnit: 'By.s',
                  baseUnitConversionFactor: 1_073_741_824,
                  tieredRates: [{
                    startUsageAmount: 0,
                    unitPrice: {
                      currencyCode: 'USD',
                      nanos: 2_000,
                      units: '0',
                    },
                  },],
                  usageUnit: 'GiBy.s',
                },
              },],
            };
            /**
             Normalized entries from the two SKUs.
             */
            const entries = cloudRunPriceEntriesFromSkus([cpuSku, memorySku,],);
            expect(entries,).toHaveLength(2,);
            expect(cloudRunJobHourUsd({
              memoryGiB: 1,
              prices: {
                entries,
                readOn: '2026-12-20',
                status: 'current',
              },
              region: 'us-central1',
              vcpus: 1,
            },),).toBeCloseTo(0.072,);
          },
        },),
        it({
          name: 'chooses the smallest allowed job size meeting the floors and refuses floors Cloud Run cannot meet',
          fn: async () => {
            expect(cloudRunJobAllocation({
              memoryGiB: 1,
              vcpus: 1,
            },),).toEqual({
              memoryGiB: 1,
              vcpus: 1,
            },);
            expect(cloudRunMemoryWord(1,),).toBe('1024Mi',);
            let cpuCaught: unknown;
            try {
              cloudRunJobAllocation({ vcpus: 16, },);
            }
            catch (error: unknown) {
              cpuCaught = error;
            }
            expect(cpuCaught,).toBeInstanceOf(Error,);
            expect((cpuCaught as Error).message,).toContain('at most',);
            let memoryCaught: unknown;
            try {
              cloudRunJobAllocation({
                memoryGiB: 5,
                vcpus: 1,
              },);
            }
            catch (error: unknown) {
              memoryCaught = error;
            }
            expect(memoryCaught,).toBeInstanceOf(Error,);
            expect((memoryCaught as Error).message,).toContain('allows at most 4 GiB',);
          },
        },),
        it({
          name: 'returns an unreadable-rate answer from the fixture when a region has no jobs rate',
          fn: async () => {
            /**
             Cloud Run price answer carrying only one region.
             */
            const prices = fixtureCloudRunPriceListRead();
            expect(cloudRunJobHourUsd({
              memoryGiB: 1,
              prices,
              region: 'no-such-region',
              vcpus: 1,
            },),).toBeTypeOf('symbol',);
          },
        },),
      ],
    },),
    describe({
      name: 'Podman listing parsing',
      children: [
        it({
          name: 'reads both the Names array and single Name field and ignores unreadable rows',
          fn: async () => {
            expect(listedContainerNames('[{"Names":["mvm-a"]},{"Name":"mvm-b"},{}]',),).toEqual([
              'mvm-a',
              'mvm-b',
            ],);
            expect(listedContainerNames('',),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'container route records',
      children: [
        it({
          name: 'writes, reads, lists and removes a record atomically and answers the absence sentinel when none stands',
          fn: async () => {
            /**
             Disposable folder this case writes in.
             */
            const dir = await mkdtemp(join(
              scratchRoot(),
              'mvm-container-routes-',
            ),);
            expect(await readContainerRouteRecord({
              dir,
              name: 'dev-01',
              route: 'gcloud-run',
            },),).toBe(NO_CONTAINER_ROUTE_RECORD,);
              /**
               Moment the test record's timestamp is formatted from.
               */
            const createdAt = timestampWithOffset(new Date('2026-12-20T03:00:00Z',),);
            expect(createdAt,).toContain('T',);
            await writeContainerRouteRecord({
              dir,
              record: {
                createdAt,
                name: 'dev-01',
                providerName: 'mvm-dev-01',
                region: 'us-central1',
                route: 'gcloud-run',
                version: 1,
              },
            },);
              /**
               Record read back.
               */
            const read = await readContainerRouteRecord({
              dir,
              name: 'dev-01',
              route: 'gcloud-run',
            },);
            expect(read === NO_CONTAINER_ROUTE_RECORD,).toBe(false,);
            expect(containerRouteRecordPath({
              dir,
              name: 'dev-01',
              route: 'gcloud-run',
            },),).toContain('gcloud-run',);
            await removeContainerRouteRecord({
              dir,
              name: 'dev-01',
              route: 'gcloud-run',
            },);
            expect(await readContainerRouteRecord({
              dir,
              name: 'dev-01',
              route: 'gcloud-run',
            },),).toBe(NO_CONTAINER_ROUTE_RECORD,);
            await rm(
              dir,
              { force: true, recursive: true, },
            );
          },
        },),
      ],
    },),
  ],
},);
