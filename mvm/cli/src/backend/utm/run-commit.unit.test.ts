/**
 The UTM `run-commit` port: a fresh Linux machine each run with its timed-end
 launch agents and no kept template, the size and memory refusal of `create`,
 streamed output over guest SSH, a byte-exact pull as root, and the machine
 ended at the end, on an interrupt and when setup fails.

 The Mac's host programs are the stand-in `fixture.utm-ssh-stand-in.ts`; the
 guest SSH client is the shared stand-in
 `../host-run-commit/fixture.run-commit-guest-ssh-stand-in.ts`.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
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
  createProviderRecordStore,
  createUtmRunCommitPort,
  devToolsLockRoot,
  devToolsRecipeOf,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  readHostNotes,
  runCommitWithPorts,
} from '../../../dist/final/node/index.mjs';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 Stand-in ssh program path for the Mac.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.utm-ssh-stand-in.ts',
);

/**
 Guest SSH stand-in program path, shared with the Hyper-V tests.
 */
const GUEST_SSH_STAND_IN = join(
  import.meta.dirname,
  '../host-run-commit/fixture.run-commit-guest-ssh-stand-in.ts',
);

/**
 Alias the tests name in their hosts file.
 */
const HOST_ALIAS = 'mac-host';

await mkdir(join(homedir(), 'temp', 'agent',), { recursive: true, },);
const ROOT = await mkdtemp(join(homedir(), 'temp', 'agent', 'utmd-',),);
const RECORDS = createProviderRecordStore({
  dir: join(ROOT, 'provider-records',),
},);
const STATE = join(ROOT, 'state',);
const HOST_ROOT = join(ROOT, 'host-root',);
const DATA_DIR = join(ROOT, 'data',);
const BIN = join(ROOT, 'bin',);
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();
await mkdir(STATE, { recursive: true, },);
await mkdir(HOST_ROOT, { recursive: true, },);
await mkdir(DATA_DIR, { recursive: true, },);
await mkdir(BIN, { recursive: true, },);

/**
 Writes a finished base record and bundle folder into the world.
 */
async function writeBaseReady(): Promise<void> {
  /**
   Folder holding the repository lock the base recipe digest is read from.
   */
  const lockRoot = await devToolsLockRoot();
  if ((typeof lockRoot) !== 'string')
    throw new Error('the UTM run-commit test fixture needs a chromapm.lock.json',);
  /**
   Recipe digest of the Arm base the record names.
   */
  const recipe = await devToolsRecipeOf({
    architecture: 'arm64',
    root: lockRoot,
    system: 'ubuntu',
  },);
  const baseFolder = join(HOST_ROOT, 'base',);
  const bundle = join(baseFolder, 'mvm-base.utm',);
  await mkdir(join(bundle, 'Data',), { recursive: true, },);
  await writeFile(join(bundle, 'Data', 'disk.raw',), 'base disk',);
  await writeFile(
    join(baseFolder, 'base.json',),
    JSON.stringify({
      bundle,
      efiSourceSha256: 'efi',
      folder: baseFolder,
      imageSha256: 'image',
      madeAt: new Date()
        .toISOString(),
      qemuImgSourceSha256: 'qemu',
      recipeDigest: recipe.digest,
      state: 'ready',
      uuid: 'UUID-BASE',
    },),
  );
}

await writeBaseReady();
await writeFile(
  join(STATE, 'hosts.jsonc',),
  JSON.stringify({
    hosts: {
      [HOST_ALIAS]: { backends: ['utm',], },
    },
  },),
);
// ssh-keygen writes a disposable keypair at the requested path, so a create
// runs without the host's OpenSSH client.
await writeFile(
  join(BIN, 'ssh-keygen',),
  `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
const at = args.indexOf('-f')
if (at === -1) process.exit(2)
const file = args[at + 1]
fs.mkdirSync(path.dirname(file), { recursive: true })
fs.writeFileSync(file, 'private')
fs.writeFileSync(file + '.pub', 'ssh-ed25519 AAAATEST mvm\\n')
`,
  { mode: 0o755, },
);

/**
 Environment installed for every call of one case.
 */
function envOf(extra: Readonly<Record<string, string>> = {},): Readonly<Record<string, string>> {
  return {
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    [HOST_ROOT_FOLDER_ENV]: HOST_ROOT,
    [HOSTS_FILE_ENV]: join(STATE, 'hosts.jsonc',),
    MVM_FAKE_HOST_ALIAS: HOST_ALIAS,
    MVM_FAKE_SSH_DIR: STATE,
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    MVM_UTM_DATA_DIR: DATA_DIR,
    MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
    MVM_UTMCTL_COMMAND: JSON.stringify(['utmctl',],),
    MVM_UTMCTL_TIMEOUT_MS: '30000',
    PATH: `${BIN}:${process.env.PATH ?? ''}`,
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
 Lists the attempt folders under mvm's folder on the stand-in Mac, leaving out
 the base and bookkeeping entries.
 */
async function attemptFolders(): Promise<readonly string[]> {
  try {
    const entries = await readdir(HOST_ROOT,);
    return entries.filter(function attempt(name,) {
      return (name !== 'base') && (name !== 'notes')
        && (name !== 'notes.json') && (name !== 'hold.json');
    },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Lists the launch agent plists left in the stand-in Mac home.
 */
async function launchAgents(): Promise<readonly string[]> {
  try {
    return await readdir(join(STATE, HOST_ALIAS, 'home', 'Library', 'LaunchAgents',),);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Reads the UTM stand-in rows.
 */
async function utmRows(): Promise<readonly Record<string, unknown>[]> {
  try {
    const parsed: unknown = JSON.parse(await readFile(
      join(STATE, 'utm.json',),
      'utf8',
    ),);
    if (((typeof parsed) !== 'object') || (parsed === null))
      return [];
    const {rows} = (parsed as { readonly rows?: unknown; });
    return Array.isArray(rows,) ? rows as readonly Record<string, unknown>[] : [];
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Clears the stand-in Mac's machines, notes, agents, key folders and call logs so
 one case starts on a host of its own.
 */
async function resetWorld(): Promise<void> {
  await Promise.all([
    rm(join(STATE, 'mac-host',), { force: true, recursive: true, },),
    rm(join(STATE, 'calls.jsonl',), { force: true, },),
    rm(join(STATE, 'utmctl-calls.jsonl',), { force: true, },),
    rm(join(STATE, 'launchctl-calls.jsonl',), { force: true, },),
    rm(join(HOST_ROOT, 'notes',), { force: true, recursive: true, },),
    rm(join(HOST_ROOT, 'notes.json',), { force: true, },),
    rm(join(HOST_ROOT, 'hold.json',), { force: true, },),
    rm(join(DATA_DIR, 'keys',), { force: true, recursive: true, },),
  ],);
  const entries = await readdir(HOST_ROOT,);
  await Promise.all(entries
    .filter(function keepBase(name,) {
      return name !== 'base';
    },)
    .map(function remove(name,) {
      return rm(join(HOST_ROOT, name,), { force: true, recursive: true, },);
    },),);
  await writeFile(join(STATE, `${HOST_ALIAS}.json`,), JSON.stringify({ mode: 'ok', },),);
  await writeFile(join(STATE, 'utm.json',), JSON.stringify({ rows: [], silent: false, },),);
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
 One port with a machine already made by the stand-in Mac.
 */
async function createdPort({
  name,
  memoryGiB = 1,
  vcpus = 1,
}: {
  readonly name: string;
  readonly memoryGiB?: number;
  readonly vcpus?: number;
},): Promise<{ readonly port: ReturnType<typeof createUtmRunCommitPort>; readonly id: string }> {
  const port = createUtmRunCommitPort({ host: HOST_ALIAS, },);
  await port.createMachine({
    memoryGiB,
    name,
    templateName: 'work-template',
    templatePresent: false,
    vcpus,
  },);
  const notes = await readHostNotes({ alias: HOST_ALIAS, os: 'macos', },);
  const note = notes.find(function named(entry,) {
    return entry.name === name;
  },);
  return {
    id: (typeof note?.machineId) === 'string' ? note.machineId : '',
    port,
  };
}

//endregion Fixtures

await describe({
  name: 'UTM run-commit port',
  concurrency: 1,
  timeout: 120_000,
  children: [
    it({
      name: 'a fresh machine each run, no kept template, and timed-end launch agents on every create',
      fn: async () => {
        await resetWorld();
        await withEnv({}, async () => {
          const first = await createdPort({ name: 'fresh-a', },);
          expect(first.id,).not.toBe('',);
          expect(await launchAgents(),).toHaveLength(2,);
          expect((await utmRows()).some(function started(row,) {
            return (row.name === 'mvm-fresh-a') && (row.status === 'started');
          },),).toBe(true,);
          await first.port.destroyMachine({
            name: 'fresh-a',
            templatePresent: false,
            templateSaved: false,
          },);
          expect(await noteFiles(),).toEqual([],);
          expect(await attemptFolders(),).toEqual([],);
          expect(await launchAgents(),).toEqual([],);
          expect(await utmRows(),).toEqual([],);
          const port = createUtmRunCommitPort({ host: HOST_ALIAS, },);
          expect(await port.listTemplates(),).toEqual([],);
          await port.destroyMachine({
            name: 'fresh-b',
            templatePresent: false,
            templateSaved: false,
          },);
          const second = await createdPort({ name: 'fresh-b', },);
          expect(second.id,).not.toBe(first.id,);
          await second.port.destroyMachine({
            name: 'fresh-b',
            templatePresent: false,
            templateSaved: false,
          },);
          expect(await noteFiles(),).toEqual([],);
          expect(await attemptFolders(),).toEqual([],);
          expect(await launchAgents(),).toEqual([],);
        },);
      },
      timeout: 90_000,
    },),
    it({
      name: 'refuses more than half the memory the Mac has, as create does, and passes size to create',
      fn: async () => {
        await resetWorld();
        await withEnv({}, async () => {
          const port = createUtmRunCommitPort({ host: HOST_ALIAS, },);
          let refused: unknown;
          try {
            await port.createMachine({
              memoryGiB: 5,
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
          expect(await noteFiles(),).toEqual([],);
          const made = await createdPort({
            name: 'sized',
            memoryGiB: 3,
            vcpus: 4,
          },);
          const notes = await readHostNotes({ alias: HOST_ALIAS, os: 'macos', },);
          const note = notes.find(function named(entry,) {
            return entry.name === 'sized';
          },);
          const plist = await readFile(
            join(note?.folder ?? '', 'sized.utm', 'config.plist',),
            'utf8',
          );
          expect(plist,).toContain('<key>CPUCount</key><integer>4</integer>',);
          expect(plist,).toContain(`<key>MemorySize</key><integer>${String(3 * 1_024,)}</integer>`,);
          await made.port.destroyMachine({
            name: 'sized',
            templatePresent: false,
            templateSaved: false,
          },);
        },);
      },
      timeout: 90_000,
    },),
    it({
      name: 'streams the command output while it runs over guest SSH and stops it on interrupt',
      fn: async () => {
        const reached = join(ROOT, 'stream-reached',);
        const release = join(ROOT, 'stream-release',);
        await resetWorld();
        await rm(reached, { force: true, },);
        await rm(release, { force: true, },);
        await withEnv({
          MVM_GUEST_SSH_LONG_MARKER: 'long-marker',
          MVM_GUEST_SSH_STREAM_MARKER: 'stream-marker',
          MVM_GUEST_SSH_STREAM_REACHED: reached,
          MVM_GUEST_SSH_STREAM_RELEASE: release,
        }, async () => {
          const { port, } = await createdPort({ name: 'stream', },);
          const originalWrite = process.stdout.write.bind(process.stdout,);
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
      timeout: 90_000,
    },),
    it({
      name: 'pulls a file byte for byte as root over guest SSH',
      fn: async () => {
        const bytes = Buffer.from([0, 1, 2, 127, 128, 200, 255, 10, 13, 0,],);
        const guestFile = join(ROOT, 'pulled-bytes.bin',);
        await writeFile(guestFile, bytes,);
        const log = join(ROOT, 'guest-ssh-pull.log',);
        await rm(log, { force: true, },);
        await resetWorld();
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
          expect(calls.some(function rootBase64(call) {
            return call.remoteCommand.includes('sudo --non-interactive -- base64',);
          },),).toBe(true,);
          await port.destroyMachine({
            name: 'pull',
            templatePresent: false,
            templateSaved: false,
          },);
        },);
      },
      timeout: 90_000,
    },),
    it({
      name: 'ends the machine when setup fails, and on Ctrl-C',
      fn: async () => {
        await resetWorld();
        const fixture = await copyGitRepository({ root: join(ROOT, 'git-fail',), },);
        const port = createUtmRunCommitPort({ host: HOST_ALIAS, },);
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
              provider: 'utm',
            },],
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
        },);
        expect(outcome.exitCode,).toBe(125,);
        expect(await noteFiles(),).toEqual([],);
        expect(await attemptFolders(),).toEqual([],);
        expect(await launchAgents(),).toEqual([],);
        const notes = await withEnv({}, async function readNotes() {
          return await readHostNotes({ alias: HOST_ALIAS, os: 'macos', },);
        },);
        expect(notes,).toEqual([],);

        const longFixture = await copyGitRepository({ root: join(ROOT, 'git-long',), },);
        const childScript = `
const mod = await import(process.env.MVM_PROBE_ENTRY);
const port = mod.createUtmRunCommitPort({ host: process.env.MVM_PROBE_HOST });
const records = mod.createProviderRecordStore({ dir: process.env.MVM_PROBE_RECORDS });
await mod.runCommitWithPorts({
  args: { memoryGiB: 1, quietReport: true, vcpus: 1, words: ['long-marker'] },
  attemptsFor: () => [{ create: { memoryGiB: 1, vcpus: 1 }, port, provider: 'utm' }],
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
          return ((await noteFiles()).length === 0)
            && ((await attemptFolders()).length === 0)
            && ((await launchAgents()).length === 0);
        }, 'the interrupted machine to be gone',);
      },
      timeout: 120_000,
    },),
  ],
},);
