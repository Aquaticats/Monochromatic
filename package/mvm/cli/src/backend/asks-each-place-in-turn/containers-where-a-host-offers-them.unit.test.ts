/**
 Controls for containers wherever a host offers them: a job that declares no
 virtual-machine need takes the cheapest offer, container or machine, a job that
 declares one takes the cheapest virtual-machine offer and never a container, and
 a full quota or an allowed wait keeps no job from a place with room.

 Every provider is a stand-in, with fixture prices and a disposable record
 folder; no Podman, Beam or Google Cloud command is run.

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
  BeamCreateFailureError,
  ContainerRouteFailureError,
  GcloudCreateFailureError,
  LXO_THRESHOLD_PERCENT,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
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
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';

//region Stand-ins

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
 Builds one stand-in provider over an in-memory machine map.

 @param kind - provider this stand-in stands for

 @returns the stand-in

 @example
 ```ts
 const podman = standIn('podman');
 ```
 */
function standIn(kind: StandInKind,): StandIn {
  /**
   Machines the stand-in holds.
   */
  const machines = new Map<string, VmInfo>();
  /**
   Calls the stand-in recorded.
   */
  const creates: Parameters<Backend['create']>[0][] = [];
  /**
   The stand-in record its backend closes over.
   */
  const record: StandIn = {
    backend: {
      clone: async function clone(): Promise<void> {},
      create: async function create(args,): Promise<CreatedMachine> {
        creates.push(args,);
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
          machineKind: (kind === 'podman') || (kind === 'beam-container') || (kind === 'gcloud-run')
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
      list: async function list(): Promise<readonly VmInfo[]> {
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

//endregion Stand-ins

//region World

/**
 A machine with room under the LXO threshold.
 */
const ADMITTED: LocalResourceProbe = {
  atOrAboveThreshold: false,
  readings: [],
};

/**
 The virtual-machine toolchain answer of a usable local backend.
 */
const USABLE_VM_TOOLCHAIN: LocalToolchainCheck = {
  kvm: true,
  platform: 'linux',
  qemuImg: true,
  reason: '',
  usable: true,
  virsh: true,
};

/**
 The container toolchain answer of a machine with Podman.
 */
const USABLE_CONTAINER_TOOLCHAIN: LocalContainerToolchainCheck = {
  platform: 'linux',
  podman: true,
  reason: '',
  usable: true,
};

/**
 The container toolchain answer of a machine without Podman.
 */
const NO_CONTAINER_TOOLCHAIN: LocalContainerToolchainCheck = {
  platform: 'linux',
  podman: false,
  reason: 'podman is not found',
  usable: false,
};

/**
 One case's stand-ins and backend.
 */
type World = {
  readonly backend: Backend;
  readonly providers: Readonly<Record<StandInKind, StandIn>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds one case's world with stand-in providers and fixture prices.

 @param options - prices and offers the case needs

 @returns the world

 @example
 ```ts
 await using world = await buildWorld({});
 ```
 */
async function buildWorld({
  beamPrices,
  cloudRunOffers,
  cloudRunPrices,
  containerToolchain = NO_CONTAINER_TOOLCHAIN,
  gcloudOffers,
  gcloudPrices,
  probe = ADMITTED,
}: {
  readonly beamPrices?: () => Promise<BeamPriceListRead>;
  readonly cloudRunOffers?: () => Promise<readonly CloudRunPricedOffer[]>;
  readonly cloudRunPrices?: () => Promise<CloudRunPriceListRead>;
  readonly containerToolchain?: LocalContainerToolchainCheck;
  readonly gcloudOffers?: () => Promise<readonly GcloudPricedOffer[]>;
  readonly gcloudPrices?: () => Promise<GcloudPriceListRead>;
  readonly probe?: LocalResourceProbe;
} = {},): Promise<World> {
  /**
   Disposable record folder.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-containers-',
  ),);
  /**
   Records store of this case.
   */
  const records = createProviderRecordStore({
    dir,
    overrides: {
      isAlive: function alive(pid: number,): boolean {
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
   Every provider's stand-in.
   */
  const providers: Record<StandInKind, StandIn> = {
    aws: standIn('aws',),
    beam: standIn('beam',),
    'beam-container': standIn('beam-container',),
    gcloud: standIn('gcloud',),
    'gcloud-run': standIn('gcloud-run',),
    libvirt: standIn('libvirt',),
    podman: standIn('podman',),
  };
  /**
   Attempt counter for deterministic records.
   */
  const attempts = { count: 0, };
  /**
   The assembled backend.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchainAnswer(): Promise<LocalContainerToolchainCheck> {
      return containerToolchain;
    },
    isLocalCustomTemplate: async function notCustom(): Promise<boolean> {
      return false;
    },
    listCloudRunOffers: cloudRunOffers ?? async function defaultRunOffers(): Promise<readonly CloudRunPricedOffer[]> {
      return [{
        memoryGiB: 8,
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.1,
        region: 'us-central1',
        vcpus: 4,
      },];
    },
    listGcloudOffers: gcloudOffers ?? async function defaultVmOffers(): Promise<readonly GcloudPricedOffer[]> {
      return [{
        custom: false,
        machineType: 'n4-highcpu-4',
        memoryGiB: 8,
        model: 'SPOT',
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.05,
        region: 'northamerica-northeast1',
        vcpus: 4,
        zone: 'northamerica-northeast1-a',
      },];
    },
    logReadings: function log(): void {},
    newAttemptId: function nextAttempt(): string {
      attempts.count += 1;
      return `attempt-${String(attempts.count,)}`;
    },
    notifyOwner: async function notify() {
      return {
        failure: '',
        sent: true,
      };
    },
    now: function fixedNow(): Date {
      return new Date('2026-12-20T03:00:00Z',);
    },
    probeResources: async function probeAnswer(): Promise<LocalResourceProbe> {
      return probe;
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
    readCloudRunPriceList: cloudRunPrices ?? async function cloudRunRates(): Promise<CloudRunPriceListRead> {
      return fixtureCloudRunPriceListRead();
    },
    readGcloudPriceList: gcloudPrices ?? async function gcloudRates(): Promise<GcloudPriceListRead> {
      return fixtureGcloudPriceListRead();
    },
    records,
    spotProviderVerdicts: () => Promise.resolve(new Map(),),
    toolchain: async function vmToolchain(): Promise<LocalToolchainCheck> {
      return USABLE_VM_TOOLCHAIN;
    },
  },);
  return {
    backend,
    providers,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
  };
}

//endregion World

/**
 A reading that sends work away from this workstation.
 */
const OVER_THE_LINE: LocalResourceProbe = {
  atOrAboveThreshold: true,
  readings: [],
  thresholdResource: {
    atOrAboveThreshold: true,
    fraction: (LXO_THRESHOLD_PERCENT + 1) / 100,
    resource: 'cpu',
    source: '/fixture/stat',
    status: 'measured',
    total: 100,
    used: LXO_THRESHOLD_PERCENT + 1,
  },
};

/**
 What each Google Cloud machine of {@link googleMachinesIn} costs an hour, less
 than Beam's container in the fixture prices.
 */
const CHEAPER_THAN_THE_CONTAINER_USD = 0.02;

/**
 A quota wait a caller allows; its length does not matter, because the stand-ins
 wait for nothing.
 */
const ALLOWED_WAIT_SECONDS = 5;

/**
 Builds a listing of one Google Cloud machine in each zone, all cheaper than
 Beam's container.

 @param zones - zones, in the order they are offered

 @returns the listing a world takes

 @example
 ```ts
 await using world = await buildWorld({ gcloudOffers: googleMachinesIn(['us-east1-b',],), },);
 ```
 */
function googleMachinesIn(zones: readonly string[],): () => Promise<readonly GcloudPricedOffer[]> {
  return async function machines(): Promise<readonly GcloudPricedOffer[]> {
    return zones.map(function machineIn(zone,): GcloudPricedOffer {
      return {
        custom: false,
        machineType: 'n4-highcpu-4',
        memoryGiB: 8,
        model: 'SPOT',
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: CHEAPER_THAN_THE_CONTAINER_USD,
        region: zone.slice(
          0,
          zone.lastIndexOf('-',),
        ),
        vcpus: 4,
        zone,
      };
    },);
  };
}

/**
 Zones Google Cloud's stand-in was asked for, in order.

 @param world - world of the case

 @returns the zones
 */
function zonesAsked(world: World,): readonly string[] {
  return world.providers
    .gcloud
    .creates
    .map(function zoneOf({ location, },) {
      return location ?? 'no zone';
    },);
}

/**
 Quota waits Google Cloud's stand-in was given, in order.

 @param world - world of the case

 @returns the waits in seconds
 */
function waitsAsked(world: World,): readonly number[] {
  return world.providers
    .gcloud
    .creates
    .map(function waitOf({ quotaWaitSeconds, },) {
      // Google Cloud's own create waits with no end when it is given no number.
      return quotaWaitSeconds ?? Number.POSITIVE_INFINITY;
    },);
}

await describe({
  name: 'containers wherever a host offers them',
  concurrency: 1,
  children: [
    it({
      name: 'runs a container job in a Beam container on the spot tier when no machine costs less',
      fn: async () => {
        await using world = await buildWorld();
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('beam-container',);
        expect(made.machineKind,).toBe('container',);
        expect(world.providers['beam-container'].creates.map(function tierOf({ cpuTier, },) {
          return cpuTier;
        },),).toEqual(['spot',],);
        expect(world.providers.beam.creates.length,).toBe(0,);
        expect(world.providers.gcloud.creates.length,).toBe(0,);
        expect(world.providers['gcloud-run'].creates.length,).toBe(0,);
        expect((made.notes ?? []).join(' ',),).toContain('0.0360 USD per hour',);
        expect((made.notes ?? []).join(' ',),).not.toContain('sudo',);
      },
    },),
    it({
      name: 'gives a container job to a Google Cloud machine that costs less than every container, and says its commands are not root',
      fn: async () => {
        await using world = await buildWorld({ gcloudOffers: googleMachinesIn(['northamerica-northeast1-a',],), },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.providers['beam-container'].creates.length,).toBe(0,);
        expect((made.notes ?? []).join(' ',),).toContain('put sudo before one that needs root',);
      },
    },),
    it({
      name: 'says it in a run too, whose answer prints no notes of the machine',
      fn: async (ctx,) => {
        await using world = await buildWorld({ gcloudOffers: googleMachinesIn(['northamerica-northeast1-a',],), },);
        /**
         Progress lines of the run.
         */
        const said: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(message: unknown,): void {
          said.push(String(message,),);
        },);
        const { created, } = await world.backend.run({ words: ['true',], },);
        expect(created.provider,).toBe('gcloud',);
        expect(said.join('',),).toContain('put sudo before one that needs root',);
      },
    },),
    it({
      name: 'asks Google Cloud once when its whole quota is full, then takes the container',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: googleMachinesIn(['northamerica-northeast1-a', 'us-east1-b',],),
        },);
        world.providers.gcloud.createError = new GcloudCreateFailureError({
          kind: 'quota',
          message: "Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0 globally.",
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('beam-container',);
        expect(zonesAsked(world,),).toEqual(['northamerica-northeast1-a',],);
      },
    },),
    it({
      name: 'after a quota of one machine family in one region, asks the next region and not that one again',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: googleMachinesIn(['northamerica-northeast1-a', 'northamerica-northeast1-b', 'us-east1-b',],),
        },);
        world.providers.gcloud.createError = new GcloudCreateFailureError({
          kind: 'quota',
          message: "Quota 'N4_CPUS' exceeded. Limit: 24.0 in region northamerica-northeast1.",
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('beam-container',);
        expect(zonesAsked(world,),).toEqual(['northamerica-northeast1-a', 'us-east1-b',],);
      },
    },),
    it({
      name: 'waits at no full provider while another has room, whatever wait the caller allows',
      fn: async () => {
        await using world = await buildWorld({ gcloudOffers: googleMachinesIn(['northamerica-northeast1-a',],), },);
        world.providers.gcloud.createError = new GcloudCreateFailureError({
          kind: 'quota',
          message: "Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0 globally.",
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', quotaWaitSeconds: ALLOWED_WAIT_SECONDS, },);
        expect(made.provider,).toBe('beam-container',);
        expect(waitsAsked(world,),).toEqual([0,],);
      },
    },),
    it({
      name: 'spends the wait the caller allows once, at the first full provider, when no offer has room',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: googleMachinesIn(['northamerica-northeast1-a', 'us-east1-b',],),
        },);
        world.providers.gcloud.createError = new GcloudCreateFailureError({
          kind: 'quota',
          message: "Quota 'CPUS_ALL_REGIONS' exceeded. Limit: 32.0 globally.",
        },);
        world.providers.beam.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'no room',
        },);
        for (const provider of ['beam-container', 'gcloud-run',] as const) {
          world.providers[provider].createError = new ContainerRouteFailureError({
            kind: 'capacity',
            message: 'no room',
          },);
        }
        let caught: unknown;
        try {
          await world.backend.create({ name: 'dev-01', quotaWaitSeconds: ALLOWED_WAIT_SECONDS, },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(waitsAsked(world,),).toEqual([0, ALLOWED_WAIT_SECONDS,],);
        expect(zonesAsked(world,),).toEqual(['northamerica-northeast1-a', 'northamerica-northeast1-a',],);
      },
    },),
    it({
      name: 'tries this workstation Podman first for a container job and never a virtual machine',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: USABLE_CONTAINER_TOOLCHAIN, },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('podman',);
        expect(made.machineKind,).toBe('container',);
        expect(world.providers.podman.creates.length,).toBe(1,);
        expect(world.providers.libvirt.creates.length,).toBe(0,);
        expect(world.providers.beam.creates.length,).toBe(0,);
        expect(world.providers.gcloud.creates.length,).toBe(0,);
      },
    },),
    it({
      name: 'runs a virtual-machine job in the cheapest virtual-machine offer and never a container',
      fn: async () => {
        await using world = await buildWorld({ probe: OVER_THE_LINE, },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('beam',);
        expect(made.machineKind,).not.toBe('container',);
        expect(world.providers.beam.creates.length,).toBe(1,);
        expect(world.providers.gcloud.creates.length,).toBe(0,);
        expect(world.providers['gcloud-run'].creates.length,).toBe(0,);
        expect(world.providers['beam-container'].creates.length,).toBe(0,);
        expect(world.providers.podman.creates.length,).toBe(0,);
        expect(world.providers.libvirt.creates.length,).toBe(0,);
      },
    },),
    it({
      name: 'gives a container job to the next cheapest machine when Beam has no spot room, and never asks for a dearer Beam container',
      fn: async () => {
        await using world = await buildWorld();
        world.providers['beam-container'].createError = new ContainerRouteFailureError({
          kind: 'capacity',
          message: 'Beam had no capacity for the sandbox',
        },);
        world.providers.beam.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'Beam had no capacity for the machine',
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.providers['beam-container'].creates.map(function tierOf({ cpuTier, },) {
          return cpuTier;
        },),).toEqual(['spot',],);
        expect(world.providers['gcloud-run'].creates.length,).toBe(0,);
        expect((made.notes ?? []).join(' ',),).toContain('put sudo before one that needs root',);
      },
    },),
    it({
      name: 'takes a Cloud Run job only after every cheaper machine refused, and never a Beam container dearer than Beam\'s machine',
      fn: async () => {
        await using world = await buildWorld({
          cloudRunOffers: async function dearRun() {
            return [{
              memoryGiB: 8,
              priceReadOn: FIXTURE_PRICE_READ_ON,
              priceStatus: 'current',
              priceUsdPerHour: 0.5,
              region: 'us-central1',
              vcpus: 4,
            },];
          },
        },);
        for (const provider of ['beam', 'beam-container', 'gcloud',] as const) {
          world.providers[provider].createError = (provider === 'beam-container')
            ? new ContainerRouteFailureError({
              kind: 'capacity',
              message: 'no room',
            },)
            : (provider === 'beam')
              ? new BeamCreateFailureError({
                kind: 'capacity',
                message: 'no room',
              },)
              : new GcloudCreateFailureError({
                kind: 'capacity',
                message: 'no room',
              },);
        }
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('gcloud-run',);
        expect(world.providers.beam.creates.map(function tierOf({ cpuTier, },) {
          return cpuTier;
        },),).toEqual(['spot', 'shared', 'performance',],);
        expect(world.providers.gcloud.creates.length,).toBe(1,);
        expect(world.providers['beam-container'].creates.length,).toBe(1,);
      },
    },),
    it({
      name: 'never asks Beam for a job that needs KVM, and hands the need to Google Cloud',
      fn: async () => {
        await using world = await buildWorld({ probe: OVER_THE_LINE, },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({
          name: 'dev-01',
          needs: ['kvm',],
        },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.providers.beam.creates.length,).toBe(0,);
        expect(world.providers.gcloud.creates[0]?.needs,).toEqual(['kvm',],);
        expect((made.notes ?? []).join(' ',),).toContain('Beam\'s machines have no /dev/kvm',);
      },
    },),
  ],
},);
