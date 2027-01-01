/**
 Unit tests for `--rental spot|on-demand`: the command line reads the two words on
 `create`, `run`, `run-commit` and `sizes`, which places sell which kind, the
 refusals of a place that sells neither kind, and what the ready line and the
 run record say about the kind a machine was rented as. No machine is started.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { formatMessage, } from '@optique/core/message';
import { parseSync, } from '@optique/core/parser';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  backendSellsRental,
  beamSizesLines,
  beamTiersForRental,
  buildRunReportFromUsage,
  gcloudModelOfRental,
  gcloudRunCreate,
  gcloudRunSizes,
  hetznerRun,
  hetznerSizes,
  isProviderRecord,
  ovhCreate,
  ovhSizes,
  planCloudOffers,
  PROVIDER_RECORDS_DIR_ENV,
  providerRecordOf,
  readyProviderRecordOf,
  recordText,
  parser,
  readyLine,
  refuseRentalOfBackendThatRentsNothing,
  refuseSpotOnOnDemandBackend,
  rentalOfBeamTier,
  rentalOfGcloudModel,
  RENTAL_KINDS,
} from '../dist/final/node/index.mjs';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
} from './backend/price-lists/fixture.price-lists.ts';

process.env[PROVIDER_RECORDS_DIR_ENV] = await mkdtemp(join(
  scratchRoot(),
  'mvm-rental-kind-records-',
),);

/**
 What the parser read from some words, or `'refused'`.
 */
function parsed(words: readonly string[],): unknown {
  try {
    const result = parseSync(parser, words,);
    return result.success ? result.value : 'refused';
  }
  catch {
    return 'refused';
  }
}

/**
 The refusal message the parser answers for some words.
 */
function refusalOf(words: readonly string[],): string {
  try {
    const result = parseSync(parser, words,);
    return result.success ? 'accepted' : formatMessage(result.error,);
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

/**
 The message a refusal threw, or `'none'` when nothing was thrown.
 */
function refusal(run: () => void,): string {
  try {
    run();
    return 'none';
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the command line',
      children: [
        it({
          name: 'reads --rental spot or on-demand on create, run, run-commit and sizes',
          fn: async () => {
            expect(RENTAL_KINDS,).toEqual(['spot', 'on-demand',],);
            expect(parsed(['create', '--rental', 'spot', 'dev-01',],),).toMatchObject({ cmd: 'create', name: 'dev-01', rental: 'spot', },);
            expect(parsed(['create', '--rental', 'on-demand', 'dev-01',],),).toMatchObject({ cmd: 'create', rental: 'on-demand', },);
            expect(parsed(['run', '--rental', 'spot', '--', 'true',],),).toMatchObject({ cmd: 'run', rental: 'spot', words: ['true',], },);
            expect(parsed(['run-commit', '--rental', 'on-demand', '--', 'true',],),).toMatchObject({ cmd: 'runCommit', rental: 'on-demand', words: ['true',], },);
            expect(parsed(['sizes', '--rental', 'spot',],),).toMatchObject({ cmd: 'sizes', rental: 'spot', },);
          },
        },),
        it({
          name: 'leaves the rental kind unset when the caller names none, so every place keeps its order',
          fn: async () => {
            expect(parsed(['create', 'dev-01',],),).not.toHaveProperty('rental',);
            expect(parsed(['run', '--', 'true',],),).not.toHaveProperty('rental',);
            expect(parsed(['run-commit', '--', 'true',],),).not.toHaveProperty('rental',);
            expect(parsed(['sizes',],),).not.toHaveProperty('rental',);
          },
        },),
        it({
          name: 'refuses a rental word that is neither spot nor on-demand',
          fn: async () => {
            expect(parsed(['create', '--rental', 'preemptible', 'dev-01',],),).toBe('refused',);
            expect(parsed(['sizes', '--rental', 'yes',],),).toBe('refused',);
          },
        },),
        it({
          name: 'reads --no-spot on create, run, run-commit and sizes as on-demand',
          fn: async () => {
            expect(parsed(['create', 'dev-01', '--no-spot',],),).toMatchObject({ cmd: 'create', name: 'dev-01', rental: 'on-demand', },);
            expect(parsed(['run', '--no-spot', '--', 'true',],),).toMatchObject({ cmd: 'run', rental: 'on-demand', words: ['true',], },);
            expect(parsed(['run-commit', '--no-spot', '--', 'true',],),).toMatchObject({ cmd: 'runCommit', rental: 'on-demand', words: ['true',], },);
            expect(parsed(['sizes', '--no-spot',],),).toMatchObject({ cmd: 'sizes', rental: 'on-demand', },);
          },
        },),
        it({
          name: 'accepts --no-spot beside --rental on-demand on every command that takes --rental',
          fn: async () => {
            expect(parsed(['create', '--rental', 'on-demand', '--no-spot', 'dev-01',],),).toMatchObject({ cmd: 'create', rental: 'on-demand', },);
            expect(parsed(['run', '--rental', 'on-demand', '--no-spot', '--', 'true',],),).toMatchObject({ cmd: 'run', rental: 'on-demand', },);
            expect(parsed(['run-commit', '--rental', 'on-demand', '--no-spot', '--', 'true',],),).toMatchObject({ cmd: 'runCommit', rental: 'on-demand', },);
            expect(parsed(['sizes', '--rental', 'on-demand', '--no-spot',],),).toMatchObject({ cmd: 'sizes', rental: 'on-demand', },);
          },
        },),
        it({
          name: 'refuses --no-spot beside --rental spot in one sentence naming both words',
          fn: async () => {
            for (const words of [
              ['create', '--rental', 'spot', '--no-spot', 'dev-01',],
              ['run', '--rental', 'spot', '--no-spot', '--', 'true',],
              ['run-commit', '--rental', 'spot', '--no-spot', '--', 'true',],
              ['sizes', '--rental', 'spot', '--no-spot',],
            ]) {
              const message = refusalOf(words,);
              expect(message,).toContain('--no-spot',);
              expect(message,).toContain('--rental spot',);
              expect(message,).not.toContain('\n',);
            }
          },
        },),
      ],
    }),
    describe({
      name: 'what each place sells',
      children: [
        it({
          name: 'says which rented places sell spot, on-demand or both, and that local and host places sell neither',
          fn: async () => {
            expect(backendSellsRental({ backend: 'gcloud', rental: 'spot', },),).toBe(true,);
            expect(backendSellsRental({ backend: 'aws', rental: 'on-demand', },),).toBe(true,);
            expect(backendSellsRental({ backend: 'beam', rental: 'spot', },),).toBe(true,);
            expect(backendSellsRental({ backend: 'beam-container', rental: 'on-demand', },),).toBe(true,);
            expect(backendSellsRental({ backend: 'gcloud-run', rental: 'spot', },),).toBe(false,);
            expect(backendSellsRental({ backend: 'gcloud-run', rental: 'on-demand', },),).toBe(true,);
            expect(backendSellsRental({ backend: 'hetzner', rental: 'spot', },),).toBe(false,);
            expect(backendSellsRental({ backend: 'hetzner', rental: 'on-demand', },),).toBe(true,);
            expect(backendSellsRental({ backend: 'ovh', rental: 'spot', },),).toBe(false,);
            expect(backendSellsRental({ backend: 'ovh', rental: 'on-demand', },),).toBe(true,);
            for (const backend of ['podman', 'libvirt', 'hyper-v', 'utm', 'windows-sandbox',]) {
              expect(backendSellsRental({ backend, rental: 'spot', },),).toBe(false,);
              expect(backendSellsRental({ backend, rental: 'on-demand', },),).toBe(false,);
            }
          },
        },),
        it({
          name: 'maps a rental kind to the provider model or tier and back',
          fn: async () => {
            expect(gcloudModelOfRental('spot',),).toBe('SPOT',);
            expect(gcloudModelOfRental('on-demand',),).toBe('STANDARD',);
            expect(rentalOfGcloudModel('SPOT',),).toBe('spot',);
            expect(rentalOfGcloudModel('STANDARD',),).toBe('on-demand',);
            expect(rentalOfBeamTier('spot',),).toBe('spot',);
            expect(rentalOfBeamTier('shared',),).toBe('on-demand',);
            expect(rentalOfBeamTier('performance',),).toBe('on-demand',);
          },
        },),
      ],
    }),
    describe({
      name: 'refusals',
      children: [
        it({
          name: 'refuses a rental kind on a place that rents nothing in one sentence saying where its machines run',
          fn: async () => {
            const message = refusal(() => {
              refuseRentalOfBackendThatRentsNothing({ backend: 'libvirt', rental: 'spot', runsOn: 'on this computer', },);
            },);
            expect(message,).toContain('the libvirt backend rents nothing',);
            expect(message,).toContain('on this computer',);
            expect(message,).toContain('--rental spot',);
          },
        },),
        it({
          name: 'refuses spot on a place that sells on-demand alone and allows on-demand',
          fn: async () => {
            const message = refusal(() => {
              refuseSpotOnOnDemandBackend({ backend: 'hetzner', rental: 'spot', },);
            },);
            expect(message,).toContain('the hetzner backend has no spot machines',);
            expect(message,).toContain('--rental spot',);
            expect(refusal(() => {
              refuseSpotOnOnDemandBackend({ backend: 'hetzner', rental: 'on-demand', },);
            },),).toBe('none',);
          },
        },),
      ],
    }),
    describe({
      name: 'what names the machine',
      children: [
        it({
          name: 'prints the rental kind on the ready line when the machine was rented',
          fn: async () => {
            const line = readyLine({
              backend: 'gcloud',
              cloud: 'Google Cloud',
              machineType: 'n4-highcpu-4',
              name: 'dev-01',
              rental: 'spot',
              zone: 'us-central1-a',
            },);
            expect(line,).toContain('rented as spot',);
            const local = readyLine({ backend: 'libvirt', name: 'dev-01', },);
            expect(local,).not.toContain('rented as',);
          },
        },),
      ],
    }),
    describe({
      name: 'the machine record',
      children: [
        it({
          name: 'writes the rental kind the machine was rented as and refuses a word that is neither kind',
          fn: async () => {
            const identity = { pid: 42, processStart: 'start', };
            const creating = providerRecordOf({
              attempt: 'a',
              createdAt: '2026-12-31T12:00:00+00:00',
              identity,
              name: 'dev-01',
              owner: 'run',
              provider: 'gcloud',
              rental: 'spot',
              state: 'creating',
            },);
            expect(creating.rental,).toBe('spot',);
            const ready = readyProviderRecordOf({ creating, providerName: 'mvm-dev-01', rental: 'on-demand', },);
            expect(ready.rental,).toBe('on-demand',);
            expect(recordText(ready,),).toContain('"rental": "on-demand"',);
            expect(isProviderRecord(ready,),).toBe(true,);
            expect(isProviderRecord({ ...ready, rental: 'preemptible', },),).toBe(false,);
          },
        },),
      ],
    }),
    describe({
      name: 'the virtual provider offers',
      children: [
        it({
          name: 'keeps only offers of the rental kind asked for, so a place that sells no spot is passed over for spot',
          fn: async () => {
            const prices = fixtureGcloudPriceListRead();
            const base = {
              beamPrices: fixtureBeamPriceListRead(),
              cloudRunOffers: [{ memoryGiB: 8, priceStatus: 'current' as const, region: 'us-central1', vcpus: 4, },],
              cloudRunPrices: fixtureCloudRunPriceListRead(),
              exclusions: new Map(),
              gcloudOffers: [],
              gcloudPrices: prices,
            };
            const spotPlanned = planCloudOffers({ ...base, args: { name: 'dev-01', rental: 'spot', }, },);
            expect(spotPlanned.offers.every((offer) => offer.provider !== 'gcloud-run',),).toBe(true,);
            expect(spotPlanned.offers.every((offer) => (offer.provider !== 'beam-container') || offer.description.includes(' spot '),),).toBe(true,);
            expect(spotPlanned.offers.filter((offer) => offer.provider === 'beam',).map((offer) => offer.description,),).toHaveLength(1,);
            expect(spotPlanned.offers.some((offer) => offer.provider === 'beam-container',),).toBe(true,);
            const onDemandPlanned = planCloudOffers({ ...base, args: { name: 'dev-01', rental: 'on-demand', }, },);
            expect(onDemandPlanned.offers.some((offer) => offer.provider === 'gcloud-run',),).toBe(true,);
            expect(onDemandPlanned.offers.filter((offer) => offer.provider === 'beam',).every((offer) => !offer.description.includes('Beam spot'),),).toBe(true,);
            expect(onDemandPlanned.offers.filter((offer) => offer.provider === 'beam',).map((offer) => offer.description,),).toHaveLength(2,);
            expect(onDemandPlanned.offers.filter((offer) => offer.provider === 'beam-container',).every((offer) => !offer.description.includes(' spot '),),).toBe(true,);
            const all = planCloudOffers({ ...base, args: { name: 'dev-01', }, },);
            expect(all.offers.some((offer) => (offer.provider === 'beam') && offer.description.includes('Beam spot'),),).toBe(true,);
            expect(all.offers.some((offer) => offer.provider === 'gcloud-run',),).toBe(true,);
          },
        },),
      ],
    }),
    describe({
      name: 'a place that sells on-demand alone',
      children: [
        it({
          name: 'refuses spot on Google Cloud Run, Hetzner Cloud and OVHcloud in one sentence each',
          fn: async () => {
            const caught = async (run: () => Promise<unknown>,): Promise<string> => {
              try {
                await run();
                return 'none';
              }
              catch (error) {
                return caughtValueText(error,);
              }
            };
            expect(await caught(() => gcloudRunCreate({ name: 'dev-01', rental: 'spot', },),),).toContain('the gcloud-run backend has no spot machines',);
            expect(await caught(() => gcloudRunSizes({ rental: 'spot', },),),).toContain('the gcloud-run backend has no spot machines',);
            expect(await caught(async () => hetznerRun({ rental: 'spot', words: ['true',], },),),).toContain('the hetzner backend has no spot machines',);
            expect(await caught(() => hetznerSizes({ rental: 'spot', },),),).toContain('the hetzner backend has no spot machines',);
            expect(await caught(() => ovhCreate({ name: 'dev-01', rental: 'spot', },),),).toContain('the ovh backend has no spot machines',);
            expect(await caught(() => ovhSizes({ rental: 'spot', },),),).toContain('the ovh backend has no spot machines',);
          },
        },),
      ],
    }),
    describe({
      name: 'Beam tiers',
      children: [
        it({
          name: 'keeps spot for spot, shared and performance for on-demand, and lists only the kind asked for',
          fn: async () => {
            expect(beamTiersForRental({ rental: 'spot', },),).toEqual(['spot',],);
            expect(beamTiersForRental({ rental: 'on-demand', },),).toEqual(['shared', 'performance',],);
            expect(beamTiersForRental({},),).toEqual(['spot', 'shared', 'performance',],);
            const allocation = { memoryGiB: 8, vcpus: 4, };
            const floors = { fromDefault: true, request: allocation, };
            const prices = fixtureBeamPriceListRead();
            const spot = beamSizesLines({ allocation, floors, prices, rental: 'spot', },);
            expect(spot,).toHaveLength(2,);
            expect(spot[0],).toContain('spot tier alone',);
            expect(spot[1]?.startsWith('* ',),).toBe(true,);
            expect(spot[1],).toContain('spot tier',);
            const onDemand = beamSizesLines({ allocation, floors, prices, rental: 'on-demand', },);
            expect(onDemand,).toHaveLength(3,);
            expect(onDemand[0],).toContain('shared first, then performance',);
            expect(onDemand[1]?.startsWith('* ',),).toBe(true,);
            expect(onDemand[1],).toContain('shared tier',);
            expect(onDemand[2],).toContain('performance tier',);
          },
        },),
      ],
    }),
    describe({
      name: 'the run record',
      children: [
        it({
          name: 'records which rental kind the machine ran as and names it on the summary line',
          fn: async () => {
            const built = buildRunReportFromUsage({
              created: {
                machineKind: 'virtual-machine',
                rental: 'on-demand',
                size: { vcpus: 4, },
                sizeLine: '',
              },
              job: {
                command: 'true',
                packageFolder: '.',
                repository: 'https://example.invalid/owner/repo.git',
              },
              provider: 'gcloud',
              status: 0,
              usage: {
                averageProcessors: 0.2,
                commandSeconds: 1,
                cpuSeconds: 0,
                highestProcessors: 0.4,
                machineCreateSeconds: 1,
                memoryKills: 0,
                peakMemoryBytes: 100,
                setupSeconds: 1,
              },
            },);
            expect(built.record.rental,).toBe('on-demand',);
            expect(built.summaryLine,).toContain('rented as on-demand',);
            const local = buildRunReportFromUsage({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 4, },
                sizeLine: '',
              },
              job: {
                command: 'true',
                packageFolder: '.',
                repository: 'https://example.invalid/owner/repo.git',
              },
              provider: 'libvirt',
              status: 0,
              usage: {
                averageProcessors: 0.2,
                commandSeconds: 1,
                cpuSeconds: 0,
                highestProcessors: 0.4,
                machineCreateSeconds: 1,
                memoryKills: 0,
                peakMemoryBytes: 100,
                setupSeconds: 1,
              },
            },);
            expect(local.record.rental,).toBeUndefined();
          },
        },),
      ],
    }),
  ],
},);
