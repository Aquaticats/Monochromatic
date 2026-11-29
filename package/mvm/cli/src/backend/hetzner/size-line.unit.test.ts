/**
 Cases for the one line a Hetzner create prints about the machine it takes, which
 is also the line an MCP caller is answered with.

 The type below is a stand-in written by hand from `GET /server_types` as
 `https://docs.hetzner.cloud/#server-types` documents it, never a recording, and
 no request leaves this process: the cases read no API at all.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type {
  HetznerServerType,
  SizeFloors,
} from '../../../dist/final/node/index.mjs';
import {
  describeChosenSize,
  NOT_SIZED,
} from '../../../dist/final/node/index.mjs';

//region The stand-in type and floors

/**
 One server type as `GET /server_types` documents it, carrying only the fields
 this build reads, so the line's words are compared with a record rather than
 with a second hand-written sentence.
 */
const TYPE: HetznerServerType = {
  architecture: 'x86',
  cores: 4,
  cpu_type: 'shared',
  deprecation: null,
  disk: 80,
  memory: 8,
  name: 'cx33',
  prices: [{
    location: 'fsn1',
    price_hourly: { gross: '0.0151', },
    price_monthly: { gross: '9.0000', },
  },],
};

/**
 Locations the hour of the machine is read for, which is the one the type is
 offered in.
 */
const LOCATIONS = ['fsn1',];

/**
 Currency the account's pricing header names, standing for what `GET /pricing`
 answers.
 */
const CURRENCY = 'EUR';

/**
 The floors a create has in effect when the caller wrote both numbers.
 */
const CALLER_FLOORS: SizeFloors = {
  fromDefault: false,
  request: {
    memoryGiB: 4,
    vcpus: 2,
  },
};

/**
 The floors a create has in effect when the caller wrote neither number.
 */
const DEFAULT_FLOORS: SizeFloors = {
  fromDefault: true,
  request: {
    memoryGiB: 8,
    vcpus: 4,
  },
};

//endregion The stand-in type and floors

await describe({
  name: describeChosenSize.name,
  children: [
    //region Whose floors the line names

    it({
      name: 'names the caller\'s own floors when the caller wrote both numbers',
      fn: async () => {
        expect(describeChosenSize({
          currency: '',
          floors: CALLER_FLOORS,
          locations: LOCATIONS,
          record: TYPE,
          serverTypeName: TYPE.name,
        },),).toBe(
          'size at least 2 vCPUs and at least 4 GiB of memory fits cx33 (4 cores, 8 GB of memory, 80 GB of disk)',
        );
      },
    },),
    it({
      name: 'names the default\'s floors and the hour when the caller wrote neither number',
      fn: async () => {
        expect(describeChosenSize({
          currency: CURRENCY,
          floors: DEFAULT_FLOORS,
          locations: LOCATIONS,
          record: TYPE,
          serverTypeName: TYPE.name,
        },),).toBe(
          'the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory, since the caller wrote neither number, fit cx33 (4 cores, 8 GB of memory, 80 GB of disk), 0.0151 EUR per hour gross, which includes VAT as Hetzner states it and excludes the public IPv4 address every server also gets',
        );
      },
    },),
    it({
      name: 'prints the figure without a currency when the pricing read was refused',
      fn: async () => {
        expect(describeChosenSize({
          currency: '',
          floors: DEFAULT_FLOORS,
          locations: LOCATIONS,
          record: TYPE,
          serverTypeName: TYPE.name,
        },),).toContain('0.0151 per hour gross',);
      },
    },),

    //endregion Whose floors the line names

    //region A size named outright

    it({
      name: 'says a named size is made exactly as typed, with no floors and no hour',
      fn: async () => {
        expect(describeChosenSize({
          currency: CURRENCY,
          floors: {
            fromDefault: false,
            request: {},
          },
          locations: LOCATIONS,
          record: NOT_SIZED,
          serverTypeName: 'ccx13',
        },),).toBe('server type ccx13, named outright and made as typed',);
      },
    },),

    //endregion A size named outright
  ],
},);
