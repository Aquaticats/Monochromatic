/**
 Controls for ordering the spot offers of a provider that has just had a spot
 machine taken away behind the other spot offers: its spot offer moves behind,
 its on-demand offer and container offers keep their place, it is still asked
 when every other provider refuses, all spot providers naughty keeps the order,
 the log is read once for one call, an unreadable log changes nothing, and one
 line on standard error names the provider, why and since when.

 Every provider is a stand-in, the log lives in a disposable folder, and no
 cloud or real log is reached.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  AwsCreateFailureError,
  BeamCreateFailureError,
  ContainerRouteFailureError,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  GcloudCreateFailureError,
  SPOT_MACHINE_LOG_DIR_ENV,
  SPOT_MACHINE_LOG_FILE_NAME,
  type AwsChainOffers,
  type Backend,
  type BeamPriceListRead,
  type CloudRunPricedOffer,
  type CloudRunPriceListRead,
  type CreatedMachine,
  type GcloudPricedOffer,
  type GcloudPriceListRead,
  type LocalContainerToolchainCheck,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type SpotProviderVerdict,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import {
  it,
} from '../../fixture.test-limits.ts';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 Which provider one stand-in stands for.
 */
type StandInKind = 'aws' | 'beam' | 'beam-container' | 'gcloud' | 'gcloud-run' | 'libvirt' | 'podman';

/**
 One stand-in provider's calls and held machines.
 */
type StandIn = {
  readonly kind: StandInKind;
  readonly backend: Backend;
  readonly machines: Map<string, VmInfo>;
  readonly creates: Parameters<Backend['create']>[0][];
  createError?: Error;
};

/**
 One create call any provider received, in the order asked.
 */
type CreateCall = {
  readonly args: Parameters<Backend['create']>[0];
  readonly provider: StandInKind;
};

/**
 Everything one case works with.
 */
type World = {
  readonly backend: Backend;
  readonly calls: CreateCall[];
  readonly providers: Record<StandInKind, StandIn>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds one stand-in provider over an in-memory machine map.

 @param calls - shared call log, in the order asked

 @param kind - provider this stand-in stands for

 @returns the stand-in
 */
function standIn({
  calls,
  kind,
}: {
  readonly calls: CreateCall[];
  readonly kind: StandInKind;
},): StandIn {
  /**
   Machines this stand-in holds.
   */
  const machines = new Map<string, VmInfo>();
  /**
   Creates this stand-in received.
   */
  const creates: Parameters<Backend['create']>[0][] = [];
  /**
   The stand-in record.
   */
  const record: StandIn = {
    backend: {
      clone: async function clone(): Promise<void> {},
      create: async function create(args,): Promise<CreatedMachine> {
        creates.push(args,);
        calls.push({
          args,
          provider: kind,
        },);
        if (record.createError !== undefined)
          throw record.createError;
        machines.set(
          args.name,
          {
            name: args.name,
            state: 'running',
          },
        );
        return {
          machineKind: ((kind === 'podman') || (kind === 'beam-container') || (kind === 'gcloud-run'))
            ? 'container'
            : 'virtual-machine',
          provider: kind,
          providerName: `${kind}-${args.name}`,
          sizeLine: `${kind} size for ${args.name}`,
        };
      },
      destroy: async function destroy(target,) {
        machines.delete(target.word,);
      },
      destroyAll: async function destroyAll(): Promise<void> {
        machines.clear();
      },
      exec: async function exec() {
        return {
          exitCode: 0,
          stderr: '',
          stdout: `ran on ${kind}`,
        };
      },
      leftovers: async function leftovers() {
        return [];
      },
      list: async function list() {
        return [...machines.values(),];
      },
      pullFile: async function pullFile() {
        return Buffer.from('',);
      },
      pushFile: async function pushFile(args,) {
        return args.guestPath;
      },
      run: async function run() {
        throw new Error('a stand-in run is never called directly',);
      },
      shell: async function shell(): Promise<void> {},
      sizes: async function sizes() {
        return { lines: [`${kind} sizes`,], };
      },
      update: async function update(): Promise<void> {},
    },
    creates,
    kind,
    machines,
  };
  return record;
}

/**
 Builds one Google Cloud virtual-machine offer.

 @param model - whether it is spot or standard capacity

 @param priceUsdPerHour - hourly price in USD

 @returns the offer
 */
function gcloudOffer({
  model,
  priceUsdPerHour,
}: {
  readonly model: 'SPOT' | 'STANDARD';
  readonly priceUsdPerHour: number;
},): GcloudPricedOffer {
  return {
    custom: false,
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    model,
    priceReadOn: FIXTURE_PRICE_READ_ON,
    priceStatus: 'current',
    priceUsdPerHour,
    region: 'stand-in-region',
    vcpus: 4,
    zone: `stand-in-zone-${model.toLowerCase()}`,
  };
}

/**
 Builds one Cloud Run job offer.

 @param priceUsdPerHour - hourly price in USD

 @returns the offer
 */
function cloudRunOffer(priceUsdPerHour: number,): CloudRunPricedOffer {
  return {
    memoryGiB: 8,
    priceReadOn: FIXTURE_PRICE_READ_ON,
    priceStatus: 'current',
    priceUsdPerHour,
    region: 'container-region',
    vcpus: 4,
  };
}

/**
 Builds the unusable local toolchain answer.

 @returns unusable check
 */
function unusableToolchain(): LocalToolchainCheck {
  return {
    kvm: false,
    platform: 'linux',
    qemuImg: false,
    reason: 'stand-in local toolchain unavailable',
    usable: false,
    virsh: false,
  };
}

/**
 Builds the unusable local container toolchain answer.

 @returns unusable check
 */
function unusableContainerToolchain(): LocalContainerToolchainCheck {
  return {
    platform: 'linux',
    podman: false,
    reason: 'stand-in podman unavailable',
    usable: false,
  };
}

/**
 Builds one case's stand-in world.

 @param options - offers, prices, clock and verdict reader overrides

 @returns the world
 */
async function buildWorld({
  awsOffers,
  beamPrices,
  cloudRunOffers,
  gcloudOffers,
  now = function fixedNow(): Date {
    return new Date('2026-12-31T23:15:00Z',);
  },
  readSpotLog = false,
  spotProviderVerdicts,
}: {
  readonly awsOffers?: () => Promise<AwsChainOffers>;
  readonly beamPrices?: () => Promise<BeamPriceListRead>;
  readonly cloudRunOffers?: (input: {
    readonly args: Parameters<Backend['create']>[0];
    readonly prices: CloudRunPriceListRead;
  },) => Promise<readonly CloudRunPricedOffer[]>;
  readonly gcloudOffers?: (input: {
    readonly args: Parameters<Backend['create']>[0];
    readonly prices: GcloudPriceListRead;
  },) => Promise<readonly GcloudPricedOffer[]>;
  readonly now?: () => Date;
  readonly readSpotLog?: boolean;
  readonly spotProviderVerdicts?: () => Promise<ReadonlyMap<string, SpotProviderVerdict>>;
} = {},): Promise<World> {
  /**
   Calls every provider received, in order.
   */
  const calls: CreateCall[] = [];
  /**
   One stand-in per provider.
   */
  const providers: Record<StandInKind, StandIn> = {
    aws: standIn({
      calls,
      kind: 'aws',
    },),
    beam: standIn({
      calls,
      kind: 'beam',
    },),
    'beam-container': standIn({
      calls,
      kind: 'beam-container',
    },),
    gcloud: standIn({
      calls,
      kind: 'gcloud',
    },),
    'gcloud-run': standIn({
      calls,
      kind: 'gcloud-run',
    },),
    libvirt: standIn({
      calls,
      kind: 'libvirt',
    },),
    podman: standIn({
      calls,
      kind: 'podman',
    },),
  };
  /**
   Disposable record folder.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-naughty-spot-',
  ),);
  /**
   Record store in the disposable folder.
   */
  const records = createProviderRecordStore({
    dir,
    overrides: {
      isAlive: function alive(pid: number,) {
        return pid === process.pid;
      },
      processStartOf: async function startOf(pid: number,) {
        return (pid === process.pid)
          ? { found: true as const, start: 'start-current', }
          : { found: false as const, gone: true, };
      },
    },
  },);
  /**
   The virtual backend over the stand-ins.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchain(): Promise<LocalContainerToolchainCheck> {
      return unusableContainerToolchain();
    },
    isLocalCustomTemplate: async function notCustom(): Promise<boolean> {
      return false;
    },
    listAwsOffers: awsOffers ?? async function noAmazon(): Promise<AwsChainOffers> {
      return { offers: [], };
    },
    listCloudRunOffers: cloudRunOffers ?? async function defaultRunOffers(): Promise<readonly CloudRunPricedOffer[]> {
      return [cloudRunOffer(0.2,),];
    },
    listGcloudOffers: gcloudOffers ?? async function defaultGcloudOffers(): Promise<readonly GcloudPricedOffer[]> {
      return [gcloudOffer({
        model: 'SPOT',
        priceUsdPerHour: 0.05,
      },),];
    },
    logReadings: function noReadings(): void {},
    newAttemptId: function attempt(): string {
      return 'attempt-1';
    },
    notifyOwner: async function notice() {
      return { failure: '', sent: true, };
    },
    now,
    probeResources: async function probe(): Promise<LocalResourceProbe> {
      return { atOrAboveThreshold: false, readings: [], };
    },
    providers: {
      aws: providers.aws.backend,
      beam: providers.beam.backend,
      'beam-container': providers['beam-container'].backend,
      gcloud: providers.gcloud.backend,
      'gcloud-run': providers['gcloud-run'].backend,
      libvirt: providers.libvirt.backend,
      podman: providers.podman.backend,
    },
    readBeamPriceList: beamPrices ?? async function beamRates(): Promise<BeamPriceListRead> {
      return fixtureBeamPriceListRead();
    },
    readCloudRunPriceList: async function cloudRunRates(): Promise<CloudRunPriceListRead> {
      return fixtureCloudRunPriceListRead();
    },
    readGcloudPriceList: async function gcloudRates(): Promise<GcloudPriceListRead> {
      return fixtureGcloudPriceListRead();
    },
    records,
    ...(readSpotLog
      ? {}
      : {
        spotProviderVerdicts: spotProviderVerdicts ?? async function noNaughtyProviders() {
          return new Map();
        },
      }),
    toolchain: async function toolchain(): Promise<LocalToolchainCheck> {
      return unusableToolchain();
    },
  },);
  return {
    backend,
    calls,
    providers,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 Makes every offered stand-in refuse for capacity, so the order of asks shows.

 @param world - the case's world
 */
function allRefuseCapacity(world: World,): void {
  world.providers.aws.createError = new AwsCreateFailureError({
    kind: 'capacity',
    message: 'Amazon had no capacity',
  },);
  world.providers.beam.createError = new BeamCreateFailureError({
    kind: 'capacity',
    message: 'Beam had no capacity',
  },);
  world.providers['beam-container'].createError = new ContainerRouteFailureError({
    kind: 'capacity',
    message: 'Beam container sandbox had no capacity',
  },);
  world.providers.gcloud.createError = new GcloudCreateFailureError({
    kind: 'capacity',
    message: 'Google Cloud had no capacity',
  },);
  world.providers['gcloud-run'].createError = new ContainerRouteFailureError({
    kind: 'capacity',
    message: 'Cloud Run had no capacity',
  },);
  world.providers.libvirt.createError = new Error('local refused',);
  world.providers.podman.createError = new Error('local refused',);
}

/**
 Names one create call, so an order of asks reads plainly.

 @param call - one recorded create

 @returns its short name
 */
function nameOfCall(call: CreateCall,): string {
  const { args, provider, } = call;
  if (provider === 'beam')
    return `beam:${args.cpuTier ?? ''}`;
  if (provider === 'beam-container')
    return `beam-container:${args.cpuTier ?? ''}`;
  if (provider === 'gcloud')
    return `gcloud:${args.provisioningModel ?? ''}`;
  if (provider === 'gcloud-run')
    return `gcloud-run:${args.location ?? ''}`;
  if (provider === 'aws')
    return `aws:${args.awsMarket ?? ''}`;
  return provider;
}

/**
 Names every recorded create call in order.

 @param calls - recorded calls

 @returns short names
 */
function orderOf(calls: readonly CreateCall[],): string[] {
  return calls.map(nameOfCall,);
}

/**
 Builds a verdict map with naughty providers whose newest machine was taken away
 at the given moment with the given reason.

 @param entries - provider, moment and reason

 @returns verdict map
 */
function naughtyProviders(entries: readonly {
  readonly endedAt: string;
  readonly provider: string;
  readonly reason: string;
}[],): ReadonlyMap<string, SpotProviderVerdict> {
  return new Map(entries.map(function entry({
    endedAt,
    provider,
    reason,
  },) {
    return [
      provider,
      {
        lastEnd: {
          endedAt,
          end: 'taken-away' as const,
          provider,
          readyAt: '2026-12-31T22:00:00.000Z',
          reason,
        },
        naughty: true,
      },
    ] as const;
  },),);
}

/**
 Keeps the lines about a moved spot provider out of captured standard error.

 @param chunks - text written to standard error

 @returns matching lines
 */
function movedSpotLinesOf(chunks: readonly string[],): string[] {
  return chunks.join('')
    .split('\n',)
    .filter(function movedSpotLine(line,) {
      return line.includes('moved behind',);
    },);
}

/**
 The moment a made-up provider took a spot machine away.
 */
const TAKEN_AT = '2026-12-31T23:05:51.000Z';

/**
 Runs one operation expecting it to throw, so its refusal does not end the case.

 @param run - operation to run

 @returns its error text, or empty text when it did not throw
 */
async function refusalTextOf(run: () => Promise<unknown>,): Promise<string> {
  try {
    await run();
  }
  catch (error: unknown) {
    return String(error,);
  }
  return '';
}

//endregion Fixtures

await describe({
  name: 'naughty spot providers',
  concurrency: 1,
  children: [
    it({
      name: 'moves the naughty provider spot offer behind a good spot offer while its on-demand and container offers keep their places',
      fn: async () => {
        await using world = await buildWorld({
          cloudRunOffers: async function oneContainer(): Promise<readonly CloudRunPricedOffer[]> {
            return [cloudRunOffer(0.04,),];
          },
          gcloudOffers: async function spotAndStandard(): Promise<readonly GcloudPricedOffer[]> {
            return [
              gcloudOffer({
                model: 'SPOT',
                priceUsdPerHour: 0.05,
              },),
              gcloudOffer({
                model: 'STANDARD',
                priceUsdPerHour: 0.1,
              },),
            ];
          },
          spotProviderVerdicts: async function beamNaughty() {
            return naughtyProviders([{
              endedAt: TAKEN_AT,
              provider: 'beam',
              reason: 'spot-taken-back',
            },],);
          },
        },);
        allRefuseCapacity(world,);
        await refusalTextOf(() => world.backend.create({ name: 'dev-01', },),);
        expect(orderOf(world.calls,),).toEqual([
          'beam-container:spot',
          'gcloud:SPOT',
          'gcloud-run:container-region',
          'beam:spot',
          'beam:shared',
          'gcloud:STANDARD',
          'beam:performance',
        ],);
      },
    },),
    it({
      name: 'asks the naughty provider after every other provider refuses',
      fn: async () => {
        await using world = await buildWorld({
          spotProviderVerdicts: async function beamNaughty() {
            return naughtyProviders([{
              endedAt: TAKEN_AT,
              provider: 'beam',
              reason: 'spot-taken-back',
            },],);
          },
        },);
        world.providers.gcloud.createError = new GcloudCreateFailureError({
          kind: 'capacity',
          message: 'Google Cloud had no capacity',
        },);
        const made = await world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },);
        const firstTwo = world.calls.slice(
          0,
          2,
        );
        expect(orderOf(firstTwo,),).toEqual(['gcloud:SPOT', 'beam:spot',],);
        expect(world.providers.gcloud.creates,).toHaveLength(1,);
        expect(world.providers.beam.creates,).toHaveLength(1,);
        expect(made.provider,).toBe('beam',);
      },
    },),
    it({
      name: 'reads the log once for one call even when several offers and providers are asked',
      fn: async () => {
        let reads = 0;
        await using world = await buildWorld({
          spotProviderVerdicts: async function countReads() {
            reads += 1;
            return naughtyProviders([{
              endedAt: TAKEN_AT,
              provider: 'beam',
              reason: 'spot-taken-back',
            },],);
          },
        },);
        allRefuseCapacity(world,);
        await refusalTextOf(() => world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },),);
        expect(reads,).toBe(1,);
        expect(world.calls.length,).toBeGreaterThan(1,);
      },
    },),
    it({
      name: 'keeps the order unchanged and writes no line when every spot provider is naughty',
      fn: async (ctx,) => {
        /**
         Text written to standard error.
         */
        const written: string[] = [];
        ctx.sinon.stub(
          process.stderr,
          'write',
        )
          .callsFake(function capture(chunk: unknown,): boolean {
            written.push(String(chunk,),);
            return true;
          },);
        let reads = 0;
        await using world = await buildWorld({
          gcloudOffers: async function spotAndStandard(): Promise<readonly GcloudPricedOffer[]> {
            return [
              gcloudOffer({
                model: 'SPOT',
                priceUsdPerHour: 0.05,
              },),
              gcloudOffer({
                model: 'STANDARD',
                priceUsdPerHour: 0.1,
              },),
            ];
          },
          spotProviderVerdicts: async function bothNaughty() {
            reads += 1;
            return naughtyProviders([
              {
                endedAt: TAKEN_AT,
                provider: 'beam',
                reason: 'spot-taken-back',
              },
              {
                endedAt: TAKEN_AT,
                provider: 'gcloud',
                reason: 'spot-taken-back',
              },
            ],);
          },
        },);
        allRefuseCapacity(world,);
        await refusalTextOf(() => world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },),);
        expect(reads,).toBe(1,);
        expect(orderOf(world.calls,),).toEqual([
          'beam:spot',
          'gcloud:SPOT',
          'beam:shared',
          'gcloud:STANDARD',
          'beam:performance',
        ],);
        expect(movedSpotLinesOf(written,),).toEqual([],);
      },
    },),
    it({
      name: 'writes one line on standard error naming the provider, why and since when only when the order changed',
      fn: async (ctx,) => {
        /**
         Disposable log folder.
         */
        const dir = await mkdtemp(join(
          scratchRoot(),
          'mvm-naughty-spot-log-',
        ),);
        await using _clean = {
          async [Symbol.asyncDispose](): Promise<void> {
            await rm(
              dir,
              { force: true, recursive: true, },
            );
          },
        };
        await mkdir(dir, { recursive: true, },);
        await writeFile(
          join(
            dir,
            SPOT_MACHINE_LOG_FILE_NAME,
          ),
          `${JSON.stringify({
            endedAt: TAKEN_AT,
            end: 'taken-away',
            provider: 'beam',
            readyAt: '2026-12-31T22:00:00.000Z',
            reason: 'spot-taken-back',
          },)}\n`,
        );
        const prior = process.env[SPOT_MACHINE_LOG_DIR_ENV];
        process.env[SPOT_MACHINE_LOG_DIR_ENV] = dir;
        using _restore = {
          [Symbol.dispose](): void {
            if (prior === undefined)
              Reflect.deleteProperty(
                process.env,
                SPOT_MACHINE_LOG_DIR_ENV,
              );
            else
              process.env[SPOT_MACHINE_LOG_DIR_ENV] = prior;
          },
        };
        /**
         Text written to standard error.
         */
        const written: string[] = [];
        ctx.sinon.stub(
          process.stderr,
          'write',
        )
          .callsFake(function capture(chunk: unknown,): boolean {
            written.push(String(chunk,),);
            return true;
          },);
        await using world = await buildWorld({
          readSpotLog: true,
        },);
        allRefuseCapacity(world,);
        await refusalTextOf(() => world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },),);
        expect(world.calls[0],).toMatchObject({
          provider: 'gcloud',
        },);
        /**
         Lines naming the moved provider.
         */
        const moved = movedSpotLinesOf(written,);
        expect(moved,).toHaveLength(1,);
        expect(moved[0],).toContain('Beam (beam)',);
        expect(moved[0],).toContain('spot-taken-back',);
        expect(moved[0],).toContain(TAKEN_AT,);
      },
    },),
    it({
      name: 'leaves the order unchanged and writes nothing when the log cannot be read, and moves the provider once the folder holds a readable log',
      fn: async (ctx,) => {
        /**
         Disposable folder holding the blocked log path and later the log.
         */
        const dir = await mkdtemp(join(
          scratchRoot(),
          'mvm-naughty-spot-unreadable-',
        ),);
        await using _clean = {
          async [Symbol.asyncDispose](): Promise<void> {
            await rm(
              dir,
              { force: true, recursive: true, },
            );
          },
        };
        /**
         A regular file standing where the log folder is looked for.
         */
        const blocked = join(dir, 'not-a-folder',);
        await writeFile(blocked, 'x',);
        const prior = process.env[SPOT_MACHINE_LOG_DIR_ENV];
        using _restore = {
          [Symbol.dispose](): void {
            if (prior === undefined)
              Reflect.deleteProperty(
                process.env,
                SPOT_MACHINE_LOG_DIR_ENV,
              );
            else
              process.env[SPOT_MACHINE_LOG_DIR_ENV] = prior;
          },
        };
        process.env[SPOT_MACHINE_LOG_DIR_ENV] = blocked;
        /**
         Text written to standard error.
         */
        const written: string[] = [];
        ctx.sinon.stub(
          process.stderr,
          'write',
        )
          .callsFake(function capture(chunk: unknown,): boolean {
            written.push(String(chunk,),);
            return true;
          },);
        await using unreadable = await buildWorld({
          readSpotLog: true,
        },);
        allRefuseCapacity(unreadable,);
        await refusalTextOf(() => unreadable.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },),);
        const unreadableFirst = unreadable.calls.slice(
          0,
          2,
        );
        expect(orderOf(unreadableFirst,),).toEqual(['beam:spot', 'gcloud:SPOT',],);
        expect(movedSpotLinesOf(written,),).toEqual([],);

        process.env[SPOT_MACHINE_LOG_DIR_ENV] = dir;
        await writeFile(
          join(
            dir,
            SPOT_MACHINE_LOG_FILE_NAME,
          ),
          `${JSON.stringify({
            endedAt: TAKEN_AT,
            end: 'taken-away',
            provider: 'beam',
            readyAt: '2026-12-31T22:00:00.000Z',
            reason: 'spot-taken-back',
          },)}\n`,
        );
        await using readable = await buildWorld({
          readSpotLog: true,
        },);
        allRefuseCapacity(readable,);
        await refusalTextOf(() => readable.backend.create({
          name: 'dev-02',
          needs: ['own-kernel',],
        },),);
        const readableFirst = readable.calls.slice(
          0,
          2,
        );
        expect(orderOf(readableFirst,),).toEqual(['gcloud:SPOT', 'beam:spot',],);
        expect(movedSpotLinesOf(written,),).toHaveLength(1,);
      },
    },),
  ],
},);
