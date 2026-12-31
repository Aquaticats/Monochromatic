/**
 The Hyper-V `run-commit` port: a fresh Linux machine each run with its deadline
 task and no kept template, the size and memory refusal of `create`, streamed
 output over the relay's SSH, a byte-exact pull, and the machine ended at the
 end, on an interrupt and when setup fails.

 Every host program is the stand-in `../hosts/fixture.ssh-stand-in.ts`, and the
 guest SSH client is the shared stand-in
 `../host-run-commit/fixture.run-commit-guest-ssh-stand-in.ts`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  existsSync,
} from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createHyperVRunCommitPort,
  createProviderRecordStore,
  HOST_ROOT_FOLDER_ENV,
  HOST_SCP_COMMAND_ENV,
  HOSTS_FILE_ENV,
  HYPER_V_BASE_DISK_ENV,
  HYPER_V_DATA_DIR_ENV,
  HYPER_V_GUEST_SSH_COMMAND_ENV,
  readHyperVNotes,
  runCommitWithPorts,
} from '../../../dist/final/node/index.mjs';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  '../hosts/fixture.ssh-stand-in.ts',
);

/**
 Guest SSH stand-in program path.
 */
const GUEST_SSH_STAND_IN = join(
  import.meta.dirname,
  '../host-run-commit/fixture.run-commit-guest-ssh-stand-in.ts',
);

/**
 Alias the tests name in their hosts file.
 */
const HOST_ALIAS = 'x13-win';

await mkdir(join(homedir(), 'temp', 'agent',), { recursive: true, },);
const ROOT = await mkdtemp(join(homedir(), 'temp', 'agent', 'hvrc-',),);
const RECORDS = createProviderRecordStore({
  dir: join(ROOT, 'provider-records',),
},);
const STATE = join(ROOT, 'state',);
const HOST_ROOT = join(ROOT, 'host-root',);
const DATA_DIR = join(ROOT, 'data',);
const BASE_DISK = join(HOST_ROOT, 'base.vhdx',);
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();
await mkdir(STATE, { recursive: true, },);
await mkdir(HOST_ROOT, { recursive: true, },);
await mkdir(DATA_DIR, { recursive: true, },);
await writeFile(BASE_DISK, 'stand-in base disk\n',);
await writeFile(
  join(STATE, 'hosts.jsonc',),
  JSON.stringify({
    hosts: {
      [HOST_ALIAS]: { backends: ['hyper-v',], },
    },
  },),
);

/**
 Environment installed for every call of one case.
 */
function envOf(extra: Readonly<Record<string, string>> = {},): Readonly<Record<string, string>> {
  return {
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    [HOST_ROOT_FOLDER_ENV]: HOST_ROOT,
    [HOST_SCP_COMMAND_ENV]: JSON.stringify([
      STAND_IN_RUNTIME,
      SSH_STAND_IN,
      '--scp',
    ],),
    [HOSTS_FILE_ENV]: join(STATE, 'hosts.jsonc',),
    [HYPER_V_BASE_DISK_ENV]: BASE_DISK,
    [HYPER_V_DATA_DIR_ENV]: DATA_DIR,
    [HYPER_V_GUEST_SSH_COMMAND_ENV]: JSON.stringify([
      STAND_IN_RUNTIME,
      GUEST_SSH_STAND_IN,
    ],),
    MVM_FAKE_HOST_ALIAS: HOST_ALIAS,
    MVM_FAKE_SSH_DIR: STATE,
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
    ...extra,
  };
}

/**
 Installs environment variables for the callback and restores them after.
 */
async function withEnv<T>(
  extra: Readonly<Record<string, string>>,
  fn: () => Promise<T>,
): Promise<T> {
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(envOf(extra,),)) {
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
 Reads the machines the stand-in host holds.
 */
async function standInMachines(): Promise<readonly Record<string, unknown>[]> {
  try {
    const parsed: unknown = JSON.parse(await readFile(
      join(STATE, HOST_ALIAS, 'hyperv-vms.json',),
      'utf8',
    ),);
    return Array.isArray(parsed,) ? parsed as readonly Record<string, unknown>[] : [];
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Reads the create calls the stand-in host recorded.
 */
async function createLog(): Promise<readonly Record<string, unknown>[]> {
  try {
    return (await readFile(
      join(STATE, HOST_ALIAS, 'hyper-v-create-log.jsonl',),
      'utf8',
    ))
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
 Reads the deadline tasks the stand-in host recorded.
 */
async function deadlineTasks(): Promise<readonly string[]> {
  try {
    const parsed: unknown = JSON.parse(await readFile(
      join(STATE, HOST_ALIAS, 'tasks.json',),
      'utf8',
    ),);
    if (((typeof parsed) !== 'object') || (parsed === null))
      return [];
    return Object.keys(parsed,)
      .filter(function deadline(name,) {
        return name.startsWith('mvm-deadline-',);
      },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Reads the notes the host root holds, by file name.
 */
async function noteFiles(): Promise<readonly string[]> {
  try {
    return (await readdir(join(HOST_ROOT, 'notes',),))
      .filter(function note(name,) {
        return name.endsWith('.json',);
      },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Clears the stand-in host's machines, create log, tasks, notes and world so one
 case starts on a host of its own.
 */
async function resetHost(): Promise<void> {
  await Promise.all([
    rm(join(STATE, HOST_ALIAS, 'hyperv-vms.json',), { force: true, },),
    rm(join(STATE, HOST_ALIAS, 'hyper-v-create-log.jsonl',), { force: true, },),
    rm(join(STATE, HOST_ALIAS, 'tasks.json',), { force: true, },),
  ],);
  await rm(join(HOST_ROOT, 'notes',), { force: true, recursive: true, },);
  await writeFile(join(STATE, `${HOST_ALIAS}.json`,), JSON.stringify({ mode: 'ok', },),);
}

/**
 Waits by polling a condition, bounded.

 @param condition - predicate to reach

 @param label - what the wait names
 */
async function waitFor(condition: () => Promise<boolean>, label: string,): Promise<void> {
  const began = Date.now();
  // oxlint-disable-next-line no-await-in-loop -- bounded poll of the condition
  while (!await condition()) {
    if ((Date.now() - began) > 30_000)
      throw new Error(`timed out waiting for ${label}`,);
    // oxlint-disable-next-line no-await-in-loop -- bounded wait between looks
    await new Promise(function tick(resolve,) {
      setTimeout(resolve, 20,);
    },);
  }
}

/**
 One port with a machine already made by the stand-in host.
 */
async function createdPort({
  name,
  memoryGiB = 1,
  vcpus = 1,
}: {
  readonly name: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<{ readonly port: ReturnType<typeof createHyperVRunCommitPort>; readonly id: string }> {
  const port = createHyperVRunCommitPort({ host: HOST_ALIAS, },);
  await port.createMachine({
    memoryGiB,
    name,
    templateName: 'work-template',
    templatePresent: false,
    vcpus,
  },);
  const machines = await standInMachines();
  const machine = machines.find(function named(entry) {
    return entry.name === `mvm-${name}`;
  },);
  return {
    id: (typeof machine?.id) === 'string' ? machine.id : '',
    port,
  };
}

//endregion Fixtures

await describe({
  name: 'Hyper-V run-commit port',
  concurrency: 1,
  timeout: 120_000,
  children: [
    it({
      name: 'a fresh machine each run, no kept template, and a deadline task on every create',
      fn: async () => {
        await resetHost();
        await withEnv({}, async () => {
          const first = await createdPort({ name: 'fresh-a', },);
          expect(await deadlineTasks(),).toHaveLength(1,);
          const log = await createLog();
          expect(log.at(-1,),).toMatchObject({
            memoryGiB: 1,
            vcpus: 1,
          },);
          await first.port.destroyMachine({
            name: 'fresh-a',
            templatePresent: false,
            templateSaved: false,
          },);
          const port = createHyperVRunCommitPort({ host: HOST_ALIAS, },);
          expect(await port.listTemplates(),).toEqual([],);
          await port.destroyMachine({
            name: 'fresh-b',
            templatePresent: false,
            templateSaved: false,
          },);
          const second = await createdPort({ name: 'fresh-b', },);
          expect(second.id,).not.toBe(first.id,);
          expect((await createLog()).length,).toBe(2,);
          await second.port.destroyMachine({
            name: 'fresh-b',
            templatePresent: false,
            templateSaved: false,
          },);
          expect(await standInMachines(),).toEqual([],);
          expect(await deadlineTasks(),).toEqual([],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'refuses more than half the memory the host has, as create does, and passes size to create',
      fn: async () => {
        await resetHost();
        await withEnv({}, async () => {
          const port = createHyperVRunCommitPort({ host: HOST_ALIAS, },);
          let refused: unknown;
          try {
            await port.createMachine({
              memoryGiB: 3,
              name: 'too-big',
              templateName: 'work-template',
              templatePresent: false,
              vcpus: 1,
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('would take more than half of it',);
          expect(await createLog(),).toEqual([],);
          const made = await createdPort({ name: 'sized', },);
          expect((await createLog()).at(-1,),).toMatchObject({
            memoryGiB: 1,
            vcpus: 1,
          },);
          await made.port.destroyMachine({
            name: 'sized',
            templatePresent: false,
            templateSaved: false,
          },);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'streams the command output while it runs over the relay SSH and stops it on interrupt',
      fn: async () => {
        const reached = join(ROOT, 'stream-reached',);
        const release = join(ROOT, 'stream-release',);
        await resetHost();
        await rm(reached, { force: true, },);
        await rm(release, { force: true, },);
        await withEnv({
          MVM_GUEST_SSH_LONG_MARKER: 'long-marker',
          MVM_GUEST_SSH_STREAM_MARKER: 'stream-marker',
          MVM_GUEST_SSH_STREAM_REACHED: reached,
          MVM_GUEST_SSH_STREAM_RELEASE: release,
        }, async () => {
          const { port, } = await createdPort({ name: 'stream', },);
          /**
           Original standard output writer.
           */
          const originalWrite = process.stdout.write.bind(process.stdout,);
          /**
           Chunks the streamed command wrote to standard output.
           */
          const chunks: string[] = [];
          process.stdout.write = (function capture(chunk: unknown,) {
            chunks.push(String(chunk,),);
            return true;
          }) as typeof process.stdout.write;
          using _restoreStdout = {
            [Symbol.dispose]() {
              process.stdout.write = originalWrite;
            },
          };
          const running = port.streamCommand({
            name: 'stream',
            words: ['sh', '-c', 'stream-marker',],
          },);
          await waitFor(async function hasReached() {
            return existsSync(reached,);
          }, 'the first streamed chunk',);
          expect(chunks.join('',),).toContain('first chunk',);
          expect(chunks.join('',),).not.toContain('second chunk',);
          await writeFile(release, 'go',);
          expect(await running,).toBe(0,);
          expect(chunks.join('',),).toContain('second chunk',);
          const abort = new AbortController();
          const long = port.streamCommand({
            name: 'stream',
            signal: abort.signal,
            words: ['sh', '-c', 'long-marker',],
          },);
          await waitFor(async function hasStarted() {
            return chunks.join('',)
              .includes('long started',);
          }, 'the long command to start',);
          abort.abort();
          expect(await long,).toBe(130,);
          await port.destroyMachine({
            name: 'stream',
            templatePresent: false,
            templateSaved: false,
          },);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'pulls a file byte for byte as root over the relay SSH',
      fn: async () => {
        /**
         Bytes the stand-in guest answers, including NUL and high bytes.
         */
        const bytes = Buffer.from([0, 1, 2, 127, 128, 200, 255, 10, 13, 0,],);
        const guestFile = join(ROOT, 'pulled-bytes.bin',);
        await writeFile(guestFile, bytes,);
        const log = join(ROOT, 'guest-ssh-pull.log',);
        await rm(log, { force: true, },);
        await resetHost();
        await withEnv({
          MVM_GUEST_SSH_LOG: log,
          MVM_GUEST_SSH_PULL_FILE: guestFile,
        }, async () => {
          const { port, } = await createdPort({ name: 'pull', },);
          const pulled = await port.pullFile({
            guestPath: '/root/result.bin',
            name: 'pull',
          },);
          expect(pulled.equals(bytes,),).toBe(true,);
          const calls = (await readFile(log, 'utf8',))
            .split('\n',)
            .filter(Boolean,)
            .map(function parsed(line,) {
              return JSON.parse(line,) as { readonly remoteCommand: string; };
            },);
          expect(calls.some(function rootCat(call) {
            return call.remoteCommand.includes(`sudo --non-interactive -- cat -- '/root/result.bin'`,);
          },),).toBe(true,);
          await port.destroyMachine({
            name: 'pull',
            templatePresent: false,
            templateSaved: false,
          },);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'ends the machine when setup fails, and on Ctrl-C',
      fn: async () => {
        await resetHost();
        const fixture = await copyGitRepository({ root: join(ROOT, 'git-fail',), },);
        const port = createHyperVRunCommitPort({ host: HOST_ALIAS, },);
        const outcome = await withEnv({
          MVM_GUEST_SSH_FAIL_MARKER: 'command_started=0',
        }, async function runOnce() {
          return await runCommitWithPorts({
            args: {
              memoryGiB: 1,
              quietReport: true,
              vcpus: 1,
              words: ['true',],
            },
            attemptsFor: () => [{
              create: { memoryGiB: 1, vcpus: 1, },
              port,
              provider: 'hyper-v',
            },],
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
        },);
        expect(outcome.exitCode,).toBe(125,);
        expect(await standInMachines(),).toEqual([],);
        expect(await noteFiles(),).toEqual([],);
        expect(await deadlineTasks(),).toEqual([],);
        const notes = await withEnv({}, async function readNotes() {
          return await readHyperVNotes(HOST_ALIAS,);
        },);
        expect(notes,).toEqual([],);

        const longFixture = await copyGitRepository({ root: join(ROOT, 'git-long',), },);
        const childScript = `
const mod = await import(process.env.MVM_PROBE_ENTRY);
const port = mod.createHyperVRunCommitPort({ host: process.env.MVM_PROBE_HOST });
const records = mod.createProviderRecordStore({ dir: process.env.MVM_PROBE_RECORDS });
await mod.runCommitWithPorts({
  args: { memoryGiB: 1, quietReport: true, vcpus: 1, words: ['long-marker'] },
  attemptsFor: () => [{ create: { memoryGiB: 1, vcpus: 1 }, port, provider: 'hyper-v' }],
  records,
  root: process.env.MVM_PROBE_WORK,
  validateName: () => {},
});
`;
        const child = spawn(
          process.execPath,
          ['--input-type=module-typescript', '-e', childScript,],
          {
            env: {
              ...process.env,
              ...envOf({ MVM_GUEST_SSH_LONG_MARKER: 'long-marker', },),
              MVM_PROBE_ENTRY: join(import.meta.dirname, '../../../dist/final/node/index.mjs',),
              MVM_PROBE_HOST: HOST_ALIAS,
              MVM_PROBE_RECORDS: RECORDS.dir,
              MVM_PROBE_WORK: longFixture.work,
            },
            stdio: ['ignore', 'pipe', 'pipe',],
          },
        );
        const output: string[] = [];
        child.stdout?.on('data', function got(chunk: Buffer,) {
          output.push(chunk.toString('utf8',),);
        },);
        await waitFor(async function started() {
          return output.join('',)
            .includes('long started',);
        }, 'the child run to start its long command',);
        child.kill('SIGINT',);
        await once(child, 'close',);
        await waitFor(async function gone() {
          return ((await standInMachines()).length === 0)
            && ((await noteFiles()).length === 0)
            && ((await deadlineTasks()).length === 0);
        }, 'the interrupted machine to be gone',);
      },
      timeout: 120_000,
    },),
  ],
},);
