/**
 Controls for Amazon as one more place the virtual provider `auto` asks: it is
 taken when cheapest, taken when Google Cloud refuses for capacity, passed over
 with one log line when nobody is signed in at Amazon, and never asked when the
 caller names another backend.

 Every provider is a stand-in, prices and offers are fixtures, the record folder
 is disposable and no real machine or Amazon call is made.

 @module
 */

import {
  mkdtemp,
  readFile,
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
  AwsSignInError,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  GcloudCreateFailureError,
  type AwsChainOffer,
  type AwsChainOffers,
  type Backend,
  type CloudRunPricedOffer,
  type CreatedMachine,
  type GcloudPricedOffer,
  type LocalContainerToolchainCheck,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  it,
} from '../../fixture.test-limits.ts';
import {
  beamEnv,
  prepareBeamWorld,
} from '../beam/fixture.beam-world.ts';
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
 Builds one stand-in provider over an in-memory machine map.

 @param kind - provider this stand-in stands for

 @returns the stand-in

 @example
 ```ts
 const aws = standIn('aws');
 ```
 */
function standIn(kind: StandInKind,): StandIn {
  const machines = new Map<string, VmInfo>();
  const creates: Parameters<Backend['create']>[0][] = [];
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
 One Amazon offer of four vCPUs and eight gibibytes at the given hourly price.

 @param usdPerHour - spot price an hour

 @returns the offer with its price read date

 @example
 ```ts
 const offer = amazonOfferAt(0.02);
 ```
 */
function amazonOfferAt(usdPerHour: number,): AwsChainOffer {
  return {
    offer: {
      memoryGiB: 8,
      market: 'spot',
      name: 'm7i.xlarge',
      region: 'us-east-1',
      usdPerHour,
      vcpus: 4,
    },
    priceReadOn: FIXTURE_PRICE_READ_ON,
    priceStatus: 'current',
  };
}

/**
 One Google Cloud virtual-machine offer at the given hourly price.

 @param priceUsdPerHour - spot price an hour

 @returns the offer

 @example
 ```ts
 const offer = gcloudOfferAt(0.05);
 ```
 */
function gcloudOfferAt(priceUsdPerHour: number,): GcloudPricedOffer {
  return {
    custom: false,
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    model: 'SPOT',
    priceReadOn: FIXTURE_PRICE_READ_ON,
    priceStatus: 'current',
    priceUsdPerHour,
    region: 'stand-in-region',
    vcpus: 4,
    zone: 'stand-in-zone-a',
  };
}

/**
 The unusable local toolchain answer, so this workstation takes no job.

 @returns unusable check

 @example
 ```ts
 const toolchain = unusableToolchain();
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
 The unusable container toolchain answer.

 @returns unusable check

 @example
 ```ts
 const toolchain = unusableContainerToolchain();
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
 One case's stand-ins and backend.
 */
type World = {
  readonly backend: Backend;
  readonly aws: StandIn;
  readonly beamContainer: StandIn;
  readonly gcloud: StandIn;
  readonly podman: StandIn;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds one case's world.

 @param awsOffers - what the Amazon offer listing answers

 @param gcloudPrice - hourly price of the one Google Cloud offer

 @param workstationLast - whether this workstation can run a container and only its load sends the job away

 @returns the world

 @example
 ```ts
 await using world = await buildWorld({ awsOffers: async () => ({ offers: [amazonOfferAt(0.01)] }) });
 ```
 */
async function buildWorld({
  awsOffers,
  gcloudError,
  gcloudPrice = 0.05,
  workstationLast = false,
}: {
  readonly awsOffers: () => Promise<AwsChainOffers>;
  readonly gcloudError?: Error;
  readonly gcloudPrice?: number;
  readonly workstationLast?: boolean;
},): Promise<World> {
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-amazon-in-chain-',
  ),);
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
  const providers: Record<StandInKind, StandIn> = {
    aws: standIn('aws',),
    beam: standIn('beam',),
    'beam-container': standIn('beam-container',),
    gcloud: standIn('gcloud',),
    'gcloud-run': standIn('gcloud-run',),
    libvirt: standIn('libvirt',),
    podman: standIn('podman',),
  };
  if (gcloudError !== undefined)
    providers.gcloud.createError = gcloudError;
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchain(): Promise<LocalContainerToolchainCheck> {
      return workstationLast
        ? {
          platform: 'linux',
          podman: true,
          reason: '',
          usable: true,
        }
        : unusableContainerToolchain();
    },
    isLocalCustomTemplate: async function notCustom(): Promise<boolean> {
      return false;
    },
    listAwsOffers: awsOffers,
    listCloudRunOffers: async function runOffers(): Promise<readonly CloudRunPricedOffer[]> {
      return [{
        memoryGiB: 8,
        priceReadOn: FIXTURE_PRICE_READ_ON,
        priceStatus: 'current',
        priceUsdPerHour: 0.2,
        region: 'stand-in-run-region',
        vcpus: 4,
      },];
    },
    listGcloudOffers: async function vmOffers(): Promise<readonly GcloudPricedOffer[]> {
      return [gcloudOfferAt(gcloudPrice,),];
    },
    logReadings: function log(): void {},
    newAttemptId: function attempt(): string {
      return 'attempt-1';
    },
    notifyOwner: async function notify() {
      return { failure: '', sent: true, };
    },
    now: function fixedNow(): Date {
      return new Date('2026-12-26T10:00:00Z',);
    },
    probeResources: async function probe(): Promise<LocalResourceProbe> {
      return { atOrAboveThreshold: workstationLast, readings: [], };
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
    readBeamPriceList: async function beamRates() {
      return await fixtureBeamPriceListRead();
    },
    readCloudRunPriceList: async function cloudRunRates() {
      return await fixtureCloudRunPriceListRead();
    },
    readGcloudPriceList: async function cloudRates() {
      return await fixtureGcloudPriceListRead();
    },
    records,
    spotProviderVerdicts: () => Promise.resolve(new Map(),),
    toolchain: async function toolchain(): Promise<LocalToolchainCheck> {
      return unusableToolchain();
    },
  },);
  return {
    aws: providers.aws,
    backend,
    beamContainer: providers['beam-container'],
    gcloud: providers.gcloud,
    podman: providers.podman,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
  };
}

//endregion Fixtures

await describe({
  name: 'Amazon as one more place the virtual provider asks',
  children: [
    it({
      name: 'takes Amazon when its offer is the cheapest, naming what a later run pays for its missing template',
      fn: async () => {
        await using world = await buildWorld({
          awsOffers: async function offers(): Promise<AwsChainOffers> {
            return { offers: [amazonOfferAt(0.001,),], };
          },
        },);
        const made = await world.backend.create({
          name: 'dev-01',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('aws',);
        expect(world.aws.creates.length,).toBe(1,);
        expect(world.aws.creates[0]?.awsMarket,).toBe('spot',);
        expect(world.aws.creates[0]?.location,).toBe('us-east-1',);
        expect(world.aws.creates[0]?.serverType,).toBe('m7i.xlarge',);
        const notes = (made.notes ?? []).join(' ',);
        expect(notes,).toContain('AWS m7i.xlarge spot in us-east-1',);
        expect(notes,).toContain('keeps no template between runs',);
        expect(notes,).toContain('0.0010 USD per hour',);
      },
    },),
    it({
      name: 'takes Amazon for a job a container could run when it costs least, and says its commands are not root',
      fn: async () => {
        await using world = await buildWorld({
          awsOffers: async function offers(): Promise<AwsChainOffers> {
            return { offers: [amazonOfferAt(0.001,),], };
          },
        },);
        const made = await world.backend.create({ name: 'dev-04', },);
        expect(made.provider,).toBe('aws',);
        expect((made.notes ?? []).join(' ',),).toContain('put sudo before one that needs root',);
      },
    },),
    it({
      name: 'asks no other place, this workstation included, once a signal interrupted the create at Amazon',
      fn: async () => {
        await using world = await buildWorld({
          awsOffers: async function offers(): Promise<AwsChainOffers> {
            return { offers: [amazonOfferAt(0.001,),], };
          },
          workstationLast: true,
        },);
        world.aws.createError = new AwsCreateFailureError({
          kind: 'interrupted',
          message: 'the create was interrupted',
        },);
        let caught: unknown;
        try {
          await world.backend.create({ name: 'dev-05', },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('was interrupted on',);
        expect(world.aws.creates.length,).toBe(1,);
        expect(world.gcloud.creates.length,).toBe(0,);
        expect(world.beamContainer.creates.length,).toBe(0,);
        expect(world.podman.creates.length,).toBe(0,);
      },
    },),
    it({
      name: 'takes Amazon when Google Cloud is full and Amazon costs more',
      fn: async () => {
        await using world = await buildWorld({
          awsOffers: async function offers(): Promise<AwsChainOffers> {
            return { offers: [amazonOfferAt(0.002,),], };
          },
          gcloudError: new GcloudCreateFailureError({
            kind: 'capacity',
            message: 'stand-in Google Cloud has no room',
          },),
          // Both prices stand under the one of the Beam fixture, so Beam is asked after them.
          gcloudPrice: 0.001,
        },);
        const made = await world.backend.create({
          name: 'dev-02',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('aws',);
        expect(world.gcloud.creates.length,).toBe(1,);
        expect(world.aws.creates.length,).toBe(1,);
      },
    },),
    it({
      name: 'passes Amazon over without a sign-in, taking Google Cloud and answering with no error',
      fn: async () => {
        await using world = await buildWorld({
          awsOffers: async function offers(): Promise<AwsChainOffers> {
            throw new AwsSignInError('nobody is signed in to AWS: type `aws sso login --profile mvm`',);
          },
          gcloudPrice: 0.001,
        },);
        const made = await world.backend.create({
          name: 'dev-03',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.aws.creates.length,).toBe(0,);
        expect(world.gcloud.creates.length,).toBe(1,);
      },
    },),
    it({
      name: 'never asks Amazon when the caller names another backend',
      fn: async () => {
        await using sandbox: Sandbox = await createSandbox({},);
        /**
         State of the Beam stand-in world.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         File the stand-in Amazon command writes when anything runs it.
         */
        const marker = join(
          sandbox.state,
          'amazon-was-asked',
        );
        /**
         Stand-in Amazon command that records its own call.
         */
        const script = join(
          sandbox.state,
          'record-aws.mjs',
        );
        await writeFile(
          script,
          `import { writeFileSync } from 'node:fs';\nwriteFileSync(${JSON.stringify(marker,)}, 'called');\nprocess.exit(1);\n`,
        );
        const ran = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: {
            ...beamEnv({ state, },),
            MVM_AWS_COMMAND: JSON.stringify([
              process.execPath,
              script,
            ],),
          },
          sandbox,
        },);
        expect(ran.exitCode,).toBe(0,);
        expect(ran.stderr,).toContain('no VMs found',);
        const asked = await (async function markerThere() {
          try {
            return await readFile(marker, 'utf8',);
          }
          catch (error: unknown) {
            if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
              return '';
            throw error;
          }
        })();
        expect(asked,).toBe('',);
      },
    },),
  ],
},);
