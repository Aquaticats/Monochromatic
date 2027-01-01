/**
 The macOS machines of the UTM backend on stand-ins for ssh and the Mac's
 programs: the helper built once and rebuilt when older than its source, create
 from the kept base without writing the base, list, exec, push, pull, destroy
 with the guest shutdown first, delete-after, and clean-up of a cut-off create.
 No real Mac is reached.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  stat,
  utimes,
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
  ensureMacosGuestHelper,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  isMacosNote,
  MACOS_BASE_BUNDLE_ENV,
  MACOS_LEASES_PATH_ENV,
  MACOS_SCREENSHOT_WAIT_ENV,
  macosBaseBundle,
  macosHelperBinary,
  macosHelperFolder,
  macosHelperProcessPath,
  macosMachineSize,
  MACOS_GUEST_HELPER_ENTITLEMENTS,
  MACOS_GUEST_HELPER_SWIFT_SOURCE,
  MACOS_MAX_MEMORY_GIB,
  MACOS_MAX_VCPUS,
  readHostNotes,
  utmBackend,
  utmScreenshot,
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
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

/**
 One test world: throwaway root, stand-in ssh state, base bundle with access
 files and a lease file.
 */
type World = {
  readonly alias: string;
  readonly baseConfig: string;
  readonly baseBundle: string;
  readonly baseDisk: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds a fresh world folder with a kept base bundle.
 */
async function makeWorld(): Promise<World> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'umw-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  const baseFolder = join(folder, 'macos-base',);
  const baseBundle = join(baseFolder, 'base.utm',);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await mkdir(join(baseBundle, 'Data',), { recursive: true, },);
  await mkdir(join(baseFolder, 'access',), { recursive: true, },);
  const baseConfig = join(baseBundle, 'config.plist',);
  const baseDisk = join(baseBundle, 'Data', 'disk.img',);
  await writeFile(baseConfig, 'BASE-CONFIG\n',);
  await writeFile(baseDisk, 'BASE-DISK\n',);
  await writeFile(join(baseFolder, 'access', 'guest_key',), 'BASE-KEY\n', { mode: 0o600, },);
  await writeFile(join(baseFolder, 'access', 'guestpass.txt',), 'BASE-PASS\n', { mode: 0o600, },);
  await writeFile(join(state, 'dhcpd_leases',), '',);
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
  return {
    alias: 'mac-host',
    baseBundle,
    baseConfig,
    baseDisk,
    root,
    state,
  };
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
    [MACOS_SCREENSHOT_WAIT_ENV]: '300',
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
async function readCalls({
  file,
  state,
}: {
  readonly file: string;
  readonly state: string;
},): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(state, file,),
      'utf8',
    )).split('\n',)
      .filter(Boolean,);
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

//endregion Fixtures

await describe({
  name: 'the UTM backend macOS machines on Mac stand-ins',
  concurrency: 1,
  children: [
    it({
      name: 'builds and signs the helper once, and again when the binary is older than its source',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const first = await ensureMacosGuestHelper({ alias: world.alias, },);
          expect(first,).toBe(macosHelperBinary(),);
          expect(await pathStands(first,),).toBe(true,);
          const swiftcCalls = await readCalls({ file: 'swiftc-calls.jsonl', state: world.state, },);
          const codesignCalls = await readCalls({ file: 'codesign-calls.jsonl', state: world.state, },);
          expect(swiftcCalls,).toHaveLength(1,);
          expect(codesignCalls,).toHaveLength(1,);
          expect(codesignCalls[0],).toContain('--entitlements',);
          expect(await readFile(join(macosHelperFolder(), 'macos-guest-helper.swift',), 'utf8'),)
            .toBe(MACOS_GUEST_HELPER_SWIFT_SOURCE,);
          expect(MACOS_GUEST_HELPER_ENTITLEMENTS,).toContain('com.apple.security.virtualization',);
          await ensureMacosGuestHelper({ alias: world.alias, },);
          expect(await readCalls({ file: 'swiftc-calls.jsonl', state: world.state, },),).toHaveLength(1,);
          const old = new Date(2_020, 0, 1,);
          await utimes(first, old, old,);
          const sourcePath = join(macosHelperFolder(), 'macos-guest-helper.swift',);
          const sourceStat = await stat(sourcePath,);
          await utimes(sourcePath, sourceStat.atime, new Date(sourceStat.mtimeMs + 1_000,),);
          await ensureMacosGuestHelper({ alias: world.alias, },);
          expect(await readCalls({ file: 'swiftc-calls.jsonl', state: world.state, },),).toHaveLength(2,);
        },);
      },
    },),
    it({
      name: 'keeps the helper window borderless, off-screen and closed after a picture, and runs without AppKit when no session is signed in',
      fn: async () => {
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).not.toContain('styleMask: [.titled',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('PictureWindow',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('styleMask: [.borderless]',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('canBecomeKey',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('ignoresMouseEvents = true',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('isReleasedWhenClosed = false',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('screenFrame.width + 4096',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('orderOut(nil)',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('CGSessionCopyCurrentDictionary()',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('MVM_MACOS_HELPER_NO_SESSION',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('if sessionPresent {',);
        expect(MACOS_GUEST_HELPER_SWIFT_SOURCE,).toContain('NOSESSION',);
      },
    },),
    it({
      name: 'creates a macOS machine from the base without writing the base, then lists, runs, copies both ways and destroys it',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const baseBefore = await stat(world.baseConfig,);
          const baseDiskBefore = await stat(world.baseDisk,);
          const made = await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 4,
            name: 'mac-1',
            vcpus: 2,
          },);
          expect(made.provider,).toBe('utm',);
          expect(made.providerName,).toBe('mvm-mac-1',);
          expect(made.sizeLine,).toContain('2 processors, 4 GiB',);
          expect(await readFile(world.baseConfig, 'utf8'),).toBe('BASE-CONFIG\n',);
          expect(await readFile(world.baseDisk, 'utf8'),).toBe('BASE-DISK\n',);
          expect((await stat(world.baseConfig,)).mtimeMs,).toBe(baseBefore.mtimeMs,);
          expect((await stat(world.baseDisk,)).mtimeMs,).toBe(baseDiskBefore.mtimeMs,);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          expect(isMacosNote(notes[0] ?? { folder: '', },),).toBe(true,);
          const helperCalls = await readCalls({ file: 'helper-calls.jsonl', state: world.state, },);
          expect(helperCalls.some(function reidCall(line,) {
            return line.startsWith('reid ',);
          },),).toBe(true,);
          expect(helperCalls.some(function runCall(line,) {
            return line.startsWith('run ',);
          },),).toBe(true,);
          const rows = await utmBackend.list({ host: world.alias, },);
          expect(rows.map(function state(row,) {
            return [row.name, row.state,];
          },),).toEqual([['mac-1', 'running',],],);
          const ran = await utmBackend.exec({ name: 'mac-1', words: ['echo', 'hello',], },);
          expect(ran.exitCode,).toBe(0,);
          expect(ran.stdout.trim(),).toBe('hello',);
          const localFile = join(world.state, 'push-me.txt',);
          await writeFile(localFile, 'x',);
          const pushed = await utmBackend.pushFile({
            guestPath: '/tmp/pushed.txt',
            hostPath: localFile,
            name: 'mac-1',
          },);
          expect(pushed,).toBe('/tmp/pushed.txt',);
          expect(await readFile(join(world.state, 'guest-ssh-last-input.txt',), 'utf8'),)
            .toBe(Buffer.from('x',)
              .toString('base64',),);
          const pulled = await utmBackend.pullFile({
            guestPath: '/tmp/from-guest.txt',
            name: 'mac-1',
          },);
          expect(pulled.toString('utf8',),).toBe('pulled',);
          await utmBackend.destroy({ by: 'name', word: 'mac-1', },);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(0,);
          const guestCalls = await readCalls({ file: 'guest-ssh-calls.jsonl', state: world.state, },);
          expect(guestCalls.some(function shutdown(line,) {
            return line.includes('shutdown');
          },),).toBe(true,);
          expect(await readFile(world.baseConfig, 'utf8'),).toBe('BASE-CONFIG\n',);
          expect(await readFile(world.baseDisk, 'utf8'),).toBe('BASE-DISK\n',);
        },);
      },
    },),
    it({
      name: 'passes a deadline to the helper for delete-after and refuses a size over the Mac limits',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          expect(macosMachineSize({ memoryGiB: 6, vcpus: 4, },),).toEqual({
            memoryGiB: 6,
            vcpus: 4,
          },);
          let overCpus: unknown;
          try {
            macosMachineSize({ vcpus: MACOS_MAX_VCPUS + 1, },);
          }
          catch (error: unknown) {
            overCpus = error;
          }
          expect(String(overCpus,),).toContain('takes at most',);
          let overMemory: unknown;
          try {
            macosMachineSize({ memoryGiB: MACOS_MAX_MEMORY_GIB + 1, },);
          }
          catch (error: unknown) {
            overMemory = error;
          }
          expect(String(overMemory,),).toContain('takes at most',);
          await utmBackend.create({
            deleteAfter: '5m',
            host: world.alias,
            image: 'macos',
            memoryGiB: 4,
            name: 'mac-2',
            vcpus: 2,
          },);
          const helperCalls = await readCalls({ file: 'helper-calls.jsonl', state: world.state, },);
          const runCall = helperCalls.find(function run(line,) {
            return line.startsWith('run ',);
          },);
          expect(runCall,).toBeDefined();
          expect((runCall ?? '').split(' ',),).toHaveLength(3,);
          await utmBackend.destroy({ by: 'name', word: 'mac-2', },);
        },);
      },
    },),
    it({
      name: 'cleans the folder of a cut-off create of the same name before making the next one',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const oldFolder = join(world.root, 'macos-mac-cut-old',);
          await mkdir(oldFolder, { recursive: true, },);
          await writeFile(join(oldFolder, 'stray.txt',), 'leftover',);
          await writeFile(
            join(world.root, 'notes.json',),
            JSON.stringify([{
              attempt: 'old-attempt',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-25T20:00:00.000Z',
              folder: oldFolder,
              name: 'mac-cut',
              pid: 1,
              state: 'making',
            },],),
          );
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 4,
            name: 'mac-cut',
            vcpus: 2,
          },);
          expect(await pathStands(oldFolder,),).toBe(false,);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          expect(notes[0]?.attempt,).not.toBe('old-attempt',);
          expect(notes[0]?.folder,).not.toBe(oldFolder,);
          expect(macosHelperProcessPath(notes[0]?.folder ?? '',),).toContain('guest-process',);
          expect(macosBaseBundle(),).toBe(world.baseBundle,);
          await utmBackend.destroy({ by: 'name', word: 'mac-cut', },);
        },);
      },
    },),
    it({
      name: 'saves a macOS machine screen as PNG and removes the request files',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 2,
            name: 'mac-shot',
            vcpus: 2,
          },);
          const out = join(world.state, 'mac-shot.png',);
          expect(await utmScreenshot({ file: out, name: 'mac-shot', },),).toBe(out,);
          const bytes = await readFile(out,);
          expect([...bytes.subarray(0, 8,),],).toEqual([137, 80, 78, 71, 13, 10, 26, 10,],);
          expect([...bytes.subarray(- 8,),],).toEqual([73, 69, 78, 68, 174, 66, 96, 130,],);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const folder = notes[0]?.folder ?? '';
          const leftovers = await Promise.all(
            ['screenshot.request', 'screenshot.done', 'screenshot.failed', 'screen.png',]
              .map(async function standsLeftover(leftover,) {
                return await pathStands(join(folder, leftover,),);
              },),
          );
          expect(leftovers,).toEqual([false, false, false, false,],);
          await utmBackend.destroy({ by: 'name', word: 'mac-shot', },);
        },);
      },
    },),
    it({
      name: 'refuses a macOS screen the helper could not capture and quotes its words',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 2,
            name: 'mac-fail',
            vcpus: 2,
          },);
          await writeFile(join(world.state, 'mac-screenshot-mode',), 'failed\n',);
          const out = join(world.state, 'mac-fail.png',);
          let failed: unknown;
          try {
            await utmScreenshot({ file: out, name: 'mac-fail', },);
          }
          catch (error: unknown) {
            failed = error;
          }
          expect(String(failed,),).toContain('could not capture its screen',);
          expect(String(failed,),).toContain('view capture failed',);
          expect(await pathStands(out,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'mac-fail', },);
        },);
      },
    },),
    it({
      name: 'refuses a cut-off macOS PNG without writing a file',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 2,
            name: 'mac-cut-png',
            vcpus: 2,
          },);
          await writeFile(join(world.state, 'mac-screenshot-mode',), 'badpng\n',);
          const out = join(world.state, 'mac-cut-png.png',);
          let cut: unknown;
          try {
            await utmScreenshot({ file: out, name: 'mac-cut-png', },);
          }
          catch (error: unknown) {
            cut = error;
          }
          expect(String(cut,),).toContain('is not a whole PNG',);
          expect(String(cut,),).toContain('so no file was written',);
          expect(await pathStands(out,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'mac-cut-png', },);
        },);
      },
    },),
    it({
      name: 'refuses a macOS picture the helper did not answer and names the wait',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 2,
            name: 'mac-silent',
            vcpus: 2,
          },);
          await writeFile(join(world.state, 'mac-screenshot-mode',), 'silent\n',);
          const out = join(world.state, 'mac-silent.png',);
          let silent: unknown;
          try {
            await utmScreenshot({ file: out, name: 'mac-silent', },);
          }
          catch (error: unknown) {
            silent = error;
          }
          expect(String(silent,),).toContain('did not answer a picture request within 300 ms',);
          expect(await pathStands(out,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'mac-silent', },);
        },);
      },
    },),
    it({
      name: 'refuses a macOS picture with one sentence when nobody is signed in at the Mac',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 2,
            name: 'mac-nosession',
            vcpus: 2,
          },);
          await writeFile(join(world.state, 'mac-screenshot-mode',), 'nosession\n',);
          const out = join(world.state, 'mac-nosession.png',);
          let refused: unknown;
          try {
            await utmScreenshot({ file: out, name: 'mac-nosession', },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toBe('Error: no one was signed in at the Mac\'s screen when this macOS machine started, so it cannot be pictured; one made after someone signs in there can be',);
          expect(await pathStands(out,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'mac-nosession', },);
        },);
      },
    },),
    it({
      name: 'refuses a macOS picture when the helper process is gone',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            image: 'macos',
            memoryGiB: 2,
            name: 'mac-dead',
            vcpus: 2,
          },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const folder = notes[0]?.folder ?? '';
          await writeFile(macosHelperProcessPath(folder,), '999999\tUNKNOWN\n',);
          const out = join(world.state, 'mac-dead.png',);
          let dead: unknown;
          try {
            await utmScreenshot({ file: out, name: 'mac-dead', },);
          }
          catch (error: unknown) {
            dead = error;
          }
          expect(String(dead,),).toContain('is not running',);
          expect(String(dead,),).toContain('helper process 999999 is gone',);
          expect(await pathStands(out,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'mac-dead', },);
        },);
      },
    },),
    it({
      name: 'refuses --network none on a macOS machine, naming the virtio socket and its guest requirement',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          let net: unknown;
          try {
            await utmBackend.create({
              host: world.alias,
              image: 'macos',
              memoryGiB: 2,
              name: 'mac-none',
              network: 'none',
              vcpus: 2,
            },);
          }
          catch (error: unknown) {
            net = error;
          }
          expect(String(net,),).toContain('does not make a macos machine with --network none yet',);
          expect(String(net,),).toContain('VZVirtioSocketDevice',);
          expect(String(net,),).toContain('VZVirtualMachineConfiguration',);
          expect(String(net,),).toContain('no machine was made',);
        },);
      },
    },),
  ],
},);
