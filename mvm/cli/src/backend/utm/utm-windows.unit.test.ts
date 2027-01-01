/**
 The Windows for Arm machines of the UTM backend on stand-ins for ssh and the
 Mac's programs: the starter built once and rebuilt when older than its source,
 create from the kept base without writing the base, list, exec with words
 kept, push, pull, destroy with the guest shutdown first, delete-after, a
 missing base's refusal, and clean-up of a cut-off create. No real Mac is
 reached.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  rm,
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
  ensureWindowsGuestStarter,
  folderStands,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  hostNotePath,
  isWindowsNote,
  macStarterBinary,
  macStarterFolder,
  macStarterProcessPath,
  readHostNotes,
  recordedProcessAlive,
  utmBackend,
  utmScreenshot,
  WINDOWS_BASE_BUNDLE_ENV,
  WINDOWS_GUEST_QEMU_STARTER_C_SOURCE,
  WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS,
  waitForWindowsGuestSsh,
  windowsBaseBundle,
  windowsGuestPortFor,
  windowsPowerShellScriptFromWords,
  writeHostFileWhole,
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
 Stand-in ssh program for a Windows guest.
 */
const WINDOWS_GUEST_SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.windows-guest-ssh-stand-in.ts',
);

/**
 Refusal answers a shell gives before Node starts, so a probe bounded below
 Node's start still carries them. The words are the stand-in's own at
 fixture.windows-guest-ssh-stand-in.ts:95-108.
 */
const WINDOWS_GUEST_SSH_REFUSAL_BEFORE_NODE_STARTS = JSON.stringify([
  'sh',
  '-c',
  `mode=$(cat "$MVM_FAKE_SSH_DIR/ssh-mode" 2>/dev/null)
case "$mode" in
  no-listener) printf 'channel 0: open failed: connect failed: Connection refused\\n' >&2; exit 255;;
  refused) printf 'Connection reset by 127.0.0.1 port 2222\\n' >&2; exit 255;;
  key-denied) printf 'mvm@127.0.0.1: Permission denied (publickey).\\n' >&2; exit 255;;
esac
exec "$0" "$@"`,
  STAND_IN_RUNTIME,
  WINDOWS_GUEST_SSH_STAND_IN,
],);

await mkdir(
  join(homedir(), 'temp', 'agent',),
  { recursive: true, },
);
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

/**
 One test world: throwaway root, stand-in ssh state, Windows base bundle and a
 lease file.
 */
type World = {
  readonly alias: string;
  readonly baseBundle: string;
  readonly baseConfig: string;
  readonly baseData: string;
  readonly baseEfi: string;
  readonly baseKey: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds a fresh world folder with a kept Windows base bundle.
 */
async function makeWorld(): Promise<World> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'www-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  const baseBundle = join(folder, 'windows-base', 'machines', 'mvm-probe-win11.utm',);
  const baseConfig = join(baseBundle, 'config.plist',);
  const baseData = join(baseBundle, 'Data', 'disk.qcow2',);
  const baseEfi = join(baseBundle, 'Data', 'efi_vars.fd',);
  const baseKey = join(baseBundle, 'id_ed25519',);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await mkdir(join(baseBundle, 'Data',), { recursive: true, },);
  await writeFile(baseConfig, 'BASE-CONFIG\n',);
  await writeFile(baseData, 'BASE-DISK\n',);
  await writeFile(baseEfi, 'BASE-EFI\n',);
  await writeFile(baseKey, 'BASE-KEY\n', { mode: 0o600, },);
  await writeFile(join(state, 'dhcpd_leases',), '',);
  await writeFile(join(state, 'mac-host.json',), JSON.stringify({ mode: 'ok', },),);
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
    baseData,
    baseEfi,
    baseKey,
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
  extraEnv: Readonly<Record<string, string>> = {},
): Promise<T> {
  const env: Readonly<Record<string, string>> = {
    MVM_FAKE_HOST_ALIAS: world.alias,
    MVM_FAKE_SSH_DIR: world.state,
    [HOST_ROOT_FOLDER_ENV]: world.root,
    [HOSTS_FILE_ENV]: join(world.state, 'hosts.jsonc',),
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '30000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    MVM_UTMCTL_COMMAND: JSON.stringify(['utmctl',],),
    MVM_UTMCTL_TIMEOUT_MS: '10000',
    MVM_UTM_DATA_DIR: join(world.state, 'utm-data',),
    [WINDOWS_BASE_BUNDLE_ENV]: world.baseBundle,
    MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, WINDOWS_GUEST_SSH_STAND_IN,],),
    MVM_UTM_MACOS_SHUTDOWN_WAIT_MS: '200',
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
    ...extraEnv,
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

/**
 Creates one Windows machine in the world.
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
    image: 'windows',
    memoryGiB: 4,
    name,
    vcpus: 2,
  },);
}

//endregion Fixtures

await describe({
  name: 'the UTM backend Windows for Arm machines on Mac stand-ins',
  concurrency: 1,
  children: [
    it({
      name: 'builds and signs the Windows starter once, with the hypervisor entitlement, and again when older than its source',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const first = await ensureWindowsGuestStarter({ alias: world.alias, },);
          expect(first,).toBe(macStarterBinary('windows',),);
          expect(await pathStands(first,),).toBe(true,);
          const clangCalls = await readCalls({ file: 'clang-calls.jsonl', state: world.state, },);
          expect(clangCalls,).toHaveLength(1,);
          expect(clangCalls[0],).toContain('CoreFoundation',);
          expect(await readFile(join(macStarterFolder('windows',), 'windows-guest-starter.c',), 'utf8'),)
            .toBe(WINDOWS_GUEST_QEMU_STARTER_C_SOURCE,);
          expect(WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS,).toContain('com.apple.security.hypervisor',);
          const entitlements = await readCalls({ file: 'codesign-entitlements.jsonl', state: world.state, },);
          expect(entitlements.join('\n',),).toContain('com.apple.security.hypervisor',);
          await ensureWindowsGuestStarter({ alias: world.alias, },);
          expect(await readCalls({ file: 'clang-calls.jsonl', state: world.state, },),).toHaveLength(1,);
          const old = new Date(2_020, 0, 1,);
          await utimes(first, old, old,);
          const sourcePath = join(macStarterFolder('windows',), 'windows-guest-starter.c',);
          const sourceStat = await stat(sourcePath,);
          await utimes(sourcePath, sourceStat.atime, new Date(sourceStat.mtimeMs + 1_000,),);
          await ensureWindowsGuestStarter({ alias: world.alias, },);
          expect(await readCalls({ file: 'clang-calls.jsonl', state: world.state, },),).toHaveLength(2,);
        },);
      },
    },),
    it({
      name: 'creates a Windows machine from the base without writing the base, then lists, runs, copies both ways and destroys it',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const baseConfigBefore = await stat(world.baseConfig,);
          const baseDataBefore = await stat(world.baseData,);
          const baseEfiBefore = await stat(world.baseEfi,);
          const made = await utmBackend.create({
            host: world.alias,
            image: 'windows',
            memoryGiB: 4,
            name: 'win-1',
            vcpus: 2,
          },);
          expect(made.provider,).toBe('utm',);
          expect(made.providerName,).toBe('mvm-win-1',);
          expect(made.sizeLine,).toContain('2 processors, 4 GiB',);
          expect(await readFile(world.baseConfig, 'utf8',),).toBe('BASE-CONFIG\n',);
          expect(await readFile(world.baseData, 'utf8',),).toBe('BASE-DISK\n',);
          expect(await readFile(world.baseEfi, 'utf8',),).toBe('BASE-EFI\n',);
          expect((await stat(world.baseConfig,)).mtimeMs,).toBe(baseConfigBefore.mtimeMs,);
          expect((await stat(world.baseData,)).mtimeMs,).toBe(baseDataBefore.mtimeMs,);
          expect((await stat(world.baseEfi,)).mtimeMs,).toBe(baseEfiBefore.mtimeMs,);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          expect(isWindowsNote(notes[0] ?? { folder: '', },),).toBe(true,);
          const port = windowsGuestPortFor(notes[0]?.machineId ?? '',);
          const helperCalls = await readCalls({ file: 'helper-calls.jsonl', state: world.state, },);
          const reidCall = helperCalls.find(function reidCall(line,) {
            return line.startsWith('reid ',);
          },) ?? '';
          expect(reidCall.split(' ',),).toHaveLength(8,);
          expect(reidCall,).toContain(notes[0]?.machineId ?? '',);
          const runCall = helperCalls.find(function runCall(line,) {
            return line.startsWith('run ',);
          },) ?? '';
          expect(runCall.split(' ',)[2],).toBe(String(port,),);
          const rows = await utmBackend.list({ host: world.alias, },);
          expect(rows.map(function state(row,) {
            return [row.name, row.state,];
          },),).toEqual([['win-1', 'running',],],);
          const ran = await utmBackend.exec({
            name: 'win-1',
            words: [
              'Write-Output',
              "it's a b $x \u00FC",
            ],
          },);
          expect(ran.exitCode,).toBe(0,);
          const guestCalls = await readCalls({ file: 'guest-ssh-calls.jsonl', state: world.state, },);
          const scripts = guestCalls.map(function scriptOf(line,) {
            const parsed = JSON.parse(line,) as { script: string; };
            return parsed.script;
          },);
          expect(scripts.some(function quoted(script,) {
            return script.includes(`'it''s a b $x \u00FC'`,);
          },),).toBe(true,);
          const hello = await utmBackend.exec({
            name: 'win-1',
            words: ['Write-Output', 'hello',],
          },);
          expect(hello.exitCode,).toBe(0,);
          expect(hello.stdout.trim(),).toBe('hello',);
          const exiting = await utmBackend.exec({
            name: 'win-1',
            words: ['exit 7',],
          },);
          expect(exiting.exitCode,).toBe(7,);
          const localFile = join(world.state, 'push-me.txt',);
          await writeFile(localFile, 'x',);
          const pushed = await utmBackend.pushFile({
            guestPath: String.raw`C:\mvm\pushed.txt`,
            hostPath: localFile,
            name: 'win-1',
          },);
          expect(pushed,).toBe(String.raw`C:\mvm\pushed.txt`,);
          /**
           Line the guest reads: the file as base64, ended by a line break because the reader waits for that.
           */
          const pushedLine = `${Buffer.from('x',)
            .toString('base64',)}\n`;
          expect(await readFile(join(world.state, 'guest-ssh-last-input.txt',), 'utf8'),)
            .toBe(pushedLine,);
          const pulled = await utmBackend.pullFile({
            guestPath: String.raw`C:\mvm\from-guest.txt`,
            name: 'win-1',
          },);
          expect(pulled.toString('utf8',),).toBe('pulled',);
          await utmBackend.destroy({ by: 'name', word: 'win-1', },);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(0,);
          const allGuestCalls = await readCalls({ file: 'guest-ssh-calls.jsonl', state: world.state, },);
          expect(allGuestCalls.some(function shutdown(line,) {
            return line.includes('shutdown');
          },),).toBe(true,);
          const keyFolder = join(world.state, 'utm-data', 'keys', notes[0]?.machineId ?? '',);
          expect(await pathStands(keyFolder,),).toBe(false,);
          expect(await readFile(world.baseConfig, 'utf8',),).toBe('BASE-CONFIG\n',);
          expect(await readFile(world.baseData, 'utf8',),).toBe('BASE-DISK\n',);
          expect(await readFile(world.baseEfi, 'utf8',),).toBe('BASE-EFI\n',);
        },);
      },
    },),
    it({
      name: 'passes a deadline counted from the Mac clock to the Windows starter for delete-after',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const clockSeconds = 1_767_268_859;
          await writeFile(
            join(world.state, 'date.json',),
            JSON.stringify({ epochSeconds: clockSeconds, offsetSeconds: 0, },),
          );
          await createMachine({ deleteAfter: '5m', name: 'win-deadline', world, },);
          const helperCalls = await readCalls({ file: 'helper-calls.jsonl', state: world.state, },);
          const runCall = helperCalls.find(function run(line,) {
            return line.startsWith('run ',);
          },) ?? '';
          const runWords = runCall.split(' ',);
          expect(runWords,).toHaveLength(4,);
          expect(runWords[3],).toBe(String(clockSeconds + 300,),);
          await utmBackend.destroy({ by: 'name', word: 'win-deadline', },);
        },);
      },
    },),
    it({
      name: 'refuses a missing Windows base by naming the path and the host it looked on',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const missing = join(world.state, 'not-there.utm',);
          process.env[WINDOWS_BASE_BUNDLE_ENV] = missing;
          let caught: unknown;
          try {
            await createMachine({ name: 'win-missing', world, },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain(missing,);
          expect(String(caught,),).toContain(world.alias,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(0,);
          expect(windowsBaseBundle(),).toBe(missing,);
        },);
      },
    },),
    it({
      name: 'cleans what a cut-off create left, including a live starter, before making the next one of the same name',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const oldFolder = join(world.root, 'windows-win-cut-old',);
          await mkdir(oldFolder, { recursive: true, },);
          await writeFile(join(oldFolder, 'stray.txt',), 'leftover',);
          await writeHostFileWhole({
            alias: world.alias,
            os: 'macos',
            path: hostNotePath({ attempt: 'old-attempt', os: 'macos', },),
            text: JSON.stringify({
              attempt: 'old-attempt',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-25T20:00:00.000Z',
              folder: oldFolder,
              name: 'win-cut',
              pid: 1,
              state: 'making',
            },),
          },);
          await createMachine({ name: 'win-cut', world, },);
          expect(await pathStands(oldFolder,),).toBe(false,);
          let notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          expect(notes[0]?.attempt,).not.toBe('old-attempt',);
          const firstFolder = notes[0]?.folder ?? '';
          const firstMachineId = notes[0]?.machineId ?? '';
          expect(macStarterProcessPath(firstFolder,),).toContain('guest-process',);
          expect(windowsBaseBundle(),).toBe(world.baseBundle,);
          // A create cut off after its starter started leaves a making note and a live starter.
          const noteText = await readFile(join(world.root, 'notes', `${notes[0]?.attempt ?? ''}.json`,), 'utf8',);
          const raw = JSON.parse(noteText,) as Record<string, unknown>;
          raw.state = 'making';
          await writeHostFileWhole({
            alias: world.alias,
            os: 'macos',
            path: hostNotePath({ attempt: notes[0]?.attempt ?? '', os: 'macos', },),
            text: JSON.stringify(raw,),
          },);
          await createMachine({ name: 'win-cut', world, },);
          expect(await pathStands(firstFolder,),).toBe(false,);
          const firstKeyFolder = join(world.state, 'utm-data', 'keys', firstMachineId,);
          expect(await pathStands(firstKeyFolder,),).toBe(false,);
          notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          expect(notes[0]?.folder,).not.toBe(firstFolder,);
          await utmBackend.destroy({ by: 'name', word: 'win-cut', },);
        },);
      },
    },),
    it({
      name: 'quotes each PowerShell word on its own so quotes, spaces, dollar signs and umlauts stay',
      fn: async () => {
        const script = windowsPowerShellScriptFromWords({
          words: [
            'Write-Output',
            "it's a b $x \u00FC",
          ],
        },);
        expect(script,).toContain(`& 'Write-Output' 'it''s a b $x \u00FC'`,);
        expect(windowsPowerShellScriptFromWords({ words: ['$x = 1; Write-Output $x',], },),)
          .toContain('$x = 1; Write-Output $x',);
      },
    },),
    it({
      name: 'names the last SSH attempt for nothing listening, a refusal and a key not taken, and takes a picture on Windows timeout',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const folder = join(world.root, 'windows-win-timeout-abc',);
          const cases = [
            {
              expect: 'nothing listens on the forwarded port',
              mode: 'no-listener',
              text: 'connect failed: Connection refused',
            },
            {
              expect: 'the connection was refused before SSH answered',
              mode: 'refused',
              text: 'Connection reset by 127.0.0.1 port 2222',
            },
            {
              expect: 'the key is not taken by the guest',
              mode: 'key-denied',
              text: 'Permission denied (publickey)',
            },
          ] as const;
          for (const testCase of cases) {
            // oxlint-disable-next-line no-await-in-loop -- one mode at a time
            await writeFile(join(world.state, 'ssh-mode',), testCase.mode,);
            let caught: unknown;
            try {
              // oxlint-disable-next-line no-await-in-loop -- one mode at a time
              await waitForWindowsGuestSsh({
                address: '127.0.0.1',
                alias: world.alias,
                deadlineMs: 250,
                folder,
                keyPath: '/nonexistent-key',
                port: 2_222,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(String(caught,),).toContain(testCase.expect,);
            expect(String(caught,),).toContain(testCase.text,);
            expect(String(caught,),).toContain('exit 255',);
            expect(String(caught,),).toContain('timeout-screen.ppm',);
          }
          const hostCalls = await readCalls({ file: 'calls.jsonl', state: world.state, },);
          expect(hostCalls.some(function picture(line,) {
            return line.includes('screendump') && line.includes('timeout-screen.ppm');
          },),).toBe(true,);
        }, { MVM_UTM_SSH_COMMAND: WINDOWS_GUEST_SSH_REFUSAL_BEFORE_NODE_STARTS, },);
      },
    },),
    it({
      name: 'refuses a host answer word that is neither allowed word',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeFile(join(world.state, 'mac-host.json',), JSON.stringify({ mode: 'odd-word', },),);
          let folderCaught: unknown;
          try {
            await folderStands({ alias: world.alias, folder: join(world.root, 'x',), },);
          }
          catch (error: unknown) {
            folderCaught = error;
          }
          expect(String(folderCaught,),).toContain('whether folder',);
          expect(String(folderCaught,),).toContain('MAYBE',);
          let processCaught: unknown;
          try {
            await recordedProcessAlive({ alias: world.alias, pid: 1, startedAt: 'start-1', },);
          }
          catch (error: unknown) {
            processCaught = error;
          }
          expect(String(processCaught,),).toContain('whether process',);
          expect(String(processCaught,),).toContain('MAYBE',);
        },);
      },
    },),
    it({
      name: 'copies the Windows firmware into the attempt folder',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const firmware = join(world.root, 'UTM-firmware.fd',);
          await writeFile(firmware, 'FIRMWARE\n',);
          process.env.MVM_UTM_QEMU_FIRMWARE_PATH = firmware;
          using _restoreFirmware = {
            [Symbol.dispose]() {
              Reflect.deleteProperty(process.env, 'MVM_UTM_QEMU_FIRMWARE_PATH',);
            },
          };
          await createMachine({ name: 'win-firmware', world, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const folder = notes[0]?.folder ?? '';
          expect(await readFile(join(folder, 'edk2-aarch64-code.fd',), 'utf8',),)
            .toBe('FIRMWARE\n',);
          await utmBackend.destroy({ by: 'name', word: 'win-firmware', },);
        },);
      },
    },),
    it({
      name: 'keeps the SSH verdict when the timeout picture fails',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const folder = join(world.root, 'windows-win-timeout-fail',);
          await writeFile(join(world.state, 'ssh-mode',), 'refused',);
          process.env.MVM_HOST_COMMAND_TIMEOUT_MS = '1';
          let caught: unknown;
          try {
            await waitForWindowsGuestSsh({
              address: '127.0.0.1',
              alias: world.alias,
              deadlineMs: 250,
              folder,
              keyPath: '/nonexistent-key',
              port: 2_222,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          const text = String(caught,);
          expect(text,).toContain('the connection was refused before SSH answered',);
          expect(text,).toContain('Connection reset by 127.0.0.1 port 2222',);
          expect(text,).toContain('exit 255',);
          expect(text,).not.toContain('timeout-screen.ppm',);
        }, { MVM_UTM_SSH_COMMAND: WINDOWS_GUEST_SSH_REFUSAL_BEFORE_NODE_STARTS, },);
      },
    },),
    it({
      name: 'saves a Windows machine screen as PNG',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'win-shot', world, },);
          const out = join(world.state, 'win-shot.png',);
          expect(await utmScreenshot({ file: out, name: 'win-shot', },),).toBe(out,);
          const bytes = await readFile(out,);
          expect([...bytes.subarray(0, 8,),],).toEqual([137, 80, 78, 71, 13, 10, 26, 10,],);
          expect([...bytes.subarray(- 8,),],).toEqual([73, 69, 78, 68, 174, 66, 96, 130,],);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const folder = notes[0]?.folder ?? '';
          expect(
            await pathStands(join(folder, 'screen.ppm',),),
          ).toBe(false,);
          expect(
            await pathStands(join(folder, 'screen.png',),),
          ).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'win-shot', },);
        },);
      },
    },),
    it({
      name: 'saves an all-black Windows screen like any other picture',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'win-black', world, },);
          await writeFile(join(world.state, 'screen.json',), JSON.stringify({ mode: 'black', },),);
          const out = join(world.state, 'black.png',);
          expect(await utmScreenshot({ file: out, name: 'win-black', },),).toBe(out,);
          const bytes = await readFile(out,);
          expect([...bytes.subarray(0, 8,),],).toEqual([137, 80, 78, 71, 13, 10, 26, 10,],);
          await utmBackend.destroy({ by: 'name', word: 'win-black', },);
        },);
      },
    },),
    it({
      name: 'refuses a Windows screen where QEMU has no display output yet',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'win-inactive', world, },);
          await writeFile(join(world.state, 'screen.json',), JSON.stringify({ mode: 'inactive', },),);
          const refused = join(world.state, 'inactive.png',);
          let inactive: unknown;
          try {
            await utmScreenshot({ file: refused, name: 'win-inactive', },);
          }
          catch (error: unknown) {
            inactive = error;
          }
          expect(String(inactive,),).toContain('no display output yet',);
          expect(await pathStands(refused,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'win-inactive', },);
        },);
      },
    },),
    it({
      name: 'refuses a Windows screen when the attempt folder holds no monitor socket',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'win-nosock', world, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const folder = notes[0]?.folder ?? '';
          await rm(join(folder, 'monitor.sock',), { force: true, },);
          const refused = join(world.state, 'nosock.png',);
          let noSocket: unknown;
          try {
            await utmScreenshot({ file: refused, name: 'win-nosock', },);
          }
          catch (error: unknown) {
            noSocket = error;
          }
          expect(String(noSocket,),).toContain('holds no QEMU monitor socket',);
          expect(await pathStands(refused,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'win-nosock', },);
        },);
      },
    },),
    it({
      name: 'refuses when sips fails and quotes what sips said',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'win-sipsfail', world, },);
          await writeFile(join(world.state, 'sips-mode',), 'fail\n',);
          const refused = join(world.state, 'sipsfail.png',);
          let sipsFailed: unknown;
          try {
            await utmScreenshot({ file: refused, name: 'win-sipsfail', },);
          }
          catch (error: unknown) {
            sipsFailed = error;
          }
          expect(String(sipsFailed,),).toContain('sips could not turn',);
          expect(String(sipsFailed,),).toContain('sips refused the picture',);
          expect(await pathStands(refused,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'win-sipsfail', },);
        },);
      },
    },),
    it({
      name: 'refuses a cut-off PNG from sips without writing a file',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await createMachine({ name: 'win-cut', world, },);
          await writeFile(join(world.state, 'sips-mode',), 'cut\n',);
          const refused = join(world.state, 'cut.png',);
          let cut: unknown;
          try {
            await utmScreenshot({ file: refused, name: 'win-cut', },);
          }
          catch (error: unknown) {
            cut = error;
          }
          expect(String(cut,),).toContain('not a whole PNG',);
          expect(String(cut,),).toContain('so no file was written',);
          expect(await pathStands(refused,),).toBe(false,);
          await utmBackend.destroy({ by: 'name', word: 'win-cut', },);
        },);
      },
    },),
    it({
      name: 'refuses --network none on a Windows machine with the measured Automatic Repair reason',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          let net: unknown;
          try {
            await utmBackend.create({
              host: world.alias,
              image: 'windows',
              memoryGiB: 2,
              name: 'win-none',
              network: 'none',
              vcpus: 2,
            },);
          }
          catch (error: unknown) {
            net = error;
          }
          expect(String(net,),).toContain('does not make a windows machine with --network none yet',);
          expect(String(net,),).toContain('virtserialport name org.qemu.guest_agent.0',);
          expect(String(net,),).toContain('Automatic Repair',);
          expect(String(net,),).toContain('no machine was made',);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(0,);
        },);
      },
    },),
  ],
},);
