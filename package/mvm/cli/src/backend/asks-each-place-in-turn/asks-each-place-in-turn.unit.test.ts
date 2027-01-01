/**
 Controls for the local, Beam, Google Cloud virtual provider.

 Every case injects three stand-in providers, a disposable provider-record
 folder and fixture resource readings: no real machine is made, no cloud is
 reached and no host resource is read. The cases cover the record crash points,
 adoption, two matches, the LXO threshold, local-only refusals, Beam failure
 classes, all-full notification, provider sweep and ephemeral teardown.

 @module
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  DesktopNotificationError,
  type DesktopNotification,
} from '@monochromatic-dev/desktop-notification-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  allProvidersFullBody,
  askOrder,
  BeamCreateFailureError,
  classifyBeamAnswer,
  ContainerRouteFailureError,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  describeAskOrder,
  defaultHostPlaces,
  GcloudCreateFailureError,
  hostPlacesOfChain,
  IncompleteListingError,
  NO_PROVIDER_RECORD,
  notifyOwnerAllFull,
  isSharedSizeRefusal,
  LXO_JOB_THRESHOLD_PERCENT,
  LXO_THRESHOLD_PERCENT,
  OWNER_NOTIFICATION_TITLE,
  printListing,
  type Backend,
  type CreatedMachine,
  type LocalContainerToolchainCheck,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type OwnerNotice,
  type OwnerNotificationOutcome,
  type CloudRunPricedOffer,
  type CloudRunPriceListRead,
  type GcloudPricedOffer,
  type GcloudPriceListRead,
  type BeamPriceListRead,
  type ProviderRecord,
  type VmInfo,
  GcloudZoneFailureError,
  sayGcloudZoneFailure,
  UnreadPlacesListingError,
} from '../../../dist/final/node/index.mjs';
import { UNREACHABLE_BUS_ADDRESS, } from '../../fixture.cli-harness.ts';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 What one stand-in provider's create, list or destroy is told to do.
 */
type StandInScenario = {
  createError?: Error;
  createLeavesMachine?: boolean;
  listError?: Error;
  /**
   Runs after the listing has read its machines and before it answers, as another caller's create can.
   */
  duringList?: () => Promise<void>;
  destroyError?: Error;
  destroyLeavesMachine?: boolean;
  destroyAllError?: Error;
  execError?: Error;
  leftovers?: readonly string[];
};

/**
 Calls and machines one stand-in provider holds.
 */
type StandInKind = 'aws' | 'beam' | 'beam-container' | 'gcloud' | 'gcloud-run' | 'libvirt' | 'podman';

type StandIn = {
  readonly kind: StandInKind;
  readonly backend: Backend;
  readonly machines: Map<string, VmInfo>;
  readonly calls: {
    clone: Parameters<Backend['clone']>[0][];
    create: Parameters<Backend['create']>[0][];
    destroy: string[];
    destroyAll: number;
    exec: Parameters<Backend['exec']>[0][];
    list: number;
    push: Parameters<Backend['pushFile']>[0][];
    pull: Parameters<Backend['pullFile']>[0][];
    shell: Parameters<Backend['shell']>[0][];
  };
  readonly scenario: StandInScenario;
  onCreate?: (args: Parameters<Backend['create']>[0],) => Promise<void>;
  onExec?: () => void;
};

/**
 Builds one stand-in provider over an in-memory machine map.

 @param kind - provider this stand-in stands for

 @returns the stand-in

 @example
 ```ts
 const beam = createStandIn('beam');
 ```
 */
function createStandIn(kind: StandInKind,): StandIn {
  /**
   Held machines by unprefixed name.
   */
  const machines = new Map<string, VmInfo>();
  /**
   Calls the stand-in recorded.
   */
  const calls: StandIn['calls'] = {
    clone: [],
    create: [],
    destroy: [],
    destroyAll: 0,
    exec: [],
    list: 0,
    pull: [],
    push: [],
    shell: [],
  };
  /**
   Scenario a test can change after creating the stand-in.
   */
  const scenario: StandInScenario = {};
  /**
   The stand-in record whose callbacks the Backend functions close over.
   */
  const standIn: StandIn = {
    backend: {
      clone: async function clone(args,) {
        calls.clone.push(args,);
        if (scenario.createError !== undefined)
          throw scenario.createError;
        machines.set(
          args.destination,
          {
            name: args.destination,
            state: 'running',
          },
        );
      },
      create: async function create(args,): Promise<CreatedMachine> {
        calls.create.push(args,);
        await standIn.onCreate?.(args,);
        if (scenario.createLeavesMachine === true) {
          machines.set(
            args.name,
            {
              name: args.name,
              state: 'running',
            },
          );
        }
        if (scenario.createError !== undefined)
          throw scenario.createError;
        machines.set(
          args.name,
          {
            name: args.name,
            state: 'running',
          },
        );
        return {
          provider: kind,
          providerName: kind === 'libvirt' ? args.name : `mvm-${args.name}`,
          sizeLine: `${kind} size for ${args.name}`,
          ...(kind === 'gcloud'
            ? {
              project: 'stand-in-project',
              zone: 'stand-in-zone-a',
            }
            : {}),
        };
      },
      destroy: async function destroy(target,) {
        calls.destroy.push(target.word,);
        if (scenario.destroyError !== undefined)
          throw scenario.destroyError;
        if (scenario.destroyLeavesMachine !== true)
          machines.delete(target.word,);
      },
      destroyAll: async function destroyAll() {
        calls.destroyAll += 1;
        if (scenario.destroyAllError !== undefined)
          throw scenario.destroyAllError;
        machines.clear();
      },
      exec: async function exec(args,) {
        calls.exec.push(args,);
        standIn.onExec?.();
        if (scenario.execError !== undefined)
          throw scenario.execError;
        return {
          exitCode: 0,
          stderr: '',
          stdout: `ran on ${kind}`,
        };
      },
      leftovers: async function leftovers() {
        return (scenario.leftovers ?? []).map(function leftoverEntry(name,) {
          return {
            backend: kind,
            display: name,
            kind: 'machine-folder' as const,
            name,
          };
        },);
      },
      list: async function list(): Promise<readonly VmInfo[]> {
        calls.list += 1;
        if (scenario.listError !== undefined)
          throw scenario.listError;
        /**
         Machines standing when the listing was asked.
         */
        const standing = [...machines.values(),];
        /**
         The other caller's work, which runs once although its own create lists every provider again.
         */
        const { duringList, } = scenario;
        Reflect.deleteProperty(scenario, 'duringList',);
        await duringList?.();
        return standing;
      },
      pullFile: async function pullFile(args,) {
        calls.pull.push(args,);
        return Buffer.from(`pulled from ${kind}`,);
      },
      pushFile: async function pushFile(args,) {
        calls.push.push(args,);
        return args.guestPath;
      },
      run: async function run() {
        throw new Error('the stand-in run is never called directly',);
      },
      shell: async function shell(args,) {
        calls.shell.push(args,);
      },
      sizes: async function sizes() {
        return { lines: [`${kind} sizes`,], };
      },
      update: async function update() {},
    },
    calls,
    kind,
    machines,
    scenario,
  };
  return standIn;
}

/**
 The probe answer of a machine with room.

 @returns an admitted probe

 @example
 ```ts
 const probe = admittedProbe();
 ```
 */
function admittedProbe(): LocalResourceProbe {
  return {
    atOrAboveThreshold: false,
    readings: [],
  };
}

/**
 A share above the `LXO` threshold, in percent.
 */
const OVER_PERCENT = LXO_THRESHOLD_PERCENT + 1;

/**
 The probe answer of a machine whose CPU is above the threshold.

 @returns a probe over the threshold

 @example
 ```ts
 const probe = thresholdProbe();
 ```
 */
function thresholdProbe(): LocalResourceProbe {
  /**
   The CPU reading above the threshold.
   */
  const reading = {
    atOrAboveThreshold: true,
    fraction: OVER_PERCENT / 100,
    resource: 'cpu',
    source: '/fixture/stat',
    status: 'measured' as const,
    total: 100,
    used: OVER_PERCENT,
  };
  return {
    atOrAboveThreshold: true,
    readings: [reading,],
    thresholdResource: reading,
  };
}

/**
 Leaves this workstation without room for the last try it gets after every other
 place, the way libvirt says it.

 @param world - the case's stand-ins

 @example
 ```ts
 noRoomHere(world,);
 ```
 */
function noRoomHere(world: World,): void {
  world.local.scenario.createError = new Error('failed to start the session daemon: /dev/kvm unusable',);
}

/**
 The toolchain answer of a usable Linux local backend.

 @returns usable check

 @example
 ```ts
 usableToolchain();
 ```
 */
function usableToolchain(): LocalToolchainCheck {
  return {
    kvm: true,
    platform: 'linux',
    qemuImg: true,
    reason: '',
    usable: true,
    virsh: true,
  };
}

/**
 The toolchain answer of a machine whose local backend cannot run.

 @returns unusable check

 @example
 ```ts
 unusableToolchain();
 ```
 */
function unusableToolchain(): LocalToolchainCheck {
  return {
    kvm: false,
    platform: 'linux',
    qemuImg: true,
    reason: '/dev/kvm is missing or not usable',
    usable: false,
    virsh: true,
  };
}

/**
 The container toolchain answer of a test where Podman is not found.

 @returns unusable container check

 @example
 ```ts
 unusableContainerToolchain();
 ```
 */
function unusableContainerToolchain(): LocalContainerToolchainCheck {
  return {
    platform: 'linux',
    podman: false,
    reason: 'podman is not found',
    usable: false,
  };
}

/**
 The container toolchain answer of a machine with Podman.

 @returns usable container check

 @example
 ```ts
 usableContainerToolchain();
 ```
 */
function usableContainerToolchain(): LocalContainerToolchainCheck {
  return {
    platform: 'linux',
    podman: true,
    reason: '',
    usable: true,
  };
}

/**
 Everything one virtual-provider case works with.
 */
type World = {
  readonly backend: Backend;
  readonly aws: StandIn;
  readonly beam: StandIn;
  readonly beamContainer: StandIn;
  readonly gcloud: StandIn;
  readonly gcloudRun: StandIn;
  readonly local: StandIn;
  readonly podman: StandIn;
  readonly logs: LocalResourceProbe[];
  readonly notifications: OwnerNotice[];
  readonly records: ReturnType<typeof createProviderRecordStore>;
  readonly dir: string;
  readonly clean: () => Promise<void>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds one case's injected world.

 @param options - providers' scenarios, probe and toolchain answers

 @returns the world

 @example
 ```ts
 const world = await buildWorld({ probe: thresholdProbe() });
 ```
 */
async function buildWorld({
  beamPrices,
  cloudRunOffers,
  cloudRunPrices,
  containerToolchain = unusableContainerToolchain(),
  gcloudOffers,
  gcloudPrices,
  isLocalCustomTemplate,
  ownerOutcome = {
    failure: '',
    sent: true,
  },
  probe = admittedProbe(),
  toolchain = usableToolchain(),
}: {
  readonly beamPrices?: () => Promise<BeamPriceListRead>;
  readonly cloudRunOffers?: (input: {
    readonly args: Parameters<Backend['create']>[0];
    readonly prices: CloudRunPriceListRead;
  },) => Promise<readonly CloudRunPricedOffer[]>;
  readonly cloudRunPrices?: () => Promise<CloudRunPriceListRead>;
  readonly containerToolchain?: LocalContainerToolchainCheck;
  readonly gcloudOffers?: (input: {
    readonly args: Parameters<Backend['create']>[0];
    readonly prices: GcloudPriceListRead;
  },) => Promise<readonly GcloudPricedOffer[]>;
  readonly gcloudPrices?: () => Promise<GcloudPriceListRead>;
  readonly isLocalCustomTemplate?: (image?: string,) => Promise<boolean>;
  readonly ownerOutcome?: OwnerNotificationOutcome;
  readonly probe?: LocalResourceProbe;
  readonly toolchain?: LocalToolchainCheck;
} = {},): Promise<World> {
  /**
   Disposable record folder.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-virtual-provider-',
  ),);
  /**
   Store whose process table knows only this process.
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
   Stand-in local provider.
   */
  const local = createStandIn('libvirt',);
  /**
   Stand-in Beam provider.
   */
  const beam = createStandIn('beam',);
  /**
   Stand-in Google Cloud provider.
   */
  const gcloud = createStandIn('gcloud',);
  /**
   Stand-in local Podman route.
   */
  const podman = createStandIn('podman',);
  /**
   Stand-in Beam container route.
   */
  const beamContainer = createStandIn('beam-container',);
  /**
   Stand-in Google Cloud Run route.
   */
  const gcloudRun = createStandIn('gcloud-run',);
  /**
   Stand-in AWS provider.
   */
  const aws = createStandIn('aws',);
  /**
   Notifications the owner received.
   */
  const notifications: OwnerNotice[] = [];
  /**
   Resource probes that were logged.
   */
  const logs: LocalResourceProbe[] = [];
  /**
   Attempt counter for deterministic records.
   */
  const attemptState = { count: 0, };
  /**
   The assembled backend.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchainAnswer(): Promise<LocalContainerToolchainCheck> {
      return containerToolchain;
    },
    isLocalCustomTemplate: isLocalCustomTemplate ?? async function notCustom(): Promise<boolean> {
      return false;
    },
    listCloudRunOffers: cloudRunOffers ?? async function defaultRunOffers(): Promise<readonly CloudRunPricedOffer[]> {
      return [{
        memoryGiB: 8,
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.1,
        region: 'stand-in-run-region',
        vcpus: 4,
      },];
    },
    listGcloudOffers: gcloudOffers ?? async function defaultOffers(): Promise<readonly GcloudPricedOffer[]> {
      return [{
        custom: false,
        machineType: 'n4-highcpu-4',
        memoryGiB: 8,
        model: 'SPOT',
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.05,
        region: 'stand-in-region',
        vcpus: 4,
        zone: 'stand-in-zone-a',
      },];
    },
    logReadings: function log(reading: LocalResourceProbe,): void {
      logs.push(reading,);
    },
    newAttemptId: function nextAttempt(): string {
      attemptState.count += 1;
      return `attempt-${String(attemptState.count,)}`;
    },
    notifyOwner: async function notify(notice: OwnerNotice,) {
      notifications.push(notice,);
      return ownerOutcome;
    },
    now: function fixedNow(): Date {
      return new Date('2026-12-19T18:00:00Z',);
    },
    probeResources: async function probeAnswer(): Promise<LocalResourceProbe> {
      return probe;
    },
    providers: {
      aws: aws.backend,
      beam: beam.backend,
      'beam-container': beamContainer.backend,
      gcloud: gcloud.backend,
      'gcloud-run': gcloudRun.backend,
      libvirt: local.backend,
      podman: podman.backend,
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
    toolchain: async function toolchainAnswer(): Promise<LocalToolchainCheck> {
      return toolchain;
    },
  },);
  return {
    backend,
    aws,
    beam,
    beamContainer,
    clean: async function remove(): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
    dir,
    gcloud,
    gcloudRun,
    local,
    podman,
    logs,
    notifications,
    records,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 Runs one operation and answers the caught value's message, or empty text.

 @param run - operation to run

 @returns message text of what it threw, or empty text

 @example
 ```ts
 const said = await thrownBy(() => backend.create({ name: 'dev-01' }));
 ```
 */
async function thrownBy(run: () => unknown,): Promise<string> {
  try {
    await run();
  }
  catch (error: unknown) {
    return caughtValueText(error,);
  }
  return '';
}

/**
 Writes a dead creating record for one name on one provider.

 @param world - the case's world

 @param name - machine name without mvm's prefix

 @param provider - provider the record names

 @example
 ```ts
 await plantStaleCreating(world, 'dev-01', 'beam');
 ```
 */
async function plantStaleCreating(
  world: World,
  name: string,
  provider: ProviderRecord['provider'],
): Promise<void> {
  await world.records.writeCreating({
    attempt: 'stale-attempt',
    createdAt: '2026-12-19T17:00:00-05:00',
    name,
    pid: 999,
    processStart: 'dead-start',
    provider,
    state: 'creating',
    version: 1,
  },);
}

//endregion Fixtures


/**
 Sets one environment variable for a scope, restoring it after.

 @param name - variable name

 @param value - value to set, or absent to delete it

 @returns disposable restoring the variable

 @example
 ```ts
 using _env = withEnv({ name: 'MVM_GCLOUD_PROJECT' });
 ```
 */
function withEnv({
  name,
  value,
}: {
  readonly name: string;
  readonly value?: string;
},): Disposable {
  /**
   Value held before this scope.
   */
  const prior = process.env[name];
  if (value === undefined) {
    Reflect.deleteProperty(process.env, name,);
  }
  else {
    process.env[name] = value;
  }
  return {
    [Symbol.dispose](): void {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, name,);
      }
      else {
        process.env[name] = prior;
      }
    },
  };
}

/**
 Reads a record expected to exist, failing on the absent sentinel.

 @param value - lookup answer

 @returns the record

 @example
 
 */
function recordOf(value: ProviderRecord | typeof NO_PROVIDER_RECORD,): ProviderRecord {
  if (value === NO_PROVIDER_RECORD)
    throw new Error('expected a provider record, got the absent sentinel',);
  return value;
}

//region A rental asks only places that rent

await describe({
  name: 'auto and a rental ask only places that rent',
  concurrency: 1,
  children: [
    it({
      name: 'does not choose this workstation for create with --rental on-demand',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: usableContainerToolchain(), },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', rental: 'on-demand', },);
        expect(world.podman.calls.create.length,).toBe(0,);
        expect(world.local.calls.create.length,).toBe(0,);
        expect(made.provider,).not.toBe('podman',);
        expect(made.provider,).not.toBe('libvirt',);
      },
    },),
    it({
      name: 'does not choose this workstation for create with --rental spot',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: usableContainerToolchain(), },);
        await world.backend.create({ name: 'dev-01', rental: 'spot', },);
        expect(world.podman.calls.create.length,).toBe(0,);
        expect(world.local.calls.create.length,).toBe(0,);
      },
    },),
    it({
      name: 'does not choose this workstation for run with a rental kind',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: usableContainerToolchain(), },);
        /**
         What the ephemeral run answered.
         */
        const outcome = await world.backend.run({ rental: 'on-demand', words: ['true',], },);
        expect(world.podman.calls.create.length,).toBe(0,);
        expect(world.local.calls.create.length,).toBe(0,);
        expect(outcome.created.provider,).not.toBe('podman',);
        expect(outcome.created.provider,).not.toBe('libvirt',);
      },
    },),
    it({
      name: 'does not list this workstation sizes when a rental kind is asked',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: usableContainerToolchain(), },);
        /**
         What the listing answered.
         */
        const answer = await world.backend.sizes({ rental: 'on-demand', },);
        expect(answer.lines.join(' ',),).not.toContain('podman sizes',);
        expect(answer.lines.join(' ',),).not.toContain('libvirt sizes',);
      },
    },),
    it({
      name: 'refuses a local-only create with a rental kind, naming the way without the option',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', rental: 'on-demand', screen: 'on', },),);
        expect(said,).toContain('no rented place is left',);
        expect(said,).toContain('--no-spot',);
        expect(said,).toContain('--rental on-demand',);
        expect(world.local.calls.create.length,).toBe(0,);
      },
    },),
  ],
},);

//endregion A rental asks only places that rent

//region Record crash boundaries and adoption

await describe({
  name: 'provider records and crash recovery',
  concurrency: 1,
  children: [
    it({
      name: 'replaces a stale creating record whose create left no machine',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        await plantStaleCreating(world, 'dev-01', 'beam',);
        /**
         What the repeated create made.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(world.beam.calls.create.length,).toBe(1,);
        expect(made.provider,).toBe('beam',);
        expect(recordOf(await world.records.read('dev-01',)).state,).toBe('ready',);
        expect(recordOf(await world.records.read('dev-01',)).provider,).toBe('beam',);
      },
    },),
    it({
      name: 'adopts a machine a crashed create left and reports it on a repeated create',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        await plantStaleCreating(world, 'dev-01', 'gcloud',);
        /**
         What the repeated create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(world.gcloud.calls.create.length,).toBe(0,);
        expect(made.provider,).toBe('gcloud',);
        expect(made.sizeLine,).toContain('adopted existing machine',);
        expect(made.sizeLine,).toContain('Google Cloud (gcloud)',);
        expect(recordOf(await world.records.read('dev-01',)).state,).toBe('ready',);
      },
    },),
    it({
      name: 'reconciles a crashed create that left a machine so exec reaches it',
      fn: async () => {
        await using world = await buildWorld({},);
        world.beam.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        await plantStaleCreating(world, 'dev-01', 'beam',);
        /**
         What exec answered.
         */
        const result = await world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },);
        expect(result.stdout,).toBe('ran on beam',);
        expect(recordOf(await world.records.read('dev-01',)).state,).toBe('ready',);
        expect(recordOf(await world.records.read('dev-01',)).provider,).toBe('beam',);
      },
    },),
    it({
      name: 'refuses a second create and a follow-up while the create owner is alive',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         This process's identity for a record that is still being created.
         */
        const identity = await world.records.identity();
        await world.records.writeCreating({
          attempt: 'live-attempt',
          createdAt: '2026-12-19T18:00:00-05:00',
          name: 'dev-01',
          pid: identity.pid,
          processStart: identity.processStart,
          provider: 'beam',
          state: 'creating',
          version: 1,
        },);
        expect(await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),),).toContain('still in progress',);
        expect(await thrownBy(() => world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },),),).toContain('still in progress',);
        expect(world.beam.calls.create.length,).toBe(0,);
      },
    },),
    it({
      name: 'refuses exec for a crashed create that left no machine, and destroy removes its stale record',
      fn: async () => {
        await using world = await buildWorld({},);
        await plantStaleCreating(world, 'dev-01', 'beam',);
        expect(await thrownBy(() => world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },),),).toContain('interrupted and left no machine',);
        await world.backend.destroy({ word: 'dev-01', },);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'names every place it asked, Amazon included, when no place has the machine',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What a command for a machine nobody has is answered.
         */
        const refused = await thrownBy(() => world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },),);
        /**
         What ending a machine nobody has is answered.
         */
        const notEnded = await thrownBy(() => world.backend.destroy({ word: 'dev-01', },),);
        for (const place of ['local (libvirt)', 'Beam (beam)', 'Google Cloud (gcloud)', 'AWS (aws)',]) {
          expect(refused,).toContain(place,);
          expect(notEnded,).toContain(place,);
        }
      },
    },),
    it({
      name: 'adopts a machine with no record on a follow-up call',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        /**
         What exec answered.
         */
        const result = await world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },);
        expect(result.stdout,).toBe('ran on libvirt',);
        expect(recordOf(await world.records.read('dev-01',)).provider,).toBe('libvirt',);
      },
    },),
    it({
      name: 'refuses two matches on different providers and destroy ends both',
      fn: async () => {
        await using world = await buildWorld({},);
        world.beam.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        /**
         What exec refused with.
         */
        const said = await thrownBy(() => world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },),);
        expect(said,).toContain('Beam (beam)',);
        expect(said,).toContain('Google Cloud (gcloud)',);
        expect(said,).toContain('destroy',);
        await world.backend.destroy({ word: 'dev-01', },);
        expect(world.beam.machines.size,).toBe(0,);
        expect(world.gcloud.machines.size,).toBe(0,);
      },
    },),
    it({
      name: 'pins a gcloud record project and zone for a follow-up and restores the environment',
      fn: async () => {
        await using world = await buildWorld({},);
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        await world.records.writeReplacing({
          attempt: 'adopted',
          createdAt: '2026-12-19T18:00:00-05:00',
          name: 'dev-01',
          pid: process.pid,
          processStart: 'start-current',
          project: 'stand-in-project',
          provider: 'gcloud',
          providerName: 'mvm-dev-01',
          state: 'ready',
          version: 1,
          zone: 'stand-in-zone-a',
        },);
        /**
         Environment values seen during the provider call.
         */
        const seen: string[][] = [];
        world.gcloud.onExec = function capture(): void {
          seen.push([
            process.env.MVM_GCLOUD_PROJECT ?? '',
            process.env.MVM_GCLOUD_ZONES ?? '',
          ],);
        };
        using _project = withEnv({ name: 'MVM_GCLOUD_PROJECT', },);
        using _zones = withEnv({ name: 'MVM_GCLOUD_ZONES', },);
        await world.backend.exec({
          name: 'dev-01',
          words: ['true',],
        },);
        expect(seen,).toEqual([['stand-in-project', 'stand-in-zone-a',],],);
        expect(process.env.MVM_GCLOUD_PROJECT,).toBeUndefined();
        expect(process.env.MVM_GCLOUD_ZONES,).toBeUndefined();
      },
    },),
  ],
},);

//endregion Record crash boundaries and adoption

//region Local step and LXO

await describe({
  name: 'local step under the LXO threshold',
  concurrency: 1,
  children: [
    it({
      name: 'skips local at the threshold, logs the readings and creates on Beam with the provider named',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        /**
         Records seen while Beam's create was called.
         */
        const duringCreate: ProviderRecord[] = [];
        world.beam.onCreate = async function capture(): Promise<void> {
          const record = await world.records.read('dev-01',);
          if (record === NO_PROVIDER_RECORD)
            throw new Error('expected a record during create',);
          duringCreate.push(record,);
        };
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(world.local.calls.create.length,).toBe(0,);
        expect(world.beam.calls.create.length,).toBe(1,);
        expect(world.logs.length,).toBe(1,);
        expect(made.provider,).toBe('beam',);
        expect((made.notes ?? []).join(' '),).toContain('created',);
        expect((made.notes ?? []).join(' '),).toContain('Beam (beam)',);
        expect(duringCreate[0]?.state,).toBe('creating',);
        expect(duringCreate[0]?.provider,).toBe('beam',);
        expect(recordOf(await world.records.read('dev-01',)).state,).toBe('ready',);
        expect(recordOf(await world.records.read('dev-01',)).providerName,).toBe('mvm-dev-01',);
      },
    },),
    ...([
      {
        args: { name: 'dev-01', screen: 'on' as const, },
        label: 'screen on',
      },
      {
        args: { name: 'dev-01', network: 'none' as const, },
        label: 'network none',
      },
      {
        args: { image: 'reactos', name: 'dev-01', },
        label: 'the ReactOS image',
      },
      {
        args: { image: 'windows', name: 'dev-01', },
        label: 'a Windows image',
      },
    ]).map(function localOnlyCase(testCase,) {
      return it({
        name: `runs ${testCase.label} here at the threshold, because no other place can take it`,
        fn: async () => {
          await using world = await buildWorld({ probe: thresholdProbe(), },);
          /**
           What the create answered.
           */
          const made = await world.backend.create(testCase.args,);
          expect(made.provider,).toBe('libvirt',);
          expect(world.local.calls.create.length,).toBe(1,);
          expect(world.beam.calls.create.length,).toBe(0,);
          expect(world.gcloud.calls.create.length,).toBe(0,);
        },
      },);
    },),
    it({
      name: 'lists only this workstation for a Windows image, asking no cloud',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the listing answered.
         */
        const answer = await world.backend.sizes({
          image: 'windows',
          vcpus: 4,
        },);
        expect(answer.lines.join(' ',),).toContain('libvirt sizes',);
        expect(answer.lines.join(' ',),).not.toContain('container sizes',);
        expect(answer.lines.join(' ',),).not.toContain('Beam');
        expect(answer.lines.join(' ',),).not.toContain('Google Cloud');
      },
    },),
    it({
      name: 'runs a local custom template here at the threshold without asking a cloud',
      fn: async () => {
        await using world = await buildWorld({
          isLocalCustomTemplate: async function custom(image,) {
            return image === 'my-custom';
          },
          probe: thresholdProbe(),
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({
          image: 'my-custom',
          name: 'dev-01',
        },);
        expect(made.provider,).toBe('libvirt',);
        expect(world.beam.calls.create.length,).toBe(0,);
        expect(world.gcloud.calls.create.length,).toBe(0,);
      },
    },),
    it({
      name: 'refuses a local-only request when the local toolchain cannot run, naming why',
      fn: async () => {
        await using world = await buildWorld({ toolchain: unusableToolchain(), },);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({
          name: 'dev-01',
          screen: 'on',
        },),);
        expect(said,).toContain('/dev/kvm',);
        expect(world.beam.calls.create.length,).toBe(0,);
      },
    },),
    it({
      name: 'moves to Beam when a local create fails for lack of capacity',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.scenario.createError = new Error('failed to start the session daemon: /dev/kvm unusable',);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(world.local.calls.create.length,).toBe(1,);
        expect(world.beam.calls.create.length,).toBe(1,);
        expect(made.provider,).toBe('beam',);
        expect(world.local.machines.size,).toBe(0,);
      },
    },),
    it({
      name: 'reports a local request failure without moving to a cloud',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.scenario.createError = new Error('VM dev-01 already exists: its folder holds a machine',);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(said,).toContain('request reason',);
        expect(world.beam.calls.create.length,).toBe(0,);
        expect(world.gcloud.calls.create.length,).toBe(0,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'creates locally under the threshold and records libvirt with its own name',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('libvirt',);
        expect(world.beam.calls.create.length,).toBe(0,);
        expect(recordOf(await world.records.read('dev-01',)).provider,).toBe('libvirt',);
        expect(recordOf(await world.records.read('dev-01',)).providerName,).toBe('dev-01',);
      },
    },),
  ],
},);

//endregion Local step and LXO

//region The job line and no other place

/**
 Kibibytes per gibibyte, the step between `/proc/meminfo`'s unit and a job's.
 */
const KIBIBYTES_PER_GIBIBYTE = 1_048_576;

/**
 An idle computer with one processor and one gibibyte for each percent, so that
 a job's numbers are their own percentages.

 @returns a probe below every line for what is in use

 @example
 ```ts
 const probe = idleProbe();
 ```
 */
function idleProbe(): LocalResourceProbe {
  return {
    atOrAboveThreshold: false,
    readings: [
      {
        atOrAboveThreshold: false,
        processors: 100,
        resource: 'cpu',
        source: '/fixture/stat',
        status: 'measured',
        total: 100,
        used: 0,
      },
      {
        atOrAboveThreshold: false,
        resource: 'memory',
        source: '/fixture/meminfo',
        status: 'measured',
        total: 100 * KIBIBYTES_PER_GIBIBYTE,
        used: 0,
      },
    ],
  };
}

await describe({
  name: 'the LXO line for what a job asks, and a job no other place takes',
  concurrency: 1,
  children: [
    ...([
      {
        args: { vcpus: LXO_JOB_THRESHOLD_PERCENT, },
        here: true,
        label: 'processors on the line',
      },
      {
        args: { vcpus: LXO_JOB_THRESHOLD_PERCENT + 1, },
        here: false,
        label: 'processors past the line',
      },
      {
        args: { memoryGiB: LXO_JOB_THRESHOLD_PERCENT, },
        here: true,
        label: 'memory on the line',
      },
      {
        args: { memoryGiB: LXO_JOB_THRESHOLD_PERCENT + 1, },
        here: false,
        label: 'memory past the line',
      },
    ]).map(function jobCase({ args, here, label, },): ReturnType<typeof it> {
      return it({
        name: `makes a guest asking for ${label} ${here ? 'on this workstation' : 'in a cloud'}`,
        fn: async () => {
          await using world = await buildWorld({ probe: idleProbe(), },);
          /**
           What the create answered.
           */
          const made = await world.backend.create({ ...args, name: 'dev-01', needs: ['own-kernel'], },);
          // Which cloud takes it is the price order's business.
          expect(made.provider === 'libvirt',).toBe(here,);
          expect(world.local.calls.create.length,).toBe(here ? 1 : 0,);
        },
      },);
    },),
    it({
      name: 'runs a job past the line here when every cloud offer is full, having waited for none',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.beam.scenario.createError = new BeamCreateFailureError({ kind: 'capacity', message: 'full', },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({ kind: 'capacity', message: 'full', },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel'],
          quotaWaitSeconds: 600,
        },);
        expect(made.provider,).toBe('libvirt',);
        expect(world.beam.calls.create.length,).toBeGreaterThan(0,);
        for (const call of [...world.beam.calls.create, ...world.gcloud.calls.create,])
          expect(call.quotaWaitSeconds,).toBe(0,);
        expect(world.notifications.length,).toBe(0,);
      },
    },),
    it({
      name: 'makes a container here past the line when every cloud offer of either kind is full',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: usableContainerToolchain(), probe: thresholdProbe(), },);
        world.beamContainer.scenario.createError = new ContainerRouteFailureError({ kind: 'capacity', message: 'full', },);
        world.gcloudRun.scenario.createError = new ContainerRouteFailureError({ kind: 'capacity', message: 'full', },);
        world.beam.scenario.createError = new BeamCreateFailureError({ kind: 'capacity', message: 'full', },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({ kind: 'capacity', message: 'full', },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', },);
        expect(made.provider,).toBe('podman',);
        expect(world.beamContainer.calls.create.length,).toBeGreaterThan(0,);
        expect(world.beam.calls.create.length,).toBeGreaterThan(0,);
        expect(world.gcloud.calls.create.length,).toBeGreaterThan(0,);
        expect(world.podman.calls.create.length,).toBe(1,);
      },
    },),
    it({
      name: 'runs it here when a cloud refuses for a reason that is not room',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.beam.scenario.createError = new BeamCreateFailureError({ kind: 'malformed-config', message: 'no token', },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('libvirt',);
        expect((made.notes ?? []).join(' ',),).toContain('not room',);
        expect((made.notes ?? []).join(' ',),).toContain('no token',);
      },
    },),
    it({
      name: 'names every cloud refusal and this workstation when the last try here fails too',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.beam.scenario.createError = new BeamCreateFailureError({ kind: 'capacity', message: 'beam is full', },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({ kind: 'capacity', message: 'gcloud is full', },);
        world.local.scenario.createError = new Error('VM dev-01 already exists: its folder holds a machine',);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(said,).toContain('beam is full',);
        expect(said,).toContain('then this workstation',);
        expect(said,).toContain('already exists',);
      },
    },),
  ],
},);

await describe({
  name: 'sizes under the LXO line for what a job asks',
  concurrency: 1,
  children: [
    { share: LXO_JOB_THRESHOLD_PERCENT, stays: true, },
    { share: LXO_JOB_THRESHOLD_PERCENT + 1, stays: false, },
  ].map(function sizesCase({ share, stays, },): ReturnType<typeof it> {
    return it({
      name: `lists ${stays ? 'this workstation' : 'the cloud offers'} for ${String(share,)}% of its processors`,
      fn: async () => {
        await using world = await buildWorld({ probe: idleProbe(), },);
        /**
         What the listing answered.
         */
        const answer = await world.backend.sizes({ needs: ['own-kernel'], vcpus: share, },);
        expect(answer.lines.includes('libvirt sizes',),).toBe(stays,);
      },
    },);
  },),
},);

await describe({
  name: 'sizes states the place order a create asks',
  concurrency: 1,
  children: [
    it({
      name: 'askOrder puts this workstation first when its room admits, last when its load passed it over, and out when it cannot run',
      fn: async () => {
        expect(askOrder({ standing: 'first', },),).toEqual(['this-workstation', 'cloud-offers',],);
        expect(askOrder({ standing: 'last', },),).toEqual(['cloud-offers', 'this-workstation',],);
        expect(askOrder({ standing: 'never', },),).toEqual(['cloud-offers',],);
      },
    },),
    it({
      name: 'names this workstation last for a container job its load passed over',
      fn: async () => {
        await using world = await buildWorld({
          containerToolchain: usableContainerToolchain(),
          probe: thresholdProbe(),
        },);
        /**
         What the listing answered.
         */
        const answer = await world.backend.sizes({},);
        /**
         The header line naming the place order.
         */
        const header = answer.lines[0] ?? '';
        expect(header,).toBe(`${describeAskOrder({
          kind: 'container',
          standing: 'last',
        },)}:`,);
        expect(header,).toContain("this workstation's Podman last",);
      },
    },),
    it({
      name: 'names the cloud offers alone when the local container route cannot run the job',
      fn: async () => {
        await using world = await buildWorld({ containerToolchain: unusableContainerToolchain(), },);
        /**
         What the listing answered.
         */
        const answer = await world.backend.sizes({},);
        /**
         The header line naming the place order.
         */
        const header = answer.lines[0] ?? '';
        expect(header,).toContain("this workstation's Podman cannot run the job",);
        expect(header,).not.toContain('last',);
      },
    },),
    it({
      name: 'names the cloud offers alone when the local virtual-machine route cannot run the job',
      fn: async () => {
        await using world = await buildWorld({ toolchain: unusableToolchain(), },);
        /**
         What the listing answered.
         */
        const answer = await world.backend.sizes({ needs: ['own-kernel'], },);
        /**
         The header line naming the place order.
         */
        const header = answer.lines[0] ?? '';
        expect(header,).toContain("this workstation's libvirt cannot run the job",);
        expect(header,).not.toContain('last',);
      },
    },),
  ],
},);

//endregion The job line and no other place

//region Beam refusals and overflow

await describe({
  name: 'Beam failure classes and overflow',
  concurrency: 1,
  children: [
    ...([
      {
        kind: 'capacity' as const,
        label: 'capacity',
      },
      {
        kind: 'account-quota' as const,
        label: 'account quota',
      },
      {
        kind: 'outage' as const,
        label: 'outage',
      },
    ]).map(function overflowCase(testCase,) {
      return it({
        name: `overflows to Google Cloud on a Beam ${testCase.label} refusal and asks neither to wait while an offer is left`,
        fn: async () => {
          // The caller's quota wait is spent only when no offer is left to ask.
          await using world = await buildWorld({ toolchain: unusableToolchain(), },);
          world.beam.scenario.createError = new BeamCreateFailureError({
            kind: testCase.kind,
            message: `Beam refused for ${testCase.label}`,
          },);
          /**
           What the create answered.
           */
          const made = await world.backend.create({
            name: 'dev-01',
            needs: ['own-kernel'],
            quotaWaitSeconds: 7,
          },);
          expect(world.beam.calls.create[0]?.quotaWaitSeconds,).toBe(0,);
          expect(world.gcloud.calls.create[0]?.quotaWaitSeconds,).toBe(0,);
          expect(made.provider,).toBe('gcloud',);
          expect(recordOf(await world.records.read('dev-01',)).provider,).toBe('gcloud',);
          expect(recordOf(await world.records.read('dev-01',)).zone,).toBe('stand-in-zone-a',);
          expect(recordOf(await world.records.read('dev-01',)).project,).toBe('stand-in-project',);
        },
      },);
    },),
    it({
      name: 'passes zero quota wait to Google Cloud when the caller names none, so a full quota moves to the next offer',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'Beam refused for capacity',
        },);
        await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(world.gcloud.calls.create[0]?.quotaWaitSeconds,).toBe(0,);
      },
    },),
    it({
      name: 'moves past a shared-size refusal to the next priced offer and creates on Google Cloud',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'shared-size',
          message: 'Beam refused the shared size',
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.gcloud.calls.create.length,).toBe(1,);
        expect(recordOf(await world.records.read('dev-01',)).provider,).toBe('gcloud',);
      },
    },),
    it({
      name: 'stops on a name-taken refusal and leaves the other machine standing',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'name-taken',
          message: 'Error: name already exists',
        },);
        world.beam.scenario.createLeavesMachine = true;
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(said,).toContain('another caller',);
        expect(world.gcloud.calls.create.length,).toBe(0,);
        expect(world.beam.machines.has('dev-01',),).toBe(true,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'classifies capacity, account quota, shared size, name taken, timeout, signal and unreadable answers',
      fn: async () => {
        expect(classifyBeamAnswer({
          stderr: 'Error: no capacity for the spot tier',
          stdout: '',
          status: 1,
          timedOut: false,
        },),).toBe('capacity',);
        expect(classifyBeamAnswer({
          stderr: 'Error: concurrency_limit_reached: cpu quota exceeded',
          stdout: '',
          status: 1,
          timedOut: false,
        },),).toBe('account-quota',);
        expect(classifyBeamAnswer({
          stderr: 'Error: the shared tier supports at most 8 vCPU and 16 GiB RAM',
          stdout: '',
          status: 1,
          timedOut: false,
        },),).toBe('shared-size',);
        expect(isSharedSizeRefusal({
          stderr: 'Error: the shared tier supports at most 8 vCPU and 16 GiB RAM',
          stdout: '',
          status: 1,
          timedOut: false,
        },),).toBe(true,);
        expect(classifyBeamAnswer({
          stderr: 'Error: name already exists',
          stdout: '',
          status: 1,
          timedOut: false,
        },),).toBe('name-taken',);
        expect(classifyBeamAnswer({
          stderr: '',
          stdout: '',
          status: 1,
          timedOut: true,
        },),).toBe('outage',);
        expect(classifyBeamAnswer({
          stderr: '',
          stdout: '',
          timedOut: false,
        },),).toBe('outage',);
        expect(classifyBeamAnswer({
          stderr: '',
          stdout: 'not json',
          status: 0,
          timedOut: false,
        },),).toBe('outage',);
      },
    },),
  ],
},);

//endregion Beam refusals and overflow

//region Hosts of the account

await describe({
  name: hostPlacesOfChain.name,
  children: [
    it({
      name: 'asks no host of the account for a chain of given providers or run-commit ports',
      fn: async () => {
        await using world = await buildWorld();
        /**
         Providers as a test hands them.
         */
        const providers = {
          aws: world.aws.backend,
          beam: world.beam.backend,
          'beam-container': world.beamContainer.backend,
          gcloud: world.gcloud.backend,
          'gcloud-run': world.gcloudRun.backend,
          libvirt: world.local.backend,
          podman: world.podman.backend,
        };
        expect(await hostPlacesOfChain({ providers, },).places(),).toEqual([],);
        expect(await hostPlacesOfChain({ runCommitPorts: new Map(), },).places(),).toEqual([],);
      },
    },),
    it({
      name: 'asks the hosts of the account for the chain a person uses, and given hosts always',
      fn: async () => {
        expect(hostPlacesOfChain({},),).toBe(defaultHostPlaces,);
        expect(hostPlacesOfChain({ hostPlaces: defaultHostPlaces, runCommitPorts: new Map(), },),)
          .toBe(defaultHostPlaces,);
      },
    },),
  ],
},);

//endregion Hosts of the account

//region All-full notification and records

await describe({
  name: 'all three providers full',
  concurrency: 1,
  children: [
    it({
      name: 'tells the owner and writes the refusal line in the provider record when all three are full',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        noRoomHere(world,);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'Beam had no capacity',
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'capacity',
          message: 'Google Cloud had no zone capacity',
        },);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(world.notifications.length,).toBe(1,);
        expect(world.notifications[0]?.name,).toBe('dev-01',);
        expect((world.notifications[0]?.refusals ?? []).join(' '),).toContain('Beam',);
        expect((world.notifications[0]?.refusals ?? []).join(' '),).toContain('Google Cloud',);
        /**
         Record left with the refusal line.
         */
        const record = recordOf(await world.records.read('dev-01',));
        expect(record.state,).toBe('refused',);
        expect(record.note,).toContain('local, Beam and Google Cloud',);
        expect(record.note,).toContain('AWS joins the lineup',);
        expect(said,).toContain('local, Beam and Google Cloud',);
        expect(said,).toContain('AWS joins the lineup',);
      },
    },),
    it({
      name: 'treats a full Google Cloud quota with local and Beam full as all three full',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        noRoomHere(world,);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'account-quota',
          message: 'Beam account quota full',
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'quota',
          message: 'Google Cloud quota exceeded',
        },);
        await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(world.notifications.length,).toBe(1,);
        expect(recordOf(await world.records.read('dev-01',)).state,).toBe('refused',);
      },
    },),
    it({
      name: 'does not tell the owner when Beam failed from an outage rather than being full',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        noRoomHere(world,);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'outage',
          message: 'Beam API timed out',
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'capacity',
          message: 'Google Cloud had no zone capacity',
        },);
        await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(world.notifications.length,).toBe(0,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'writes in the record that the owner was told',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        noRoomHere(world,);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'Beam had no capacity',
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'capacity',
          message: 'Google Cloud had no zone capacity',
        },);
        await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        /**
         Record left with the refusal line.
         */
        const record = recordOf(await world.records.read('dev-01',));
        expect(record.note,).toContain('The owner was told by a desktop notification.',);
        expect(record.note,).not.toContain('not told',);
      },
    },),
    it({
      name: 'writes in the record that the owner was not told, and why',
      fn: async () => {
        await using world = await buildWorld({
          ownerOutcome: {
            failure: 'the stand-in could not show it',
            sent: false,
          },
          probe: thresholdProbe(),
        },);
        noRoomHere(world,);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'Beam had no capacity',
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'capacity',
          message: 'Google Cloud had no zone capacity',
        },);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        /**
         Record left with the refusal line.
         */
        const record = recordOf(await world.records.read('dev-01',));
        expect(record.note,).toContain('AWS joins the lineup',);
        expect(record.note,).toContain('The owner was not told: the stand-in could not show it',);
        // The refusal is the create's own, whatever became of the notification.
        expect(said,).toContain('every machine offer refused',);
      },
    },),
    it({
      name: 'posts the all-full notification on its own channel, with the words it always had',
      fn: async () => {
        using _bus = withEnv({
          name: 'DBUS_SESSION_BUS_ADDRESS',
          value: UNREACHABLE_BUS_ADDRESS,
        },);
        /**
         Notifications handed to the stand-in.
         */
        const posted: DesktopNotification[] = [];
        /**
         One sentence per refusal, as the chain hands them over.
         */
        const refusals = [`local: cpu ${String(OVER_PERCENT,)}%`, 'Beam: no capacity', 'Google Cloud: no zone capacity',];
        /**
         What the delivery answered.
         */
        const outcome = await notifyOwnerAllFull({
          name: 'dev-01',
          post: async function record(notification,): Promise<void> {
            posted.push(notification,);
          },
          refusals,
        },);
        expect(outcome,).toEqual({
          failure: '',
          sent: true,
        },);
        /**
         Body the owner reads.
         */
        const body = allProvidersFullBody({
          name: 'dev-01',
          refusals,
        },);
        expect(body,).toContain('dev-01',);
        expect(body,).toContain('AWS joins the lineup',);
        // No urgency, expiry, sound or icon of its own: it pops up as it did.
        expect(posted,).toEqual([{
          appName: 'mvm',
          body,
          channel: {
            description: 'Local, Beam and Google Cloud all refused a machine',
            icon: '',
            name: 'monochromatic-mvm-no-room-left',
            startsWithoutPopUp: false,
            title: 'No room for a machine',
          },
          title: OWNER_NOTIFICATION_TITLE,
        },],);
      },
    },),
    it({
      name: 'answers why a notification could not be shown, without failing',
      fn: async () => {
        using _bus = withEnv({
          name: 'DBUS_SESSION_BUS_ADDRESS',
          value: UNREACHABLE_BUS_ADDRESS,
        },);
        /**
         What the delivery answered.
         */
        const outcome = await notifyOwnerAllFull({
          name: 'dev-01',
          post: async function refuse(): Promise<void> {
            throw new DesktopNotificationError({
              reason: 'no-service',
              words: 'the stand-in has no notification service',
            },);
          },
          refusals: [`local: cpu ${String(OVER_PERCENT,)}%`,],
        },);
        expect(outcome,).toEqual({
          failure: 'the desktop notification was not shown: the stand-in has no notification service',
          sent: false,
        },);
      },
    },),
  ],
},);

//endregion All-full notification and records

//region List, destroy, sweep, clone and run

await describe({
  name: 'list, destroy, destroyAll, leftovers, clone and run',
  concurrency: 1,
  children: [
    it({
      name: 'lists every provider with its provider field and removes a stale record',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.machines.set(
          'local-01',
          { name: 'local-01', state: 'running', },
        );
        world.beam.machines.set(
          'beam-01',
          { name: 'beam-01', state: 'running', },
        );
        world.gcloud.machines.set(
          'cloud-01',
          { name: 'cloud-01', state: 'running', },
        );
        await plantStaleCreating(world, 'gone-01', 'beam',);
        /**
         Every listed row.
         */
        const rows = await world.backend.list();
        const byName = new Map(rows.map(function pair(row,) {
          return [row.name, row.provider,];
        },),);
        expect(byName.get('local-01',),).toBe('libvirt',);
        expect(byName.get('beam-01',),).toBe('beam',);
        expect(byName.get('cloud-01',),).toBe('gcloud',);
        expect(await world.records.read('gone-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'finds, runs on and destroys a machine whose record was written before the backend was renamed',
      fn: async () => {
        await using world = await buildWorld({},);
        world.beam.machines.set(
          'old-01',
          { name: 'old-01', state: 'running', },
        );
        // The record the version on main wrote: the same fields, with no field the
        // renamed backend added.
        await writeFile(
          join(world.dir, 'old-01.json',),
          `${JSON.stringify({
            attempt: '2f6538fd-8417-4edc-97c8-de6005fe0770',
            createdAt: '2026-12-25T06:15:45-05:00',
            name: 'old-01',
            pid: 1_327_249,
            processStart: '46580840',
            provider: 'beam',
            providerName: 'mvm-old-01',
            state: 'ready',
            version: 1,
          }, null, 2)}\n`,
        );
        /**
         Every listed row.
         */
        const rows = await world.backend.list();
        expect(rows.map(function name(row,) {
          return row.name;
        },),).toContain('old-01',);
        expect(rows.find(function same(row,) {
          return row.name === 'old-01';
        },)?.provider,).toBe('beam',);
        /**
         What exec answered.
         */
        const answer = await world.backend.exec({
          words: ['true',],
          name: 'old-01',
        },);
        expect(answer.stdout,).toBe('ran on beam',);
        await world.backend.destroy({ word: 'old-01', },);
        expect(world.beam.machines.size,).toBe(0,);
        expect(await world.records.read('old-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'removes a stale record on the next create',
      fn: async () => {
        await using world = await buildWorld({},);
        await plantStaleCreating(world, 'gone-01', 'beam',);
        /**
         What the create made.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('libvirt',);
        expect(await world.records.read('gone-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'keeps the record of a machine made while the providers were being listed',
      fn: async () => {
        await using world = await buildWorld({},);
        await plantStaleCreating(world, 'ending-01', 'libvirt',);
        world.gcloud.scenario.duringList = async function anotherCallerCreates(): Promise<void> {
          await world.backend.create({ name: 'new-01', needs: ['own-kernel'], },);
          await world.backend.create({ name: 'ending-01', needs: ['own-kernel'], },);
        };
        await world.backend.list();
        expect(recordOf(await world.records.read('new-01',),).state,).toBe('ready',);
        expect(recordOf(await world.records.read('ending-01',),).state,).toBe('ready',);
      },
    },),
    it({
      name: 'keeps the record of a machine made while a sweep read its last listing',
      fn: async () => {
        await using world = await buildWorld({},);
        await plantStaleCreating(world, 'gone-01', 'beam',);
        world.gcloud.scenario.duringList = async function anotherCallerCreates(): Promise<void> {
          await world.backend.create({ name: 'new-01', needs: ['own-kernel'], },);
        };
        await world.backend.destroyAll();
        expect(recordOf(await world.records.read('new-01',),).state,).toBe('ready',);
        expect(await world.records.read('gone-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'a failed listing carries readable machines for display and keeps records whose absence is unknown',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.machines.set('local-01', { name: 'local-01', state: 'running', },);
        world.gcloud.machines.set('cloud-01', { name: 'cloud-01', state: 'running', },);
        world.beam.scenario.listError = new Error('Beam listing answered 500 for another-round-01',);
        await plantStaleCreating(world, 'gone-01', 'beam',);
        try {
          await world.backend.list();
        }
        catch (error: unknown) {
          expect(caughtValueText(error,),).toContain('Beam (beam)',);
          if (!(error instanceof IncompleteListingError))
            throw error;
          expect(error.machines,).toEqual([
            { name: 'local-01', state: 'running', provider: 'libvirt', },
            { name: 'cloud-01', state: 'running', provider: 'gcloud', },
          ],);
          expect(await world.records.read('gone-01',),).not.toBe(NO_PROVIDER_RECORD,);
          return;
        }
        throw new Error('an incomplete provider list was treated as proof of absence',);
      },
    },),
    it({
      name: 'prints only the requested prefix on partial success and leaves absence undecided',
      fn: async ctx => {
        await using world = await buildWorld({},);
        world.local.machines.set('yd-01', { name: 'yd-01', state: 'running', },);
        world.gcloud.machines.set('yz-02', { name: 'yz-02', state: 'running', },);
        world.beam.scenario.listError = new Error('cannot read yz-03',);
        const log = ctx.sinon.stub(console, 'log',);
        const error = ctx.sinon.stub(console, 'error',);
        const reason = await thrownBy(() => printListing({ backend: world.backend, prefix: 'yd-', },),);
        expect(log.calledOnce,).toBe(true,);
        expect(log.firstCall.args[0],).toContain('yd-01',);
        expect(log.firstCall.args[0],).not.toContain('yz-',);
        expect(error.calledOnce,).toBe(true,);
        expect(error.firstCall.args[0],).toContain('1 left out',);
        expect(reason,).toContain('Beam (beam)',);
        expect(reason,).not.toContain('yz-',);
        log.resetHistory();
        error.resetHistory();
        const missing = await thrownBy(() => printListing({ backend: world.backend, prefix: 'zz-', },),);
        expect(missing,).toContain('incomplete',);
        expect(log.called,).toBe(false,);
        expect(error.called,).toBe(false,);
      },
    },),
    it({
      name: 'reports a provider listing failure in list instead of claiming absence',
      fn: async () => {
        await using world = await buildWorld({},);
        world.beam.scenario.listError = new Error('Beam listing answered 500',);
        /**
         What list refused with.
         */
        const said = await thrownBy(() => world.backend.list(),);
        expect(said,).toContain('Beam (beam)',);
        expect(said,).toContain('500',);
      },
    },),
    it({
      name: 'destroy ends every match across all three providers, confirms gone and removes the record',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        world.beam.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        await world.records.writeReplacing({
          attempt: 'ready',
          createdAt: '2026-12-19T18:00:00-05:00',
          name: 'dev-01',
          pid: process.pid,
          processStart: 'start-current',
          provider: 'gcloud',
          providerName: 'mvm-dev-01',
          state: 'ready',
          version: 1,
        },);
        await world.backend.destroy({ word: 'dev-01', },);
        expect(world.local.machines.size,).toBe(0,);
        expect(world.beam.machines.size,).toBe(0,);
        expect(world.gcloud.machines.size,).toBe(0,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
        expect(world.local.calls.destroy,).toEqual(['dev-01',],);
        expect(world.beam.calls.destroy,).toEqual(['dev-01',],);
        expect(world.gcloud.calls.destroy,).toEqual(['dev-01',],);
      },
    },),
    it({
      name: 'a listing that fails on another provider is a warning once the machine is gone where its record put it',
      fn: async () => {
        await using world = await buildWorld({},);
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        await world.records.writeReplacing({
          attempt: 'ready',
          createdAt: '2026-12-22T16:42:27-05:00',
          name: 'dev-01',
          pid: process.pid,
          processStart: 'start-current',
          provider: 'gcloud',
          providerName: 'mvm-dev-01',
          state: 'ready',
          version: 1,
        },);
        world.local.scenario.listError = new Error('podman ps failed with status 125',);
        await world.backend.destroy({ word: 'dev-01', },);
        expect(world.gcloud.machines.size,).toBe(0,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'a listing that fails still fails the destroy where it is the recorded provider\'s or no record stands',
      fn: async () => {
        await using world = await buildWorld({},);
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        world.local.scenario.listError = new Error('podman ps failed with status 125',);
        /**
         What a destroy without a record refuses with.
         */
        const withoutRecord = await thrownBy(() => world.backend.destroy({ word: 'dev-01', },),);
        expect(withoutRecord,).toContain('podman ps failed with status 125',);
        await using recorded = await buildWorld({},);
        await recorded.records.writeReplacing({
          attempt: 'ready',
          createdAt: '2026-12-22T16:42:27-05:00',
          name: 'dev-01',
          pid: process.pid,
          processStart: 'start-current',
          provider: 'gcloud',
          providerName: 'mvm-dev-01',
          state: 'ready',
          version: 1,
        },);
        recorded.gcloud.scenario.listError = new Error('Google Cloud listing answered 503',);
        /**
         What a destroy refuses with when the recorded provider cannot be read.
         */
        const unreadable = await thrownBy(() => recorded.backend.destroy({ word: 'dev-01', },),);
        expect(unreadable,).toContain('Google Cloud listing answered 503',);
        expect(recordOf(await recorded.records.read('dev-01',),).provider,).toBe('gcloud',);
      },
    },),
    it({
      name: 'refuses to destroy a name no provider lists and no record holds',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What a destroy of a mistyped name refuses with.
         */
        const said = await thrownBy(() => world.backend.destroy({ word: 'dev-10', },),);
        expect(said,).toContain('no mvm-managed machine named dev-10',);
      },
    },),
    it({
      name: 'keeps the record and names the provider when a destroy cannot confirm a machine gone',
      fn: async () => {
        await using world = await buildWorld({},);
        world.beam.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        world.gcloud.machines.set(
          'dev-01',
          { name: 'dev-01', state: 'running', },
        );
        world.beam.scenario.destroyError = new Error('beam rm refused',);
        /**
         What destroy refused with.
         */
        const said = await thrownBy(() => world.backend.destroy({ word: 'dev-01', },),);
        expect(said,).toContain('Beam (beam)',);
        expect(said,).toContain('auto destroy dev-01',);
        expect(world.beam.machines.has('dev-01',),).toBe(true,);
      },
    },),
    it({
      name: 'destroyAll sweeps every provider and removes the record',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.machines.set(
          'local-01',
          { name: 'local-01', state: 'running', },
        );
        world.beam.machines.set(
          'beam-01',
          { name: 'beam-01', state: 'running', },
        );
        world.gcloud.machines.set(
          'cloud-01',
          { name: 'cloud-01', state: 'running', },
        );
        await world.records.writeReplacing({
          attempt: 'ready',
          createdAt: '2026-12-19T18:00:00-05:00',
          name: 'cloud-01',
          pid: process.pid,
          processStart: 'start-current',
          provider: 'gcloud',
          providerName: 'mvm-cloud-01',
          state: 'ready',
          version: 1,
        },);
        await world.backend.destroyAll();
        expect(world.local.machines.size,).toBe(0,);
        expect(world.beam.machines.size,).toBe(0,);
        expect(world.gcloud.machines.size,).toBe(0,);
        expect(world.local.calls.destroyAll,).toBe(1,);
        expect(world.beam.calls.destroyAll,).toBe(1,);
        expect(world.gcloud.calls.destroyAll,).toBe(1,);
        expect(await world.records.read('cloud-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'continues the sweep past one provider failure and reports it',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.machines.set(
          'local-01',
          { name: 'local-01', state: 'running', },
        );
        world.beam.machines.set(
          'beam-01',
          { name: 'beam-01', state: 'running', },
        );
        world.gcloud.machines.set(
          'cloud-01',
          { name: 'cloud-01', state: 'running', },
        );
        world.beam.scenario.destroyAllError = new Error('beam sweep refused',);
        /**
         What destroyAll refused with.
         */
        const said = await thrownBy(() => world.backend.destroyAll(),);
        expect(said,).toContain('Beam (beam)',);
        expect(world.local.machines.size,).toBe(0,);
        expect(world.gcloud.machines.size,).toBe(0,);
        expect(world.beam.machines.size,).toBe(1,);
      },
    },),
    it({
      name: 'combines every provider leftover folder once',
      fn: async () => {
        await using world = await buildWorld({},);
        world.local.scenario.leftovers = ['left-01', 'shared-01',];
        world.beam.scenario.leftovers = ['beam-left',];
        world.gcloud.scenario.leftovers = ['shared-01', 'cloud-left',];
        expect(await world.backend.leftovers(),).toEqual([
          {
            backend: 'libvirt',
            display: 'left-01',
            kind: 'machine-folder',
            name: 'left-01',
          },
          {
            backend: 'libvirt',
            display: 'shared-01',
            kind: 'machine-folder',
            name: 'shared-01',
          },
          {
            backend: 'beam',
            display: 'beam-left',
            kind: 'machine-folder',
            name: 'beam-left',
          },
          {
            backend: 'gcloud',
            display: 'cloud-left',
            kind: 'machine-folder',
            name: 'cloud-left',
          },
        ],);
      },
    },),
    it({
      name: 'clones on the source provider and records the destination there',
      fn: async () => {
        await using world = await buildWorld({},);
        world.beam.machines.set(
          'source-01',
          { name: 'source-01', state: 'running', },
        );
        await world.backend.clone({
          destination: 'clone-01',
          source: 'source-01',
        },);
        expect(world.beam.calls.clone.length,).toBe(1,);
        expect(world.beam.machines.has('clone-01',),).toBe(true,);
        expect(recordOf(await world.records.read('clone-01',)).provider,).toBe('beam',);
        expect(recordOf(await world.records.read('clone-01',)).state,).toBe('ready',);
      },
    },),
    it({
      name: 'runs an ephemeral machine on Beam at the threshold, execs through the record and sweeps it',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        /**
         What the run answered.
         */
        const outcome = await world.backend.run({ needs: ['own-kernel'], words: ['uname',], },);
        expect(outcome.created.provider,).toBe('beam',);
        expect(outcome.result.stdout,).toContain('ran on beam',);
        expect(outcome.machineGone,).toBe(true,);
        expect(world.beam.machines.size,).toBe(0,);
        expect(await world.records.list(),).toEqual([],);
      },
    },),
  ],
},);

//endregion List, destroy, sweep, clone and run

//region Price-ordered choice

/**
 Builds one stand-in Google Cloud offer whose price and status follow the price
 list the virtual provider read.

 @param args - fields the case overrides

 @returns the offer

 @example
 ```ts
 const offer = offerFromPrices({ prices, priceUsdPerHour: 0.02964 });
 ```
 */
function offerFromPrices({
  priceUsdPerHour,
  prices,
}: {
  readonly priceUsdPerHour?: number;
  readonly prices: GcloudPriceListRead;
},): GcloudPricedOffer {
  return {
    custom: false,
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    model: 'SPOT',
    ...((priceUsdPerHour === undefined) ? {} : { priceUsdPerHour, }),
    ...((prices.readOn === undefined) ? {} : { priceReadOn: prices.readOn, }),
    ...((prices.reason === undefined) ? {} : { priceReason: prices.reason, }),
    priceStatus: prices.status,
    region: 'northamerica-northeast1',
    vcpus: 4,
    zone: 'northamerica-northeast1-a',
  };
}

await describe({
  name: 'price-ordered choice across providers and regions',
  concurrency: 1,
  children: [
    it({
      name: 'chooses the cheapest priced offer across Beam and Google Cloud and names its price, region and read date',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: async function offers({ prices, }) {
            return [offerFromPrices({
              priceUsdPerHour: 0.02964,
              prices,
            },),];
          },
          probe: thresholdProbe(),
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.gcloud.calls.create.length,).toBe(1,);
        expect(world.beam.calls.create.length,).toBe(0,);
        expect(world.gcloud.calls.create[0]?.location,).toBe('northamerica-northeast1-a',);
        expect(world.gcloud.calls.create[0]?.serverType,).toBe('n4-highcpu-4',);
        expect(world.gcloud.calls.create[0]?.provisioningModel,).toBe('SPOT',);
        /**
         Notes the create answered with.
         */
        const notes = (made.notes ?? []).join(' ',);
        expect(notes,).toContain('0.02964 USD per hour',);
        expect(notes,).toContain('region northamerica-northeast1',);
        expect(notes,).toContain('read on 2026-12-19',);
      },
    },),
    it({
      name: 'moves to the next price up after a capacity refusal and notifies nobody while a machine answers',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: async function offers({ prices, }) {
            return [offerFromPrices({
              priceUsdPerHour: 0.02,
              prices,
            },),];
          },
          probe: thresholdProbe(),
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'capacity',
          message: 'Google Cloud had no zone capacity',
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('beam',);
        expect(world.gcloud.calls.create.length,).toBe(1,);
        expect(world.beam.calls.create.length,).toBe(1,);
        expect(world.beam.calls.create[0]?.cpuTier,).toBe('spot',);
        expect(world.notifications.length,).toBe(0,);
        expect((made.notes ?? []).join(' ',),).toContain('0.0360 USD per hour',);
        expect((made.notes ?? []).join(' ',),).toContain('region global',);
      },
    },),
    it({
      name: 'keeps this workstation first under the threshold and names its zero hourly charge and region',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: async function offers({ prices, }) {
            return [offerFromPrices({
              priceUsdPerHour: 0.001,
              prices,
            },),];
          },
          probe: admittedProbe(),
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('libvirt',);
        expect(world.gcloud.calls.create.length,).toBe(0,);
        expect((made.notes ?? []).join(' ',),).toContain('0.0000 USD per hour',);
        expect((made.notes ?? []).join(' ',),).toContain('region this-workstation',);
      },
    }),
    it({
      name: 'uses a stale dated copy, names its old read date and refresh failure in the answer',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: async function offers({ prices, }) {
            return [offerFromPrices({
              priceUsdPerHour: 0.02964,
              prices,
            },),];
          },
          gcloudPrices: async function stalePrices(): Promise<GcloudPriceListRead> {
            return fixtureGcloudPriceListRead({
              readOn: '2026-12-18',
              reason: 'refresh failed: offline',
              source: 'dated-copy',
              status: 'stale',
            },);
          },
          probe: thresholdProbe(),
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('gcloud',);
        /**
         Notes the create answered with.
         */
        const notes = (made.notes ?? []).join(' ',);
        expect(notes,).toContain('stale Google Cloud price list read on 2026-12-18',);
        expect(notes,).toContain('refresh failed: offline',);
        expect(notes,).toContain('stale price list read on 2026-12-18',);
      },
    },),
    it({
      name: 'names an unreadable price list fallback and keeps a priced provider ahead of its unpriced offers',
      fn: async () => {
        await using world = await buildWorld({
          gcloudOffers: async function offers({ prices, }) {
            return [offerFromPrices({
              prices,
            },),];
          },
          gcloudPrices: async function unreadablePrices(): Promise<GcloudPriceListRead> {
            return {
              reason: 'catalog refused',
              status: 'unavailable',
            };
          },
          probe: thresholdProbe(),
        },);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },);
        expect(made.provider,).toBe('beam',);
        expect(world.gcloud.calls.create.length,).toBe(0,);
        /**
         Notes the create answered with.
         */
        const notes = (made.notes ?? []).join(' ',);
        expect(notes,).toContain('Google Cloud price list could not be read (catalog refused)',);
        expect(notes,).toContain('fall back to unpriced provider order after priced machines',);
      },
    },),
    it({
      name: 'fires the all-full notification only after every cloud offer refused for capacity',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        noRoomHere(world,);
        world.beam.scenario.createError = new BeamCreateFailureError({
          kind: 'capacity',
          message: 'Beam had no capacity',
        },);
        world.gcloud.scenario.createError = new GcloudCreateFailureError({
          kind: 'quota',
          message: 'Google Cloud quota exceeded',
        },);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel'], },),);
        expect(world.notifications.length,).toBe(1,);
        expect(said,).toContain('every machine offer refused',);
        expect((world.notifications[0]?.refusals ?? []).join(' ',),).toContain('Google Cloud',);
      },
    },),
  ],
},);

//endregion Price-ordered choice

//region A zone that does not answer

/**
 What the Google Cloud listing throws when one zone did not answer.

 @param names - machines the answering zones showed

 @param places - zones that did not answer, omitted when they cannot be told

 @returns the failure
 */
function zoneUnread({
  names = [],
  places,
}: {
  readonly names?: readonly string[];
  readonly places?: readonly string[];
} = {},): UnreadPlacesListingError {
  return new UnreadPlacesListingError({
    machines: names.map(function row(name,) {
      return {
        name,
        state: 'running',
      };
    },),
    ...(places === undefined ? {} : { places, }),
    unavailable: 'every instance record in the selected zones',
  },);
}

/**
 A ready record of a Google Cloud machine in one zone.

 @param world - the case's world

 @param name - machine name

 @param zone - zone it is recorded in
 */
async function recordOnGcloud({
  world,
  name,
  zone,
}: {
  readonly world: World;
  readonly name: string;
  readonly zone: string;
},): Promise<void> {
  await world.records.writeReplacing({
    attempt: 'earlier-attempt',
    createdAt: '2026-12-19T17:00:00-05:00',
    name,
    pid: 999,
    processStart: 'dead-start',
    provider: 'gcloud',
    state: 'ready',
    version: 1,
    zone,
  },);
}

await describe({
  name: 'a Google Cloud zone that does not answer',
  concurrency: 1,
  children: [
    it({
      name: 'does not stop a create that lands on another provider',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = zoneUnread({ places: ['far-zone-a',], },);
        expect((await world.backend.create({ name: 'dev-01', needs: ['own-kernel',], },)).provider,).toBe('beam',);
      },
    },),
    it({
      name: 'does not stop a create that lands on Google Cloud',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = zoneUnread({ places: ['far-zone-a',], },);
        expect((await world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
          serverType: 'n4-highcpu-4',
        },)).provider,).toBe('gcloud',);
      },
    },),
    it({
      name: 'still refuses a name an answering zone holds',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = zoneUnread({
          names: ['dev-01',],
          places: ['far-zone-a',],
        },);
        expect(await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel',], },),),)
          .toContain('already held',);
      },
    },),
    it({
      name: 'refuses a name this computer records in the unread zone, and keeps the record',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        await recordOnGcloud({
          name: 'dev-01',
          world,
          zone: 'far-zone-a',
        },);
        world.gcloud.scenario.listError = zoneUnread({ places: ['far-zone-a',], },);
        expect(await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel',], },),),)
          .toContain('this computer records',);
        expect(recordOf(await world.records.read('dev-01',),).zone,).toBe('far-zone-a',);
      },
    },),
    it({
      name: 'takes a name whose recorded zone answered and holds nothing',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        await recordOnGcloud({
          name: 'dev-01',
          world,
          zone: 'near-zone-a',
        },);
        world.gcloud.scenario.listError = zoneUnread({ places: ['far-zone-a',], },);
        expect((await world.backend.create({ name: 'dev-01', needs: ['own-kernel',], },)).provider,).toBe('beam',);
      },
    },),
    it({
      name: 'goes past a refused Google Cloud attempt in a zone that answered',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = zoneUnread({ places: ['far-zone-a',], },);
        world.gcloud.scenario.createError = new Error('the stand-in refuses this create',);
        expect(await thrownBy(() => world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
          serverType: 'n4-highcpu-4',
        },),),).not.toContain('could not read',);
      },
    },),
    it({
      name: 'says a machine may stand when the unread zones cannot be told',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = zoneUnread();
        world.gcloud.scenario.createError = new Error('the stand-in refuses this create',);
        expect(await thrownBy(() => world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
          serverType: 'n4-highcpu-4',
        },),),).toContain('could not read',);
      },
    },),
    it({
      name: 'still refuses when a listing cannot be read at all',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = new Error('the stand-in cannot list',);
        expect(await thrownBy(() => world.backend.create({ name: 'dev-01', needs: ['own-kernel',], },),),)
          .toContain('could not check',);
      },
    },),
    it({
      name: 'reaches and clones a machine an answering zone showed, and not one none showed',
      fn: async () => {
        await using world = await buildWorld({ probe: thresholdProbe(), },);
        world.gcloud.scenario.listError = zoneUnread({
          names: ['dev-01',],
          places: ['far-zone-a',],
        },);
        await world.backend.clone({
          destination: 'dev-02',
          source: 'dev-01',
        },);
        expect(world.gcloud.calls.clone,).toHaveLength(1,);
        expect(await thrownBy(() => world.backend.exec({ name: 'absent', words: ['true',], },),),)
          .toContain('which provider holds it is unknown',);
      },
    },),
    it({
      name: 'is said once in one create however many listings meet it',
      fn: async () => {
        /**
         Warnings the create's reads made.
         */
        const warnings: string[] = [];
        /**
         The same failure, met by two reads.
         */
        const failure = new GcloudZoneFailureError({
          message: 'far-zone-a did not answer',
          said: ['far-zone-a did not answer',],
        },);
        await using world = await buildWorld({
          gcloudOffers: async function offersMeetingTheFailureTwice() {
            for (let read = 0; read < 2; read += 1) {
              sayGcloudZoneFailure({
                failure,
                rl: {
                  warn(message: string,) {
                    warnings.push(message,);
                  },
                },
              },);
            }
            return [];
          },
          probe: thresholdProbe(),
        },);
        await world.backend.create({ name: 'dev-01', needs: ['own-kernel',], },);
        expect(warnings,).toHaveLength(1,);
      },
    },),
  ],
},);

//endregion A zone that does not answer
