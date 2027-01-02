/**
 Controls for the host places of `auto`: a job only a host offers goes there
 first, overflow asks hosts only after every cloud refused, a host with no room
 is passed over with a line, an absent hosts file fails no create, and the
 provider record routes every follow-up call to the host place.

 No host is reached: the providers and the host places are stand-ins of this
 test.

 @module
 */

import {
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BeamCreateFailureError,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  defaultHostPlaces,
  GcloudCreateFailureError,
  hostJobReason,
  HOST_SSH_COMMAND_ENV,
  HOSTS_FILE_ENV,
  type Backend,
  type CreatedMachine,
  type HostNote,
  type HostPlace,
  type HostPlaces,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type ProviderName,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import { fixtureBeamPriceListRead, fixtureCloudRunPriceListRead, fixtureGcloudPriceListRead, } from '../price-lists/fixture.price-lists.ts';
import { LAST_RESORT_MS, PLUGIN_END_MS, } from '../../fixture.test-limits.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 One stand-in place: records creates and holds machines.
 */
type Place = {
  readonly backend: Backend;
  readonly created: Parameters<Backend['create']>[0][];
  readonly destroys: Parameters<Backend['destroy']>[0][];
  readonly execs: Parameters<Backend['exec']>[0][];
  readonly machines: Map<string, VmInfo>;
  readonly screenshots: Parameters<NonNullable<Backend['screenshot']>>[0][];
  failCreate?: Error;
};

/**
 Builds one stand-in place whose create fails with `failCreate` when set.
 */
function placeOf(kind: ProviderName | 'hyper-v' | 'utm',): Place {
  /**
   Machines this stand-in holds.
   */
  const machines = new Map<string, VmInfo>();
  /**
   Create calls recorded.
   */
  const created: Parameters<Backend['create']>[0][] = [];
  /**
   Exec calls recorded.
   */
  const execs: Parameters<Backend['exec']>[0][] = [];
  /**
   Destroy calls recorded.
   */
  const destroys: Parameters<Backend['destroy']>[0][] = [];
  /**
   Screenshot calls recorded.
   */
  const screenshots: Parameters<NonNullable<Backend['screenshot']>>[0][] = [];
  /**
   The stand-in when a test sets a create failure.
   */
  const place: Place = {
    backend: {
      clone: async function clone(): Promise<void> {},
      create: async function create(args,): Promise<CreatedMachine> {
        created.push(args,);
        if (place.failCreate !== undefined)
          throw place.failCreate;
        machines.set(args.name, { name: args.name, provider: kind, region: 'stand-in', state: 'running', },);
        return {
          provider: kind,
          providerName: `${kind}-${args.name}`,
          sizeLine: `${kind} size`,
        };
      },
      destroy: async function destroy(args,): Promise<void> {
        destroys.push(args,);
        machines.delete(args.word,);
      },
      destroyAll: async function destroyAll(): Promise<void> {
        machines.clear();
      },
      exec: async function exec(args,) {
        execs.push(args,);
        return { exitCode: 0, stderr: '', stdout: `ran on ${kind}`, };
      },
      leftovers: async function leftovers() {
        return [];
      },
      list: async function list() {
        return [...machines.values(),];
      },
      pullFile: async function pullFile() {
        return Buffer.from('stand-in',);
      },
      pushFile: async function pushFile(args,) {
        return args.guestPath;
      },
      run: async function run() {
        throw new Error('a stand-in runs nothing',);
      },
      screenshot: async function screenshot(args,) {
        screenshots.push(args,);
        return args.file;
      },
      shell: async function shell(): Promise<void> {},
      sizes: async function sizes() {
        return { lines: [], };
      },
      update: async function update(): Promise<void> {},
    },
    created,
    destroys,
    execs,
    machines,
    screenshots,
  };
  return place;
}

/**
 One chain of stand-in places, host backends included.
 */
function chainOf(): Record<ProviderName | 'hyper-v' | 'utm', Place> {
  return {
    aws: placeOf('aws',),
    beam: placeOf('beam',),
    'beam-container': placeOf('beam-container',),
    gcloud: placeOf('gcloud',),
    'gcloud-run': placeOf('gcloud-run',),
    'hyper-v': placeOf('hyper-v',),
    libvirt: placeOf('libvirt',),
    podman: placeOf('podman',),
    utm: placeOf('utm',),
  };
}

/**
 Stand-in host places seam: places listed, memory answer, and create calls.
 */
function hostSeamOf({
  create,
  places,
  memoryBytes,
  notesNamed,
}: {
  readonly places: readonly HostPlace[];
  readonly memoryBytes: number;
  readonly create: (place: HostPlace, args: Parameters<Backend['create']>[0],) => Promise<CreatedMachine>;
  readonly notesNamed?: (place: HostPlace, name: string,) => Promise<readonly HostNote[]>;
},): {
  readonly seam: HostPlaces;
  readonly creates: { readonly alias: string; readonly backend: string }[];
  readonly memoryAsked: string[];
  readonly namesAsked: string[];
} {
  /**
   Host create calls made.
   */
  const creates: { readonly alias: string; readonly backend: string }[] = [];
  /**
   Hosts whose memory was read.
   */
  const memoryAsked: string[] = [];
  /**
   Hosts asked whether a name is taken.
   */
  const namesAsked: string[] = [];
  return {
    creates,
    memoryAsked,
    namesAsked,
    seam: {
      places: async function placesAnswer() {
        return places;
      },
      availableMemory: async function availableMemory(place,) {
        memoryAsked.push(place.alias,);
        return memoryBytes;
      },
      notesNamed: async function notesNamedOnHost(place, name,) {
        namesAsked.push(place.alias,);
        if (notesNamed === undefined)
          return [];
        return await notesNamed(place, name,);
      },
      create: async function createOnHost(place, args,) {
        creates.push({ alias: place.alias, backend: place.backend, },);
        return await create(place, args,);
      },
    },
  };
}

/**
 Builds a backend over the stand-ins, a disposable record folder and unusable
 local toolchain.
 */
async function backendOf({
  chain,
  dir,
  hostPlaces,
  toolchain: givenToolchain,
}: {
  readonly chain: Record<ProviderName | 'hyper-v' | 'utm', Place>;
  readonly dir: string;
  readonly hostPlaces: HostPlaces;
  readonly toolchain?: LocalToolchainCheck;
},): Promise<{ readonly backend: Backend; readonly records: ReturnType<typeof createProviderRecordStore>; }> {
  /**
   Record store in the disposable folder.
   */
  const records = createProviderRecordStore({ dir, },);
  /**
   Local toolchain answer that sends every job away from this workstation,
   unless a case hands in a usable one.
   */
  const toolchain: LocalToolchainCheck = givenToolchain ?? {
    kvm: false,
    platform: 'linux',
    qemuImg: false,
    reason: 'stand-in toolchain unavailable',
    usable: false,
    virsh: false,
  };
  /**
   Local reading far below every threshold.
   */
  const probe: LocalResourceProbe = { atOrAboveThreshold: false, readings: [], };
  /**
   The virtual backend.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchain() {
      return { platform: 'linux', podman: false, reason: 'stand-in podman unavailable', usable: false, };
    },
    hostPlaces,
    isLocalCustomTemplate: async function notCustom() {
      return false;
    },
    listAwsOffers: async function noAmazon() {
      return { failure: '', offers: [], };
    },
    listCloudRunOffers: async function noRunOffers() {
      return [];
    },
    listGcloudOffers: async function noGcloudOffers() {
      return [];
    },
    logReadings: function log() {},
    newAttemptId: function attempt() {
      return 'attempt-1';
    },
    notifyOwner: async function noNotice() {
      return { failure: '', sent: true, };
    },
    probeResources: async function probeAnswer() {
      return probe;
    },
    providers: {
      aws: chain.aws.backend,
      beam: chain.beam.backend,
      'beam-container': chain['beam-container'].backend,
      gcloud: chain.gcloud.backend,
      'gcloud-run': chain['gcloud-run'].backend,
      'hyper-v': chain['hyper-v'].backend,
      libvirt: chain.libvirt.backend,
      podman: chain.podman.backend,
      utm: chain.utm.backend,
    },
    readBeamPriceList: async function beamPrices() {
      return await fixtureBeamPriceListRead();
    },
    readCloudRunPriceList: async function cloudRunPrices() {
      return await fixtureCloudRunPriceListRead();
    },
    readGcloudPriceList: async function gcloudPrices() {
      return await fixtureGcloudPriceListRead();
    },
    records,
    spotProviderVerdicts: () => Promise.resolve(new Map(),),
    toolchain: async function toolchainAnswer() {
      return toolchain;
    },
  },);
  return { backend, records, };
}

/**
 One way a Windows screen host can be passed over before this workstation takes
 the job.
 */
type FallbackCase = {
  readonly label: string;
  readonly expected: string;
  readonly boundMs?: number;
  readonly memoryBytes?: number;
  readonly notesNamed?: (place: HostPlace, name: string,) => Promise<readonly HostNote[]>;
};

/**
 Makes a cleanup disposable for the temporary folder of one case.

 @param dir - folder to remove when the case ends

 @returns a disposable that removes it
 */
function cleanupOf(dir: string,): { [Symbol.asyncDispose]: () => Promise<void> } {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      // A question mvm gave up writes its last record after the create has answered, so the folder may fill once more.
      await rm(
        dir,
        {
          force: true,
          maxRetries: 10,
          recursive: true,
          retryDelay: 50,
        },
      );
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'sends a macOS job to the Mac host before any cloud is asked, names the place and the reason, and routes a follow-up through the record',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = hostSeamOf({
          create: async function createOnMac(place,) {
            return {
              osFamily: 'linux',
              provider: place.backend,
              providerName: 'mvm-mac-1',
              sizeLine: 'utm size',
            };
          },
          memoryBytes: 16 * 1_073_741_824,
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        const made = await backend.create({
          image: 'macos',
          memoryGiB: 2,
          name: 'mac-1',
          vcpus: 2,
        },);
        expect(made.provider,).toBe('utm',);
        expect(made.notes?.join(' '),).toContain('host mac-host (utm)',);
        expect(made.notes?.join(' '),).toContain('the job needs macOS, which only this host offers',);
        expect(hosts.creates,).toEqual([{ alias: 'mac-host', backend: 'utm', },],);
        expect(chain.utm.created,).toHaveLength(0,);
        expect(chain.gcloud.created,).toHaveLength(0,);
        const record = await records.read('mac-1',);
        const absent = (typeof record) === 'symbol';
        expect(absent ? undefined : {
          host: record.host,
          provider: record.provider,
          state: record.state,
        },).toEqual({
          host: 'mac-host',
          provider: 'utm',
          state: 'ready',
        },);
        await backend.exec({
          name: 'mac-1',
          words: ['true',],
        },);
        expect(chain.utm.execs,).toHaveLength(1,);
        expect(chain.utm.execs[0]?.host,).toBe('mac-host',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'passes a host over with a line saying it has no memory for the size, and asks the next host',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = {
          creates: [] as { readonly alias: string }[][],
          seam: {
            places: async function placesAnswer() {
              return [
                { alias: 'mac-one', backend: 'utm', },
                { alias: 'mac-host', backend: 'utm', },
              ] as const;
            },
            availableMemory: async function availableMemory(place,) {
              return (place.alias === 'mac-one') ? (2 * 1_073_741_824) : (16 * 1_073_741_824);
            },
            notesNamed: async function notesNamed() {
              return [];
            },
            create: async function createOnHost(place,) {
              return {
                provider: place.backend,
                providerName: 'mvm-linux-1',
                sizeLine: 'utm size',
              };
            },
          } satisfies HostPlaces,
        };
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        const made = await backend.create({
          image: 'macos',
          memoryGiB: 2,
          name: 'mac-2',
          vcpus: 2,
        },);
        expect(made.provider,).toBe('utm',);
        expect(made.notes?.join(' '),).toContain('host mac-one was passed over for mac-2',);
        expect(made.notes?.join(' '),).toContain('more than half of it',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'asks no host for a job this workstation makes, and names no special reason for an ordinary image',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        /**
         Whether the host seam was asked anything.
         */
        const asked = { places: 0, };
        const hosts = hostSeamOf({
          create: async function never() {
            throw new Error('no host should be asked',);
          },
          memoryBytes: 16 * 1_073_741_824,
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const seam: HostPlaces = {
          ...hosts.seam,
          places: async function placesAnswer() {
            asked.places += 1;
            return [];
          },
        };
        /**
         Records in the disposable folder.
         */
        const records = createProviderRecordStore({ dir, },);
        const backend = createAsksEachPlaceInTurnBackend({
          containerToolchain: async function noContainer() {
            return { platform: 'linux', podman: false, reason: 'no podman', usable: false, };
          },
          hostPlaces: seam,
          isLocalCustomTemplate: async function no() {
            return false;
          },
          listAwsOffers: async function noAmazon() {
            return { failure: '', offers: [], };
          },
          listCloudRunOffers: async function noRun() {
            return [];
          },
          listGcloudOffers: async function noGcloud() {
            return [];
          },
          logReadings: function log() {},
          newAttemptId: function attempt() {
            return 'attempt-1';
          },
          notifyOwner: async function notice() {
            return { failure: '', sent: true, };
          },
          probeResources: async function probe() {
            return { atOrAboveThreshold: false, readings: [], };
          },
          providers: {
            aws: chain.aws.backend,
            beam: chain.beam.backend,
            'beam-container': chain['beam-container'].backend,
            gcloud: chain.gcloud.backend,
            'gcloud-run': chain['gcloud-run'].backend,
            'hyper-v': chain['hyper-v'].backend,
            libvirt: chain.libvirt.backend,
            podman: chain.podman.backend,
            utm: chain.utm.backend,
          },
          readBeamPriceList: async function beamPrices() {
            return await fixtureBeamPriceListRead();
          },
          readCloudRunPriceList: async function runPrices() {
            return await fixtureCloudRunPriceListRead();
          },
          readGcloudPriceList: async function gcloudPrices() {
            return await fixtureGcloudPriceListRead();
          },
          records,
          spotProviderVerdicts: () => Promise.resolve(new Map(),),
          toolchain: async function usable() {
            return { kvm: true, platform: 'linux', qemuImg: true, reason: '', usable: true, virsh: true, };
          },
        },);
        const made = await backend.create({
          name: 'plain-1',
          needs: ['own-kernel',],
          vcpus: 2,
        },);
        expect(made.provider,).toBe('libvirt',);
        expect(asked.places,).toBe(0,);
        expect(hostJobReason({ image: 'ubuntu', }),).toBe('',);
        expect(hostJobReason({ image: 'macos', }),).toBe('macOS',);
        expect(hostJobReason({ image: 'ubuntu-arm64', }),).toBe('Arm',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'asks hosts only after every cloud refused for capacity, and says the overflow in the answer',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const gcloudOffer = {
          memoryGiB: 8,
          model: 'SPOT' as const,
          priceReadOn: '2026-12-25',
          priceStatus: 'current' as const,
          priceUsdPerHour: 0.01,
          region: 'stand-in-region',
          vcpus: 4,
          zone: 'stand-in-zone',
          custom: false,
          machineType: 'n4-standard-4',
        };
        const hosts = hostSeamOf({
          create: async function createOnHost(place,) {
            return {
              provider: place.backend,
              providerName: 'mvm-over-1',
              sizeLine: 'host size',
            };
          },
          memoryBytes: 64 * 1_073_741_824,
          places: [{ alias: 'win-host', backend: 'hyper-v', },],
        },);
        const records = createProviderRecordStore({ dir, },);
        const backend = createAsksEachPlaceInTurnBackend({
          containerToolchain: async function noContainer() {
            return { platform: 'linux', podman: false, reason: 'no podman', usable: false, };
          },
          hostPlaces: hosts.seam,
          isLocalCustomTemplate: async function no() {
            return false;
          },
          listAwsOffers: async function noAmazon() {
            return { failure: '', offers: [], };
          },
          listCloudRunOffers: async function noRun() {
            return [];
          },
          listGcloudOffers: async function offers() {
            return [gcloudOffer,];
          },
          logReadings: function log() {},
          newAttemptId: function attempt() {
            return 'attempt-1';
          },
          notifyOwner: async function notice() {
            return { failure: '', sent: true, };
          },
          probeResources: async function probe() {
            return { atOrAboveThreshold: false, readings: [], };
          },
          providers: {
            aws: chain.aws.backend,
            beam: chain.beam.backend,
            'beam-container': chain['beam-container'].backend,
            gcloud: chain.gcloud.backend,
            'gcloud-run': chain['gcloud-run'].backend,
            'hyper-v': chain['hyper-v'].backend,
            libvirt: chain.libvirt.backend,
            podman: chain.podman.backend,
            utm: chain.utm.backend,
          },
          readBeamPriceList: async function beamPrices() {
            return await fixtureBeamPriceListRead();
          },
          readCloudRunPriceList: async function runPrices() {
            return await fixtureCloudRunPriceListRead();
          },
          readGcloudPriceList: async function gcloudPrices() {
            return await fixtureGcloudPriceListRead();
          },
          records,
          spotProviderVerdicts: () => Promise.resolve(new Map(),),
          toolchain: async function unusable() {
            return { kvm: false, platform: 'linux', qemuImg: false, reason: 'no kvm', usable: false, virsh: false, };
          },
        },);
        chain.gcloud.failCreate = new GcloudCreateFailureError({ kind: 'capacity', message: 'no room in this region', },);
        chain.beam.failCreate = new BeamCreateFailureError({ kind: 'capacity', message: 'no room at Beam', },);
        const made = await backend.create({
          name: 'over-1',
          needs: ['own-kernel',],
          vcpus: 2,
        },);
        expect(made.provider,).toBe('hyper-v',);
        expect(made.notes?.join(' '),).toContain('every cloud and this workstation were full',);
        expect(chain.gcloud.created,).toHaveLength(1,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'reads no host place from a missing hosts file, without failing',
      fn: async () => {
        /**
         Disposable folder for the absent hosts file.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        /**
         Prior hosts file setting, present or not.
         */
        const prior = {
          present: process.env[HOSTS_FILE_ENV] !== undefined,
          value: process.env[HOSTS_FILE_ENV] ?? '',
        };
        using _restore = {
          [Symbol.dispose](): void {
            if (prior.present)
              process.env[HOSTS_FILE_ENV] = prior.value;
            else
              Reflect.deleteProperty(process.env, HOSTS_FILE_ENV,);
          },
        };
        process.env[HOSTS_FILE_ENV] = join(dir, 'absent.jsonc',);
        const started = performance.now();
        const places = await defaultHostPlaces.places();
        expect(places,).toEqual([],);
        expect(performance.now() - started,).toBeLessThan(1_000,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'a host that refuses a special job fails the create naming the refusal, with no cloud asked',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = hostSeamOf({
          create: async function refuse() {
            throw new Error('the macOS base is not on the Mac',);
          },
          memoryBytes: 16 * 1_073_741_824,
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        /**
         Failure the create threw, or the sentinel when it did not throw.
         */
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              image: 'macos',
              memoryGiB: 2,
              name: 'mac-3',
              needs: ['own-kernel',],
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        expect(String(refused,),).toContain('the macOS base is not on the Mac',);
        expect(chain.gcloud.created,).toHaveLength(0,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'bounds only the question, so a host create longer than the bound makes the machine there once and records it',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = hostSeamOf({
          create: async function slowCreate(place,) {
            await delay(80,);
            return {
              provider: place.backend,
              providerName: 'mvm-slow-1',
              sizeLine: 'utm size',
            };
          },
          memoryBytes: 16 * 1_073_741_824,
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: {
            ...hosts.seam,
            questionBoundMs: 20,
          },
        },);
        const made = await backend.create({
          image: 'macos',
          memoryGiB: 2,
          name: 'slow-1',
          needs: ['own-kernel',],
          vcpus: 2,
        },);
        expect(made.provider,).toBe('utm',);
        expect(hosts.creates,).toHaveLength(1,);
        expect(chain.gcloud.created,).toHaveLength(0,);
        const record = await records.read('slow-1',);
        const absent = (typeof record) === 'symbol';
        expect(absent ? undefined : {
          host: record.host,
          provider: record.provider,
          state: record.state,
        },).toEqual({
          host: 'mac-host',
          provider: 'utm',
          state: 'ready',
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'destroying a cloud-recorded machine never asks a host whose listing never answers',
      fn: async () => {
        /**
         Disposable folder for records.
         */
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        /**
         How often the never-answering host was asked.
         */
        const asked = { host: 0, };
        chain['hyper-v'] = {
          ...chain['hyper-v'],
          backend: {
            ...chain['hyper-v'].backend,
            list: async function neverAnswersList(): Promise<readonly VmInfo[]> {
              asked.host += 1;
              await Promise.race([],);
              return [];
            },
            destroyAll: async function neverAnswersDestroy(): Promise<void> {
              asked.host += 1;
              await Promise.race([],);
            },
          },
        };
        const hosts = hostSeamOf({
          create: async function never() {
            throw new Error('no host should be created on',);
          },
          memoryBytes: 16 * 1_073_741_824,
          places: [{ alias: 'win-host', backend: 'hyper-v', },],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        chain.gcloud.machines.set('cloud-1', { name: 'cloud-1', provider: 'gcloud', region: 'stand-in', state: 'running', },);
        await records.writeCreating({
          attempt: 'attempt-cloud',
          createdAt: new Date().toISOString(),
          name: 'cloud-1',
          pid: process.pid,
          processStart: '',
          provider: 'gcloud',
          state: 'ready',
          version: 1,
        },);
        await backend.destroy({ word: 'cloud-1', },);
        expect(asked.host,).toBe(0,);
        expect(chain.gcloud.machines.has('cloud-1',),).toBe(false,);
        const record = await records.read('cloud-1',);
        expect(typeof record,).toBe('symbol',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'keeps a machine already on a host when auto asks for that name, passing the host over',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        chain.utm.machines.set('taken-1', { name: 'taken-1', provider: 'utm', region: 'mac-host', state: 'running', },);
        const hosts = hostSeamOf({
          create: async function never() {
            throw new Error('a host holding the name must not be asked to create',);
          },
          memoryBytes: 16 * 1_073_741_824,
          notesNamed: async function named() {
            return [{
              attempt: 'old-attempt',
              backend: 'utm',
              computer: 'other-computer',
              createdAt: '2026-12-25T19:00:00.000Z',
              folder: '/Volumes/MacData/mvm/taken-1-old',
              machineId: 'old-machine',
              name: 'taken-1',
              pid: 4_242,
              processStart: 'old-start',
              state: 'ready',
            },];
          },
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              image: 'macos',
              memoryGiB: 2,
              name: 'taken-1',
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        expect(String(refused,),).toContain('already lists mvm-taken-1',);
        expect(hosts.creates,).toHaveLength(0,);
        expect(chain.utm.created,).toHaveLength(0,);
        expect(chain.utm.machines.has('taken-1',),).toBe(true,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'leaves a machine another attempt made and keeps the record when a host create fails',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const notes: HostNote[] = [];
        const hosts = hostSeamOf({
          create: async function failsAfterMaking(place, args,) {
            chain.utm.machines.set(args.name, { name: args.name, provider: 'utm', region: place.alias, state: 'running', },);
            notes.push({
              attempt: 'other-attempt',
              backend: 'utm',
              computer: 'other-computer',
              createdAt: '2026-12-25T19:00:00.000Z',
              folder: '/Volumes/MacData/mvm/other-1-other',
              machineId: 'other-machine',
              name: args.name,
              pid: 9_999_999,
              processStart: 'other-start',
              state: 'ready',
            },);
            throw new Error('the maker refused after another session made that name',);
          },
          memoryBytes: 16 * 1_073_741_824,
          notesNamed: async function named() {
            return [...notes,];
          },
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              image: 'macos',
              memoryGiB: 2,
              name: 'other-1',
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        expect(String(refused,),).toContain('left untouched',);
        expect(chain.utm.machines.has('other-1',),).toBe(true,);
        const record = await records.read('other-1',);
        const absent = (typeof record) === 'symbol';
        expect(absent ? undefined : { host: record.host, provider: record.provider, state: record.state, },).toEqual({
          host: 'mac-host',
          provider: 'utm',
          state: 'creating',
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'ends a failed host create its own note proves and removes the record',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const identity = await createProviderRecordStore({ dir, },)
          .identity();
        const notes: HostNote[] = [];
        const hosts = hostSeamOf({
          create: async function failsAfterMaking(place, args,) {
            chain.utm.machines.set(args.name, { name: args.name, provider: 'utm', region: place.alias, state: 'running', },);
            notes.push({
              attempt: 'own-attempt',
              backend: 'utm',
              computer: identity.computer ?? 'test-computer',
              createdAt: '2026-12-25T19:00:00.000Z',
              folder: '/Volumes/MacData/mvm/own-1-own',
              name: args.name,
              pid: identity.pid,
              processStart: identity.processStart,
              state: 'making',
            },);
            throw new Error('the maker failed after it started',);
          },
          memoryBytes: 16 * 1_073_741_824,
          notesNamed: async function named() {
            return [...notes,];
          },
          places: [{ alias: 'mac-host', backend: 'utm', },],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              image: 'macos',
              memoryGiB: 2,
              name: 'own-1',
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        expect(String(refused,),).toContain('host mac-host refused own-1',);
        expect(String(refused,),).not.toContain('the record stays',);
        expect(chain.utm.machines.has('own-1',),).toBe(false,);
        const record = await records.read('own-1',);
        expect(typeof record,).toBe('symbol',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'passes a host over when its question fails and when it does not answer, and asks the next host',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = {
          creates: [] as { readonly alias: string }[][],
          seam: {
            places: async function placesAnswer() {
              return [
                { alias: 'mac-off', backend: 'utm', },
                { alias: 'mac-slow', backend: 'utm', },
                { alias: 'mac-host', backend: 'utm', },
              ] as const;
            },
            availableMemory: async function availableMemory() {
              return 16 * 1_073_741_824;
            },
            notesNamed: async function named(place,) {
              if (place.alias === 'mac-off')
                throw new Error('ssh: connect to host mac-off port 22: No route to host');
              if (place.alias === 'mac-slow')
                return await Promise.race([],);
              return [];
            },
            create: async function createOnHost(place,) {
              return {
                provider: place.backend,
                providerName: 'mvm-q-1',
                sizeLine: 'utm size',
              };
            },
          } satisfies HostPlaces,
        };
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: {
            ...hosts.seam,
            questionBoundMs: 20,
          },
        },);
        const made = await backend.create({
          image: 'macos',
          memoryGiB: 2,
          name: 'q-1',
          vcpus: 2,
        },);
        expect(made.provider,).toBe('utm',);
        expect(made.notes?.join(' '),).toContain('host mac-off was passed over for q-1',);
        expect(made.notes?.join(' '),).toContain('No route to host',);
        expect(made.notes?.join(' '),).toContain('host mac-slow did not answer within 20 ms',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'ends the ssh child when a host question runs out of its bound',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const pidFile = join(dir, 'ssh-child.pid',);
        await writeFile(
          join(dir, 'hosts.jsonc',),
          JSON.stringify({ hosts: { 'slow-host': { backends: ['utm',], }, }, },),
        );
        const script = `setTimeout(()=>{},60000)`;
        const prior = new Map<string, string>();
        for (const [key, value,] of Object.entries({
          [HOST_SSH_COMMAND_ENV]: JSON.stringify([
            'sh',
            '-c',
            'printf "%s" "$$" > "$1"; shift; exec "$0" "$@"',
            process.execPath,
            pidFile,
            '-e',
            script,
            '--',
          ],),
          [HOSTS_FILE_ENV]: join(dir, 'hosts.jsonc',),
          XDG_RUNTIME_DIR: runtimeFolderOfThisTestFile(),
        },)) {
          prior.set(key, process.env[key] ?? '',);
          process.env[key] = value;
        }
        const child = { pid: 0, };
        await using _restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (child.pid > 0) {
              try {
                process.kill(child.pid, 'SIGKILL',);
              }
              catch (error: unknown) {
                if (!(Error.isError(error,) && ('code' in error) && (error.code === 'ESRCH')))
                  throw error;
              }
            }
            for (const [key, value,] of prior) {
              if (value === '')
                Reflect.deleteProperty(process.env, key,);
              else
                process.env[key] = value;
            }
          },
        };
        const chain = chainOf();
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: {
            ...defaultHostPlaces,
            questionBoundMs: 500,
          },
        },);
        const started = performance.now();
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              image: 'macos',
              memoryGiB: 2,
              name: 'abort-1',
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        const elapsed = performance.now() - started;
        expect(String(refused,),).toContain('host slow-host did not answer within 500 ms',);
        expect(elapsed,).toBeLessThan(LAST_RESORT_MS,);
        child.pid = Number((await readFile(pidFile, 'utf8',)).trim(),);
        expect(child.pid > 0,).toBe(true,);
        const state = { alive: true, };
        const deadline = Date.now() + PLUGIN_END_MS;
        while (Date.now() < deadline) {
          try {
            process.kill(child.pid, 0,);
            state.alive = true;
          }
          catch (error: unknown) {
            if (Error.isError(error,) && ('code' in error) && (error.code === 'ESRCH')) {
              state.alive = false;
              break;
            }
            throw error;
          }
          // oxlint-disable-next-line no-await-in-loop -- one look at the child per step
          await delay(25,);
        }
        expect(state.alive,).toBe(false,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'asks no host for overflow when a cloud refused for another reason than room',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const gcloudOffer = {
          memoryGiB: 8,
          model: 'SPOT' as const,
          priceReadOn: '2026-12-25',
          priceStatus: 'current' as const,
          priceUsdPerHour: 0.01,
          region: 'stand-in-region',
          vcpus: 4,
          zone: 'stand-in-zone',
          custom: false,
          machineType: 'n4-standard-4',
        };
        const hosts = hostSeamOf({
          create: async function createOnHost(place,) {
            return {
              provider: place.backend,
              providerName: 'mvm-not-full-1',
              sizeLine: 'host size',
            };
          },
          memoryBytes: 64 * 1_073_741_824,
          places: [{ alias: 'win-host', backend: 'hyper-v', },],
        },);
        const records = createProviderRecordStore({ dir, },);
        const backend = createAsksEachPlaceInTurnBackend({
          containerToolchain: async function noContainer() {
            return { platform: 'linux', podman: false, reason: 'no podman', usable: false, };
          },
          hostPlaces: hosts.seam,
          isLocalCustomTemplate: async function no() {
            return false;
          },
          listAwsOffers: async function noAmazon() {
            return { failure: '', offers: [], };
          },
          listCloudRunOffers: async function noRun() {
            return [];
          },
          listGcloudOffers: async function offers() {
            return [gcloudOffer,];
          },
          logReadings: function log() {},
          newAttemptId: function attempt() {
            return 'attempt-1';
          },
          notifyOwner: async function notice() {
            return { failure: '', sent: true, };
          },
          probeResources: async function probe() {
            return { atOrAboveThreshold: false, readings: [], };
          },
          providers: {
            aws: chain.aws.backend,
            beam: chain.beam.backend,
            'beam-container': chain['beam-container'].backend,
            gcloud: chain.gcloud.backend,
            'gcloud-run': chain['gcloud-run'].backend,
            'hyper-v': chain['hyper-v'].backend,
            libvirt: chain.libvirt.backend,
            podman: chain.podman.backend,
            utm: chain.utm.backend,
          },
          readBeamPriceList: async function beamPrices() {
            return await fixtureBeamPriceListRead();
          },
          readCloudRunPriceList: async function runPrices() {
            return await fixtureCloudRunPriceListRead();
          },
          readGcloudPriceList: async function gcloudPrices() {
            return await fixtureGcloudPriceListRead();
          },
          records,
          spotProviderVerdicts: () => Promise.resolve(new Map(),),
          toolchain: async function unusable() {
            return { kvm: false, platform: 'linux', qemuImg: false, reason: 'no kvm', usable: false, virsh: false, };
          },
        },);
        chain.gcloud.failCreate = new GcloudCreateFailureError({ kind: 'outage', message: 'Google Cloud is down', },);
        chain.beam.failCreate = new BeamCreateFailureError({ kind: 'outage', message: 'Beam is down', },);
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              name: 'not-full-1',
              needs: ['own-kernel',],
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        expect(String(refused,),).toContain('creating not-full-1 failed',);
        expect(hosts.namesAsked,).toHaveLength(0,);
        expect(hosts.creates,).toHaveLength(0,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'asks a host in an auto listing only when a record here names it',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const asked = { hyperV: 0, utm: 0, };
        chain['hyper-v'] = {
          ...chain['hyper-v'],
          backend: {
            ...chain['hyper-v'].backend,
            list: async function listHyperV(): Promise<readonly VmInfo[]> {
              asked.hyperV += 1;
              return [];
            },
          },
        };
        chain.utm = {
          ...chain.utm,
          backend: {
            ...chain.utm.backend,
            list: async function listUtm(): Promise<readonly VmInfo[]> {
              asked.utm += 1;
              return [];
            },
          },
        };
        const hosts = hostSeamOf({
          create: async function never() {
            throw new Error('no host should be created on',);
          },
          memoryBytes: 16 * 1_073_741_824,
          places: [{ alias: 'win-host', backend: 'hyper-v', },],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        chain.gcloud.machines.set('cloud-list-1', { name: 'cloud-list-1', provider: 'gcloud', region: 'stand-in', state: 'running', },);
        const rows = await backend.list();
        expect(rows.map(function nameOf(row,) {
          return row.name;
        },),).toContain('cloud-list-1',);
        expect(asked,).toEqual({ hyperV: 0, utm: 0, },);
        await records.writeCreating({
          attempt: 'attempt-host-list',
          createdAt: new Date().toISOString(),
          host: 'win-host',
          name: 'cloud-list-1',
          pid: process.pid,
          processStart: '',
          provider: 'hyper-v',
          state: 'ready',
          version: 1,
        },);
        await backend.list();
        expect(asked.hyperV,).toBe(1,);
        expect(asked.utm,).toBe(0,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'sends a Windows image job with --screen on to the Hyper-V host first, names the place and reason, and routes exec, screenshot, list and destroy through the record',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = hostSeamOf({
          create: async function createOnWindows(place, args,) {
            chain['hyper-v'].machines.set(
              args.name,
              {
                name: args.name,
                provider: 'hyper-v',
                region: place.alias,
                state: 'running',
              },
            );
            return {
              osFamily: 'windows',
              provider: place.backend,
              providerName: `mvm-${args.name}`,
              sizeLine: 'hyper-v size',
            };
          },
          memoryBytes: 64 * 1_073_741_824,
          places: [
            { alias: 'win-host', backend: 'hyper-v', },
            { alias: 'mac-host', backend: 'utm', },
          ],
        },);
        const { backend, records, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
        },);
        const made = await backend.create({
          image: 'windows',
          memoryGiB: 2,
          name: 'win-screen-1',
          screen: 'on',
          vcpus: 2,
        },);
        expect(made.provider,).toBe('hyper-v',);
        expect(made.notes?.join(' ',),).toContain('host win-host (hyper-v)',);
        expect(made.notes?.join(' ',),).toContain('the job needs a Windows screen, which only this host offers',);
        expect(hosts.creates,).toEqual([{ alias: 'win-host', backend: 'hyper-v', },],);
        expect(hosts.namesAsked,).toEqual(['win-host',],);
        expect(chain.libvirt.created,).toHaveLength(0,);
        expect(chain.aws.created,).toHaveLength(0,);
        expect(chain.beam.created,).toHaveLength(0,);
        expect(chain.gcloud.created,).toHaveLength(0,);
        const record = await records.read('win-screen-1',);
        const absent = (typeof record) === 'symbol';
        expect(absent ? undefined : {
          host: record.host,
          provider: record.provider,
          state: record.state,
        },).toEqual({
          host: 'win-host',
          provider: 'hyper-v',
          state: 'ready',
        },);
        await backend.exec({
          name: 'win-screen-1',
          words: ['ver',],
        },);
        expect(chain['hyper-v'].execs,).toHaveLength(1,);
        expect(chain['hyper-v'].execs[0]?.host,).toBe('win-host',);
        const pictureFile = join(dir, 'screen.png',);
        const picture = await backend.screenshot?.({ file: pictureFile, name: 'win-screen-1', },);
        expect(picture,).toBe(pictureFile,);
        expect(chain['hyper-v'].screenshots,).toHaveLength(1,);
        expect(chain['hyper-v'].screenshots[0]?.host,).toBe('win-host',);
        const rows = await backend.list();
        expect(rows.map(function nameOf(row,) {
          return row.name;
        },),).toContain('win-screen-1',);
        await backend.destroy({ word: 'win-screen-1', },);
        expect(chain['hyper-v'].destroys,).toHaveLength(1,);
        expect(chain['hyper-v'].destroys[0]?.host,).toBe('win-host',);
        expect(chain['hyper-v'].machines.has('win-screen-1',),).toBe(false,);
        expect(typeof (await records.read('win-screen-1',)),).toBe('symbol',);
      },
      timeout: 60_000,
    },),
    ...([
      {
        label: 'a host that does not answer',
        notesNamed: async function off() {
          throw new Error('ssh: connect to host win-off port 22: No route to host',);
        },
        expected: 'No route to host',
      },
      {
        label: 'a host that runs out its question bound',
        notesNamed: async function slow() {
          return await Promise.race([],);
        },
        expected: 'did not answer within 20 ms',
        boundMs: 20,
      },
      {
        label: 'a host without memory for the size',
        memoryBytes: 2 * 1_073_741_824,
        expected: 'more than half of it',
      },
      {
        label: 'a host already holding the name',
        expected: 'already lists mvm-fall-1',
        notesNamed: async function named() {
          return [{
            attempt: 'old-attempt',
            backend: 'hyper-v',
            computer: 'other-computer',
            createdAt: '2026-12-25T19:00:00.000Z',
            folder: String.raw`C:\ProgramData\mvm\windows-fall-1-old`,
            machineId: 'old-machine',
            name: 'fall-1',
            pid: 4_242,
            processStart: 'old-start',
            state: 'ready',
          },];
        },
      },
    ] as readonly FallbackCase[]).map(function fallbackCase(testCase,) {
      return it({
        name: `falls back to this workstation with a line when the Windows screen host is ${testCase.label}`,
        fn: async () => {
          const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
          await using _clean = cleanupOf(dir,);
          const chain = chainOf();
          const hosts = hostSeamOf({
            create: async function never() {
              throw new Error('no host should be created on',);
            },
            memoryBytes: testCase.memoryBytes ?? (64 * 1_073_741_824),
            places: [{ alias: 'win-host', backend: 'hyper-v', },],
            ...(testCase.notesNamed === undefined ? {} : { notesNamed: testCase.notesNamed, }),
          },);
          const { backend, } = await backendOf({
            chain,
            dir,
            hostPlaces: {
              ...hosts.seam,
              ...(testCase.boundMs === undefined ? {} : { questionBoundMs: testCase.boundMs, }),
            },
            toolchain: {
              kvm: true,
              platform: 'linux',
              qemuImg: true,
              reason: '',
              usable: true,
              virsh: true,
            },
          },);
          const made = await backend.create({
            image: 'windows',
            memoryGiB: 2,
            name: 'fall-1',
            screen: 'on',
            vcpus: 2,
          },);
          expect(made.provider,).toBe('libvirt',);
          expect(chain.libvirt.created,).toHaveLength(1,);
          expect(chain.libvirt.created[0]?.screen,).toBe('on',);
          expect(chain.libvirt.created[0]?.image,).toBe('windows',);
          expect(made.notes?.join(' ',),).toContain(testCase.expected,);
          expect(made.notes?.join(' ',),).toContain('so it goes on to this workstation',);
          expect(hosts.creates,).toHaveLength(0,);
          expect(chain.aws.created,).toHaveLength(0,);
          expect(chain.beam.created,).toHaveLength(0,);
          expect(chain['beam-container'].created,).toHaveLength(0,);
          expect(chain.gcloud.created,).toHaveLength(0,);
          expect(chain['gcloud-run'].created,).toHaveLength(0,);
        },
        timeout: 60_000,
      },);
    },),
    it({
      name: 'sends a Windows image without --screen on where it went before, asking no host',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        const hosts = hostSeamOf({
          create: async function never() {
            throw new Error('no host should be created on',);
          },
          memoryBytes: 64 * 1_073_741_824,
          places: [{ alias: 'win-host', backend: 'hyper-v', },],
        },);
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
          toolchain: {
            kvm: true,
            platform: 'linux',
            qemuImg: true,
            reason: '',
            usable: true,
            virsh: true,
          },
        },);
        const made = await backend.create({
          image: 'windows',
          memoryGiB: 2,
          name: 'win-plain-1',
          vcpus: 2,
        },);
        expect(made.provider,).toBe('libvirt',);
        expect(chain.libvirt.created,).toHaveLength(1,);
        expect(hosts.namesAsked,).toHaveLength(0,);
        expect(hosts.creates,).toHaveLength(0,);
        expect(chain.aws.created,).toHaveLength(0,);
        expect(chain.beam.created,).toHaveLength(0,);
        expect(chain.gcloud.created,).toHaveLength(0,);
        expect(hostJobReason({ image: 'windows', },),).toBe('',);
        expect(hostJobReason({ image: 'windows', screen: 'on', },),).toBe('a Windows screen',);
        expect(hostJobReason({ image: 'windows-desktop', screen: 'on', },),).toBe('a Windows screen',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'never asks a cloud for a Windows screen job when the host is off and this workstation fails',
      fn: async () => {
        const dir = await mkdtemp(join(homedir(), 'temp', 'agent', 'ah-',),);
        await using _clean = cleanupOf(dir,);
        const chain = chainOf();
        chain.libvirt.failCreate = new Error('failed to start the session daemon: /dev/kvm unusable',);
        const hosts = hostSeamOf({
          create: async function never() {
            throw new Error('no host should be created on',);
          },
          memoryBytes: 64 * 1_073_741_824,
          notesNamed: async function off() {
            throw new Error('ssh: connect to host win-off port 22: No route to host',);
          },
          places: [{ alias: 'win-host', backend: 'hyper-v', },],
        },);
        const { backend, } = await backendOf({
          chain,
          dir,
          hostPlaces: hosts.seam,
          toolchain: {
            kvm: true,
            platform: 'linux',
            qemuImg: true,
            reason: '',
            usable: true,
            virsh: true,
          },
        },);
        const NOT_REFUSED = Symbol('the create did not throw');
        const refused = await (async function refusal(): Promise<unknown> {
          try {
            await backend.create({
              image: 'windows',
              memoryGiB: 2,
              name: 'win-cloud-1',
              screen: 'on',
              vcpus: 2,
            },);
            return NOT_REFUSED;
          }
          catch (error: unknown) {
            return error;
          }
        })();
        expect(String(refused,),).toContain('needs this machine',);
        expect(hosts.namesAsked,).toEqual(['win-host',],);
        expect(hosts.creates,).toHaveLength(0,);
        expect(chain.aws.created,).toHaveLength(0,);
        expect(chain.beam.created,).toHaveLength(0,);
        expect(chain['beam-container'].created,).toHaveLength(0,);
        expect(chain.gcloud.created,).toHaveLength(0,);
        expect(chain['gcloud-run'].created,).toHaveLength(0,);
      },
      timeout: 60_000,
    },),
  ],
},);
