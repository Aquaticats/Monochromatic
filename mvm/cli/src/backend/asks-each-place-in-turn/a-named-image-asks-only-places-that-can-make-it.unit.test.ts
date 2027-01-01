/**
 Controls for named images under the virtual provider: it asks only places that
 can make the image, keeps the order it asks in, names why it leaves each other
 place out, and refuses at once when no place can.

 Every provider is a stand-in that declares what the registered backend of its
 name declares about images. Prices are fixtures, the record folder is
 disposable and no Podman, libvirt, Beam or Google Cloud command is run.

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
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  BACKENDS,
  ContainerRouteFailureError,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  NO_PROVIDER_RECORD,
  type Backend,
  type CloudRunPricedOffer,
  type CreatedMachine,
  type GcloudPricedOffer,
  type VmInfo,
} from '../../../dist/final/node/index.mjs';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
  FIXTURE_PRICE_READ_ON,
} from '../price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 The places of the virtual provider.
 */
const PLACES = [
  'libvirt',
  'podman',
  'beam',
  'beam-container',
  'gcloud',
  'gcloud-run',
  'aws',
] as const;

/**
 One place of the virtual provider.
 */
type Place = typeof PLACES[number];

/**
 What the registered backend of each place says about one image.

 @param image - image asked about

 @returns the places whose backend refuses it

 @example
 ```ts
 await refusingPlaces('cachyos-plain');
 ```
 */
async function refusingPlaces(image: string,): Promise<readonly Place[]> {
  /**
   Each place beside its backend's answer.
   */
  const answers = await Promise.all(PLACES.map(async function answer(place,) {
    /**
     The registered backend of this place.
     */
    const backend = await BACKENDS[place].load();
    return {
      place,
      reason: backend.imageRefusal?.({ image, },) ?? '',
    };
  },),);
  return answers
    .filter(function refuses(entry,) {
      return entry.reason !== '';
    },)
    .map(function placeOf(entry,) {
      return entry.place;
    },);
}

/**
 One Google Cloud Run offer cheaper than every other offer, so an order by price
 asks it first whenever it is offered.
 */
const CHEAPEST_RUN_OFFER: CloudRunPricedOffer = {
  memoryGiB: 8,
  priceReadOn: FIXTURE_PRICE_READ_ON,
  priceStatus: 'current',
  priceUsdPerHour: 0.0001,
  region: 'us-central1',
  vcpus: 4,
};

/**
 One Google Cloud virtual-machine offer cheaper than every Beam tier.
 */
const CHEAPEST_VM_OFFER: GcloudPricedOffer = {
  custom: false,
  machineType: 'n4-highcpu-4',
  memoryGiB: 8,
  model: 'SPOT',
  priceReadOn: FIXTURE_PRICE_READ_ON,
  priceStatus: 'current',
  priceUsdPerHour: 0.0001,
  region: 'northamerica-northeast1',
  vcpus: 4,
  zone: 'northamerica-northeast1-a',
};

/**
 What one case's stand-ins recorded and can be told.
 */
type World = {
  readonly backend: Backend;
  /**
   Places asked to create, in order, with the image each was given.
   */
  readonly asked: string[];
  /**
   Offer listings and price lists read, in order.
   */
  readonly read: string[];
  /**
   Error each place's create throws, when it has one.
   */
  readonly failures: Map<Place, Error>;
  readonly records: ReturnType<typeof createProviderRecordStore>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds one case's world.

 @param localRuns - whether this workstation's Podman and libvirt can run

 @param refusals - image refusal replacing the registered backend's for a place

 @param localOnlyImage - image the custom template check calls local

 @returns the world

 @example
 ```ts
 await using world = await buildWorld({});
 ```
 */
async function buildWorld({
  localOnlyImage,
  localRuns = false,
  refusals = new Map(),
}: {
  readonly localOnlyImage?: string;
  readonly localRuns?: boolean;
  readonly refusals?: ReadonlyMap<Place, (args: { readonly image: string; },) => string>;
} = {},): Promise<World> {
  /**
   Disposable record folder.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-named-image-',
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
      processStartOf: async function startOf() {
        return { found: true as const, start: 'start-current', };
      },
    },
  },);
  /**
   Places asked to create.
   */
  const asked: string[] = [];
  /**
   Offer listings and price lists read.
   */
  const read: string[] = [];
  /**
   Errors the stand-ins throw.
   */
  const failures = new Map<Place, Error>();
  /**
   Machines every stand-in holds, by place.
   */
  const machines = new Map<Place, Map<string, VmInfo>>();
  /**
   Builds one stand-in that declares what the registered backend declares.

   @param place - place it stands for

   @returns the stand-in backend
   */
  async function standIn(place: Place,): Promise<Backend> {
    /**
     The registered backend of this place.
     */
    const registered = await BACKENDS[place].load();
    /**
     The image refusal this stand-in declares, when it declares one.
     */
    const imageRefusal = refusals.get(place,) ?? registered.imageRefusal;
    /**
     Machines this stand-in holds.
     */
    const held = new Map<string, VmInfo>();
    machines.set(place, held,);
    return {
      ...registered,
      ...(imageRefusal === undefined ? {} : { imageRefusal, }),
      create: async function create(args,): Promise<CreatedMachine> {
        asked.push(`${place} ${args.image ?? ''}`,);
        /**
         What this place was told to fail with.
         */
        const failure = failures.get(place,);
        if (failure !== undefined)
          throw failure;
        held.set(args.name, { name: args.name, state: 'running', },);
        return {
          provider: place,
          providerName: `${place}-${args.name}`,
          sizeLine: `${place} size`,
        };
      },
      destroy: async function destroy(target,) {
        held.delete(target.word,);
      },
      exec: async function exec() {
        return { exitCode: 0, stderr: '', stdout: `ran on ${place}`, };
      },
      list: async function list() {
        return [...held.values(),];
      },
      sizes: async function sizes() {
        return { lines: [`${place} sizes`,], };
      },
    };
  }
  /**
   Every place's stand-in.
   */
  const [libvirt, podman, beam, beamContainer, gcloud, gcloudRun, aws,] = await Promise.all([
    standIn('libvirt',),
    standIn('podman',),
    standIn('beam',),
    standIn('beam-container',),
    standIn('gcloud',),
    standIn('gcloud-run',),
    standIn('aws',),
  ],);
  /**
   The assembled virtual provider.
   */
  const backend = createAsksEachPlaceInTurnBackend({
    containerToolchain: async function containerToolchain() {
      return {
        platform: 'linux' as const,
        podman: localRuns,
        reason: localRuns ? '' : 'podman is not found',
        usable: localRuns,
      };
    },
    isLocalCustomTemplate: async function custom(image,) {
      return (localOnlyImage !== undefined) && (image === localOnlyImage);
    },
    listCloudRunOffers: async function runOffers() {
      read.push('Cloud Run offers',);
      return [CHEAPEST_RUN_OFFER,];
    },
    listGcloudOffers: async function vmOffers() {
      read.push('Google Cloud offers',);
      return [CHEAPEST_VM_OFFER,];
    },
    logReadings: function log(): void {},
    newAttemptId: function attempt(): string {
      return 'attempt';
    },
    notifyOwner: async function notify() {
      return { failure: '', sent: true, };
    },
    probeResources: async function probe() {
      return { atOrAboveThreshold: false, readings: [], };
    },
    providers: {
      aws,
      beam,
      'beam-container': beamContainer,
      gcloud,
      'gcloud-run': gcloudRun,
      libvirt,
      podman,
    },
    readBeamPriceList: async function beamRates() {
      read.push('Beam prices',);
      return await fixtureBeamPriceListRead();
    },
    readCloudRunPriceList: async function runRates() {
      read.push('Cloud Run prices',);
      return await fixtureCloudRunPriceListRead();
    },
    readGcloudPriceList: async function gcloudRates() {
      read.push('Google Cloud prices',);
      return await fixtureGcloudPriceListRead();
    },
    records,
    spotProviderVerdicts: () => Promise.resolve(new Map(),),
    toolchain: async function vmToolchain() {
      return {
        kvm: localRuns,
        platform: 'linux' as const,
        qemuImg: true,
        reason: localRuns ? '' : '/dev/kvm is missing or not usable',
        usable: localRuns,
        virsh: true,
      };
    },
  },);
  return {
    asked,
    backend,
    failures,
    read,
    records,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(dir, { force: true, recursive: true, },);
    },
  };
}

/**
 Reads the message of the failure a call throws.

 @param call - call expected to throw

 @returns the message

 @throws Error when the call did not throw

 @example
 ```ts
 const said = await thrownBy(() => world.backend.create({ name: 'dev-01' }));
 ```
 */
async function thrownBy(call: () => Promise<unknown>,): Promise<string> {
  try {
    await call();
  }
  catch (error: unknown) {
    return caughtValueText(error,);
  }
  throw new Error('the call was expected to fail and did not',);
}

/**
 A refusal of every image, for a place no registered backend is.

 @param image - image asked about

 @returns the stand-in's own reason

 @example
 ```ts
 refusesInvented({ image: 'invented-image' });
 ```
 */
function refusesInvented({ image, }: { readonly image: string; },): string {
  return (image === 'invented-image') ? 'the stand-in cannot make it' : '';
}

/**
 A capacity refusal, which moves the chain to the next offer.
 */
const FULL = new ContainerRouteFailureError({
  kind: 'capacity',
  message: 'stand-in has no capacity',
},);

//endregion Fixtures

await describe({
  name: 'a named image under the virtual provider',
  children: [
    //region What the registered backends say

    it({
      name: 'has each registered backend say which named images it cannot make',
      fn: async () => {
        expect(await refusingPlaces('cachyos-plain',),).toEqual(['beam', 'gcloud-run', 'aws',],);
        expect(await refusingPlaces('cachyos',),).toEqual(['beam', 'beam-container', 'gcloud-run', 'aws',],);
        expect(await refusingPlaces('ubuntu',),).toEqual(['beam-container',],);
        expect(await refusingPlaces('',),).toEqual([],);
        expect(await refusingPlaces('default',),).toEqual([],);
      },
    },),

    //endregion What the registered backends say

    //region Containers

    it({
      name: 'makes cachyos-plain in a Beam container from that image when the cheaper machine is full, and never asks Cloud Run, cheaper as it is',
      fn: async () => {
        await using world = await buildWorld({},);
        world.failures.set('gcloud', FULL,);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ image: 'cachyos-plain', name: 'dev-01', },);
        expect(made.provider,).toBe('beam-container',);
        expect(world.asked,).toEqual(['gcloud cachyos-plain', 'beam-container cachyos-plain',],);
        expect(world.read,).not.toContain('Cloud Run offers',);
        expect((made.notes ?? []).join(' ',),).toContain('Google Cloud (gcloud-run) was left out',);
        expect((made.notes ?? []).join(' ',),).toContain('mvm has none there for its cachyos-plain image',);
        expect((made.notes ?? []).join(' ',),).not.toContain('(beam-container) was left out',);
      },
    },),
    it({
      name: 'gives a cachyos job to a Google Cloud machine when no container place can make the image, and names each reason',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ image: 'cachyos', name: 'dev-01', },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.asked,).toEqual(['gcloud cachyos',],);
        expect((made.notes ?? []).join(' ',),).toContain('Beam (beam-container) was left out',);
        expect((made.notes ?? []).join(' ',),).toContain('the cachyos image with the dev tools is not made at Beam',);
        expect((made.notes ?? []).join(' ',),).toContain('Google Cloud (gcloud-run) was left out',);
        expect(world.read,).not.toContain('Cloud Run offers',);
      },
    },),
    it({
      name: 'sends a job that names a container image to no virtual machine',
      fn: async () => {
        await using world = await buildWorld({},);
        world.failures.set('gcloud-run', FULL,);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ image: 'docker.io/library/alpine', name: 'dev-01', },),);
        expect(world.asked,).toEqual(['gcloud-run docker.io/library/alpine',],);
        expect(said,).toContain('it is a container image, which a virtual machine cannot boot',);
      },
    },),
    it({
      name: 'makes cachyos in this workstation Podman without reading any price',
      fn: async () => {
        await using world = await buildWorld({ localRuns: true, },);
        await world.backend.create({ image: 'cachyos', name: 'dev-01', },);
        expect(world.asked,).toEqual(['podman cachyos',],);
        expect(world.read,).toEqual([],);
      },
    },),

    //endregion Containers

    //region Virtual machines

    it({
      name: 'asks Google Cloud and never Beam for a cachyos-plain virtual machine',
      fn: async () => {
        await using world = await buildWorld({},);
        world.failures.set('gcloud', new ContainerRouteFailureError({
          kind: 'request',
          message: 'stand-in stops here',
        },),);
        await thrownBy(() => world.backend.create({
          image: 'cachyos-plain',
          name: 'dev-01',
          needs: ['own-kernel',],
        },),);
        expect(world.asked,).toEqual(['gcloud cachyos-plain',],);
      },
    },),
    it({
      name: 'names why Beam was left out of a cachyos-plain virtual machine',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the create answered.
         */
        const made = await world.backend.create({
          image: 'cachyos-plain',
          name: 'dev-01',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('gcloud',);
        expect((made.notes ?? []).join(' ',),).toContain('Beam (beam) was left out',);
        expect((made.notes ?? []).join(' ',),).toContain('Beam\'s virtual machines need Debian or Ubuntu',);
      },
    },),
    it({
      name: 'asks Google Cloud and never Beam for a cachyos virtual machine',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the create answered.
         */
        const made = await world.backend.create({
          image: 'cachyos',
          name: 'dev-01',
          needs: ['own-kernel',],
        },);
        expect(made.provider,).toBe('gcloud',);
        expect(world.asked,).toEqual(['gcloud cachyos',],);
        expect((made.notes ?? []).join(' ',),).toContain('Beam (beam) was left out',);
      },
    },),
    it({
      name: 'passes the named image to the machine a run makes, leaving out the same places',
      fn: async () => {
        await using world = await buildWorld({},);
        world.failures.set('gcloud', FULL,);
        await world.backend.run({ image: 'cachyos-plain', words: ['true',], },);
        expect(world.asked,).toEqual(['gcloud cachyos-plain', 'beam-container cachyos-plain',],);
      },
    },),
    it({
      name: 'lists Google Cloud offers and no Beam machine in the sizes of a cachyos virtual machine',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the listing answered.
         */
        const listed = (await world.backend.sizes({ image: 'cachyos', needs: ['own-kernel',], },)).lines.join('\n',);
        expect(listed,).not.toContain('Beam spot tier',);
        expect(listed,).toContain('Beam (beam) was left out',);
        expect(listed,).not.toContain('Google Cloud (gcloud) was left out',);
        expect(world.read,).toContain('Google Cloud offers',);
      },
    },),

    it({
      name: 'lists no Cloud Run job and no Beam container in the sizes of a cachyos container',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the listing answered.
         */
        const listed = (await world.backend.sizes({ image: 'cachyos', },)).lines.join('\n',);
        expect(listed,).not.toContain('Cloud Run job',);
        expect(listed,).not.toContain('Beam container sandbox for',);
        expect(listed,).toContain('Google Cloud (gcloud-run) was left out',);
      },
    },),

    //endregion Virtual machines

    //region A place's own declaration

    it({
      name: 'refuses at once an image no place of the kind can make, naming every place, reading and recording nothing',
      fn: async () => {
        await using world = await buildWorld({
          localRuns: true,
          refusals: new Map([
            ['beam-container', refusesInvented,],
            ['gcloud-run', refusesInvented,],
            ['podman', refusesInvented,],
          ],),
        },);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ image: 'invented-image', name: 'dev-01', },),);
        expect(said,).toContain('no place can make the image invented-image',);
        expect(said,).toContain('this workstation (podman) was left out',);
        expect(said,).toContain('Beam (beam-container) was left out',);
        expect(said,).toContain('Google Cloud (gcloud-run) was left out',);
        expect(world.asked,).toEqual([],);
        expect(world.read,).toEqual([],);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'passes over a local container place that cannot make the image',
      fn: async () => {
        await using world = await buildWorld({
          localRuns: true,
          refusals: new Map([
            ['podman', refusesInvented,],
            ['beam-container', refusesInvented,],
          ],),
        },);
        await world.backend.create({ image: 'invented-image', name: 'dev-01', },);
        expect(world.asked,).toEqual(['gcloud-run invented-image',],);
      },
    },),
    it({
      name: 'passes over a local virtual machine place that cannot make the image',
      fn: async () => {
        await using world = await buildWorld({
          localRuns: true,
          refusals: new Map([['libvirt', refusesInvented,],],),
        },);
        await world.backend.create({ image: 'invented-image', name: 'dev-01', needs: ['own-kernel',], },);
        expect(world.asked,).toEqual(['gcloud invented-image',],);
      },
    },),
    it({
      name: 'refuses a local-only request whose image libvirt cannot make, without asking a cloud',
      fn: async () => {
        await using world = await buildWorld({
          localOnlyImage: 'invented-image',
          localRuns: true,
          refusals: new Map([['libvirt', refusesInvented,],],),
        },);
        /**
         What the create refused with.
         */
        const said = await thrownBy(() => world.backend.create({ image: 'invented-image', name: 'dev-01', },),);
        expect(said,).toContain('local custom template',);
        expect(said,).toContain('local (libvirt) was left out',);
        expect(world.asked,).toEqual([],);
      },
    },),
    it({
      name: 'gives cachyos-plain to the cheapest place that can make it, a Google Cloud machine, and not to a Cloud Run job as cheap',
      fn: async () => {
        await using world = await buildWorld({},);
        /**
         What the create answered.
         */
        const made = await world.backend.create({ image: 'cachyos-plain', name: 'dev-01', },);
        expect(world.asked,).toEqual(['gcloud cachyos-plain',],);
        expect(made.provider,).toBe('gcloud',);
        expect((made.notes ?? []).join(' ',),).toContain('Google Cloud (gcloud-run) was left out',);
      },
    },),

    //endregion A place's own declaration
  ],
},);
