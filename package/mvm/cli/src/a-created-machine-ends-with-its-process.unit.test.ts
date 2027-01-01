/**
 Controls for `--end-with-process`: the record names the given process before
 the first provider request, a create killed in the middle leaves its record,
 the sweep ends the machine after the process is gone, a living or recycled
 process is told apart by its start time, and an invalid process number is
 refused before anything is made.

 Every provider is an in-memory stand-in and the record folder is disposable,
 so no machine is made and no provider is asked.

 @module
 */

import {
  mkdtemp,
  readdir,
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
  computerMark,
  INITIAL_PID_NAMESPACE_LINK,
  createAsksEachPlaceInTurnBackend,
  createProviderRecordStore,
  endWithProcessArgOfCreate,
  NO_PROVIDER_RECORD,
  printBackgroundMessages,
  processOwnedBackend,
  refusingEndWithProcessOnBackend,
  wholePositiveProcessNumber,
  workOnEndedRunMachines,
  type Backend,
  type CreatedMachine,
  type ProviderRecord,
  type VmInfo,
} from '../dist/final/node/index.mjs';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
} from './backend/price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 Process number the tests name as the machine's owner.
 */
const GIVEN_PID = 4_242;

/**
 Start time of the given process before it is replaced by another process of the
 same number.
 */
const GIVEN_START = '424200';

/**
 Start time of a later process that reused the given number.
 */
const RECYCLED_START = '999900';

/**
 Process number no fake process table holds.
 */
const ABSENT_PID = 9_898;

/**
 Namespace identity of a process in another PID namespace.
 */
const OTHER_NAMESPACE = 'pid:[999999]';

/**
 A mutable fake process table one record store reads.
 */
type ProcessTable = {
  readonly alive: Set<number>;
  readonly namespaces: Map<number, string>;
  readonly starts: Map<number, string>;
  readonly statFailures: Set<number>;
};

/**
 One in-memory provider stand-in and the calls it recorded.
 */
type StandIn = {
  readonly backend: Backend;
  readonly calls: {
    create: Parameters<Backend['create']>[0][];
    destroy: string[];
  };
  readonly machines: Map<string, VmInfo>;
  onCreate?: (args: Parameters<Backend['create']>[0],) => Promise<void>;
  createError?: Error;
  leaveMachineOnCreateError?: boolean;
};

/**
 Builds one in-memory provider stand-in.

 @param kind - provider word the stand-in answers as

 @returns the stand-in

 @example
 ```ts
 const beam = createStandIn('beam');
 ```
 */
function createStandIn(kind: 'beam' | 'gcloud' | 'libvirt' | 'windows-sandbox',): StandIn {
  /**
   Machines the stand-in holds by unprefixed name.
   */
  const machines = new Map<string, VmInfo>();
  /**
   Calls the stand-in recorded.
   */
  const calls: StandIn['calls'] = {
    create: [],
    destroy: [],
  };
  /**
   The stand-in whose callbacks close over its maps.
   */
  const standIn: StandIn = {
    backend: {
      clone: async function clone(): Promise<void> {},
      create: async function create(args,): Promise<CreatedMachine> {
        calls.create.push(args,);
        await standIn.onCreate?.(args,);
        if (standIn.createError !== undefined) {
          if (standIn.leaveMachineOnCreateError === true) {
            machines.set(
              args.name,
              { name: args.name, state: 'running', },
            );
          }
          throw standIn.createError;
        }
        machines.set(
          args.name,
          { name: args.name, state: 'running', },
        );
        return {
          provider: kind,
          providerName: (kind === 'libvirt') ? args.name : `mvm-${args.name}`,
          sizeLine: `${kind} size`,
        };
      },
      destroy: async function destroy(target,): Promise<void> {
        calls.destroy.push(target.word,);
        machines.delete(target.word,);
      },
      destroyAll: async function destroyAll(): Promise<void> {
        machines.clear();
      },
      exec: async function exec() {
        return { exitCode: 0, stderr: '', stdout: '', };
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
      pushFile: async function pushFile() {
        return '';
      },
      run: async function run() {
        throw new Error('not used in this test',);
      },
      shell: async function shell(): Promise<void> {},
      sizes: async function sizes() {
        return { lines: [], };
      },
      update: async function update(): Promise<void> {},
    },
    calls,
    machines,
  };
  return standIn;
}

/**
 One disposable record folder with a fake process table.

 @param alive - process numbers currently alive

 @param starts - start time of each known process number

 @returns the folder, store and process table

 @example
 ```ts
 const world = await recordWorld({ alive: new Set([4242]), starts: new Map([[4242, '424200']]) });
 ```
 */
async function recordWorld({
  alive = new Set<number>([GIVEN_PID,]),
  namespaces = new Map<number, string>([[process.pid, INITIAL_PID_NAMESPACE_LINK,], [GIVEN_PID, INITIAL_PID_NAMESPACE_LINK,],]),
  starts = new Map<number, string>([[GIVEN_PID, GIVEN_START,],]),
}: {
  readonly alive?: Set<number>;
  readonly namespaces?: Map<number, string>;
  readonly starts?: Map<number, string>;
} = {},): Promise<{
  readonly [Symbol.asyncDispose]: () => Promise<void>;
  readonly dir: string;
  readonly records: ReturnType<typeof createProviderRecordStore>;
  readonly table: ProcessTable;
}> {
  /**
   Disposable folder holding records.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-end-with-process-',
  ),);
  /**
   Mutable fake process table one test changes as time passes.
   */
  const table: ProcessTable = {
    alive,
    namespaces,
    starts,
    statFailures: new Set<number>(),
  };
  /**
   Record store over the folder and table.
   */
  const records = createProviderRecordStore({
    dir,
    overrides: {
      isAlive: function isAlive(pid: number,): boolean {
        return table.alive.has(pid,);
      },
      processNamespaceOf: async function processNamespaceOf(pid: number,) {
        return table.namespaces.get(pid,) ?? '';
      },
      processStartOf: async function processStartOf(pid: number,) {
        if (table.statFailures.has(pid,))
          return { found: false as const, gone: false, };
        /**
         Start time in the fake process table.
         */
        const start = table.starts.get(pid,);
        return (start === undefined)
          ? { found: false as const, gone: true, }
          : { found: true as const, start, };
      },
    },
  },);
  return {
    [Symbol.asyncDispose]: async function disposeWorld(): Promise<void> {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
    dir,
    records,
    table,
  };
}

/**
 Reads a record expected to stand, failing when the sentinel came back.

 @param value - lookup answer

 @returns the record

 @example
 ```ts
 const record = recordOf(await records.read('dev-01'));
 ```
 */
function recordOf(value: ProviderRecord | typeof NO_PROVIDER_RECORD,): ProviderRecord {
  if (value === NO_PROVIDER_RECORD)
    throw new Error('expected a provider record, got the absent sentinel',);
  return value;
}

/**
 Reads the sweep lines left for the next command of one kind.

 @param dir - record folder holding the message directory

 @param kind - provider word the lines are keyed by

 @returns every pending line, each once

 @example
 ```ts
 const lines = await sweepLines({ dir, kind: 'beam' });
 ```
 */
async function sweepLines({
  dir,
  kind,
}: {
  readonly dir: string;
  readonly kind: string;
},): Promise<readonly string[]> {
  /**
   Lines printed by the message reader.
   */
  const lines: string[] = [];
  await printBackgroundMessages({
    dir: join(
      dir,
      'run-sweep-messages',
    ),
    key: kind,
    write: function collect(text: string,): void {
      lines.push(text.trimEnd(),);
    },
  },);
  return lines;
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region The record and its process

    it({
      name: 'writes a record naming the given process before the first provider request, then marks it ready',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Record the stand-in saw when its create was first called.
         */
        const seen: ProviderRecord[] = [];
        /**
         Stand-in provider whose create is the first request a record must precede.
         */
        const beam = createStandIn('beam',);
        beam.onCreate = async function capture(args,) {
          const record = await world.records.read(args.name,);
          seen.push(recordOf(record,),);
        };
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        expect(beam.calls.create,).toHaveLength(1,);
        expect(seen,).toHaveLength(1,);
        const [creating,] = seen;
        expect(creating?.state,).toBe('creating',);
        expect(creating?.owner,).toBe('run',);
        expect(creating?.pid,).toBe(GIVEN_PID,);
        expect(creating?.processStart,).toBe(GIVEN_START,);
        expect(creating?.processNamespace,).toBe(INITIAL_PID_NAMESPACE_LINK,);
        expect(creating?.computer,).toBe(await computerMark(),);
        expect(creating?.provider,).toBe('beam',);
        expect(creating?.providerName,).toBe('mvm-dev-01',);
        const ready = recordOf(await world.records.read('dev-01',),);
        expect(ready.state,).toBe('ready',);
        expect(ready.pid,).toBe(GIVEN_PID,);
        expect(ready.processStart,).toBe(GIVEN_START,);
      },
    },),
    it({
      name: 'leaves its creating record and machine when a create is killed in the middle, for the sweep after the process is gone',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider that leaves a machine and fails as a killed create does.
         */
        const gcloud = createStandIn('gcloud',);
        gcloud.createError = new Error('the create stopped in the middle',);
        gcloud.leaveMachineOnCreateError = true;
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: gcloud.backend,
          kind: 'gcloud',
          records: world.records,
        },);
        let caught: unknown;
        try {
          await backend.create({
            endWithProcess: GIVEN_PID,
            name: 'dev-01',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        const left = recordOf(await world.records.read('dev-01',),);
        expect(left.state,).toBe('creating',);
        expect(left.pid,).toBe(GIVEN_PID,);
        expect(gcloud.machines.has('dev-01',),).toBe(true,);
        expect(gcloud.calls.destroy,).toEqual([],);
        world.table.alive.delete(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend,
          kind: 'gcloud',
          records: world.records,
        },);
        expect(gcloud.calls.destroy,).toEqual(['dev-01',],);
        expect(gcloud.machines.has('dev-01',),).toBe(false,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'makes the machine on a second try of the same process and name after the first create failed',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider without room for the first create.
         */
        const gcloud = createStandIn('gcloud',);
        gcloud.onCreate = async function refuseTheFirst(): Promise<void> {
          if (gcloud.calls.create.length === 1)
            throw new Error('no room for the machine',);
        };
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: gcloud.backend,
          kind: 'gcloud',
          records: world.records,
        },);
        /**
         What every try asks for.
         */
        const asked = {
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        };
        let first: unknown;
        try {
          await backend.create(asked,);
        }
        catch (error: unknown) {
          first = error;
        }
        expect(String(first,),).toContain('no room for the machine',);
        await backend.create(asked,);
        expect(gcloud.machines.has('dev-01',),).toBe(true,);
        expect(recordOf(await world.records.read('dev-01',),).state,).toBe('ready',);
        let third: unknown;
        try {
          await backend.create(asked,);
        }
        catch (error: unknown) {
          third = error;
        }
        expect(String(third,),).toContain('a provider record already stands for dev-01',);
        expect(recordOf(await world.records.read('dev-01',),).state,).toBe('ready',);
      },
    },),
    it({
      name: 'ends the machine and its record after the given process is gone and leaves the one-line sweep message',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider holding the machine.
         */
        const beam = createStandIn('beam',);
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        world.table.alive.delete(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend,
          kind: 'beam',
          records: world.records,
        },);
        expect(beam.calls.destroy,).toEqual(['dev-01',],);
        expect(beam.machines.has('dev-01',),).toBe(false,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
        expect(await sweepLines({
          dir: world.dir,
          kind: 'beam',
        },),).toEqual(['ended mvm-dev-01 on the beam backend, which a run that ended left behind',],);
      },
    },),
    it({
      name: 'keeps the machine while the given process lives',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider holding the machine.
         */
        const beam = createStandIn('beam',);
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        await workOnEndedRunMachines({
          backend,
          kind: 'beam',
          records: world.records,
        },);
        expect(beam.calls.destroy,).toEqual([],);
        expect(beam.machines.has('dev-01',),).toBe(true,);
        expect(recordOf(await world.records.read('dev-01',),).state,).toBe('ready',);
      },
    },),
    it({
      name: 'ends the machine when the given process number was reused with another start time',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider holding the machine.
         */
        const beam = createStandIn('beam',);
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        world.table.starts.set(GIVEN_PID, RECYCLED_START,);
        await workOnEndedRunMachines({
          backend,
          kind: 'beam',
          records: world.records,
        },);
        expect(beam.calls.destroy,).toEqual(['dev-01',],);
        expect(beam.machines.has('dev-01',),).toBe(false,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'keeps the machine when the owner lives in another process namespace',
      fn: async () => {
        await using world = await recordWorld();
        world.table.namespaces.set(GIVEN_PID, OTHER_NAMESPACE,);
        const beam = createStandIn('beam',);
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        world.table.alive.delete(GIVEN_PID,);
        world.table.starts.delete(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend,
          kind: 'beam',
          records: world.records,
        },);
        expect(beam.calls.destroy,).toEqual([],);
        expect(beam.machines.has('dev-01',),).toBe(true,);
        expect(recordOf(await world.records.read('dev-01',),).processNamespace,).toBe(OTHER_NAMESPACE,);
      },
    },),
    it({
      name: 'keeps a record without a namespace when read from inside another process namespace',
      fn: async () => {
        await using world = await recordWorld();
        world.table.namespaces.delete(GIVEN_PID,);
        const beam = createStandIn('beam',);
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        expect(recordOf(await world.records.read('dev-01',),).processNamespace,).toBeUndefined();
        world.table.namespaces.set(process.pid, OTHER_NAMESPACE,);
        world.table.alive.delete(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend,
          kind: 'beam',
          records: world.records,
        },);
        expect(beam.calls.destroy,).toEqual([],);
        expect(beam.machines.has('dev-01',),).toBe(true,);
      },
    },),
    it({
      name: 'keeps the machine when the owner stat read fails with EMFILE',
      fn: async () => {
        await using world = await recordWorld();
        const beam = createStandIn('beam',);
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        world.table.statFailures.add(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend,
          kind: 'beam',
          records: world.records,
        },);
        expect(beam.calls.destroy,).toEqual([],);
        expect(beam.machines.has('dev-01',),).toBe(true,);
      },
    },),
    it({
      name: 'still lets a destroy end the machine and remove its record while the process lives',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider holding the machine.
         */
        const beam = createStandIn('beam',);
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        await backend.create({
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        await backend.destroy({ word: 'dev-01', },);
        expect(beam.calls.destroy,).toEqual(['dev-01',],);
        expect(beam.machines.has('dev-01',),).toBe(false,);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),
    it({
      name: 'carries --delete-after beside the process end, whichever comes first ending the machine',
      fn: async () => {
        await using world = await recordWorld();
        /**
         Stand-in provider that records the create arguments.
         */
        const gcloud = createStandIn('gcloud',);
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: gcloud.backend,
          kind: 'gcloud',
          records: world.records,
        },);
        await backend.create({
          deleteAfter: '30m',
          endWithProcess: GIVEN_PID,
          name: 'dev-01',
        },);
        expect(gcloud.calls.create[0]?.deleteAfter,).toBe('30m',);
        expect(gcloud.calls.create[0]?.endWithProcess,).toBe(GIVEN_PID,);
        world.table.alive.delete(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend,
          kind: 'gcloud',
          records: world.records,
        },);
        expect(gcloud.calls.destroy,).toEqual(['dev-01',],);
        expect(gcloud.machines.has('dev-01',),).toBe(false,);
      },
    },),

    //endregion The record and its process

    //region Refusals and auto

    it({
      name: 'refuses a missing process number and anything that is not a whole positive number before the provider is asked',
      fn: async () => {
        await using world = await recordWorld();
        for (const bad of ['0', '-1', '1.5', 'abc', '',]) {
          let caught: unknown;
          try {
            wholePositiveProcessNumber(bad,);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect(String(caught,),).toContain('whole positive number',);
        }
        /**
         Stand-in provider that must not be called.
         */
        const beam = createStandIn('beam',);
        /**
         Backend with the process-owned record in front of it.
         */
        const backend = processOwnedBackend({
          backend: beam.backend,
          kind: 'beam',
          records: world.records,
        },);
        let caught: unknown;
        try {
          await backend.create({
            endWithProcess: ABSENT_PID,
            name: 'dev-01',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(String(caught,),).toContain(`process ${String(ABSENT_PID,)} does not exist`,);
        expect(beam.calls.create,).toEqual([],);
        expect(await world.records.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
        expect(await readdir(world.dir,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses the option beside a clone source, before anything is made',
      fn: async () => {
        let caught: unknown;
        try {
          endWithProcessArgOfCreate({
            endWithProcess: String(GIVEN_PID,),
            from: 'source-01',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(String(caught,),).toContain('--from clones source-01',);
      },
    },),
    it({
      name: 'refuses a local backend without a sweep, naming the reason, before its create is called',
      fn: async () => {
        /**
         Stand-in provider that must not be called.
         */
        const sandbox = createStandIn('windows-sandbox',);
        /**
         Backend that refuses the option before calling its own create.
         */
        const backend = refusingEndWithProcessOnBackend({
          backend: sandbox.backend,
          kind: 'windows-sandbox',
        },);
        let caught: unknown;
        try {
          await backend.create({
            endWithProcess: GIVEN_PID,
            name: 'sb-01',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect(String(caught,),).toContain('windows-sandbox backend keeps neither',);
        expect(sandbox.calls.create,).toEqual([],);
      },
    },),
    it({
      name: 'writes the record before the first request of auto whichever provider makes the machine',
      fn: async () => {
        await using world = await recordWorld();
        /**
         In-memory places auto may choose, each recording what its create saw.
         */
        const beam = createStandIn('beam',);
        const libvirt = createStandIn('libvirt',);
        /**
         Records seen by one place when its create ran.
         */
        const seenByBeam: ProviderRecord[] = [];
        const seenByLibvirt: ProviderRecord[] = [];
        beam.onCreate = async function captureBeam(args,) {
          const record = await world.records.read(args.name,);
          seenByBeam.push(recordOf(record,),);
        };
        libvirt.onCreate = async function captureLibvirt(args,) {
          const record = await world.records.read(args.name,);
          seenByLibvirt.push(recordOf(record,),);
        };
        /**
         Places auto asks, with only Beam and this workstation able to answer.
         */
        const providers = {
          aws: createStandIn('beam',).backend,
          beam: beam.backend,
          'beam-container': createStandIn('beam',).backend,
          gcloud: createStandIn('gcloud',).backend,
          'gcloud-run': createStandIn('gcloud',).backend,
          libvirt: libvirt.backend,
          podman: createStandIn('libvirt',).backend,
        } as const;
        /**
         Auto backend that skips local and lands on Beam.
         */
        const onBeam = createAsksEachPlaceInTurnBackend({
          containerToolchain: async function unusableContainer() {
            return { platform: 'linux' as const, podman: false, reason: 'no podman here', usable: false, };
          },
          listCloudRunOffers: async function noCloudRunOffers() {
            return [];
          },
          listGcloudOffers: async function noGcloudOffers() {
            return [];
          },
          logReadings: function ignoreReadings(): void {},
          probeResources: async function idleProbe() {
            return { atOrAboveThreshold: false, readings: [], };
          },
          providers,
          readBeamPriceList: async function beamPrices() {
            return fixtureBeamPriceListRead();
          },
          readCloudRunPriceList: async function cloudRunPrices() {
            return fixtureCloudRunPriceListRead();
          },
          readGcloudPriceList: async function gcloudPrices() {
            return { readOn: '2026-12-19', status: 'current' as const, };
          },
          records: world.records,
          spotProviderVerdicts: () => Promise.resolve(new Map(),),
          toolchain: async function noLocalToolchain() {
            return { kvm: false, platform: 'linux' as const, qemuImg: false, reason: 'no kvm here', usable: false, virsh: false, };
          },
        },);
        await onBeam.create({
          endWithProcess: GIVEN_PID,
          name: 'auto-beam',
          needs: ['own-kernel',],
        },);
        expect(beam.calls.create,).toHaveLength(1,);
        expect(seenByBeam,).toHaveLength(1,);
        expect(seenByBeam[0]?.pid,).toBe(GIVEN_PID,);
        expect(seenByBeam[0]?.processStart,).toBe(GIVEN_START,);
        expect(seenByBeam[0]?.provider,).toBe('beam',);
        expect(recordOf(await world.records.read('auto-beam',),).state,).toBe('ready',);
        /**
         Auto backend whose probe admits this workstation, landing locally.
         */
        const onLibvirt = createAsksEachPlaceInTurnBackend({
          containerToolchain: async function unusableContainer() {
            return { platform: 'linux' as const, podman: false, reason: 'no podman here', usable: false, };
          },
          listCloudRunOffers: async function noCloudRunOffers() {
            return [];
          },
          listGcloudOffers: async function noGcloudOffers() {
            return [];
          },
          logReadings: function ignoreReadings(): void {},
          probeResources: async function idleProbe() {
            return { atOrAboveThreshold: false, readings: [], };
          },
          providers,
          readBeamPriceList: async function beamPrices() {
            return fixtureBeamPriceListRead();
          },
          readCloudRunPriceList: async function cloudRunPrices() {
            return fixtureCloudRunPriceListRead();
          },
          readGcloudPriceList: async function gcloudPrices() {
            return { readOn: '2026-12-19', status: 'current' as const, };
          },
          records: world.records,
          spotProviderVerdicts: () => Promise.resolve(new Map(),),
          toolchain: async function localToolchain() {
            return { kvm: true, platform: 'linux' as const, qemuImg: true, reason: '', usable: true, virsh: true, };
          },
        },);
        await onLibvirt.create({
          endWithProcess: GIVEN_PID,
          name: 'auto-libvirt',
          needs: ['own-kernel',],
        },);
        expect(libvirt.calls.create,).toHaveLength(1,);
        expect(seenByLibvirt,).toHaveLength(1,);
        expect(seenByLibvirt[0]?.pid,).toBe(GIVEN_PID,);
        expect(seenByLibvirt[0]?.processStart,).toBe(GIVEN_START,);
        expect(seenByLibvirt[0]?.provider,).toBe('libvirt',);
        expect(recordOf(await world.records.read('auto-libvirt',),).provider,).toBe('libvirt',);
        world.table.alive.delete(GIVEN_PID,);
        await workOnEndedRunMachines({
          backend: onLibvirt,
          kind: 'auto',
          records: world.records,
        },);
        expect(beam.machines.has('auto-beam',),).toBe(false,);
        expect(libvirt.machines.has('auto-libvirt',),).toBe(false,);
        expect(await world.records.read('auto-beam',),).toBe(NO_PROVIDER_RECORD,);
        expect(await world.records.read('auto-libvirt',),).toBe(NO_PROVIDER_RECORD,);
      },
    },),

    //endregion Refusals and auto
  ],
},);
