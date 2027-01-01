/**
 The base's secrets and the delete-after deadline of macOS machines on Mac
 stand-ins: key files readable by the account alone, no secret in output, log
 lines or error messages, a key of its own per machine, delete-after counted
 from the Mac's clock with the guest shut down from inside first, and a helper
 gone before its time ended by the next `mvm list`. No real Mac is reached.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  stat,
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
  ensureMacosBaseKey,
  ensureMacosBasePassword,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  MACOS_BASE_BUNDLE_ENV,
  MACOS_LEASES_PATH_ENV,
  readHostNotes,
  utmBackend,
} from '../../../dist/final/node/index.mjs';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 Stand-in ssh program for the Mac.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.utm-ssh-stand-in.ts',
);

/**
 Stand-in ssh program for a guest.
 */
const GUEST_SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.macos-guest-ssh-stand-in.ts',
);

await mkdir(
  join(homedir(), 'temp', 'agent',),
  { recursive: true, },
);

/**
 Runtime folder for host stand-ins.
 */
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

/**
 Base key sentinel that must never leave the key and password files.
 */
const BASE_KEY_SECRET = 'BASE-GUEST-KEY-SECRET-a41f';

/**
 Base password sentinel that must never leave the key and password files.
 */
const BASE_PASSWORD_SECRET = 'BASE-GUEST-PASSWORD-SECRET-b73c';

/**
 The stand-in Mac's clock moment, 2026-01-01T12:00:59Z.
 */
const MAC_CLOCK_SECONDS = 1_767_268_859;

/**
 Seconds in the delete-after time asked in these tests.
 */
const DELETE_AFTER_SECONDS = 300;

/**
 One test world: throwaway root, stand-in ssh state, base bundle with access
 files and a lease file.
 */
type World = {
  readonly alias: string;
  readonly baseBundle: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds a world with a kept base bundle and sentinel secrets.
 */
async function makeWorld(): Promise<World> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'mkw-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  const baseFolder = join(folder, 'macos-base',);
  const baseBundle = join(baseFolder, 'base.utm',);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await mkdir(join(baseBundle, 'Data',), { recursive: true, },);
  await mkdir(join(baseFolder, 'access',), { recursive: true, },);
  await writeFile(join(baseBundle, 'config.plist',), 'BASE-CONFIG\n',);
  await writeFile(join(baseBundle, 'Data', 'disk.img',), 'BASE-DISK\n',);
  await writeFile(join(baseFolder, 'access', 'guest_key',), BASE_KEY_SECRET, { mode: 0o600, },);
  await writeFile(join(baseFolder, 'access', 'guestpass.txt',), BASE_PASSWORD_SECRET, { mode: 0o600, },);
  await writeFile(join(state, 'dhcpd_leases',), '',);
  await writeFile(join(state, 'mac-host.json',), JSON.stringify({ mode: 'ok', },),);
  await writeFile(join(state, 'hosts.jsonc',), JSON.stringify({ hosts: { 'mac-host': { backends: ['utm',], }, }, },),);
  await writeFile(join(state, 'utm.json',), JSON.stringify({ rows: [], silent: false, },),);
  return {
    alias: 'mac-host',
    baseBundle,
    root,
    state,
  };
}

/**
 Sets the process environment for one world and restores it after.
 */
async function withWorld<T>(world: World, fn: () => Promise<T>,): Promise<T> {
  const env: Readonly<Record<string, string>> = {
    MVM_FAKE_HOST_ALIAS: world.alias,
    MVM_FAKE_SSH_DIR: world.state,
    [HOST_ROOT_FOLDER_ENV]: world.root,
    [HOSTS_FILE_ENV]: join(world.state, 'hosts.jsonc',),
    // Every stand-in here answers, so a busy test machine gets all the time it takes.
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '300',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    MVM_UTMCTL_COMMAND: JSON.stringify(['utmctl',],),
    MVM_UTMCTL_TIMEOUT_MS: '30000',
    MVM_UTM_DATA_DIR: join(world.state, 'utm-data',),
    [MACOS_BASE_BUNDLE_ENV]: world.baseBundle,
    [MACOS_LEASES_PATH_ENV]: join(world.state, 'dhcpd_leases',),
    MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
    MVM_UTM_MACOS_SHUTDOWN_WAIT_MS: '200',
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
 Reads the lines of a JSONL state file.
 */
async function readCalls({ file, state, }: {
  readonly file: string;
  readonly state: string;
},): Promise<readonly string[]> {
  try {
    return (await readFile(join(state, file,), 'utf8',)).split('\n',).filter(Boolean,);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Whether a path stands.
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Creates one macOS machine in the world.
 */
async function createMachine({
  deleteAfter,
  name,
  world,
}: {
  readonly deleteAfter?: string;
  readonly name: string;
  readonly world: World;
},): Promise<void> {
  await utmBackend.create({
    ...(deleteAfter === undefined ? {} : { deleteAfter, }),
    host: world.alias,
    image: 'macos',
    memoryGiB: 4,
    name,
    vcpus: 2,
  },);
}

/**
 Mode bits of a file.
 */
async function modeOf(path: string,): Promise<number> {
  return (await stat(path,)).mode & 0o777;
}

//endregion Fixtures

await describe({
  name: 'the macOS base secrets and delete-after on Mac stand-ins',
  concurrency: 1,
  children: [
    it({
      name: 'keeps the base key, base password and machine key at mode 0600',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'mac-mode', world, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const uuid = notes[0]?.machineId ?? '';
          /**
           Folder holding this machine's own keypair.
           */
          const machineKeyFolder = join(world.state, 'utm-data', 'keys', uuid,);
          /**
           Mode of the machine's own private key.
           */
          const machineKeyMode = await modeOf(join(machineKeyFolder, 'id_ed25519',),);
          expect(machineKeyMode,).toBe(0o600,);
          await utmBackend.destroy({ by: 'name', word: 'mac-mode', },);
          /**
           The base key and base password paths on this computer, which stay
           after the machine and its key folder are gone.
           */
          const secretPaths = [
            join(world.state, 'utm-data', 'macos-base', 'guest_key',),
            join(world.state, 'utm-data', 'macos-base', 'guestpass.txt',),
          ];
          const modes = await Promise.all(secretPaths.map(function modeAt(path,) {
            return modeOf(path,);
          },),);
          expect(modes,).toEqual([0o600, 0o600,],);
          expect(await pathStands(machineKeyFolder,),).toBe(false,);
        },);
      },
    },),
    it({
      name: 'keeps the base key and password out of output, log lines and error messages',
      fn: async ctx => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Spies over the console and the two streams, read afterwards for every
           byte written while a machine is made and ended.
           */
          const consoleSpies = (['log', 'info', 'warn', 'error', 'debug',] as const)
            .map(function spyOn(method,) {
              return ctx.sinon.spy(console, method,);
            },);
          /**
           Spy over standard output.
           */
          const outSpy = ctx.sinon.spy(process.stdout, 'write',);
          /**
           Spy over standard error.
           */
          const errSpy = ctx.sinon.spy(process.stderr, 'write',);
          await createMachine({ deleteAfter: '5m', name: 'mac-secret', world, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          await utmBackend.destroy({ by: 'name', word: 'mac-secret', },);
          await writeFile(join(world.state, 'fail-key-install',), '1',);
          let caught: unknown;
          try {
            await createMachine({ name: 'mac-fail', world, },);
          }
          catch (error: unknown) {
            caught = error;
          }
          /**
           Every piece the spies saw, console arguments and stream chunks.
           */
          const captured: string[] = [];
          for (const spy of consoleSpies) {
            for (const call of spy.args) {
              captured.push(call.map(String,).join(' ',),);
            }
          }
          for (const spy of [outSpy, errSpy,]) {
            for (const call of spy.args) {
              captured.push(String(call[0],),);
            }
          }
          const all = `${captured.join('\n',)}\n${String(caught,)}`;
          expect(String(caught,),).toContain('failed',);
          expect(all,).not.toContain(BASE_KEY_SECRET,);
          expect(all,).not.toContain(BASE_PASSWORD_SECRET,);
          expect(notes[0]?.state,).toBe('ready',);
        },);
      },
    },),
    it({
      name: 'gives each machine a key of its own, apart from the base key',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'mac-one', world, },);
          await createMachine({ name: 'mac-two', world, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const uuids = notes.map(function idOf(note,) {
            return note.machineId ?? '';
          },);
          expect(uuids,).toHaveLength(2,);
          const keys = await Promise.all(uuids.map(async function keyOf(uuid,) {
            return await readFile(join(world.state, 'utm-data', 'keys', uuid, 'id_ed25519',), 'utf8',);
          },));
          const publics = await Promise.all(uuids.map(async function pubOf(uuid,) {
            return (await readFile(join(world.state, 'utm-data', 'keys', uuid, 'id_ed25519.pub',), 'utf8',)).trim();
          },));
          expect(keys[0],).not.toBe(keys[1],);
          expect(publics[0],).not.toBe(publics[1],);
          expect(keys.join('',),).not.toContain(BASE_KEY_SECRET,);
          const guestCalls = await readCalls({ file: 'guest-ssh-calls.jsonl', state: world.state, },);
          const installs = guestCalls.filter(function install(line,) {
            return line.includes('KEY_INSTALLED',);
          },);
          expect(installs,).toHaveLength(2,);
          expect(installs[0],).not.toBe(installs[1],);
          await utmBackend.destroy({ by: 'name', word: 'mac-one', },);
          await utmBackend.destroy({ by: 'name', word: 'mac-two', },);
        },);
      },
    },),
    it({
      name: 'counts delete-after from the Mac clock and shuts the guest down from inside first',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeFile(
            join(world.state, 'date.json',),
            JSON.stringify({ epochSeconds: MAC_CLOCK_SECONDS, offsetSeconds: 0, },),
          );
          await createMachine({ deleteAfter: '5m', name: 'mac-deadline', world, },);
          const helperCalls = await readCalls({ file: 'helper-calls.jsonl', state: world.state, },);
          const runCall = helperCalls.find(function run(line,) {
            return line.startsWith('run ',);
          },) ?? '';
          /**
           Words the helper was started with.
           */
          const runWords = runCall.split(' ',);
          expect(runWords[0],).toBe('run',);
          expect(runWords[1],).toContain('mac-deadline',);
          expect(runWords[2],).toBe(String(MAC_CLOCK_SECONDS + DELETE_AFTER_SECONDS,),);
          await utmBackend.destroy({ by: 'name', word: 'mac-deadline', },);
          const guestCalls = await readCalls({ file: 'guest-ssh-calls.jsonl', state: world.state, },);
          expect(guestCalls.some(function shutdown(line,) {
            return line.includes('shutdown',);
          },),).toBe(true,);
        },);
      },
    },),
    it({
      name: 'treats only a missing local base secret file as not there',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await mkdir(join(world.state, 'utm-data', 'macos-base', 'guest_key',), { recursive: true, },);
          let caught: unknown;
          try {
            await ensureMacosBaseKey({ alias: world.alias, baseBundle: world.baseBundle, },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('EISDIR',);
        },);
      },
    },),
    it({
      name: 'renews the local base copies when the base is another one',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Local copy of the base key.
           */
          const localKey = join(world.state, 'utm-data', 'macos-base', 'guest_key',);
          await ensureMacosBaseKey({ alias: world.alias, baseBundle: world.baseBundle, },);
          expect(await readFile(localKey, 'utf8',),).toBe(`${BASE_KEY_SECRET}\n`,);
          /**
           Local copy of the base's guest password.
           */
          const localPassword = await ensureMacosBasePassword({ alias: world.alias, baseBundle: world.baseBundle, },);
          expect(await readFile(localPassword, 'utf8',),).toBe(`${BASE_PASSWORD_SECRET}\n`,);
          /**
           Another kept base with a new key and a new password.
           */
          const otherBase = join(world.state, 'other-base', 'base.utm',);
          await mkdir(join(otherBase, 'Data',), { recursive: true, },);
          await mkdir(join(world.state, 'other-base', 'access',), { recursive: true, },);
          await writeFile(join(otherBase, 'config.plist',), 'OTHER-CONFIG\n',);
          await writeFile(join(otherBase, 'Data', 'disk.img',), 'OTHER-DISK\n',);
          await writeFile(join(world.state, 'other-base', 'access', 'guest_key',), 'OTHER-BASE-KEY\n', { mode: 0o600, },);
          await writeFile(join(world.state, 'other-base', 'access', 'guestpass.txt',), 'OTHER-BASE-PASSWORD\n', { mode: 0o600, },);
          await ensureMacosBaseKey({ alias: world.alias, baseBundle: otherBase, },);
          expect(await readFile(localKey, 'utf8',),).toBe('OTHER-BASE-KEY\n',);
          // Each file has a mark of its own: the renewed key says nothing about the password.
          await ensureMacosBasePassword({ alias: world.alias, baseBundle: otherBase, },);
          expect(await readFile(localPassword, 'utf8',),).toBe('OTHER-BASE-PASSWORD\n',);
        },);
      },
    },),
    it({
      name: 'ends a machine whose helper is gone before its time on the next list',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeFile(
            join(world.state, 'date.json',),
            JSON.stringify({ epochSeconds: MAC_CLOCK_SECONDS, offsetSeconds: 0, },),
          );
          await createMachine({ deleteAfter: '5m', name: 'mac-gone', world, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const folder = notes[0]?.folder ?? '';
          const helperPid = Number((await readFile(join(folder, 'guest-process',), 'utf8',)).split('\t',)[0],);
          await writeFile(join(folder, 'guest-process',), '999999\tThu Dec 25 21:00:00 2026\n',);
          const rows = await utmBackend.list({ host: world.alias, },);
          expect(rows.map(function name(row,) {
            return row.name;
          },),).not.toContain('mac-gone',);
          expect(await pathStands(folder,),).toBe(false,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(0,);
          try {
            process.kill(helperPid, 'SIGTERM',);
          }
          catch (error: unknown) {
            if (!Error.isError(error,))
              throw error;
          }
        },);
      },
    },),
  ],
},);
