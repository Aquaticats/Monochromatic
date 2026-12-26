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
  rm,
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
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  defaultHostPlaces,
  GcloudCreateFailureError,
  hostJobReason,
  HOSTS_FILE_ENV,
  type Backend,
  type CreatedMachine,
  type HostPlace,
  type HostPlaces,
  type LocalResourceProbe,
  type LocalToolchainCheck,
  type ProviderName,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import { fixtureBeamPriceListRead, fixtureCloudRunPriceListRead, fixtureGcloudPriceListRead, } from '../price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 One stand-in place: records creates and holds machines.
 */
type Place = {
  readonly backend: Backend;
  readonly created: Parameters<Backend['create']>[0][];
  readonly execs: Parameters<Backend['exec']>[0][];
  readonly machines: Map<string, VmInfo>;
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
      shell: async function shell(): Promise<void> {},
      sizes: async function sizes() {
        return { lines: [], };
      },
      update: async function update(): Promise<void> {},
    },
    created,
    execs,
    machines,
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
}: {
  readonly places: readonly HostPlace[];
  readonly memoryBytes: number;
  readonly create: (place: HostPlace, args: Parameters<Backend['create']>[0],) => Promise<CreatedMachine>;
},): {
  readonly seam: HostPlaces;
  readonly creates: { readonly alias: string; readonly backend: string }[];
  readonly memoryAsked: string[];
} {
  /**
   Host create calls made.
   */
  const creates: { readonly alias: string; readonly backend: string }[] = [];
  /**
   Hosts whose memory was read.
   */
  const memoryAsked: string[] = [];
  return {
    creates,
    memoryAsked,
    seam: {
      places: async function placesAnswer() {
        return places;
      },
      availableMemory: async function availableMemory(place,) {
        memoryAsked.push(place.alias,);
        return memoryBytes;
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
}: {
  readonly chain: Record<ProviderName | 'hyper-v' | 'utm', Place>;
  readonly dir: string;
  readonly hostPlaces: HostPlaces;
},): Promise<{ readonly backend: Backend; readonly records: ReturnType<typeof createProviderRecordStore>; }> {
  /**
   Record store in the disposable folder.
   */
  const records = createProviderRecordStore({ dir, },);
  /**
   Local toolchain answer that sends every job away from this workstation.
   */
  const toolchain: LocalToolchainCheck = {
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
    toolchain: async function toolchainAnswer() {
      return toolchain;
    },
  },);
  return { backend, records, };
}

/**
 Makes a cleanup disposable for the temporary folder of one case.

 @param dir - folder to remove when the case ends

 @returns a disposable that removes it
 */
function cleanupOf(dir: string,): { [Symbol.asyncDispose]: () => Promise<void> } {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(dir, { force: true, recursive: true, },);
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
          expect(typeof record === 'symbol' ? undefined : {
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
                return (place.alias === 'mac-one') ? (4 * 1_073_741_824) : (16 * 1_073_741_824);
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
            toolchain: async function unusable() {
              return { kvm: false, platform: 'linux', qemuImg: false, reason: 'no kvm', usable: false, virsh: false, };
            },
          },);
          chain.gcloud.failCreate = new GcloudCreateFailureError({ kind: 'capacity', message: 'no room in this region', },);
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
        expect(typeof record === 'symbol' ? undefined : {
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
  ],
},);
