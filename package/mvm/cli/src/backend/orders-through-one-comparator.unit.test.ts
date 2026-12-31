/**
 Orders the comparators named in issue 671 keep: each case holds the order the
 hand-written comparator gave before it moved onto `compareBy`, with ties on the
 earlier keys and with values that differ in every key.

 The stands-ins here are hand-written fixtures shaped by each backend's own
 record type, never recordings, so nothing here claims what a provider offers.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  compareBySize,
  compareGcloudAttemptsBySize,
  nearestSizes,
  orderFlavors,
  orderServerTypes,
  podmanDevToolsImagesOf,
  refusalFor,
  type GcloudCreateAttempt,
  type HetznerServerType,
  type OvhFlavor,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 One named machine size for the AWS and Google Cloud offer comparator.
 */
type NamedSize = {
  readonly id: string;
  readonly memoryGiB: number;
  readonly names: readonly string[];
  readonly vcpus: number;
};

/**
 Builds one Google Cloud attempt with only the fields its comparator reads.

 @param attempt - zone, type name, vCPUs and memory of the attempt

 @returns the attempt record
 */
function gcloudAttempt({
  machineType,
  memoryGiB,
  vcpus,
  zone,
}: {
  readonly machineType: string;
  readonly memoryGiB: number;
  readonly vcpus: number;
  readonly zone: string;
}): GcloudCreateAttempt {
  return {
    bootDiskType: 'hyperdisk-balanced',
    machineType,
    memoryGiB,
    priceList: {
      reason: 'stand-in price list',
      status: 'unavailable',
    },
    region: 'us-central1',
    vcpus,
    zone,
  };
}

/**
 Builds one OVHcloud flavor with only the fields the order and distance rules read.

 @param flavor - identifier, vCPUs, memory and disk of the flavor

 @returns the flavor record
 */
function ovhFlavor({
  disk = 20,
  id,
  ram,
  vcpus,
}: {
  readonly disk?: number;
  readonly id: string;
  readonly ram: number;
  readonly vcpus: number;
}): OvhFlavor {
  return {
    available: true,
    disk,
    id,
    name: id,
    osType: 'linux',
    quota: 10,
    ram,
    region: 'bhs5',
    type: 'general',
    vcpus,
  };
}

/**
 Builds one Hetzner server type with only the fields the size order reads.

 @param type - name, cores, memory and disk of the type

 @returns the server type record
 */
function hetznerType({
  cores,
  disk,
  memory,
  name,
}: {
  readonly cores: number;
  readonly disk: number;
  readonly memory: number;
  readonly name: string;
}): HetznerServerType {
  return {
    architecture: 'x86',
    cores,
    cpu_type: 'shared',
    deprecation: null,
    disk,
    memory,
    name,
    prices: [{
      location: 'fsn1',
      price_hourly: { gross: '0.0080', },
    },],
  };
}

/**
 Slugs of the nearest sizes, read from the first word of their descriptions.

 @param nearest - nearest sizes a refusal named

 @returns each size's slug in the order named
 */
function nearestSlugs(nearest: readonly { readonly described: string; }[],): readonly string[] {
  return nearest.map(function slugOf(entry,) {
    return entry.described.split(' ',)[0] ?? '';
  },);
}

/**
 Compares two named sizes with {@link compareBySize}.

 @param left - first size

 @param right - second size

 @returns their size order
 */
function namedSizeOrder(left: NamedSize, right: NamedSize,): number {
  return compareBySize({
    left,
    namesOf: function namesOfSize(size: NamedSize,): readonly string[] {
      return size.names;
    },
    right,
  },);
}

/**
 Compares two Google Cloud attempts with {@link compareGcloudAttemptsBySize}.

 @param left - first attempt

 @param right - second attempt

 @returns their size order
 */
function attemptOrder(left: GcloudCreateAttempt, right: GcloudCreateAttempt,): number {
  return compareGcloudAttemptsBySize({
    left,
    right,
  },);
}

//endregion Fixtures

await describe({
  name: 'comparators keep their order',
  children: [
    //region Size order

    describe({
      name: compareBySize.name,
      children: [
        it({
          name: 'orders by vCPUs, then memory, then each name word, and answers zero on a full tie',
          fn: async () => {
            const smaller = {
              id: 'smaller',
              memoryGiB: 4,
              names: ['alpha', 'zone-a',],
              vcpus: 1,
            } satisfies NamedSize;
            const taller = {
              id: 'taller',
              memoryGiB: 8,
              names: ['zulu', 'zone-z',],
              vcpus: 2,
            } satisfies NamedSize;
            const sameSize = {
              id: 'same-size',
              memoryGiB: 4,
              names: ['alpha', 'zone-a',],
              vcpus: 1,
            } satisfies NamedSize;
            const sameVcpusMoreMemory = {
              id: 'more-memory',
              memoryGiB: 8,
              names: ['alpha', 'zone-a',],
              vcpus: 1,
            } satisfies NamedSize;
            const sameSizeLaterFirstWord = {
              id: 'later-first-word',
              memoryGiB: 4,
              names: ['beta', 'zone-a',],
              vcpus: 1,
            } satisfies NamedSize;
            const sameSizeLaterSecondWord = {
              id: 'later-second-word',
              memoryGiB: 4,
              names: ['alpha', 'zone-b',],
              vcpus: 1,
            } satisfies NamedSize;
            expect([
              taller,
              sameSizeLaterSecondWord,
              sameVcpusMoreMemory,
              sameSizeLaterFirstWord,
              smaller,
              sameSize,
            ].toSorted(namedSizeOrder,).map(function idOf(size,) {
              return size.id;
            },),).toEqual([
              smaller.id,
              sameSize.id,
              sameSizeLaterSecondWord.id,
              sameSizeLaterFirstWord.id,
              sameVcpusMoreMemory.id,
              taller.id,
            ],);
            expect(namedSizeOrder(smaller, sameSize,),).toBe(0,);
          },
        },),
      ],
    },),

    describe({
      name: compareGcloudAttemptsBySize.name,
      children: [
        it({
          name: 'orders by vCPUs, memory, machine type and zone, and answers zero on a full tie',
          fn: async () => {
            const base = gcloudAttempt({
              machineType: 'e2-standard-2',
              memoryGiB: 8,
              vcpus: 2,
              zone: 'us-central1-a',
            },);
            const same = gcloudAttempt({
              machineType: 'e2-standard-2',
              memoryGiB: 8,
              vcpus: 2,
              zone: 'us-central1-a',
            },);
            const allDiffer = gcloudAttempt({
              machineType: 'a2-highgpu-1',
              memoryGiB: 16,
              vcpus: 4,
              zone: 'us-central1-b',
            },);
            const moreMemory = gcloudAttempt({
              machineType: 'e2-standard-2',
              memoryGiB: 16,
              vcpus: 2,
              zone: 'us-central1-a',
            },);
            const laterType = gcloudAttempt({
              machineType: 'n2-standard-2',
              memoryGiB: 8,
              vcpus: 2,
              zone: 'us-central1-a',
            },);
            const laterZone = gcloudAttempt({
              machineType: 'e2-standard-2',
              memoryGiB: 8,
              vcpus: 2,
              zone: 'us-central1-z',
            },);
            const ordered = [
              allDiffer,
              laterZone,
              laterType,
              moreMemory,
              base,
              same,
            ].toSorted(attemptOrder,);
            expect(ordered,).toEqual([
              base,
              same,
              laterZone,
              laterType,
              moreMemory,
              allDiffer,
            ],);
            expect(attemptOrder(base, same,),).toBe(0,);
          },
        },),
      ],
    },),

    describe({
      name: orderServerTypes.name,
      children: [
        it({
          name: 'orders by cores, memory, disk and name and keeps full ties in input order',
          fn: async () => {
            const smallest = hetznerType({
              cores: 2,
              disk: 40,
              memory: 4,
              name: 'cx23',
            },);
            const sameNameTwin = hetznerType({
              cores: 2,
              disk: 40,
              memory: 4,
              name: 'cx23',
            },);
            const bigger = hetznerType({
              cores: 4,
              disk: 80,
              memory: 8,
              name: 'cx33',
            },);
            const moreDisk = hetznerType({
              cores: 2,
              disk: 80,
              memory: 4,
              name: 'cx23',
            },);
            const moreMemory = hetznerType({
              cores: 2,
              disk: 40,
              memory: 8,
              name: 'cx23',
            },);
            const laterName = hetznerType({
              cores: 2,
              disk: 40,
              memory: 4,
              name: 'cx24',
            },);
            expect(orderServerTypes({
              types: [
                bigger,
                laterName,
                moreMemory,
                moreDisk,
                smallest,
                sameNameTwin,
              ],
            },).map(function typeName(type,) {
              return type.name;
            },),).toEqual([
              smallest.name,
              sameNameTwin.name,
              laterName.name,
              moreDisk.name,
              moreMemory.name,
              bigger.name,
            ],);
            expect(orderServerTypes({
              types: [sameNameTwin, smallest,],
            },),).toEqual([sameNameTwin, smallest,],);
          },
        },),
      ],
    },),

    describe({
      name: orderFlavors.name,
      children: [
        it({
          name: 'orders by vCPUs, memory, disk, plain before flex and identifier, and keeps full ties in input order',
          fn: async () => {
            const tiny = ovhFlavor({
              disk: 20,
              id: 'd2-2',
              ram: 2,
              vcpus: 1,
            },);
            const plain = ovhFlavor({
              disk: 50,
              id: 'z-plain',
              ram: 4,
              vcpus: 2,
            },);
            const flex = ovhFlavor({
              disk: 50,
              id: 'a-flex',
              ram: 4,
              vcpus: 2,
            },);
            const earlierId = ovhFlavor({
              disk: 50,
              id: 'b2-7',
              ram: 8,
              vcpus: 2,
            },);
            const laterId = ovhFlavor({
              disk: 50,
              id: 'b3-8',
              ram: 8,
              vcpus: 2,
            },);
            const moreDisk = ovhFlavor({
              disk: 100,
              id: 'b3-8-big',
              ram: 8,
              vcpus: 2,
            },);
            const larger = ovhFlavor({
              disk: 50,
              id: 'c3-16',
              ram: 16,
              vcpus: 4,
            },);
            expect(orderFlavors({
              flavors: [
                larger,
                moreDisk,
                laterId,
                flex,
                earlierId,
                tiny,
                plain,
              ],
            },).map(function flavorId(flavor,) {
              return flavor.id;
            },),).toEqual([
              tiny.id,
              plain.id,
              flex.id,
              earlierId.id,
              laterId.id,
              moreDisk.id,
              larger.id,
            ],);
            const twin = ovhFlavor({
              disk: 50,
              id: 'z-plain',
              ram: 4,
              vcpus: 2,
            },);
            expect(orderFlavors({
              flavors: [twin, plain,],
            },),).toEqual([twin, plain,],);
          },
        },),
      ],
    },),

    //endregion Size order

    //region Distance order

    describe({
      name: nearestSizes.name,
      children: [
        it({
          name: 'orders by vCPUs off, memory off and flavour rank, and breaks equal distances by rank',
          fn: async () => {
            const exact = ovhFlavor({
              disk: 50,
              id: 'b2-exact',
              ram: 8,
              vcpus: 4,
            },);
            const onlyMemoryOff = ovhFlavor({
              disk: 50,
              id: 'b2-memory-off',
              ram: 16,
              vcpus: 4,
            },);
            const onlyVcpusOff = ovhFlavor({
              disk: 50,
              id: 'b2-vcpus-off',
              ram: 8,
              vcpus: 3,
            },);
            const bothOff = ovhFlavor({
              disk: 50,
              id: 'b2-both-off',
              ram: 16,
              vcpus: 8,
            },);
            const nearTieLater = ovhFlavor({
              disk: 50,
              id: 'b2-z-near-tie',
              ram: 16,
              vcpus: 6,
            },);
            const nearTieEarlier = ovhFlavor({
              disk: 50,
              id: 'b2-a-near-tie',
              ram: 16,
              vcpus: 6,
            },);
            const request = {
              memoryGiB: 8,
              vcpus: 4,
            };
            const pair = nearestSizes({
              flavors: [bothOff, exact,],
              priceChoice: { kind: 'unpriced', },
              request,
            },);
            expect(nearestSlugs(pair,),).toEqual([
              exact.id,
              bothOff.id,
            ],);
            const distances = nearestSizes({
              flavors: [
                bothOff,
                onlyVcpusOff,
                onlyMemoryOff,
                exact,
              ],
              priceChoice: { kind: 'unpriced', },
              request,
            },);
            expect(nearestSlugs(distances,),).toEqual([
              exact.id,
              onlyMemoryOff.id,
              onlyVcpusOff.id,
            ],);
            const tie = nearestSizes({
              flavors: [nearTieLater, nearTieEarlier,],
              priceChoice: { kind: 'unpriced', },
              request,
            },);
            expect(nearestSlugs(tie,),).toEqual([
              nearTieEarlier.id,
              nearTieLater.id,
            ],);
          },
        },),
      ],
    },),

    describe({
      name: refusalFor.name,
      children: [
        it({
          name: 'orders the nearest Hetzner types by cores off, memory off and size rank',
          fn: async () => {
            const exact = hetznerType({
              cores: 4,
              disk: 80,
              memory: 8,
              name: 'exact',
            },);
            const memoryOff = hetznerType({
              cores: 4,
              disk: 80,
              memory: 16,
              name: 'memory-off',
            },);
            const coresOff = hetznerType({
              cores: 3,
              disk: 80,
              memory: 8,
              name: 'cores-off',
            },);
            const bothOff = hetznerType({
              cores: 8,
              disk: 80,
              memory: 16,
              name: 'both-off',
            },);
            const refusalRequest = {
              memoryGiB: 8,
              vcpus: 4,
            };
            expect(nearestSlugs(refusalFor({
              currency: 'EUR',
              locations: ['fsn1',],
              request: refusalRequest,
              types: [bothOff, exact,],
            },).nearest,),).toEqual([
              exact.name,
              bothOff.name,
            ],);
            expect(nearestSlugs(refusalFor({
              currency: 'EUR',
              locations: ['fsn1',],
              request: refusalRequest,
              types: [
                bothOff,
                coresOff,
                memoryOff,
                exact,
              ],
            },).nearest,),).toEqual([
              exact.name,
              memoryOff.name,
              coresOff.name,
            ],);
            const tieLater = hetznerType({
              cores: 6,
              disk: 80,
              memory: 16,
              name: 'tie-later',
            },);
            const tieEarlier = hetznerType({
              cores: 2,
              disk: 80,
              memory: 16,
              name: 'tie-earlier',
            },);
            const tie = refusalFor({
              currency: 'EUR',
              locations: ['fsn1',],
              request: refusalRequest,
              types: [tieLater, tieEarlier,],
            },);
            expect(nearestSlugs(tie.nearest,),).toEqual([
              tieEarlier.name,
              tieLater.name,
            ],);
          },
        },),
      ],
    },),

    //endregion Distance order

    //region Date order

    describe({
      name: podmanDevToolsImagesOf.name,
      children: [
        it({
          name: 'orders by creation time descending then reference descending',
          fn: async () => {
            const prefix = 'localhost/mvm-dev-tools';
            const rows = podmanDevToolsImagesOf({
              stdout: JSON.stringify([
                { Created: 10, RepoTags: [`${prefix}:aaa`,], },
                { Created: 20, RepoTags: [`${prefix}:bbb`,], },
                { Created: 10, RepoTags: [`${prefix}:zzz`,], },
              ],),
            },);
            expect(rows,).toEqual([
              { created: 20, reference: `${prefix}:bbb`, },
              { created: 10, reference: `${prefix}:zzz`, },
              { created: 10, reference: `${prefix}:aaa`, },
            ],);
          },
        },),
      ],
    },),

    //endregion Date order
  ],
},);
