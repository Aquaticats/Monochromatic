/**
 The UTM backend on stand-ins for ssh and the Mac's programs: identity by note
 and UUID, the timeout sentence, real states, leftovers, destroy and delete-after
 agents. No real Mac is reached.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  parseUtmList,
  readHostNotes,
  UtmNoAnswerError,
  utmAgentPlist,
  utmBackend,
  runUtmctl,
  utmDataDir,
} from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.utm-ssh-stand-in.ts',
);

await mkdir(
  join(homedir(), 'temp', 'agent',),
  { recursive: true, },
);
const SHORT_RUNTIME = await mkdtemp(join(
  homedir(),
  'temp',
  'agent',
  'ut-',
),);

/**
 One test world: throwaway root, stand-in ssh state, short runtime.
 */
type World = {
  readonly alias: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds a fresh world folder.
 */
async function makeWorld(): Promise<World> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'utw-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await writeFile(
    join(state, 'mac-host.json',),
    JSON.stringify({ mode: 'ok', },),
  );
  await writeFile(
    join(state, 'hosts.jsonc',),
    JSON.stringify({ hosts: { 'mac-host': { backends: ['utm',], }, }, },),
  );
  await writeFile(
    join(state, 'utm.json',),
    JSON.stringify({ rows: [], silent: false, },),
  );
  return { alias: 'mac-host', root, state, };
}

/**
 Sets the process environment for one world and restores it after.
 */
async function withWorld<T>(
  world: World,
  fn: () => Promise<T>,
): Promise<T> {
  const env: Readonly<Record<string, string>> = {
    MVM_FAKE_HOST_ALIAS: world.alias,
    MVM_FAKE_SSH_DIR: world.state,
    [HOST_ROOT_FOLDER_ENV]: world.root,
    [HOSTS_FILE_ENV]: join(world.state, 'hosts.jsonc',),
    MVM_HOST_COMMAND_TIMEOUT_MS: '400',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '300',
    MVM_HOST_SSH_COMMAND: JSON.stringify([process.execPath, SSH_STAND_IN,],),
    MVM_UTMCTL_COMMAND: JSON.stringify(['utmctl',],),
    MVM_UTMCTL_TIMEOUT_MS: '350',
    MVM_UTM_DATA_DIR: join(world.state, 'utm-data',),
    MVM_UTM_BASE_FOLDER: world.root,
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
  };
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
 Writes UTM's stand-in list.
 */
async function writeUtmRows({
  rows,
  state,
  silent = false,
}: {
  readonly state: string;
  readonly rows: readonly { readonly uuid: string; readonly status: string; readonly name: string; }[];
  readonly silent?: boolean;
},): Promise<void> {
  await writeFile(
    join(state, 'utm.json',),
    JSON.stringify({ rows, silent, },),
  );
}

/**
 Reads the words of each `utmctl` call the stand-in logged.
 */
async function utmctlCalls({ state, }: { readonly state: string; },): Promise<readonly string[][]> {
  try {
    return (await readFile(
      join(state, 'utmctl-calls.jsonl',),
      'utf8',
    )).split('\n',)
      .filter(Boolean,)
      .map(function args(line,) {
        return (JSON.parse(line,) as { readonly args: string[]; }).args;
      },);
  }
  catch {
    return [];
  }
}

/**
 Writes one note file for the Mac host.
 */
async function writeNote({
  root,
  state,
  note,
}: {
  readonly root: string;
  readonly state: string;
  readonly note: Record<string, unknown>;
},): Promise<void> {
  await writeFile(
    join(state, 'notes-seed.json',),
    'ignored',
  );
  await writeFile(
    join(root, 'notes.json',),
    JSON.stringify([note,],),
  );
}

//endregion Fixtures

await describe({
  name: 'the UTM backend on Mac stand-ins',
  concurrency: 1,
  children: [
    it({
      name: 'matches a machine only by the UUID in its note, never by a fitting name',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await mkdir(join(world.root, 'mac-1-attempt',), { recursive: true, },);
          await writeNote({
            note: {
              attempt: 'a-1',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-25T20:00:00.000Z',
              folder: join(world.root, 'mac-1-attempt',),
              machineId: 'UUID-NOTE',
              name: 'mac-1',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          });
          await writeUtmRows({
            rows: [
              { name: 'mvm-mac-1', status: 'started', uuid: 'UUID-OTHER', },
              { name: 'mvm-mac-1', status: 'started', uuid: 'UUID-NOTE', },
            ],
            state: world.state,
          });
          await utmBackend.destroy({ by: 'name', word: 'mac-1', },);
          const calls = await utmctlCalls({ state: world.state, },);
          expect(calls.some(function onOther(args,) {
            return args.includes('UUID-OTHER',);
          },),).toBe(false,);
          expect(calls.some(function onNote(args,) {
            return (args[0] === 'delete') && args.includes('UUID-NOTE',);
          },),).toBe(true,);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(0,);
        },);
      },
    },),
    it({
      name: 'refuses a name no note carries though UTM lists a machine with that name',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeUtmRows({
            rows: [{ name: 'mvm-ghost', status: 'stopped', uuid: 'UUID-GHOST', },],
            state: world.state,
          });
          let refused: unknown;
          try {
            await utmBackend.destroy({ by: 'name', word: 'ghost', },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('nothing is ended',);
          const calls = await utmctlCalls({ state: world.state, },);
          expect(calls.some(function acts(args,) {
            return (args[0] === 'stop') || (args[0] === 'delete');
          },),).toBe(false,);
        },);
      },
    },),
    it({
      name: 'names the timeout sentence once, retries nothing and never closes UTM',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeFile(
            join(world.state, 'mac-host.json',),
            JSON.stringify({ mode: 'silent', },),
          );
          let refused: unknown;
          try {
            await runUtmctl({ alias: world.alias, args: ['list',], },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(refused instanceof UtmNoAnswerError,).toBe(true,);
          expect(String(refused,),).toContain('UTM does not answer; a question may stand at the Mac\'s screen',);
          const calls = await readFile(join(world.state, 'calls.jsonl',), 'utf8');
          expect(calls.split('\n',)
            .filter(Boolean,),).toHaveLength(1,);
          expect(calls,).not.toContain('quit',);
        },);
      },
    },),
    it({
      name: 'reports the real states of noted machines and leaves out notes without a UUID',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await mkdir(join(world.root, 'mac-1-attempt',), { recursive: true, },);
          await mkdir(join(world.root, 'mac-2-attempt',), { recursive: true, },);
          await writeFile(
            join(world.root, 'notes.json',),
            JSON.stringify([
              {
                attempt: 'a-1',
                backend: 'utm',
                computer: 'test',
                createdAt: '2026-12-25T20:00:00.000Z',
                folder: join(world.root, 'mac-1-attempt',),
                machineId: 'UUID-1',
                name: 'mac-1',
                pid: 1,
                state: 'ready',
              },
              {
                attempt: 'a-2',
                backend: 'utm',
                computer: 'test',
                createdAt: '2026-12-25T20:00:00.000Z',
                folder: join(world.root, 'mac-2-attempt',),
                machineId: 'UUID-2',
                name: 'mac-2',
                pid: 1,
                state: 'ready',
              },
              {
                attempt: 'a-3',
                backend: 'utm',
                computer: 'test',
                createdAt: '2026-12-25T20:00:00.000Z',
                folder: join(world.root, 'mac-3-attempt',),
                name: 'mac-3',
                pid: 1,
                state: 'making',
              },
            ],),
          );
          await writeUtmRows({
            rows: [
              { name: 'mvm-mac-1', status: 'started', uuid: 'UUID-1', },
              { name: 'mvm-mac-2', status: 'stopped', uuid: 'UUID-2', },
            ],
            state: world.state,
          });
          const raw = await runUtmctl({ alias: world.alias, args: ['list',], },);
          expect(JSON.stringify(raw.stdout),).toContain('UUID-1',);
          const rows = await utmBackend.list({ host: world.alias, },);
          expect(rows.map(function stateOf(row,) {
            return row.state;
          },),).toEqual(['running', 'stopped', 'making',],);
        },);
      },
    },),
    it({
      name: 'names leftovers without the base and removes nothing',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await mkdir(join(world.root, 'base',), { recursive: true, },);
          await mkdir(join(world.root, 'stray-attempt',), { recursive: true, },);
          await writeFile(join(world.root, 'notes.json',), '[]',);
          const left = await utmBackend.leftovers({ host: world.alias, },);
          expect(left.map(function name(entry,) {
            return entry.name;
          },),).toEqual(['stray-attempt',],);
        },);
      },
    },),
    it({
      name: 'keeps the note when the entry or folder remains after ending',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await mkdir(join(world.root, 'mac-1-attempt',), { recursive: true, },);
          await writeNote({
            note: {
              attempt: 'a-1',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-25T20:00:00.000Z',
              folder: join(world.root, 'mac-1-attempt',),
              machineId: 'UUID-1',
              name: 'mac-1',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          });
          await writeUtmRows({
            rows: [{ name: 'mvm-mac-1', status: 'stopped', uuid: 'UUID-1', },],
            state: world.state,
          });
          let refused: unknown;
          try {
            await utmBackend.destroy({ by: 'name', word: 'mac-1', },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('the note stays',);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
        },);
      },
    },),
    it({
      name: 'parses UTM list rows',
      fn: async () => {
        const rows = parseUtmList('UUID Status Name\nA4677F4C-4705-4B34-ABF3-E8FBE2F5377B stopped  mvm-probe\n',);
        expect(rows,).toEqual([{
          name: 'mvm-probe',
          status: 'stopped',
          uuid: 'A4677F4C-4705-4B34-ABF3-E8FBE2F5377B',
        },],);
      },
    },),
    it({
      name: 'writes delete-after agents that name utmctl itself and no wrapper',
      fn: async () => {
        const plist = utmAgentPlist({
          args: ['stop', 'UUID-1',],
          at: new Date(2026, 11, 25, 21, 30,),
          label: 'com.mvm.utm.stop.UUID-1',
        },);
        expect(plist,).toContain('<string>/opt/homebrew/bin/utmctl</string>',);
        expect(plist,).toContain('<string>stop</string>',);
        expect(plist,).toContain('<key>StartCalendarInterval</key>',);
        expect(plist,).not.toContain('sh',);
      },
    },),
    it({
      name: 'keeps UTM data under the configured folder',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          expect(utmDataDir(),).toBe(join(world.state, 'utm-data',),);
        },);
      },
    },),
  ],
},);
