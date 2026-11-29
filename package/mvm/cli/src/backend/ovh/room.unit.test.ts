/**
 Unit tests for the room a region's quota leaves: which of instances, cores and
 memory a machine does not fit under, the line that says so, and whether a
 create's refusal was the provider's quota rather than a fault.

 Quota bodies here are stand-ins written by hand from OVHcloud's schema
 (`cloud.quota.Quotas`), never a recording, so nothing in this file claims what
 OVHcloud really answers for a project. Their unit is the one the live `BHS5`
 answer of 2026-11-29 showed: megabytes, 44 GB of memory as `maxRam` 44000 beside
 a control panel reading "32 GB of 44 GB" used.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  OvhApiError,
  quotaRefusal,
  roomFor,
  roomsByRegion,
  type OvhFlavor,
} from '../../../dist/final/node/index.mjs';
import {
  flavorAnswer,
  quotaAnswer,
} from './fixture.ovh-api-stand-in.ts';

//region Fixtures

/**
 A region's quota with room for three machines of 2 vCPUs and 8 GiB, the shape
 every region outside Canada answered on 2026-11-29.
 */
const THREE_OF_EIGHT_GIB = quotaAnswer({
  maxCores: 6,
  maxInstances: 3,
  maxRam: 25_000,
  region: 'eu-west-par',
  usedCores: 0,
  usedInstances: 0,
  usedRAM: 0,
},).instance;

/**
 The size the guest rounds name, 2 vCPUs and 8 GiB, so three of them fill a
 region whose quota is {@link THREE_OF_EIGHT_GIB}.
 */
const EIGHT_GIB = flavorAnswer({
  id: 'b3-8-flex',
  ram: 8,
  vcpus: 2,
},) as OvhFlavor;

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: roomFor.name,
      children: [
        it({
          name: 'a region with room for the size answers that it has room',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: THREE_OF_EIGHT_GIB,
              region: 'eu-west-par',
            },),).toEqual({ kind: 'room', },);
          },
        },),
        it({
          name: 'a region whose every instance is used names instances, and only instances',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: quotaAnswer({
                maxCores: 6,
                maxInstances: 3,
                maxRam: 25_000,
                usedCores: 0,
                usedInstances: 3,
                usedRAM: 0,
              },).instance,
              region: 'eu-west-par',
            },),).toEqual({
              kind: 'short',
              line: 'region eu-west-par has no room for b3-8-flex (2 vCPUs, 8 GiB): instances: 3 of 3 used',
              missing: ['instances: 3 of 3 used',],
            },);
          },
        },),
        it({
          name: 'a region whose cores are all used names cores',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: quotaAnswer({
                maxCores: 6,
                maxInstances: 3,
                maxRam: 25_000,
                usedCores: 6,
                usedInstances: 0,
                usedRAM: 0,
              },).instance,
              region: 'eu-west-par',
            },),).toMatchObject({
              kind: 'short',
              missing: ['cores: 6 of 6 used',],
            },);
          },
        },),
        it({
          name: 'a region whose memory is nearly used counts the size in megabytes, so 8 GiB does not fit under 3 GB left',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: quotaAnswer({
                maxCores: 6,
                maxInstances: 3,
                maxRam: 25_000,
                usedCores: 0,
                usedInstances: 0,
                usedRAM: 22_000,
              },).instance,
              region: 'eu-west-par',
            },),).toMatchObject({
              kind: 'short',
              missing: ['memory: 22000 of 25000 used',],
            },);
          },
        },),
        it({
          name: 'a region short of two numbers names both, in instances, cores, memory order',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: quotaAnswer({
                maxCores: 2,
                maxInstances: 1,
                maxRam: 1_000,
                usedCores: 2,
                usedInstances: 1,
                usedRAM: 1_000,
              },).instance,
              region: 'eu-west-par',
            },),).toEqual({
              kind: 'short',
              line: 'region eu-west-par has no room for b3-8-flex (2 vCPUs, 8 GiB): instances: 1 of 1 used; cores: 2 of 2 used; memory: 1000 of 1000 used',
              missing: [
                'instances: 1 of 1 used',
                'cores: 2 of 2 used',
                'memory: 1000 of 1000 used',
              ],
            },);
          },
        },),
        it({
          name: 'a size that fits exactly answers that it has room, so the last machine of a full quota is offered',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: quotaAnswer({
                maxCores: 2,
                maxInstances: 3,
                maxRam: 24_576,
                usedCores: 0,
                usedInstances: 2,
                usedRAM: 16_384,
              },).instance,
              region: 'eu-west-par',
            },),).toEqual({ kind: 'room', },);
          },
        },),
        it({
          name: 'a region the API reported no quota for is not a region without room',
          fn: async () => {
            expect(roomFor({
              flavor: EIGHT_GIB,
              quota: undefined,
              region: 'eu-west-par',
            },),).toEqual({ kind: 'room', },);
          },
        },),
        it({
          name: 'asked before any size is picked, only the instance count is read',
          fn: async () => {
            expect(roomFor({
              flavor: undefined,
              quota: THREE_OF_EIGHT_GIB,
              region: 'eu-west-par',
            },),).toEqual({ kind: 'room', },);
            expect(roomFor({
              flavor: undefined,
              quota: quotaAnswer({
                maxCores: 6,
                maxInstances: 3,
                maxRam: 25_000,
                usedCores: 0,
                usedInstances: 3,
                usedRAM: 0,
              },).instance,
              region: 'eu-west-par',
            },),).toEqual({
              kind: 'short',
              line: 'region eu-west-par has no room for another instance: instances: 3 of 3 used',
              missing: ['instances: 3 of 3 used',],
            },);
          },
        },),
      ],
    },),
    describe({
      name: roomsByRegion.name,
      children: [
        it({
          name: 'keys each region quota by region name and leaves out an entry that carries none',
          fn: async () => {
            /**
             Quotas of two regions, one of which the API reported no instance
             quota for.
             */
            const rooms = roomsByRegion({
              quotas: [
                quotaAnswer({
                  region: 'bhs5',
                  usedInstances: 4,
                },),
                { region: 'bhs', },
              ],
            },);
            expect([...rooms.keys(),],).toEqual(['bhs5',],);
            expect(rooms.get('bhs5',)
              ?.usedInstances,).toBe(4,);
          },
        },),
        it({
          name: 'answers a region the API did not report as absent, not as a region with no room',
          fn: async () => {
            expect(roomsByRegion({ quotas: [], },)
              .get('eu-west-par',),).toBeUndefined();
          },
        },),
      ],
    },),
    describe({
      name: quotaRefusal.name,
      children: [
        it({
          name: 'a client-error refusal naming the quota is the provider quota',
          fn: async () => {
            expect(quotaRefusal({
              error: new OvhApiError({
                errorCode: 'QUOTA_EXCEEDED',
                message: 'You have reached your quota for this region',
                method: 'POST',
                path: '/v1/cloud/project/<project>/instance',
                status: 403,
              },),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'a refusal whose code says nothing but whose message names the quota is the provider quota',
          fn: async () => {
            expect(quotaRefusal({
              error: new OvhApiError({
                message: 'Quota exceeded for instances: Requested 1, but already used 3 of 3 instances',
                method: 'POST',
                path: '/v1/cloud/project/<project>/instance',
                status: 400,
              },),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'a refusal for a missing right is not the quota, so the walk stops instead of trying every region',
          fn: async () => {
            expect(quotaRefusal({
              error: new OvhApiError({
                errorCode: 'NOT_GRANTED_CALL',
                message: 'This call has not been granted',
                method: 'POST',
                path: '/v1/cloud/project/<project>/instance',
                status: 403,
              },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'a server fault naming the quota is not the provider quota, because a fault is not a full region',
          fn: async () => {
            expect(quotaRefusal({
              error: new OvhApiError({
                message: 'the quota service is unavailable',
                method: 'POST',
                path: '/v1/cloud/project/<project>/instance',
                status: 503,
              },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'an error this backend did not build is never read as the provider quota',
          fn: async () => {
            expect(quotaRefusal({ error: new Error('quota exceeded',), },),).toBe(false,);
            expect(quotaRefusal({ error: 'quota', },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
