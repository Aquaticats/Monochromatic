/**
 Host machine lifetime: notes that stay ready, clean-up before a reused name,
 one state question per host, and a hold published without replacing.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  acquireHostHold,
  beginHostMachine,
  createHostFileExclusively,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  hostBackend,
  hostHoldPath,
  makerProcessPath,
  NO_MAKER_PROCESS,
  parseHostNotes,
  readMakerProcess,
  readHostNotes,
  releaseHostHold,
  type HostNote,
} from '../../../dist/final/node/index.mjs';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.ssh-stand-in.ts',
);

/**
 Short runtime folder a hold socket path fits in.
 */
await mkdir(
  join(homedir(), 'temp', 'agent',),
  { recursive: true, },
);
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

/**
 Builds stand-in environment for one alias and host root.
 */
function envOf({
  alias,
  root,
  state,
}: {
  readonly alias: string;
  readonly root: string;
  readonly state: string;
},): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_HOST_ALIAS: alias,
    MVM_FAKE_SSH_DIR: state,
    [HOST_ROOT_FOLDER_ENV]: root,
    [HOSTS_FILE_ENV]: join(state, 'hosts.jsonc',),
    // Every host here answers: long, so that a busy computer under the test is never taken for a silent host.
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
  };
}

/**
 Installs environment variables for the callback and restores them after.
 */
async function withEnv<T>(
  env: Readonly<Record<string, string>>,
  fn: () => Promise<T>,
): Promise<T> {
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(env,)) {
    prior.set(key, process.env[key] ?? '',);
    process.env[key] = value;
  }
  using _restore = {
    [Symbol.dispose]() {
      for (const [key, value,] of prior) {
        if (value === '')
          Reflect.deleteProperty(process.env, key,);
        else
          process.env[key] = value;
      }
    },
  };
  return await fn();
}

/**
 Makes a host root and ssh state folder and writes one host's world and hosts
 file entry.
 */
async function prepareHost({
  alias,
  backends,
  root,
  state,
}: {
  readonly alias: string;
  readonly backends: readonly string[];
  readonly root: string;
  readonly state: string;
},): Promise<void> {
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await writeFile(
    join(state, `${alias}.json`,),
    JSON.stringify({ mode: 'ok', },),
  );
  const hostsPath = join(state, 'hosts.jsonc',);
  const existing = await (async function readExisting(): Promise<{ hosts: Record<string, { backends: string[]; }>; }> {
    try {
      const parsed: unknown = JSON.parse(await readFile(hostsPath, 'utf8',),);
      if (((typeof parsed) === 'object') && (parsed !== null) && ('hosts' in parsed)
        && ((typeof parsed.hosts) === 'object') && (parsed.hosts !== null)
        && (!Array.isArray(parsed.hosts,)))
        return { hosts: parsed.hosts as Record<string, { backends: string[]; }>, };
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    return { hosts: {}, };
  })();
  existing.hosts[alias] = { backends: [...backends,], };
  await writeFile(hostsPath, JSON.stringify(existing,),);
}

/**
 Writes notes to a host root through the stand-in ssh.
 */
async function writeNotes({
  notes,
  root,
}: {
  readonly notes: readonly HostNote[];
  readonly root: string;
}): Promise<void> {
  await writeFile(
    join(root, 'notes.json',),
    JSON.stringify(notes,),
  );
}

/**
 Builds one note.
 */
function noteOf({
  attempt = 'attempt-1',
  computer = 'test-computer',
  folder = '/Volumes/MacData/mvm/mac-1-attempt-1',
  machineId = 'machine-1',
  name = 'mac-1',
  state = 'ready',
}: {
  readonly attempt?: string;
  readonly computer?: string;
  readonly folder?: string;
  readonly machineId?: string;
  readonly name?: string;
  readonly state?: 'making' | 'ready';
},): HostNote {
  const base = {
    attempt,
    backend: 'utm',
    computer,
    createdAt: '2026-12-25T20:00:00.000Z',
    folder,
    name,
    pid: 1,
  };
  return state === 'making'
    ? { ...base, state, }
    : { ...base, machineId, state, };
}

/**
 One ready setup shared by machine tests.
 */
async function machineWorld(): Promise<{
  readonly folder: string;
  readonly root: string;
  readonly state: string;
}> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'mh-test-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  await prepareHost({ alias: 'mac-host', backends: ['utm',], root, state, },);
  return { folder, root, state, };
}

//endregion Fixtures

await describe({
  name: 'machine notes, clean-up, states and holds',
  concurrency: 1,
  children: [
    it({
      name: 'keeps a ready note with attempt and machine identifier for its whole life',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          let seenAttempt = '';
          const made = await beginHostMachine({
            backend: 'utm',
            endMachine: async function endMachine() {
              return { gone: true, };
            },
            folder: '/Volumes/MacData/mvm/mac-1',
            memoryGiB: 1,
            name: 'mac-1',
            maker: async function maker(place,) {
              seenAttempt = place.note.attempt;
              expect(place.note.state,).toBe('making',);
              expect(place.note.machineId,).toBeUndefined();
              return {
                created: { sizeLine: 'made', },
                machineId: 'vm-42',
              };
            },
          },);
          expect(made.machineId,).toBe('vm-42',);
          const notes = await readHostNotes({ alias: 'mac-host', os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          expect(notes[0]?.attempt,).toBe(seenAttempt,);
          if (notes[0]?.state === 'ready')
            expect(notes[0].machineId,).toBe('vm-42',);
        },);
      },
    },),
    it({
      name: 'writes the checkout that made the note into the note',
      fn: async () => {
        const { folder, root, state, } = await machineWorld();
        /**
         Checkout folder holding the repository marker above the working folder.
         */
        const checkout = join(folder, 'checkout',);
        /**
         Folder inside the checkout the process runs from.
         */
        const nested = join(checkout, 'inner',);
        await mkdir(nested, { recursive: true, },);
        await writeFile(join(checkout, 'chromapm.lock.json',), '{}',);
        /**
         Resolved path of the checkout, as the note records it.
         */
        const resolvedCheckout = await realpath(checkout,);
        /**
         Working folder before the test changes it.
         */
        const previous = process.cwd();
        process.chdir(nested,);
        using _cwd = {
          [Symbol.dispose]() {
            process.chdir(previous,);
          },
        };
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          await beginHostMachine({
            backend: 'utm',
            endMachine: async function endMachine() {
              return { gone: true, };
            },
            folder: '/Volumes/MacData/mvm/mac-1',
            memoryGiB: 1,
            name: 'mac-1',
            maker: async function maker() {
              return {
                created: { sizeLine: 'made', },
                machineId: 'vm-42',
              };
            },
          },);
          /**
           Notes standing on the host after the create.
           */
          const notes = await readHostNotes({ alias: 'mac-host', os: 'macos', },);
          expect(notes[0]?.checkout,).toBe(resolvedCheckout,);
        },);
      },
    },),
    it({
      name: 'refuses a ready note of a live process with the same name',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          const ready = noteOf({ name: 'mac-1', },);
          await writeNotes({ notes: [ready,], root, },);
          let ended = 0;
          let made = 0;
          let refused: unknown;
          try {
            await beginHostMachine({
              backend: 'utm',
              endMachine: async function endMachine() {
                ended += 1;
                return { gone: true, };
              },
              folder: '/Volumes/MacData/mvm/mac-1',
              memoryGiB: 1,
              name: 'mac-1',
              maker: async function maker() {
                made += 1;
                return { created: { sizeLine: 'no', }, machineId: 'vm-no', };
              },
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('mac-1',);
          expect(String(refused,),).toContain('in use',);
          expect(ended,).toBe(0,);
          expect(made,).toBe(0,);
          const notes = await readHostNotes({ alias: 'mac-host', os: 'macos', },);
          expect(notes,).toEqual([ready,],);
        },);
      },
    },),
    it({
      name: 'ends what an unfinished note names first, refusing when something is left',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          const making = noteOf({ name: 'mac-1', state: 'making', },);
          await writeNotes({ notes: [making,], root, },);
          let gotAttempt = '';
          let gotState = '';
          let refused: unknown;
          try {
            await beginHostMachine({
              backend: 'utm',
              endMachine: async function endMachine({ note, },) {
                gotAttempt = note.attempt;
                gotState = note.state;
                return { gone: false, left: 'half-made VM vm-123', };
              },
              folder: '/Volumes/MacData/mvm/mac-1',
              memoryGiB: 1,
              name: 'mac-1',
              maker: async function maker() {
                return { created: { sizeLine: 'no', }, machineId: 'vm-no', };
              },
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(gotAttempt,).toBe(making.attempt,);
          expect(gotState,).toBe('making',);
          expect(String(refused,),).toContain('half-made VM vm-123',);
          expect(String(refused,),).toContain('note stays',);
          const still = await readHostNotes({ alias: 'mac-host', os: 'macos', },);
          expect(still,).toEqual([making,],);
          const made = await beginHostMachine({
            backend: 'utm',
            endMachine: async function endMachine() {
              return { gone: true, };
            },
            folder: '/Volumes/MacData/mvm/mac-1',
            memoryGiB: 1,
            name: 'mac-1',
            maker: async function maker() {
              return { created: { sizeLine: 'made', }, machineId: 'vm-9', };
            },
          },);
          expect(made.machineId,).toBe('vm-9',);
          const notes = await readHostNotes({ alias: 'mac-host', os: 'macos', },);
          expect(notes[0]?.attempt,).not.toBe(making.attempt,);
          expect(notes[0]?.state,).toBe('ready',);
        },);
      },
    },),
    it({
      name: 'rejects a ready note without a machine identifier',
      fn: async () => {
        expect(function parseWithoutId() {
          return parseHostNotes(JSON.stringify([{
            attempt: 'a',
            backend: 'utm',
            computer: 'c',
            createdAt: 't',
            name: 'n',
            pid: 1,
            state: 'ready',
          },],),);
        },).toThrow();
      },
    },),
    it({
      name: 'asks the backend once per host for the states its notes name',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          const notes = [
            noteOf({ attempt: 'attempt-1', name: 'mac-1', },),
            noteOf({ attempt: 'attempt-2', name: 'mac-2', },),
          ];
          await writeNotes({ notes, root, },);
          let calls = 0;
          let asked = 0;
          const backend = hostBackend({
            backend: 'utm',
            operations: {
              machineStates: async function machineStates({ notes: named, },) {
                calls += 1;
                asked = named.length;
                return named.map(function ended(note,) {
                  return {
                    attempt: note.attempt,
                    state: 'ended' as const,
                  };
                },);
              },
            },
          },);
          const rows = await backend.list({ host: 'mac-host', },);
          expect(calls,).toBe(1,);
          expect(asked,).toBe(2,);
          expect(rows.map(function displayed(row,) {
            return row.state;
          },),).toEqual(['ended', 'ended',],);
        },);
      },
    },),
    it({
      name: 'a listing clears a ready note whose machine the host no longer lists',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          const ready = noteOf({ name: 'mac-1', },);
          await writeNotes({ notes: [ready,], root, },);
          const backend = hostBackend({
            backend: 'utm',
            operations: {
              endMachine: async function endMachine({ note, },) {
                expect(note.attempt,).toBe(ready.attempt,);
                return { gone: true, };
              },
              machineStates: async function machineStates({ notes, },) {
                return notes.map(function ended(note,) {
                  return {
                    attempt: note.attempt,
                    state: 'ended' as const,
                  };
                },);
              },
            },
          },);
          const rows = await backend.list({ host: 'mac-host', },);
          expect(rows,).toEqual([],);
          expect(await readHostNotes({ alias: 'mac-host', os: 'macos', },),).toEqual([],);
        },);
      },
    },),
    it({
      name: 'a create of a name clears a ready note whose machine the host no longer lists',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          const ready = noteOf({ name: 'mac-1', },);
          await writeNotes({ notes: [ready,], root, },);
          let asked = 0;
          let ended = 0;
          const made = await beginHostMachine({
            askStates: async function askStates({ notes, },) {
              asked += 1;
              return notes.map(function endedNote(note,) {
                return {
                  attempt: note.attempt,
                  state: 'ended' as const,
                };
              },);
            },
            backend: 'utm',
            endMachine: async function endMachine() {
              ended += 1;
              return { gone: true, };
            },
            folder: '/Volumes/MacData/mvm/mac-1',
            memoryGiB: 1,
            name: 'mac-1',
            maker: async function maker() {
              return {
                created: { sizeLine: 'made', },
                machineId: 'vm-9',
              };
            },
          },);
          expect(asked,).toBe(1,);
          expect(ended,).toBe(1,);
          expect(made.machineId,).toBe('vm-9',);
          const notes = await readHostNotes({ alias: 'mac-host', os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.attempt,).not.toBe(ready.attempt,);
          expect(notes[0]?.state,).toBe('ready',);
        },);
      },
    },),
    it({
      name: 'reads the maker process record from the attempt folder and answers none when absent',
      fn: async () => {
        const { root, state, } = await machineWorld();
        const folder = join(root, 'mac-1-attempt',);
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          expect(await readMakerProcess({ alias: 'mac-host', folder, os: 'macos', },),).toBe(NO_MAKER_PROCESS,);
          await mkdir(folder, { recursive: true, },);
          await writeFile(makerProcessPath(folder,), '4242\tThu Dec 25 21:00:00 2026\n',);
          expect(await readMakerProcess({ alias: 'mac-host', folder, os: 'macos', },),).toEqual({
            pid: 4_242,
            startedAt: 'Thu Dec 25 21:00:00 2026',
          },);
        },);
      },
    },),
    it({
      name: 'publishes the hold without replacing and leaves no temporary file',
      fn: async () => {
        const { root, state, } = await machineWorld();
        const path = join(root, 'hold.json',);
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          expect(await createHostFileExclusively({
            alias: 'mac-host',
            os: 'macos',
            path,
            text: 'first',
          },),).toBe(true,);
          expect(await createHostFileExclusively({
            alias: 'mac-host',
            os: 'macos',
            path,
            text: 'second',
          },),).toBe(false,);
          expect(await readFile(path, 'utf8',),).toBe('first',);
          const entries = await readdir(root,);
          expect(entries.filter(function temp(name,) {
            return name.endsWith('.tmp',);
          },),).toEqual([],);
        },);
        const windowsRoot = join(root, 'windows',);
        await mkdir(windowsRoot, { recursive: true, },);
        const winPath = join(windowsRoot, 'hold.json',);
        await withEnv(envOf({ alias: 'win-host', root: windowsRoot, state, },), async () => {
          expect(await createHostFileExclusively({
            alias: 'win-host',
            os: 'windows',
            path: winPath,
            text: 'first',
          },),).toBe(true,);
          expect(await createHostFileExclusively({
            alias: 'win-host',
            os: 'windows',
            path: winPath,
            text: 'second',
          },),).toBe(false,);
          expect(await readFile(winPath, 'utf8',),).toBe('first',);
        },);
      },
    },),
    it({
      name: 'waits once a second in a loop and names the holder process, computer, time and file',
      fn: async () => {
        const { root, state, } = await machineWorld();
        await withEnv(envOf({ alias: 'mac-host', root, state, },), async () => {
          await acquireHostHold({ alias: 'mac-host', os: 'macos', waitMs: 1_000, },);
          const holdPath = hostHoldPath('macos',);
          const holder: unknown = JSON.parse(await readFile(holdPath, 'utf8',),);
          const record = holder as {
            readonly attempt: string;
            readonly computer: string;
            readonly createdAt: number;
            readonly pid: number;
          };
          const callsPath = join(state, 'calls.jsonl',);
          const before = (await readFile(callsPath, 'utf8',))
            .split('\n',)
            .filter(Boolean,).length;
          const startedAt = Date.now();
          let refused: unknown;
          try {
            await acquireHostHold({ alias: 'mac-host', os: 'macos', waitMs: 2_200, },);
          }
          catch (error: unknown) {
            refused = error;
          }
          const elapsed = Date.now() - startedAt;
          const after = (await readFile(callsPath, 'utf8',))
            .split('\n',)
            .filter(Boolean,).length;
          expect(String(refused,),).toContain(String(record.pid,),);
          expect(String(refused,),).toContain(record.computer,);
          expect(String(refused,),).toContain(new Date(record.createdAt,).toISOString(),);
          expect(String(refused,),).toContain(holdPath,);
          expect(elapsed,).toBeGreaterThanOrEqual(2_000,);
          expect(after - before,).toBeLessThanOrEqual(18,);
          await releaseHostHold({ alias: 'mac-host', os: 'macos', },);
        },);
      },
    },),
  ],
},);
