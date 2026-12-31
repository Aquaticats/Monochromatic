/**
 Cases for the Hetzner size listing: what a create with the same arguments would
 take, printed without provisioning anything.

 Every body here is a stand-in written by hand from Hetzner's own documentation of
 `GET /server_types` and `GET /pricing`, never a recording, so nothing in this file
 claims what Hetzner really offers or bills for an account. No request leaves the
 process: this file owns `fetch` for the length of each case.

 The control this file exists for is the case that compares the size the listing
 marks with the server type a create with the same arguments chooses, through
 {@link chooseServerTypeName}, which is the create's own walk.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chooseServerTypeName,
  hetznerSizes,
  TAKEN_MARK,
} from '../../../dist/final/node/index.mjs';

//region The stand-in catalogue

/**
 Locations every case asks about, so the price of a type is read from its own
 record rather than a default list.
 */
const LOCATIONS = ['fsn1',];

/**
 One server type as `GET /server_types` documents it, carrying only the fields
 this build reads: its slug, cores, memory, disk, CPU kind and per-location price.
 
 @param name - type slug
 
 @param cores - virtual CPUs the type is sold with
 
 @param memory - GB of memory the type is sold with
 
 @param disk - GB of disk the type carries
 
 @param hourlyGross - its hourly gross price in the asked location, as a decimal string
 
 @returns the body the size walk reads
 */
function serverType({
  hourlyGross,
  cores,
  disk,
  memory,
  name,
}: {
  readonly hourlyGross: string;
  readonly cores: number;
  readonly disk: number;
  readonly memory: number;
  readonly name: string;
},) {
  return {
    architecture: 'x86',
    cores,
    cpu_type: 'shared',
    deprecation: null,
    disk,
    memory,
    name,
    prices: [{
      location: LOCATIONS[0],
      price_hourly: { gross: hourlyGross, },
      price_monthly: { gross: '1.0000', },
    },],
  };
}

/**
 The types the cases choose among, priced so the cheapest is not the smallest and
 the smallest is not the cheapest.
 */
const SERVER_TYPES = [
  serverType({ cores: 2, disk: 40, hourlyGross: '0.0060', memory: 4, name: 'cx23', },),
  serverType({ cores: 4, disk: 80, hourlyGross: '0.0151', memory: 8, name: 'cx33', },),
  serverType({ cores: 8, disk: 160, hourlyGross: '0.0290', memory: 16, name: 'cx43', },),
] as const;

/**
 The account's pricing header, from `GET /pricing`, which names the currency every
 figure is quoted in.
 */
const PRICING = {
  currency: 'EUR',
  vat_rate: '19.00',
};

/**
 Replaces `fetch` with a stand-in that answers the two reads a listing makes, and
 fails loudly on any other request.
 
 @param pricingAnswer - what `GET /pricing` answers, or `undefined` to refuse it
 
 @returns the recorded requests, and a dispose that restores fetch
 */
function installStandIn({
  pricingAnswer,
  serverTypes = SERVER_TYPES,
}: {
  readonly pricingAnswer?: Response;
  readonly serverTypes?: readonly unknown[];
} = {},): Disposable & { readonly calls: readonly string[]; } {
  const calls: string[] = [];
  const original = globalThis.fetch;
  globalThis.fetch = (async function standInFetch(input: unknown,) {
    const url = String(input,);
    calls.push(url,);
    if (url.includes('/server_types',)) {
      // The pagination block `fetchAllPages` reads, with no next page.
      return Response.json({
        meta: { pagination: { next_page: null, page: 1, }, },
        server_types: [...serverTypes,],
      },);
    }
    if (url.includes('/pricing',)) {
      return pricingAnswer ?? Response.json({ pricing: PRICING, },);
    }
    return Response.json(
      { error: { code: 'not_planned', message: `the stand-in planned no answer for ${url}`, }, },
      { status: 500, },
    );
  }) as typeof fetch;
  return {
    calls,
    [Symbol.dispose]() {
      globalThis.fetch = original;
    },
  };
}

/**
 Sets HCLOUD_TOKEN for a scope, so the backend's token check passes, and restores
 what it held after.
 
 @returns a dispose that restores the variable
 */
function withToken(): Disposable {
  const prior = process.env.HCLOUD_TOKEN;
  process.env.HCLOUD_TOKEN = 'standin-token-not-a-real-one';
  return {
    [Symbol.dispose]() {
      if (prior === undefined) {
        delete process.env.HCLOUD_TOKEN;
      }
      else {
        process.env.HCLOUD_TOKEN = prior;
      }
    },
  };
}

/**
 The type a row names, read from the row's own text.
 
 @param row - one printed row
 
 @returns the slug at the start of the row, with the row's marks removed
 */
function typeOfRow(row: string,): string {
  /**
   The slug before the row's first space and the numbers it holds.
   */
  const [slug,] = row
    .replace('* ', '',)
    .replace(TAKEN_MARK, '')
    .trim()
    .split(' ',);
  if (slug === undefined) {
    throw new Error(`the row "${row}" names no type`,);
  }
  return slug;
}

//endregion The stand-in catalogue

await describe({
  name: hetznerSizes.name,
  concurrency: 1,
  children: [
    //region What it prints

    it({
      name: 'prints the types that fit cheapest first and marks the one a create takes',
      fn: async () => {
        using _token = withToken();
        using standIn = installStandIn();
        /**
         Everything a create with these arguments could take.
         */
        const answer = await hetznerSizes({
          location: LOCATIONS.join(',',),
          memoryGiB: 8,
          vcpus: 2,
        },);
        expect(answer.lines[0],).toContain('2 server types are sold with shared cores and fit at least 2 vCPUs and at least 8 GiB of memory',);
        expect(answer.lines[0],).toContain('cheapest first',);
        // cx23 is too small, so cx33 and cx43 fit; cx33 is both cheapest and
        // smallest, so the mark is on the first row.
        expect(answer.lines,).toHaveLength(3,);
        expect(answer.lines[1]?.startsWith('* cx33 ',),).toBe(true,);
        expect(answer.lines[1],).toContain('0.0151 EUR per hour gross',);
        expect(answer.lines[1],).toContain('excludes the public IPv4 address',);
        expect(answer.lines[2],).toContain('cx43',);
        expect(answer.lines[2],).not.toContain(TAKEN_MARK,);
        // Nothing was provisioned: only the two reads a listing makes.
        expect(standIn.calls.filter(function isWrite(url,) {
          return !(url.includes('/server_types',) || url.includes('/pricing',));
        },),).toHaveLength(0,);
      },
    },),
    it({
      name: 'marks the smallest type even where a dearer one is printed first',
      fn: async () => {
        using _token = withToken();
        // One catalogue whose price order is the reverse of its size order, which
        // is what tells the listing's order apart from the create's.
        using _standIn = installStandIn({
          serverTypes: [
            serverType({ cores: 8, disk: 160, hourlyGross: '0.0010', memory: 16, name: 'cx43', },),
            serverType({ cores: 4, disk: 80, hourlyGross: '0.0151', memory: 8, name: 'cx33', },),
            serverType({ cores: 2, disk: 40, hourlyGross: '0.0060', memory: 4, name: 'cx23', },),
          ],
        },);
        /**
         Everything a create with this floor could take.
         */
        const answer = await hetznerSizes({
          location: LOCATIONS.join(',',),
          memoryGiB: 4,
        },);
        // The cheapest type is printed first and a create would not take it.
        expect(typeOfRow(answer.lines[1] ?? '',),).toBe('cx43',);
        expect(answer.lines[1],).not.toContain(TAKEN_MARK,);
        // The smallest type that fits is printed second and is the one marked.
        expect(typeOfRow(answer.lines[2] ?? '',),).toBe('cx23',);
        expect(answer.lines[2],).toContain(TAKEN_MARK,);
        expect(
          answer.lines.filter(function marked(row,) {
            return row.includes(TAKEN_MARK,);
          },),
        ).toHaveLength(1,);
      },
    },),
    it({
      name: 'orders equal prices by size order and cheaper prices above it',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn({
          serverTypes: [
            serverType({ cores: 8, disk: 160, hourlyGross: '0.0100', memory: 16, name: 'cx43', },),
            serverType({ cores: 4, disk: 80, hourlyGross: '0.0050', memory: 8, name: 'cx33', },),
            serverType({ cores: 2, disk: 40, hourlyGross: '0.0050', memory: 4, name: 'cx23', },),
          ],
        },);
        /**
         Everything a create with these arguments could take.
         */
        const answer = await hetznerSizes({
          location: LOCATIONS.join(',',),
          memoryGiB: 4,
        },);
        expect(answer.lines,).toHaveLength(4,);
        expect(typeOfRow(answer.lines[1] ?? '',),).toBe('cx23',);
        expect(typeOfRow(answer.lines[2] ?? '',),).toBe('cx33',);
        expect(typeOfRow(answer.lines[3] ?? '',),).toBe('cx43',);
      },
    },),
    it({
      name: 'prints the type the default floors select, and says the floors are the default\'s',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn();
        const answer = await hetznerSizes({ location: LOCATIONS.join(',',), },);
        // A listing with no numbers is the listing a create with no numbers would
        // take, so its header names the floors the default set and where they came
        // from rather than leaving them to the reader.
        expect(answer.lines[0],).toContain(
          'fit the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number)',
        );
        expect(answer.lines,).toHaveLength(1 + 2,);
        // cx23 has two cores and 4 GB, so it misses the default floors; cx33 is the
        // smallest type that meets both and is the one marked.
        expect(answer.lines[1]?.startsWith('* cx33 '),).toBe(true,);
        expect(answer.lines[1],).toContain(TAKEN_MARK,);
        expect(answer.lines.join('\n',),).not.toContain('cx23',);
      },
    },),
    it({
      name: 'names the type the create walk chooses for a create that writes neither number',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn();
        /**
         The type the create's own walk chooses when the caller wrote no number.
         */
        const chosen = await chooseServerTypeName({
          explicitType: '',
          locations: LOCATIONS,
          request: {},
        },);
        // The default floors reached the create's walk: cx23 is offered and cheap
        // and is no longer what a numberless create takes.
        expect(chosen.serverTypeName,).toBe('cx33',);
        expect(chosen.floors.fromDefault,).toBe(true,);
      },
    },),
    it({
      name: 'prints a type named outright as it is',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn();
        const answer = await hetznerSizes({
          location: LOCATIONS.join(',',),
          serverType: 'cx43',
        },);
        expect(answer.lines[0],).toContain('a create that names a type outright makes it exactly as typed',);
        expect(answer.lines[1],).toContain('cx43 (8 cores, 16 GB of memory, 160 GB of disk)',);
        expect(answer.lines[1],).toContain(TAKEN_MARK,);
      },
    },),
    it({
      name: 'prints the figures without a currency when the pricing read is refused',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn({
          pricingAnswer: Response.json({ error: { code: 'denied', message: 'no', }, }, { status: 403, },),
        },);
        const answer = await hetznerSizes({
          location: LOCATIONS.join(',',),
          memoryGiB: 4,
        },);
        expect(answer.lines[1],).toContain('per hour gross',);
        expect(answer.lines[1],).not.toContain('EUR',);
      },
    },),
    it({
      name: 'names the nearest types and their prices when nothing fits',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn();
        /**
         What the refusal threw.
         */
        let caught: unknown;
        try {
          await hetznerSizes({
            location: LOCATIONS.join(',',),
            vcpus: 16,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        /**
         The refusal's message, which a person reads.
         */
        const {message} = (caught as Error);
        expect(message,).toContain('nothing in fsn1 on Hetzner can be made with at least 16 vCPUs',);
        expect(message,).toContain('cx43 (8 cores, 16 GB of memory, 160 GB of disk)',);
        expect(message,).toContain('8 fewer cores than asked',);
        expect(message,).toContain('0.029 EUR per hour gross',);
      },
    },),

    //endregion What it prints

    //region The mark is the create's own type

    it({
      name: 'marks the type the create walk chooses for the same arguments',
      fn: async () => {
        using _token = withToken();
        using _standIn = installStandIn();
        /**
         The arguments both commands are given, chosen so the cheapest type that
         fits is not the smallest one that fits.
         */
        const ask = {
          location: LOCATIONS.join(',',),
          memoryGiB: 8,
          vcpus: 4,
        };
        const answer = await hetznerSizes(ask,);
        /**
         The type a create chooses, read through the create's own walk.
         */
        const chosen = await chooseServerTypeName({
          explicitType: '',
          locations: LOCATIONS,
          request: {
            memoryGiB: 8,
            vcpus: 4,
          },
        },);
        // Positive control: the walk chose a type at all.
        expect(chosen.serverTypeName,).toBe('cx33',);
        expect(typeOfRow(answer.lines[1] ?? '',),).toBe(chosen.serverTypeName,);
      },
    },),

    //endregion The mark is the create's own type
  ],
},);
