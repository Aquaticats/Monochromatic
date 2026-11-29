/**
 Unit tests for region selection: the default list holds every region of the
 project that can take an instance, whatever its country, ordered by the
 continent its own field names against the account's API host and then by name;
 an unusable region and a region that offers no instance service are left out; and
 an explicit `--location` or `MVM_OVH_REGIONS` replaces the default list in that
 order.

 Region bodies here are stand-ins written by hand from OVHcloud's schema
 (`cloud.Region`), never a recording, so nothing in this file claims what
 OVHcloud really answers for a project.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  listDefaultRegions,
  orderRegions,
  resolveRegions,
  selectDefaultRegions,
  type OvhRegion,
} from '../../../dist/final/node/index.mjs';
import {
  cloudPath,
  errorFrom,
  installEnv,
  installStandIn,
  jsonAnswer,
  regionAnswer,
  withEnv,
} from './fixture.ovh-api-stand-in.ts';

//region Fixtures

/**
 The API root this backend's own default names, which decides which continent the
 default list puts first.
 */
const CANADIAN_API_ROOT = 'https://ca.api.ovh.com';

/**
 The European API root, for the case that reads the same regions through another
 host.
 */
const EUROPEAN_API_ROOT = 'https://eu.api.ovh.com';

/**
 Regions whose names would mislead a reader and whose fields are the only thing
 that decides them: an American region named for a Canadian city, two Canadian
 regions, a European one, a Canadian region that is down, and a region with no
 country. Two more cannot take a machine: `bhs` offers storage only, the shape a
 live project showed on 2026-11-28 beside `BHS5`, and `cac1` lists an instance
 service that is down.

 The live project of 2026-11-29 answered `NA` for `BHS5` and `EU` for every one of
 its eight European regions, which is the only continent pair this file's order
 cases need.
 */
const REGIONS = [
  regionAnswer({
    countryCode: 'us',
    name: 'ottawa-ca',
  },),
  regionAnswer({ name: 'bhs5', },),
  regionAnswer({ name: 'gra11', },),
  regionAnswer({
    continentCode: 'EU',
    countryCode: 'fr',
    name: 'eu-west-par',
  },),
  regionAnswer({
    name: 'toronto-ca',
    status: 'DOWN',
  },),
  regionAnswer({
    name: 'bhs',
    services: [
      {
        endpoint: 'https://storage.stand-in.invalid/',
        name: 'storage',
        status: 'UP',
      },
    ],
  },),
  regionAnswer({
    name: 'cac1',
    services: [
      {
        endpoint: 'https://compute.stand-in.invalid/',
        name: 'instance',
        status: 'DOWN',
      },
    ],
  },),
] as const satisfies readonly OvhRegion[];

//endregion Fixtures

await describe({
  name: 'ovh regions',
  concurrency: 1,
  children: [
    //region Selection

    it({
      name: 'selectDefaultRegions keeps every region that is up and offers instances, whatever its country',
      fn: async () => {
        expect(
          selectDefaultRegions({
            details: REGIONS,
            endpointRoot: CANADIAN_API_ROOT,
          },),
        ).toEqual(['bhs5', 'gra11', 'ottawa-ca', 'eu-west-par',],);
      },
    },),
    it({
      name: 'selectDefaultRegions holds a region outside Canada, which the country rule used to leave out',
      fn: async () => {
        /**
         Names selected from regions whose only instances capable ones are
         Canadian, American and European.
         */
        const selected = selectDefaultRegions({
          details: REGIONS,
          endpointRoot: CANADIAN_API_ROOT,
        },);
        expect(selected,).toContain('eu-west-par',);
        expect(selected,).toContain('ottawa-ca',);
      },
    },),
    it({
      name: 'selectDefaultRegions reads the region fields, not the region name',
      fn: async () => {
        expect(
          selectDefaultRegions({
            details: REGIONS,
            endpointRoot: CANADIAN_API_ROOT,
          },),
        ).not.toContain('toronto-ca',);
      },
    },),
    it({
      name: 'selectDefaultRegions leaves out a region that offers no instance service that is up',
      fn: async () => {
        /**
         Names selected from regions that include a storage-only one and one
         whose instance service is down.
         */
        const selected = selectDefaultRegions({
          details: REGIONS,
          endpointRoot: CANADIAN_API_ROOT,
        },);
        expect(selected,).not.toContain('bhs',);
        expect(selected,).not.toContain('cac1',);
      },
    },),
    it({
      name: 'selectDefaultRegions returns nothing when no region qualifies',
      fn: async () => {
        expect(
          selectDefaultRegions({
            details: REGIONS.slice(
              4,
              5,
            ),
            endpointRoot: CANADIAN_API_ROOT,
          },),
        ).toEqual([],);
      },
    },),

    //endregion Selection

    //region Order

    it({
      name: 'orderRegions puts the account own continent first and names the rest in name order',
      fn: async () => {
        expect(
          orderRegions({
            details: REGIONS,
            endpointRoot: CANADIAN_API_ROOT,
          },),
        ).toEqual([
          'bhs',
          'bhs5',
          'cac1',
          'gra11',
          'ottawa-ca',
          'toronto-ca',
          'eu-west-par',
        ],);
      },
    },),
    it({
      name: 'orderRegions puts Europe first when the account is served from the European host',
      fn: async () => {
        /**
         Every region in the order the European host asks for, which puts the
         continent the host sits on before the one across the ocean.
         */
        const ordered = orderRegions({
          details: REGIONS,
          endpointRoot: EUROPEAN_API_ROOT,
        },);
        expect(ordered,)
          .toEqual([
            'eu-west-par',
            'bhs',
            'bhs5',
            'cac1',
            'gra11',
            'ottawa-ca',
            'toronto-ca',
          ],);
      },
    },),
    it({
      name: 'orderRegions falls back to name order for a host whose continent this build does not know',
      fn: async () => {
        expect(
          orderRegions({
            details: REGIONS,
            endpointRoot: 'https://api.example.invalid',
          },),
        ).toEqual([
          'bhs',
          'bhs5',
          'cac1',
          'eu-west-par',
          'gra11',
          'ottawa-ca',
          'toronto-ca',
        ],);
      },
    },),
    it({
      name: 'orderRegions reads the continent field, not the country or the name',
      fn: async () => {
        /**
         One region whose name says Europe and whose continent field says North
         America, which is what the order follows.
         */
        const ordered = orderRegions({
          details: [
            regionAnswer({
              continentCode: 'EU',
              countryCode: 'fr',
              name: 'aaa-europe',
            },),
            regionAnswer({
              countryCode: 'us',
              name: 'zzz-america',
            },),
          ],
          endpointRoot: CANADIAN_API_ROOT,
        },);
        expect(ordered,).toEqual(['zzz-america', 'aaa-europe',],);
      },
    },),

    //endregion Order

    //region Resolution

    it({
      name: 'resolveRegions lets an explicit location series win',
      fn: async () => {
        await using _env = await installEnv();
        using _set = withEnv({
          name: 'MVM_OVH_REGIONS',
          value: 'from-env',
        },);
        expect(await resolveRegions('first, second',),).toEqual(['first', 'second',],);
      },
    },),
    it({
      name: 'resolveRegions takes MVM_OVH_REGIONS when no location is given',
      fn: async () => {
        await using _env = await installEnv();
        using _set = withEnv({
          name: 'MVM_OVH_REGIONS',
          value: 'from-env, other-env',
        },);
        expect(await resolveRegions(),).toEqual(['from-env', 'other-env',],);
      },
    },),
    it({
      name: 'resolveRegions reads the project own regions when nothing overrides them',
      fn: async () => {
        await using _env = await installEnv();
        using standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/region',)) {
            return jsonAnswer([
              'bhs5',
              'eu-west-par',
              'ottawa-ca',
              'toronto-ca',
            ],);
          }
          return jsonAnswer(REGIONS.find(function named(region,) {
            return call.path === cloudPath(`/region/${region.name}`,);
          },) ?? {},);
        },);
        expect(await resolveRegions(),).toEqual(['bhs5', 'ottawa-ca', 'eu-west-par',],);
        // One clock read, one region list, and one detail read per region name.
        expect(standIn.calls.length,).toBe(6,);
      },
    },),
    //endregion Resolution

    //region Empty project

    it({
      name: 'listDefaultRegions throws naming the overrides when no region can take an instance',
      fn: async () => {
        await using _env = await installEnv();
        using _standIn = installStandIn(function answer(call,) {
          if (call.path === cloudPath('/region',)) {
            return jsonAnswer(['ottawa-ca',],);
          }
          return jsonAnswer(regionAnswer({
            countryCode: 'us',
            name: 'ottawa-ca',
            status: 'DOWN',
          },),);
        },);
        const error = await errorFrom({ run: () => listDefaultRegions() },);
        expect(Error.isError(error,),).toBe(true,);
        const text = caughtValueText(error,);
        expect(text,).toContain('instance',);
        expect(text,).toContain('MVM_OVH_REGIONS',);
        expect(text,).not.toContain('countryCode',);
      },
    },),

    //endregion Empty project
  ],
},);
