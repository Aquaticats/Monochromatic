/**
 The Windows Sandbox backend against a stand-in for the host's connection: one
 sandbox made, a command run with both streams and status, a file copied in and
 out, the sandbox ended, an open sandbox refused untouched, and a cut-off create
 cleaned up by ending exactly the sandbox it chose.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  hostNotesPath,
  readHostNotes,
  registerAndWaitScript,
  runSandboxHostPowerShell,
  runSandboxTask,
  sandboxTaskScript,
  windowsSandboxBackend,
} from '../../../dist/final/node/index.mjs';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  '..',
  'hosts',
  'fixture.ssh-stand-in.ts',
);

/**
 Short runtime folder a hold socket path fits in.
 */
await mkdir(join(homedir(), 'temp', 'agent',), { recursive: true, },);
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

/**
 Size of the binary the real run could not push inline, in bytes: its base64
 text was longer than the 32,767 characters a Windows command line holds, so the
 bytes have to travel on standard input (doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md).
 */
const BINARY_LARGER_THAN_A_WINDOWS_COMMAND_LINE = 65_536;

/**
 Builds stand-in environment for one throwaway host root and state.
 */
function envOf({
  root,
  state,
}: {
  readonly root: string;
  readonly state: string;
},): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_HOST_ALIAS: 'win-host',
    MVM_FAKE_SSH_DIR: state,
    [HOST_ROOT_FOLDER_ENV]: root,
    [HOSTS_FILE_ENV]: join(state, 'hosts.jsonc',),
    MVM_HOST_COMMAND_TIMEOUT_MS: '5000',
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
 A throwaway host root, ssh state folder and hosts file naming the one host.
 */
async function sandboxWorld(): Promise<{
  readonly root: string;
  readonly state: string;
}> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'ws-test-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await writeFile(join(state, 'win-host.json',), JSON.stringify({ mode: 'ok', },),);
  await writeFile(
    join(state, 'hosts.jsonc',),
    JSON.stringify({
      hosts: {
        'win-host': { backends: ['windows-sandbox',], },
      },
    },),
  );
  return { root, state, };
}

/**
 Reads the open sandbox identifiers the stand-in host holds.
 */
async function sandboxIds(state: string,): Promise<readonly string[]> {
  try {
    /**
     Parsed list.
     */
    const parsed: unknown = JSON.parse(await readFile(join(state, 'win-host', 'sandboxes.json',), 'utf8',),);
    return Array.isArray(parsed,) ? parsed as string[] : [];
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Reads the sandbox events the stand-in host recorded.
 */
async function sandboxEvents(state: string,): Promise<readonly Record<string, unknown>[]> {
  try {
    return (await readFile(join(state, 'win-host', 'sandbox-events.jsonl',), 'utf8',))
      .split('\n',)
      .filter(Boolean,)
      .map(function parsed(line,) {
        return JSON.parse(line,) as Record<string, unknown>;
      },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Reads the ssh calls the stand-in recorded, each with the purpose it named.
 */
async function hostCalls(state: string,): Promise<readonly { readonly purpose?: string; }[]> {
  try {
    return (await readFile(join(state, 'calls.jsonl',), 'utf8',))
      .split('\n',)
      .filter(Boolean,)
      .map(function parsed(line,) {
        return JSON.parse(line,) as { readonly purpose?: string; };
      },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Finds the folder of the checkout holding the repository lock file above one
 folder, as the notes record it.

 @param start - folder to start the search from

 @returns the checkout folder
 */
async function checkoutOf(start: string,): Promise<string> {
  for (let current = start; ; current = dirname(current,)) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one folder at a time up the tree
      await access(join(current, 'chromapm.lock.json',),);
      return current;
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
    }
    if (dirname(current,) === current)
      return start;
  }
}

/**
 Writes the stand-in host's world for one alias.
 */
async function setWorld({
  state,
  world,
}: {
  readonly state: string;
  readonly world: Record<string, unknown>;
},): Promise<void> {
  await writeFile(join(state, 'win-host.json',), JSON.stringify(world,),);
}

//endregion Fixtures

await describe({
  name: 'windows sandbox backend against the host stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'makes a sandbox, runs a command with both streams and status, copies a file both ways and ends it',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            execStatus: 7,
            execStderr: 'mvm-sbx-stderr-line\n',
            execStdout: 'mvm-sbx-stdout-line\n',
            mode: 'ok',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          const created = await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          expect(created.sizeLine,).toContain('Windows Sandbox',);
          const notes = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          const machineId = notes[0]?.state === 'ready' ? notes[0].machineId : '';
          expect(machineId,).not.toBe('',);
          expect(await sandboxIds(state,),).toEqual([machineId,],);
          const result = await windowsSandboxBackend.exec({
            name: 'sb-1',
            standardInput: 'end',
            words: ['cmd.exe', '/c', 'exit', '7',],
          },);
          expect(result.exitCode,).toBe(7,);
          expect(result.stdout,).toBe('mvm-sbx-stdout-line\n',);
          expect(result.stderr,).toBe('mvm-sbx-stderr-line\n',);
          const hostIn = join(root, 'input.bin',);
          const bytes = Buffer.from([0, 1, 2, 255, 254, 13, 10,],);
          await writeFile(hostIn, bytes,);
          const guestPath = await windowsSandboxBackend.pushFile({
            guestPath: 'mvm-sbx-both.bin',
            hostPath: hostIn,
            name: 'sb-1',
          },);
          expect(guestPath,).toBe('mvm-sbx-both.bin',);
          const pulled = await windowsSandboxBackend.pullFile({
            guestPath: 'mvm-sbx-both.bin',
            name: 'sb-1',
          },);
          expect(pulled.equals(bytes,),).toBe(true,);
          const calls = (await readFile(join(state, 'win-host', 'winapp-calls.jsonl',), 'utf8',))
            .split('\n',)
            .filter(Boolean,)
            .map(function line(entry,) {
              return JSON.parse(entry,) as { readonly kind: string; readonly sandboxId: string; };
            },);
          expect(calls.map(function kind(call,) {
            return call.kind;
          },),).toEqual(['make-work-area', 'exec', 'push', 'pull',],);
          for (const call of calls)
            expect(call.sandboxId,).toBe(machineId,);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
          expect(await sandboxIds(state,),).toEqual([],);
          expect(await readHostNotes({ alias: 'win-host', os: 'windows', },),).toHaveLength(0,);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'runs one exec with two host calls: it reads the host notes, then one sandbox task writes the script, waits, answers and removes its files',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            execStderr: 'mvm-sbx-stderr-line\n',
            execStatus: 7,
            execStdout: 'mvm-sbx-stdout-line\n',
            mode: 'ok',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          /**
           Calls the stand-in recorded before the exec.
           */
          const before = (await hostCalls(state,)).length;
          const result = await windowsSandboxBackend.exec({
            name: 'sb-1',
            standardInput: 'end',
            words: ['cmd.exe', '/c', 'ver',],
          },);
          expect(result.exitCode,).toBe(7,);
          expect(result.stdout,).toBe('mvm-sbx-stdout-line\n',);
          expect(result.stderr,).toBe('mvm-sbx-stderr-line\n',);
          /**
           Calls the stand-in recorded during the exec.
           */
          const calls = (await hostCalls(state,)).slice(before,);
          expect(calls.map(function purpose(call,) {
            return call.purpose;
          },),).toEqual(['read host notes', 'sandbox task exec',],);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'returns each stream byte for byte, including a byte that is not UTF-8 text, no last newline and nothing at all',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        /**
         Bytes standard output carries: UTF-8 letters, then a byte that is no
         UTF-8 text, with no last newline.
         */
        const stdoutBytes = Buffer.concat([
          Buffer.from('é ü € 漢', 'utf8',),
          Buffer.from([0xFF,],),
        ],);
        /**
         Bytes standard error carries: UTF-8 letters with no last newline.
         */
        const stderrBytes = Buffer.from('é ü € 漢', 'utf8',);
        await setWorld({
          state,
          world: {
            execStderrBase64: stderrBytes.toString('base64',),
            execStatus: 0,
            execStdoutBase64: stdoutBytes.toString('base64',),
            mode: 'ok',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          const result = await windowsSandboxBackend.exec({
            name: 'sb-1',
            standardInput: 'end',
            words: ['cmd.exe', '/c', 'type', 'payload.bin',],
          },);
          expect(result.stdoutBytes?.equals(stdoutBytes,),).toBe(true,);
          expect(result.stderrBytes?.equals(stderrBytes,),).toBe(true,);
          expect(result.stdout,).toBe('é ü € 漢\uFFFD',);
          expect(result.stderr,).toBe('é ü € 漢',);
          await setWorld({
            state,
            world: {
              execStderrBase64: '',
              execStatus: 0,
              execStdoutBase64: '',
              mode: 'ok',
            },
          },);
          const empty = await windowsSandboxBackend.exec({
            name: 'sb-1',
            standardInput: 'end',
            words: ['cmd.exe', '/c', 'rem',],
          },);
          /**
           No bytes at all.
           */
          const noBytes = Buffer.alloc(0,);
          expect(empty.stdoutBytes?.equals(noBytes,),).toBe(true,);
          expect(empty.stderrBytes?.equals(noBytes,),).toBe(true,);
          expect(empty.stdout,).toBe('',);
          expect(empty.stderr,).toBe('',);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'pushes and pulls a file larger than a Windows command line may be through standard input',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await withEnv(envOf({ root, state, },), async () => {
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          const hostIn = join(root, 'large.bin',);
          const bytes = Buffer.alloc(BINARY_LARGER_THAN_A_WINDOWS_COMMAND_LINE,);
          for (let index = 0; index < bytes.length; index += 1)
            bytes[index] = index % 256;
          await writeFile(hostIn, bytes,);
          const guestPath = await windowsSandboxBackend.pushFile({
            guestPath: 'mvm-sbx-large.bin',
            hostPath: hostIn,
            name: 'sb-1',
          },);
          expect(guestPath,).toBe('mvm-sbx-large.bin',);
          const pulled = await windowsSandboxBackend.pullFile({
            guestPath: 'mvm-sbx-large.bin',
            name: 'sb-1',
          },);
          expect(pulled.equals(bytes,),).toBe(true,);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'refuses a create when a sandbox is open already and touches nothing',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await mkdir(join(state, 'win-host',), { recursive: true, },);
        await writeFile(
          join(state, 'win-host', 'sandboxes.json',),
          JSON.stringify(['11111111-1111-1111-1111-111111111111',],),
        );
        await withEnv(envOf({ root, state, },), async () => {
          let refused: unknown;
          try {
            await windowsSandboxBackend.create({
              host: 'win-host',
              memoryGiB: 1,
              name: 'sb-1',
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('already open',);
          expect(String(refused,),).toContain('touches nothing',);
          expect(await sandboxIds(state,),).toEqual(['11111111-1111-1111-1111-111111111111',],);
          expect(await readHostNotes({ alias: 'win-host', os: 'windows', },),).toHaveLength(0,);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends exactly the sandbox a cut-off create left, and refuses to touch another open one',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            cutOffOnStart: true,
            mode: 'ok',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let refused: unknown;
          try {
            await windowsSandboxBackend.create({
              host: 'win-host',
              memoryGiB: 1,
              name: 'sb-1',
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('timed out',);
          const left = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(left,).toHaveLength(1,);
          expect(left[0]?.state,).toBe('making',);
          const leftIds = await sandboxIds(state,);
          expect(leftIds,).toHaveLength(1,);
          /**
           Identifier the cut-off create chose.
           */
          const cutOffId = leftIds[0] ?? '';
          await setWorld({ state, world: { mode: 'ok', }, },);
          /**
           Another sandbox open beside the cut-off one makes the next create refuse
           touching either.
           */
          await writeFile(
            join(state, 'win-host', 'sandboxes.json',),
            JSON.stringify([cutOffId, '22222222-2222-2222-2222-222222222222',],),
          );
          let refusedBeside: unknown;
          try {
            await windowsSandboxBackend.create({
              host: 'win-host',
              memoryGiB: 1,
              name: 'sb-1',
            },);
          }
          catch (error: unknown) {
            refusedBeside = error;
          }
          expect(String(refusedBeside,),).toContain('already open',);
          expect(await sandboxIds(state,),).toEqual([cutOffId, '22222222-2222-2222-2222-222222222222',],);
          await writeFile(
            join(state, 'win-host', 'sandboxes.json',),
            JSON.stringify([cutOffId,],),
          );
          /**
           Next create cleans the cut-off sandbox and makes a fresh one.
           */
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          const notes = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('ready',);
          /**
           Identifier of the fresh sandbox.
           */
          const newId = notes[0]?.state === 'ready' ? notes[0].machineId : '';
          expect(newId,).not.toBe(cutOffId,);
          expect(await sandboxIds(state,),).toEqual([newId,],);
          /**
           Temporary tasks the stand-in host held.
           */
          const tasks = await (async function taskNames(): Promise<readonly string[]> {
            try {
              /**
               Parsed task map.
               */
              const parsed: unknown = JSON.parse(await readFile(join(state, 'win-host', 'tasks.json',), 'utf8',),);
              return (((typeof parsed) === 'object') && (parsed !== null)) ? Object.keys(parsed,) : [];
            }
            catch (error: unknown) {
              if (!Error.isError(error,))
                throw error;
              return [];
            }
          })();
          expect(tasks,).toEqual([],);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
          expect(await sandboxIds(state,),).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends --all only the sandboxes this checkout made, leaving another checkout\'s note and sandbox standing',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await withEnv(envOf({ root, state, },), async () => {
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-own',
          },);
          const afterCreate = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(afterCreate,).toHaveLength(1,);
          const [ownNote,] = afterCreate;
          expect(ownNote?.state,).toBe('ready',);
          const ownId = ownNote?.state === 'ready' ? ownNote.machineId : '';
          /**
           Checkout mark this checkout writes into its notes.
           */
          const checkout = await checkoutOf(process.cwd(),);
          expect(ownNote?.checkout,).toBe(checkout,);
          /**
           Sandbox identity of the other checkout's note.
           */
          const foreignId = 'ffffffff-ffff-ffff-ffff-ffffffffffff';
          /**
           Folder of the other checkout's attempt, with a marker staying if it is left alone.
           */
          const foreignFolder = join(root, 'foreign-attempt',);
          await mkdir(foreignFolder, { recursive: true, },);
          await writeFile(join(foreignFolder, 'marker.txt',), 'kept',);
          await writeFile(
            hostNotesPath('windows',),
            JSON.stringify([
              ownNote,
              {
                attempt: 'attempt-foreign',
                backend: 'windows-sandbox',
                checkout: '/another/checkout',
                computer: 'other-computer',
                createdAt: '2026-12-25T20:00:00.000Z',
                folder: foreignFolder,
                machineId: foreignId,
                name: 'sb-foreign',
                pid: 1,
                state: 'ready',
              },
            ],),
          );
          await writeFile(
            join(state, 'win-host', 'sandboxes.json',),
            JSON.stringify([ownId, foreignId,],),
          );
          await windowsSandboxBackend.destroyAll();
          expect(await sandboxIds(state,),).toEqual([foreignId,],);
          const left = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(left,).toHaveLength(1,);
          expect(left[0]?.name,).toBe('sb-foreign',);
          expect(left[0]?.checkout,).toBe('/another/checkout',);
          expect(await readFile(join(foreignFolder, 'marker.txt',), 'utf8',),).toBe('kept',);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'destroy --all ends the other two sandboxes, fails, and names da-02 with Windows Sandbox\'s reason',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Checkout mark this checkout writes into its notes.
           */
          const checkout = await checkoutOf(process.cwd(),);
          const ids = [
            '11111111-1111-1111-1111-111111111101',
            '11111111-1111-1111-1111-111111111102',
            '11111111-1111-1111-1111-111111111103',
          ];
          const names = [
            'da-01',
            'da-02',
            'da-03',
          ];
          for (const name of names) {
            // oxlint-disable-next-line no-await-in-loop -- one short folder, each named
            await mkdir(join(root, `${name}-attempt`,), { recursive: true, },);
          }
          await writeFile(
            hostNotesPath('windows',),
            JSON.stringify(names.map(function note(name, index) {
              return {
                attempt: `${name}-attempt`,
                backend: 'windows-sandbox',
                checkout,
                computer: 'this-computer',
                createdAt: '2026-12-25T20:00:00.000Z',
                folder: join(root, `${name}-attempt`,),
                machineId: ids[index] ?? '',
                name,
                pid: 1,
                state: 'ready',
              };
            },),),
          );
          await mkdir(join(state, 'win-host',), { recursive: true, },);
          await writeFile(
            join(state, 'win-host', 'sandboxes.json',),
            JSON.stringify(ids,),
          );
          await setWorld({
            state,
            world: {
              mode: 'ok',
              sandboxesStaying: [ids[1] ?? ''],
            },
          },);
          let refused: unknown;
          try {
            await windowsSandboxBackend.destroyAll();
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('da-02',);
          expect(String(refused,),).toContain('is still open',);
          expect(await sandboxIds(state,),).toStrictEqual([ids[1] ?? '',],);
          const left = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(left.map(function name(note,) {
            return note.name;
          },),).toStrictEqual(['da-02',],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'waits for an exec command that runs past the small bound handed in and returns its status and both streams',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await mkdir(join(state, 'win-host', 'guest',), { recursive: true, },);
        await setWorld({
          state,
          world: {
            execStderr: 'mvm-sbx-long-stderr\n',
            execStdout: 'mvm-sbx-long-stdout\n',
            execStatus: 7,
            mode: 'ok',
            taskRunsMs: 180_000,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          const result = await runSandboxTask({
            alias: 'win-host',
            folder: join(root, 'sb-1',),
            operation: {
              command: ['cmd.exe', '/c', 'git', 'checkout',],
              kind: 'exec',
              sandboxId: '11111111-1111-1111-1111-111111111111',
            },
            taskName: 'mvm-sbx-exec-long',
            waitMilliseconds: 10,
            winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
          },);
          expect(result.status,).toBe(7,);
          expect(result.stdout,).toBe('mvm-sbx-long-stdout\n',);
          expect(result.stderr,).toBe('mvm-sbx-long-stderr\n',);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'a bounded wait that ends without a status names operation, machine, host and wait, ends only the task process tree and removes its files after',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T10:00:00.0000000Z';
        await setWorld({
          state,
          world: {
            mode: 'ok',
            taskPid: 4_242,
            taskRunsMs: 1_000,
            taskStartTime,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                kind: 'stop',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-stop-task',
              waitMilliseconds: 20,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('the wait for the stop task of Windows Sandbox sb-1 on host win-host ended without an exit status',);
          const events = await sandboxEvents(state,);
          const timeoutAt = events.findIndex(function timedOut(event,) {
            return event.event === 'task-timeout';
          },);
          const stopAt = events.findIndex(function stopped(event,) {
            return event.event === 'task-stop';
          },);
          expect(timeoutAt,).toBeGreaterThanOrEqual(0,);
          expect(stopAt,).toBeGreaterThan(timeoutAt,);
          const stopped = events[stopAt] ?? {};
          expect(stopped.killed,).toEqual([4_242, 4_243, 4_244,],);
          expect(stopped.kept,).toEqual([{ name: 'winapp.exe', pid: 5_000, },],);
          expect(stopped.startTime,).toBe(taskStartTime,);
          const stopScript = ((typeof stopped.script) === 'string') ? stopped.script : '';
          expect(stopScript,).toContain('$mvmTaskProcess.StartTime');
          expect(stopScript,).toContain('taskkill.exe /PID $mvmTask.pid /T /F');
          expect(stopScript.indexOf('StartTime',),).toBeLessThan(stopScript.indexOf('taskkill',),);
          expect(stopScript,).not.toContain('winapp');
          const removalAt = events.findIndex(function removal(event,) {
            return event.event === 'remove';
          },);
          expect(removalAt,).toBeGreaterThan(stopAt,);
          const left = (await readdir(join(root, 'sb-1',),)).filter(function taskFile(name,) {
            return name.startsWith('out-',) || name.startsWith('err-',) || name.startsWith('status-',)
              || name.startsWith('task-',);
          },);
          expect(left,).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'keeps the wait reason when removing the task files fails',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            mode: 'ok',
            refuseTaskFileRemoval: true,
            taskNeverWritesStatus: true,
            taskPid: 4_242,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                kind: 'stop',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-stop-refused',
              waitMilliseconds: 20,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('the wait for the stop task of Windows Sandbox sb-1 on host win-host ended without an exit status',);
          const events = await sandboxEvents(state,);
          expect(events.some(function refused(event,) {
            return event.event === 'remove-refused';
          },),).toBe(true,);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'leaves a process alone when its number is reused with another start time',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            mode: 'ok',
            runningTaskStartTime: '2026-12-31T10:00:01.0000000Z',
            taskNeverWritesStatus: true,
            taskPid: 4_242,
            taskStartTime: '2026-12-31T10:00:00.0000000Z',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                kind: 'stop',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-stop-reused',
              waitMilliseconds: 20,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('ended without an exit status',);
          const events = await sandboxEvents(state,);
          const stopped = events.find(function stopped(event,) {
            return event.event === 'task-stop';
          },);
          expect(stopped?.killed,).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'writes its own process number and start time into the task identity file',
      fn: async () => {
        const identityPath = String.raw`C:\ProgramData\mvm\sb-1\task-id.json`;
        const script = sandboxTaskScript({
          operation: { kind: 'list', },
          paths: {
            identityPath,
            statusPath: String.raw`C:\ProgramData\mvm\sb-1\s`,
            stderrPath: String.raw`C:\ProgramData\mvm\sb-1\e`,
            stdoutPath: String.raw`C:\ProgramData\mvm\sb-1\o`,
          },
          winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
        },);
        expect(script,).toContain(identityPath,);
        expect(script,).toContain('pid = $PID',);
        expect(script,).toContain('StartTime',);
      },
    },),
    it({
      name: 'ends the exec wait when the task process dies without writing a status',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T10:00:00.0000000Z';
        await setWorld({
          state,
          world: {
            mode: 'ok',
            taskPid: 4_242,
            taskProcessDied: true,
            taskStartTime,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                command: ['cmd.exe', '/c', 'ping', '-n', '999', '127.0.0.1',],
                kind: 'exec',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-exec-died',
              waitMilliseconds: 50,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('the wait for the exec task of Windows Sandbox sb-1 on host win-host ended without an exit status',);
          const events = await sandboxEvents(state,);
          expect(events.some(function gone(event,) {
            return event.event === 'task-process-gone';
          },),).toBe(true,);
          const script = registerAndWaitScript({
            identityPath: String.raw`C:\ProgramData\mvm\sb-1\task-id.json`,
            scriptPath: String.raw`C:\ProgramData\mvm\sb-1\task.ps1`,
            statusPath: String.raw`C:\ProgramData\mvm\sb-1\status`,
            taskName: 'mvm-sbx-exec-died',
          },);
          expect(script,).toContain('$mvmTaskId');
          expect(script,).toContain('$mvmStartDeadline');
          expect(script,).toContain('AddMilliseconds(1000)');
          const left = (await readdir(join(root, 'sb-1',),)).filter(function taskFile(name,) {
            return name.startsWith('out-',) || name.startsWith('err-',) || name.startsWith('status-',)
              || name.startsWith('task-',);
          },);
          expect(left,).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends the exec wait when the task never writes its identity file',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            mode: 'ok',
            taskNeverWritesIdentity: true,
            taskPid: 4_242,
            taskStartTime: '2026-12-31T10:00:00.0000000Z',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                command: ['cmd.exe', '/c', 'ping', '-n', '999', '127.0.0.1',],
                kind: 'exec',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-exec-no-id',
              waitMilliseconds: 50,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('the wait for the exec task of Windows Sandbox sb-1 on host win-host ended without an exit status',);
          const events = await sandboxEvents(state,);
          expect(events.some(function noIdentity(event,) {
            return event.event === 'task-no-identity';
          },),).toBe(true,);
          const script = registerAndWaitScript({
            identityPath: String.raw`C:\ProgramData\mvm\sb-1\task-id.json`,
            scriptPath: String.raw`C:\ProgramData\mvm\sb-1\task.ps1`,
            statusPath: String.raw`C:\ProgramData\mvm\sb-1\status`,
            taskName: 'mvm-sbx-exec-no-id',
          },);
          expect(script,).toContain('$mvmStartDeadline');
          expect(script,).toContain('AddMilliseconds(120000)');
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'a start whose host call fails keeps maker.json and cut-off clean-up still ends that maker',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T11:00:00.0000000Z';
        await setWorld({
          state,
          world: {
            mode: 'ok',
            taskHostCallBroke: true,
            taskHostCallBrokeKind: 'start',
            taskPid: 4_242,
            taskStartTime,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await windowsSandboxBackend.create({
              host: 'win-host',
              memoryGiB: 1,
              name: 'sb-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('broke',);
          const makerPath = join(root, 'sb-1', 'maker.json',);
          const maker: unknown = JSON.parse(await readFile(makerPath, 'utf8',),);
          expect(maker,).toEqual({ pid: 4_242, startTime: taskStartTime, },);
          const notes = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(notes,).toHaveLength(1,);
          expect(notes[0]?.state,).toBe('making',);
          await setWorld({
            state,
            world: {
              mode: 'ok',
              taskPid: 4_242,
              taskStartTime,
            },
          },);
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          const ready = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(ready[0]?.state,).toBe('ready',);
          const events = await sandboxEvents(state,);
          const stopped = events.find(function endedMaker(event,) {
            return event.event === 'maker-stop';
          },);
          expect(stopped?.pid,).toBe(4_242,);
          expect(stopped?.startTime,).toBe(taskStartTime,);
          expect(stopped?.killed,).toEqual([4_242,],);
          expect(stopped?.kept,).toEqual([{ name: 'winapp.exe', pid: 5_000, },],);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'an exec whose host call fails stops the task before removing its files and identity',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T12:00:00.0000000Z';
        await setWorld({
          state,
          world: {
            mode: 'ok',
            taskHostCallBroke: true,
            taskHostCallBrokeKind: 'exec',
            taskPid: 4_242,
            taskStartTime,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                command: ['cmd.exe', '/c', 'ping', '-n', '999', '127.0.0.1',],
                kind: 'exec',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-exec-broke',
              waitMilliseconds: 50,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('broke',);
          const events = await sandboxEvents(state,);
          const brokeAt = events.findIndex(function hostBroke(event,) {
            return event.event === 'task-host-call-broke';
          },);
          const stopAt = events.findIndex(function stopped(event,) {
            return event.event === 'task-stop';
          },);
          expect(brokeAt,).toBeGreaterThanOrEqual(0,);
          expect(stopAt,).toBeGreaterThan(brokeAt,);
          const stopped = events[stopAt] ?? {};
          expect(stopped.killed,).toEqual([4_242, 4_243, 4_244,],);
          expect(stopped.startTime,).toBe(taskStartTime,);
          const left = (await readdir(join(root, 'sb-1',),)).filter(function taskFile(name,) {
            return name.startsWith('out-',) || name.startsWith('err-',) || name.startsWith('status-',)
              || name.startsWith('task-',);
          },);
          expect(left,).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'answers a command line over the cmd.exe limit with status 1 and its message',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Script whose encoded command line is longer than cmd.exe holds.
           */
          const longScript = [
            '# long direct script',
            `# ${'x'.repeat(3_500,)}`,
          ].join('\n',);
          const answer = await runSandboxHostPowerShell({
            alias: 'win-host',
            deadlineMs: 5_000,
            input: '',
            script: longScript,
          },);
          expect(answer.status,).toBe(1,);
          expect(answer.stderr,).toContain('The command line is too long.',);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'runs a script too long for the cmd.exe command line over standard input and keeps its status',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Long script whose own status is 7.
           */
          const longScript = [
            '# mvm-stand-in-exit 7',
            `# ${'x'.repeat(3_500,)}`,
          ].join('\n',);
          const unbounded = await runSandboxHostPowerShell({
            alias: 'win-host',
            script: longScript,
          },);
          expect(unbounded.status,).toBe(7,);
          const bounded = await runSandboxHostPowerShell({
            alias: 'win-host',
            deadlineMs: 5_000,
            script: longScript,
          },);
          expect(bounded.status,).toBe(7,);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends a task child that holds the files after its parent is gone',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T13:00:00.0000000Z';
        await setWorld({
          state,
          world: {
            mode: 'ok',
            taskChildren: [
              {
                parentPid: 4_242,
                pid: 5_100,
                startTime: '2026-12-31T13:00:01.0000000Z',
              },
            ],
            taskPid: 4_242,
            taskProcessDied: true,
            taskStartTime,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                command: ['cmd.exe', '/c', 'ping', '-n', '999', '127.0.0.1',],
                kind: 'exec',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-exec-child',
              waitMilliseconds: 50,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('the wait for the exec task of Windows Sandbox sb-1 on host win-host ended without an exit status',);
          const events = await sandboxEvents(state,);
          const stopped = events.find(function stoppedTask(event,) {
            return event.event === 'task-stop';
          },);
          expect(stopped?.killed,).toEqual([5_100,],);
          const left = (await readdir(join(root, 'sb-1',),)).filter(function taskFile(name,) {
            return name.startsWith('out-',) || name.startsWith('err-',) || name.startsWith('status-',)
              || name.startsWith('task-',);
          },);
          expect(left,).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends old children before a reused process number but leaves the new process children alone',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T13:10:00.0000000Z';
        await setWorld({
          state,
          world: {
            mode: 'ok',
            runningTaskStartTime: '2026-12-31T13:15:00.0000000Z',
            taskChildren: [
              {
                parentPid: 4_242,
                pid: 5_100,
                startTime: '2026-12-31T13:10:01.0000000Z',
              },
              {
                parentPid: 4_242,
                pid: 5_200,
                startTime: '2026-12-31T13:15:01.0000000Z',
              },
            ],
            taskNeverWritesStatus: true,
            taskPid: 4_242,
            taskStartTime,
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                command: ['cmd.exe', '/c', 'ping', '-n', '999', '127.0.0.1',],
                kind: 'exec',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-exec-reused',
              waitMilliseconds: 50,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('ended without an exit status',);
          const events = await sandboxEvents(state,);
          const stopped = events.find(function stoppedTask(event,) {
            return event.event === 'task-stop';
          },);
          expect(stopped?.killed,).toEqual([5_100,],);
          const left = (await readdir(join(root, 'sb-1',),)).filter(function taskFile(name,) {
            return name.startsWith('out-',) || name.startsWith('err-',) || name.startsWith('status-',)
              || name.startsWith('task-',);
          },);
          expect(left,).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'keeps the task identity file when ending its programs fails',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        await setWorld({
          state,
          world: {
            mode: 'ok',
            stopTaskFails: true,
            taskNeverWritesStatus: true,
            taskPid: 4_242,
            taskStartTime: '2026-12-31T13:20:00.0000000Z',
          },
        },);
        await withEnv(envOf({ root, state, },), async () => {
          let caught: unknown;
          try {
            await runSandboxTask({
              alias: 'win-host',
              folder: join(root, 'sb-1',),
              operation: {
                kind: 'stop',
                sandboxId: '11111111-1111-1111-1111-111111111111',
              },
              taskName: 'mvm-sbx-stop-fails',
              waitMilliseconds: 20,
              winapp: String.raw`C:\ProgramData\mvm\winapp\winapp.exe`,
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('ended without an exit status',);
          const left = await readdir(join(root, 'sb-1',),);
          expect(left.some(function identity(name,) {
            return name.startsWith('task-',) && name.endsWith('.json',);
          },),).toBe(true,);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'destroy ends a task child found in the machine folder before removing it',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T13:30:00.0000000Z';
        await withEnv(envOf({ root, state, },), async () => {
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          const folder = join(root, 'sb-1',);
          await writeFile(
            join(folder, 'task-orphan.json',),
            JSON.stringify({ pid: 4_242, startTime: taskStartTime, },),
          );
          await writeFile(join(folder, 'out-orphan.txt',), 'held',);
          await writeFile(join(folder, 'task-alive',), 'held',);
          await setWorld({
            state,
            world: {
              mode: 'ok',
              taskChildren: [
                {
                  parentPid: 4_242,
                  pid: 5_100,
                  startTime: '2026-12-31T13:30:01.0000000Z',
                },
              ],
              taskProcessDied: true,
              taskProcessDiedPid: 4_242,
              taskStartTime,
            },
          },);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
          const notes = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(notes,).toHaveLength(0,);
          const events = await sandboxEvents(state,);
          const stopped = events.find(function stoppedOrphan(event,) {
            return (event.event === 'task-stop') && (event.pid === 4_242);
          },);
          expect(stopped?.killed,).toEqual([5_100,],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'destroy ends a task still running after its mvm was killed before removing it',
      fn: async () => {
        const { root, state, } = await sandboxWorld();
        const taskStartTime = '2026-12-31T13:40:00.0000000Z';
        await withEnv(envOf({ root, state, },), async () => {
          await windowsSandboxBackend.create({
            host: 'win-host',
            memoryGiB: 1,
            name: 'sb-1',
          },);
          const folder = join(root, 'sb-1',);
          await writeFile(
            join(folder, 'task-killed-mvm.json',),
            JSON.stringify({ pid: 4_242, startTime: taskStartTime, },),
          );
          await writeFile(join(folder, 'out-killed-mvm.txt',), 'held',);
          await writeFile(join(folder, 'task-alive',), 'held',);
          await setWorld({
            state,
            world: {
              mode: 'ok',
              runningTaskStartTime: taskStartTime,
              taskStartTime,
            },
          },);
          await windowsSandboxBackend.destroy({ word: 'sb-1', },);
          const notes = await readHostNotes({ alias: 'win-host', os: 'windows', },);
          expect(notes,).toHaveLength(0,);
          const events = await sandboxEvents(state,);
          const stopped = events.find(function stoppedTask(event,) {
            return (event.event === 'task-stop') && (event.pid === 4_242);
          },);
          expect(stopped?.killed,).toEqual([4_242, 4_243, 4_244,],);
        },);
      },
      timeout: 120_000,
    },),
  ],
},);
