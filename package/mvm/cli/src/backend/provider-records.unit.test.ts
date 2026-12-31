/**
 Controls for the provider record: atomic creating and ready writes, the
 exclusive claim, temp-file ignoring, corrupt records, owner liveness and the
 folder override.

 The atomic-rename control fails when the rename is taken away: it replaces the
 rename operation with one that throws, and expects the earlier record to remain
 whole and the write to reject.

 @module
 */

import {
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createProviderRecordStore,
  isProviderRecord,
  NO_PROVIDER_RECORD,
  PROVIDER_RECORDS_DIR_ENV,
  PROVIDER_RECORD_VERSION,
  providerRecordPath,
  providerRecordsDir,
  ProviderRecordExistsError,
  type ProviderRecord,
  type ProviderRecordIoOverrides,
  type ProviderRecordState,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 One optional record override a case may write.
 */
type RecordPatch = {
  readonly attempt?: string;
  readonly createdAt?: string;
  readonly name?: string;
  readonly note?: string;
  readonly pid?: number;
  readonly processStart?: string;
  readonly project?: string;
  readonly provider?: ProviderRecord['provider'];
  readonly providerName?: string;
  readonly state?: ProviderRecordState;
  readonly zone?: string;
};

/**
 One record shaped like a real creating record, with the fields a case overrides.

 @param overrides - fields to replace

 @returns the record

 @example
 ```ts
 const record = baseRecord({ name: 'dev-01' });
 ```
 */
function baseRecord(overrides: RecordPatch = {},): ProviderRecord {
  return {
    attempt: overrides.attempt ?? 'attempt-1',
    createdAt: overrides.createdAt ?? '2026-12-19T18:00:00-05:00',
    name: overrides.name ?? 'dev-01',
    pid: overrides.pid ?? process.pid,
    processStart: overrides.processStart ?? 'start-current',
    provider: overrides.provider ?? 'beam',
    state: overrides.state ?? 'creating',
    version: PROVIDER_RECORD_VERSION,
    ...(overrides.note === undefined ? {} : { note: overrides.note, }),
    ...(overrides.project === undefined ? {} : { project: overrides.project, }),
    ...(overrides.providerName === undefined ? {} : { providerName: overrides.providerName, }),
    ...(overrides.zone === undefined ? {} : { zone: overrides.zone, }),
  };
}

/**
 The fake process operations a record store uses.

 @param alive - process numbers treated as alive

 @param starts - process numbers and their start fields

 @returns operations overriding the real process reads

 @example
 ```ts
 const io = processOverrides({ alive: new Set([42]), starts: new Map([[42, 's1']]) });
 ```
 */
function processOverrides({
  alive = new Set<number>([process.pid,]),
  starts = new Map<number, string>([[process.pid, 'start-current',],]),
}: {
  readonly alive?: Set<number>;
  readonly starts?: Map<number, string>;
} = {},): ProviderRecordIoOverrides {
  return {
    isAlive: function isAlive(pid: number,): boolean {
      return alive.has(pid,);
    },
    processStartOf: async function startOf(pid: number,) {
      /**
       Start field in the fake process table.
       */
      const start = starts.get(pid,);
      return (start === undefined)
        ? { found: false as const, gone: true, }
        : { found: true as const, start, };
    },
  };
}

/**
 One disposable folder under the test harness's scratch root.
 */
type TempFolder = AsyncDisposable & {
  readonly path: string;
};

/**
 Creates a disposable folder for one case.

 @returns the folder, removed at scope exit

 @example
 ```ts
 await using folder = await recordFolder();
 ```
 */
async function recordFolder(): Promise<TempFolder> {
  /**
   Created folder path.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'mvm-provider-records-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 Reads a record expected to exist, failing when the sentinel came back.

 @param value - lookup answer

 @returns the record

 @example
 ```ts
 const record = recordOf(await store.read('dev-01'));
 ```
 */
function recordOf(value: ProviderRecord | typeof NO_PROVIDER_RECORD,): ProviderRecord {
  if ((typeof value) === 'symbol')
    throw new Error('expected a provider record, got the absent sentinel',);
  return value;
}

/**
 Sets one environment variable for a scope, restoring it after.

 @param name - variable name

 @param value - value to set, or absent to delete it

 @returns disposable restoring the variable

 @example
 ```ts
 using _env = withEnv({ name: PROVIDER_RECORDS_DIR_ENV, value: '/fixture' });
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

//endregion Fixtures

await describe({
  name: 'provider records',
  children: [
    it({
      name: 'writes a creating record, then replaces it with a ready one through a temporary file and rename',
      fn: async () => {
        await using folder = await recordFolder();
        /**
         Opinionated store over the fixture folder.
         */
        const store = createProviderRecordStore({
          dir: folder.path,
          overrides: processOverrides(),
        },);
        /**
         The creating record.
         */
        const creating = baseRecord();
        await store.writeCreating(creating,);
        expect(
          recordOf(await store.read('dev-01',),),
        ).toEqual(creating,);
        expect((await readdir(folder.path,)).filter(function hidden(entry,) {
          return entry.startsWith('.',);
        },),).toEqual([],);
        /**
         The ready record.
         */
        const ready = baseRecord({
          providerName: 'mvm-dev-01',
          state: 'ready',
        },);
        await store.writeReplacing(ready,);
        expect(
          recordOf(await store.read('dev-01',),),
        ).toEqual(ready,);
        /**
         Parsed file text on disk.
         */
        const onDisk: unknown = JSON.parse(await readFile(
          providerRecordPath({
            dir: folder.path,
            name: 'dev-01',
          },),
          'utf8',
        ),);
        if (!isProviderRecord(onDisk,))
          throw new Error('the record file did not hold a provider record',);
        expect(onDisk.providerName,).toBe('mvm-dev-01',);
        expect(onDisk.state,).toBe('ready',);
      },
    },),
    it({
      name: 'keeps the earlier record whole and rejects when the atomic rename fails',
      fn: async () => {
        await using folder = await recordFolder();
        /**
         Store with working renames.
         */
        const store = createProviderRecordStore({
          dir: folder.path,
          overrides: processOverrides(),
        },);
        /**
         The first ready record.
         */
        const original = baseRecord({
          providerName: 'mvm-dev-01',
          state: 'ready',
        },);
        await store.writeCreating(original,);
        await store.writeReplacing(original,);
        /**
         Rename calls this failing store saw.
         */
        const counted = { renames: 0, };
        /**
         Store whose rename always fails.
         */
        const failing = createProviderRecordStore({
          dir: folder.path,
          overrides: {
            ...processOverrides(),
            rename: async function refuseRename(): Promise<void> {
              counted.renames += 1;
              throw new Error('rename refused for the control',);
            },
          },
        },);
        /**
         The replacement that must not land.
         */
        const replacement = baseRecord({
          attempt: 'attempt-2',
          providerName: 'mvm-dev-01-new',
          state: 'ready',
        },);
        /**
         What the failing write threw.
         */
        const outcome = await (async function attemptWrite(): Promise<{
          readonly caught: boolean;
        }> {
          try {
            await failing.writeReplacing(replacement,);
            return { caught: false, };
          }
          catch (error: unknown) {
            if (!(Error.isError(error,)))
              throw error;
            return { caught: true, };
          }
        })();
        expect(outcome.caught,).toBe(true,);
        expect(counted.renames,).toBe(1,);
        expect(recordOf(await store.read('dev-01',),).attempt,).toBe('attempt-1',);
        expect(recordOf(await store.read('dev-01',),).providerName,).toBe('mvm-dev-01',);
        expect((await readdir(folder.path,)).filter(function temporary(entry,) {
          return entry.endsWith('.tmp',);
        },),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a second creating claim for one name and keeps the first record',
      fn: async () => {
        await using folder = await recordFolder();
        /**
         Store over the fixture folder.
         */
        const store = createProviderRecordStore({
          dir: folder.path,
          overrides: processOverrides(),
        },);
        /**
         First claimed record.
         */
        const first = baseRecord({ attempt: 'first', },);
        await store.writeCreating(first,);
        /**
         What the second claim threw.
         */
        const outcome = await (async function attemptClaim(): Promise<{
          readonly caught: unknown;
        }> {
          try {
            await store.writeCreating(baseRecord({ attempt: 'second', },),);
            return { caught: 'none', };
          }
          catch (error: unknown) {
            return { caught: error, };
          }
        })();
        expect(outcome.caught,).toBeInstanceOf(ProviderRecordExistsError,);
        expect(recordOf(await store.read('dev-01',),).attempt,).toBe('first',);
      },
    },),
    it({
      name: 'ignores a dot temporary file and a corrupt record, and the next write removes the temporary file',
      fn: async () => {
        await using folder = await recordFolder();
        await writeFile(
          join(folder.path, '.dev-01.crashed.tmp',),
          'half a record',
        );
        await writeFile(
          join(folder.path, 'dev-02.json',),
          '{ this is not json',
        );
        /**
         Store over the fixture folder.
         */
        const store = createProviderRecordStore({
          dir: folder.path,
          overrides: processOverrides(),
        },);
        expect(await store.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
        expect(await store.read('dev-02',),).toBe(NO_PROVIDER_RECORD,);
        expect(await store.list(),).toEqual([],);
        await store.writeReplacing(baseRecord({
          name: 'dev-01',
          providerName: 'mvm-dev-01',
          state: 'ready',
        },),);
        expect((await readdir(folder.path,)).includes('.dev-01.crashed.tmp',),).toBe(false,);
        expect((await store.list()).map(function nameOf(record,) {
          return record.name;
        },),).toEqual(['dev-01',],);
      },
    },),
    it({
      name: 'tells a live owner from a dead one and a reused process number',
      fn: async () => {
        await using folder = await recordFolder();
        /**
         Store whose process table knows process 42 and this process, both start s1.
         */
        const store = createProviderRecordStore({
          dir: folder.path,
          overrides: processOverrides({
            alive: new Set([process.pid, 42,]),
            starts: new Map([[process.pid, 's1',], [42, 's1',],]),
          },),
        },);
        expect(
          await store.ownerIsAlive(baseRecord({
            pid: 42,
            processStart: 's1',
          },),),
        ).toBe(true,);
        expect(
          await store.ownerIsAlive(baseRecord({
            pid: 42,
            processStart: 's0',
          },),),
        ).toBe(false,);
        expect(
          await store.ownerIsAlive(baseRecord({
            pid: 43,
            processStart: 's1',
          },),),
        ).toBe(false,);
        /**
         Identity answers this process's own number and start.
         */
        const identity = await store.identity();
        expect(identity.pid,).toBe(process.pid,);
        expect(identity.processStart,).toBe('s1',);
      },
    },),
    it({
      name: 'refuses a record path whose name would escape or fails the name rule',
      fn: async () => {
        expect(() => providerRecordPath({
          dir: '/fixture',
          name: '../evil',
        },),).toThrow('invalid VM name',);
        expect(() => providerRecordPath({
          dir: '/fixture',
          name: 'Upper',
        },),).toThrow('invalid VM name',);
      },
    },),
    it({
      name: 'moves the record folder when MVM_PROVIDER_RECORDS_DIR names another',
      fn: async () => {
        using _env = withEnv({
          name: PROVIDER_RECORDS_DIR_ENV,
          value: '/fixture/provider-records',
        },);
        expect(providerRecordsDir(),).toBe('/fixture/provider-records',);
      },
    },),
    it({
      name: 'removes a record and its temporary files, and treats a missing one as removed',
      fn: async () => {
        await using folder = await recordFolder();
        /**
         Store over the fixture folder.
         */
        const store = createProviderRecordStore({
          dir: folder.path,
          overrides: processOverrides(),
        },);
        await store.writeCreating(baseRecord(),);
        await store.remove('dev-01',);
        expect(await store.read('dev-01',),).toBe(NO_PROVIDER_RECORD,);
        await store.remove('dev-01',);
      },
    },),
  ],
},);
