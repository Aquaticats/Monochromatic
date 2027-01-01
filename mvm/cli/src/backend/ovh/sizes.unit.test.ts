/**
 Cases for the OVHcloud size listing: what a create with the same arguments would
 take, printed without making anything.

 Every body here is a stand-in written by hand from OVHcloud's schema, never a
 recording, so nothing in this file claims what OVHcloud really offers or bills.
 The prices are the live CA answer's own rows of 2026-11-28, used so the order the
 listing prints is one a reader can check against the catalogue.

 The control this file exists for is the second case: the size the listing marks
 and the size a create sends to the API for the same arguments are compared
 against one stand-in, so a listing that grew a rule of its own fails here.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ovhCreate,
  ovhSizes,
  TAKEN_MARK,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  failureAnswer,
  flavorAnswer,
  imageAnswer,
  installEnv,
  installStandIn,
  instanceAnswer,
  jsonAnswer,
  matching,
  regionAnswer,
  routedAnswers as routed,
  sshKeyAnswer,
} from './fixture.ovh-api-stand-in.ts';

//region The stand-in catalogue

/**
 Region every case resolves in, named on the command line so no region list is
 read.
 */
const REGION = 'bhs5';

/**
 The address line every machine carries, as the live CA answer of 2026-11-28
 states it.
 */
const ADDRESS_ADDON = {
  blobs: { commercial: { price: { interval: 'PT1H', }, }, },
  planCode: 'publicip.ip.hour.consumption',
  pricings: [{ interval: 0, intervalUnit: 'none', price: 432_000, type: 'consumption', },],
  product: 'publiccloud-publicip-ip',
};

/**
 The storage line the earlier ranges name, priced at zero because their local
 storage is included in the row.
 */
const FREE_STORAGE_ADDON = {
  planCode: 'instance.local-storage-free-gb.hour.consumption',
  pricings: [{ interval: 1, intervalUnit: 'hour', price: 0, type: 'consumption', },],
  product: 'publiccloud-local-storage-free-gb',
};

/**
 One instance plan as the catalogue states it: its own row, the family naming the
 addon that bills its storage, and the disks its technical blob lists.
 
 @param diskGb - GB the plan states
 
 @param planCode - the plan's own hourly code
 
 @param rowPrice - its row, in the catalogue's units of 1/100000000 of a currency unit
 
 @returns the addon the price read parses
 */
function planAddon({
  diskGb,
  planCode,
  rowPrice,
}: {
  readonly diskGb: number;
  readonly planCode: string;
  readonly rowPrice: number;
},) {
  return {
    addonFamilies: [{ addons: [FREE_STORAGE_ADDON.planCode,], name: 'local-storage', },],
    blobs: { technical: { storage: { disks: [{ capacity: diskGb, number: 1, },], }, }, },
    planCode,
    pricings: [{ interval: 1, intervalUnit: 'hour', price: rowPrice, type: 'consumption', },],
    product: 'publiccloud-instance',
  };
}

/**
 The sizes the cases choose among, as the project's own list of 2026-11-28 spells
 them: the smallest Discovery size, a plain size with a flexible twin, a memory
 size with a twin, and a GPU size the family rule leaves out.
 */
const FLAVORS = [
  flavorAnswer({ disk: 25, hourlyPlanCode: 'd2-2.consumption', id: 'd2-2', ram: 2, vcpus: 1 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'd2-4.consumption', id: 'd2-4', ram: 4, vcpus: 2 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'd2-8.consumption', id: 'd2-8', ram: 8, vcpus: 4 }),
  flavorAnswer({ disk: 100, hourlyPlanCode: 'b3-16.consumption', id: 'b3-16', ram: 16, vcpus: 4 }),
  flavorAnswer({ disk: 50, hourlyPlanCode: 'b3-16.consumption', id: 'b3-16-flex', ram: 16, vcpus: 4 }),
  flavorAnswer({ disk: 25, hourlyPlanCode: 't1-45.consumption', id: 't1-45', ram: 45, vcpus: 8 }),
] as const;

/**
 The catalogue answer that prices those sizes: rows in cents of a currency unit,
 so the order is the listing's own and a reader can check it by hand.
 */
const CATALOG = {
  addons: [
    ADDRESS_ADDON,
    FREE_STORAGE_ADDON,
    planAddon({ diskGb: 25, planCode: 'd2-2.consumption', rowPrice: 1_670_000, },),
    planAddon({ diskGb: 50, planCode: 'd2-4.consumption', rowPrice: 3_500_000, },),
    planAddon({ diskGb: 50, planCode: 'd2-8.consumption', rowPrice: 5_960_000, },),
    planAddon({ diskGb: 100, planCode: 'b3-16.consumption', rowPrice: 16_370_000, },),
    planAddon({ diskGb: 25, planCode: 't1-45.consumption', rowPrice: 90_000_000, },),
  ],
  locale: { currencyCode: 'CAD', },
};

/**
 The reads a listing makes, and the writes a create after it would make, so one
 stand-in answers both in the same case.
 
 @returns the answers, by method and path
 */
function catalogueRoutes() {
  return {
    [`GET ${cloudPath('/flavor',)}?region=${REGION}`]: [jsonAnswer([...FLAVORS,],),],
    [`GET ${cloudPath('/image',)}?region=${REGION}`]: [jsonAnswer([imageAnswer(),],),],
    'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [jsonAnswer(CATALOG,),],
    [`GET ${cloudPath('/instance',)}`]: [jsonAnswer([],),],
    [`GET ${cloudPath(`/region/${REGION}`,)}`]: [jsonAnswer(regionAnswer(),),],
    [`GET ${cloudPath('/sshkey',)}`]: [jsonAnswer([],),],
    [`POST ${cloudPath('/sshkey',)}`]: [jsonAnswer(sshKeyAnswer(),),],
    [`POST ${cloudPath('/instance',)}`]: [jsonAnswer(instanceAnswer({ status: 'BUILD', },),),],
    [`GET ${cloudPath('/instance/instance-1',)}`]: [
      jsonAnswer(instanceAnswer({ status: 'ACTIVE', },),),
    ],
  };
}

/**
 The size line of one row, without the mark a create's pick carries.
 
 @param lines - the listing's lines
 
 @param index - which row to read, counting the header as row 0
 
 @returns the row with its marks removed
 */
function rowAt({
  index,
  lines,
}: {
  readonly index: number;
  readonly lines: readonly string[];
},): string {
  /**
   The row itself, when the listing printed one at that place.
   */
  const row = lines[index];
  if (row === undefined) {
    throw new Error(`the listing printed ${String(lines.length,)} lines and has no row ${String(index,)}`,);
  }
  return row
    .replace('* ', '',)
    .replace(TAKEN_MARK, '')
    .trim();
}

//endregion The stand-in catalogue

await describe({
  name: 'ovh sizes',
  concurrency: 1,
  children: [
    //region What the listing prints

    it({
      name: 'prints the sizes that fit cheapest first, marks the one a create takes, and writes nothing',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        /**
         The listing a create with these arguments would take.
         */
        const answer = await ovhSizes({
          location: REGION,
          memoryGiB: 7,
          vcpus: 2,
        },);
        expect(answer.lines[0],).toContain('- region bhs5: ',);
        expect(answer.lines[0],).toContain('cheapest first by the whole hour OVHcloud bills',);
        // Four sizes fit (d2-8, b2-7 and its twin are absent from this catalogue,
        // so d2-8, b3-16 and its twin), and the listing prints at most four rows.
        expect(answer.lines,).toHaveLength(1 + 2,);
        // d2-8's row is the cheapest, so the mark is on the first one.
        expect(answer.lines[1]?.startsWith('* d2-8 ',),).toBe(true,);
        expect(answer.lines[1],).toContain(TAKEN_MARK,);
        // The twin is cheaper than its plain size, so it comes before it and is
        // the machine the listing describes.
        expect(answer.lines[2],).toContain('b3-16-flex',);
        expect(answer.lines[2],).toContain('the flexible twin of b3-16',);
        expect(answer.lines[2],).not.toContain(TAKEN_MARK,);
        // A listing touches nothing: no instance, no key, no snapshot.
        expect(standIn.calls.filter(function isWrite(call,) {
          return call.method !== 'GET';
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'names one size when only one fits',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        const answer = await ovhSizes({
          location: REGION,
          memoryGiB: 16,
          vcpus: 4,
        },);
        expect(answer.lines[0],).toContain('1 size fits',);
        expect(answer.lines,).toHaveLength(2,);
        expect(answer.lines[1]?.startsWith('* b3-16-flex ',),).toBe(true,);
      },
    },),
    it({
      name: 'prints the size the default floors select, and says the floors are the default\'s',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        const answer = await ovhSizes({ location: REGION, },);
        // A listing with no numbers is the listing a create with no numbers would
        // take, so its header names the floors the default set and where they came
        // from rather than leaving them to the reader.
        expect(answer.lines[0],).toContain('- region bhs5: ',);
        expect(answer.lines[0],).toContain(
          '2 sizes fit the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number)',
        );
        expect(answer.lines[0],).toContain('cheapest first by the whole hour OVHcloud bills',);
        expect(answer.lines,).toHaveLength(1 + 2,);
        // d2-8 is the cheapest size with at least four vCPUs and 8 GiB, so the
        // mark is on it; the one-vCPU size is no longer what a create takes.
        expect(answer.lines[1]?.startsWith('* d2-8 '),).toBe(true,);
        expect(answer.lines[1],).toContain(TAKEN_MARK,);
        expect(answer.lines[1],).toContain('OVHcloud lists no flexible twin for it',);
        expect(answer.lines[1],).toContain('CAD per hour',);
        expect(answer.lines.join('\n',),).not.toContain('d2-2',);
      },
    },),
    it({
      name: 'says a size has no flexible twin and another is one',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        const answer = await ovhSizes({
          location: REGION,
          memoryGiB: 4,
          vcpus: 2,
        },);
        /**
         Every row, with its marks removed, as one text.
         */
        const rows = answer.lines.slice(1,)
          .join('\n',);
        expect(rows,).toContain('d2-4 (2 vCPUs, 4000 MiB (3.91 GiB) of memory',);
        expect(rows,).toContain('and OVHcloud lists no flexible twin for it, so it is taken as it is',);
        expect(rows,).toContain('b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory',);
        expect(rows,).toContain('the flexible twin of b3-16',);
      },
    },),
    it({
      name: 'lists by the numbers and prints no price when the price read fails',
      fn: async () => {
        await using _env = await installEnv();
        /**
         The catalogue's own routes, with the price answer replaced by a refusal.
         */
        const routes = catalogueRoutes();
        using _standIn = installStandIn(routed({
          ...routes,
          'GET /v1/order/catalog/public/cloud?ovhSubsidiary=CA': [
            failureAnswer({
              message: 'the price read is refused by this stand-in',
              status: 503,
            },),
          ],
        },),);
        const answer = await ovhSizes({
          location: REGION,
          memoryGiB: 4,
          vcpus: 2,
        },);
        expect(answer.lines[0],).toContain('by their numbers, because no hourly price could be read',);
        expect(answer.lines.join('\n',),).toContain('no published hourly price could be read so the smallest numbers win',);
        expect(answer.lines.join('\n',),).not.toContain('CAD per hour',);
        // Without prices the smallest numbers win, which is d2-4 for this ask.
        expect(answer.lines[1]?.startsWith('* d2-4 ',),).toBe(true,);
      },
    },),
    it({
      name: 'answers a region that can give nothing with the nearest sizes, their prices and the ways a size is named, rather than failing the whole listing',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        /**
         The listing of a region no size can meet.
         */
        const answer = await ovhSizes({
          location: REGION,
          vcpus: 8,
        },);
        /**
         The one line the region's refusal prints, which a person reads.
         */
        const message = answer.lines.join('\n',);
        // Processors alone ask for 2 GiB of memory for each named processor, so the
        // ask is 8 vCPUs and 16 GiB of memory.
        expect(message,).toContain('nothing region bhs5 on OVHcloud can be made with at least 8 vCPUs and at least 16 GiB of memory',);
        // The nearest sizes named with their numbers, the way they stand off
        // the ask including the memory the named processors imply, and their hour.
        expect(message,).toContain('the 3 sizes nearest the ask are: b3-16-flex (4 vCPUs, 16000 MiB (15.63 GiB) of memory',);
        expect(message,).toContain('4 fewer vCPUs than asked and exactly the 16 GiB of memory asked',);
        expect(message,).toContain('d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory',);
        expect(message,).toContain('4 fewer vCPUs than asked and 8 GiB less memory than asked',);
        expect(message,).toContain('CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax',);
        // The GPU size is named as the largest the family rule left out.
        expect(message,).toContain('t1-45',);
        expect(answer.lines,).toHaveLength(1,);
        expect(standIn.calls.filter(function isWrite(call,) {
          return call.method !== 'GET';
        },),).toHaveLength(0,);
      },
    },),

    it({
      name: 'names the option the calling command parses among the ways a size is named, when a region can give nothing',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        /**
         The listing of a region no size can meet, for a caller that parses an
         option named the way the MCP tool names it.
         */
        const answer = await ovhSizes({
          location: REGION,
          overrideFlag: '`server_type`',
          vcpus: 8,
        },);
        expect(answer.lines.join('\n',),).toContain('name a size outright with `server_type` or MVM_OVH_FLAVOR',);
        // A listing reads and writes nothing.
        expect(standIn.calls.filter(function isWrite(call,) {
          return call.method !== 'GET';
        },),).toHaveLength(0,);
      },
    },),

    //endregion What the listing prints

    //region The mark is the create's own size

    it({
      name: 'marks the size a create with the same arguments sends to the API',
      fn: async ctx => {
        await using _env = await installEnv();
        /**
         The arguments both commands are given.
         */
        const ask = {
          location: REGION,
          memoryGiB: 8,
          vcpus: 2,
        };
        /**
         The listing, read against a stand-in of its own so the create below gets
         every read it needs answered.
         */
        const answer = await (async function readListing() {
          using listingStandIn = installStandIn(
            routed(catalogueRoutes(),),
          );
          return await ovhSizes(ask,);
        })();
        using standIn = installStandIn(
          routed(catalogueRoutes(),),
        );
        /**
         Everything the create prints while it chooses and makes the machine.
         */
        const info = ctx.sinon.stub(console, 'info',);
        info.returns(undefined,);
        await ovhCreate({
          ...ask,
          name: 'dev',
        },);
        /**
         The body the create sent, whose flavor is the machine actually made.
         */
        const [created,] = matching({
          calls: standIn.calls,
          method: 'POST',
          path: cloudPath('/instance',),
        },);
        if (created === undefined) {
          throw new Error('expected the create to send one instance body',);
        }
        /**
         The size the create made, as the API was told.
         */
        const made = (created.body as { readonly flavorId: string; }).flavorId;
        // Positive control: the stand-in answered a create at all.
        expect(standIn.calls.length,).toBeGreaterThan(0,);
        expect(rowAt({
          index: 1,
          lines: answer.lines,
        },).startsWith(`${made} (`,),).toBe(true,);
        expect(answer.lines[1],).toContain(TAKEN_MARK,);
      },
    },),

    //endregion The mark is the create's own size
  ],
},);
