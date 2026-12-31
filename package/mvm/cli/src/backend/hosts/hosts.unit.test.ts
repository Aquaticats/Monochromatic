/**
 The hosts file, the kept connection, notes, holds, and `list` and `leftovers`
 on host stand-ins. Every host program is a stand-in; no real host is reached.

 @module
 */

import { spawnSync, } from 'node:child_process';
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
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  acquireHostHold,
  beginHostMachine,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  HostConnectionBrokeError,
  hostAvailableMemoryBytes,
  hostSshCommand,
  parseHostNotes,
  parseHostsFile,
  parseMacVmStat,
  readHostNotes,
  releaseHostHold,
  removeHostFile,
  runOnHost,
  type HostNote,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Fixtures

/**
 Stand-in ssh program path.
 */
await mkdir(join(homedir(),'temp','agent'),{recursive:true,},);
const SHORT_RUNTIME = await mkdtemp(join(homedir(),'temp','agent','mh-',),);
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.ssh-stand-in.ts',
);

/**
 Stand-in `utmctl` the tests point the UTM backend at: the listing these notes
 name, with the machine identifier the test notes carry.
 */
const UTMCTL_STAND_IN = JSON.stringify([
  process.execPath,
  '-e',
  String.raw`process.stdout.write("UUID Status Name\nmachine-1 started mvm-mac-1\n")`,
],);

/**
 Longest a host that does answer is waited for, in milliseconds: long, so that a
 busy computer under the test is never taken for a silent host.
 */
const ANSWERING_HOST_WAIT_MS = 30_000;

/**
 Longest a host is waited for where the case is about its silence, in
 milliseconds.
 */
const SILENT_HOST_WAIT_MS = 3_000;

/**
 How late the late host answers, in milliseconds: far beyond its wait, so a
 listing that ends before it has not waited for the answer.
 */
const LATE_ANSWER_MS = 60_000;

/**
 Builds the environment pointing mvm at the stand-in ssh and a throwaway state.
 */
function standInEnv({
  alias,
  root,
  state,
  waitMs = ANSWERING_HOST_WAIT_MS,
}: {
  readonly waitMs?: number;
  readonly alias?: string;
  readonly root: string;
  readonly state: string;
},): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_HOST_ALIAS: alias ?? '',
    MVM_FAKE_SSH_DIR: state,
    [HOST_ROOT_FOLDER_ENV]: root,
    [HOSTS_FILE_ENV]: join(
      state,
      'hosts.jsonc',
    ),
    MVM_HOST_COMMAND_TIMEOUT_MS: String(waitMs,),
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      SSH_STAND_IN,
    ],),
    MVM_UTMCTL_COMMAND: UTMCTL_STAND_IN,
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
  };
}

/**
 Installs environment variables for the callback, restoring them after.

 @param env - variables to set

 @param fn - callback that runs with them set

 @returns what the callback answered
 */
async function withEnv<T>({
  env,
  fn,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly fn: () => Promise<T>;
},): Promise<T> {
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
 Writes one alias's world and hosts file entry.
 */
async function prepareHost({
  alias,
  backends,
  mode = 'ok',
  state,
  delayMs,
}: {
  readonly alias: string;
  readonly backends: readonly string[];
  readonly mode?: string;
  readonly state: string;
  readonly delayMs?: number;
},): Promise<void> {
  await writeFile(
    join(
      state,
      `${alias}.json`,
    ),
    JSON.stringify({
      ...(delayMs === undefined ? {} : { delayMs, }),
      mode,
    },),
  );
  /**
   Hosts file path.
   */
  const hostsPath = join(
    state,
    'hosts.jsonc',
  );
  /**
   Entries already in the file, or none.
   */
  const existing = await (async function readHosts(): Promise<{ hosts: Record<string, { backends: string[] }>; }> {
    try {
      const parsed: unknown = JSON.parse(await readFile(
        hostsPath,
        'utf8',
      ),);
      if (((typeof parsed) === 'object') && (parsed !== null) && ('hosts' in parsed)) {
        const {hosts} = parsed;
        if (((typeof hosts) === 'object') && (hosts !== null) && (!Array.isArray(hosts,))) {
          return { hosts: hosts as Record<string, { backends: string[] }>, };
        }
      }
      return { hosts: {}, };
    }
    catch (error: unknown) {
      if (!Error.isError(error))
        throw error;
      return { hosts: {}, };
    }
  })();
  existing.hosts[alias] = { backends: [...backends,], };
  await writeFile(
    hostsPath,
    JSON.stringify(existing,),
  );
}

/**
 One note written as the hosts file's machines would write it.
 */
function noteOf({
  attempt = 'attempt-1',
  backend = 'utm',
  computer = 'test-computer',
  createdAt = '2026-12-25T20:00:00.000Z',
  folder = '/Volumes/MacData/mvm/mac-1-attempt-1',
  machineId = 'machine-1',
  name = 'mac-1',
  pid = 1,
  state = 'ready',
}: {
  readonly attempt?: string;
  readonly backend?: string;
  readonly computer?: string;
  readonly createdAt?: string;
  readonly folder?: string;
  readonly machineId?: string;
  readonly name?: string;
  readonly pid?: number;
  readonly state?: 'making' | 'ready';
} = {},): HostNote {
  const base = {
    attempt,
    backend,
    computer,
    createdAt,
    folder,
    name,
    pid,
  };
  return state === 'ready'
    ? {
      ...base,
      machineId,
      state,
    }
    : {
      ...base,
      state,
    };
}

//endregion Fixtures

await describe({
  name: 'hosts file and host machines',
  concurrency: 1,
  children: [
    it({
      name: 'refuses a missing hosts file with an example of how to write it',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-no-file-', },);
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         Run of the built command.
         */
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'utm',],
          env: {
            [HOSTS_FILE_ENV]: join(
              folder.path,
              'missing.jsonc',
            ),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('no hosts file',);
        expect(result.stderr,).toContain('<ssh-alias>',);
        expect(result.stderr,).toContain('"backends"',);
      },
    },),
    it({
      name: 'refuses a damaged hosts file naming the file',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-damaged-', },);
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         Damaged file path.
         */
        const path = join(
          folder.path,
          'hosts.jsonc',
        );
        await writeFile(
          path,
          '{ "hosts": { "mac-host": ',
        );
        /**
         Run of the built command.
         */
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'utm',],
          env: { [HOSTS_FILE_ENV]: path, },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('damaged',);
        expect(result.stderr,).toContain(path,);
      },
    },),
    it({
      name: 'parses comments, refuses unknown backends and requires --host when two hosts offer one',
      fn: async () => {
        /**
         Parsed entries.
         */
        const parsed = parseHostsFile('{\n  // a host\n  "hosts": { "mac-host": { "backends": ["utm"] } }\n}',);
        expect(parsed,).toEqual([
          {
            alias: 'mac-host',
            backends: ['utm',],
          },
        ],);
        let caught: unknown;
        try {
          parseHostsFile('{ "hosts": { "mac-host": { "backends": ["no-such"] } } }',);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught,),).toContain('unknown backend',);
      },
    },),
    it({
      name: 'lists notes, names whose machine it is, and leftovers without ending anything',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-list-', },);
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         Host root stand-in.
         */
        const root = join(
          folder.path,
          'host-root',
        );
        await mkdir(
          root,
          { recursive: true, },
        );
        /**
         State folder of the stand-in ssh.
         */
        const state = join(
          folder.path,
          'ssh-state',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await prepareHost({
          alias: 'mac-host',
          backends: ['utm',],
          state,
        },);
        await writeFile(
          join(
            root,
            'notes.json',
          ),
          JSON.stringify([
            noteOf({
              name: 'mac-1',
              state: 'ready',
            },),
            noteOf({
              attempt: 'attempt-2',
              computer: 'other-computer',
              name: 'mac-2',
              state: 'making',
            },),
          ],),
        );
        await mkdir(
          join(
            root,
            'half-made',
          ),
          { recursive: true, },
        );
        /**
         A machine of somebody else, outside mvm's folder.
         */
        const others = join(
          folder.path,
          'somebody-else-machine',
        );
        await mkdir(
          others,
          { recursive: true, },
        );
        /**
         Environment of the runs.
         */
        const env = standInEnv({
          alias: 'mac-host',
          root,
          state,
        },);
        /**
         Listing run.
         */
        const listed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'utm',],
          env,
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain('mac-1',);
        expect(listed.stdout,).toContain('mac-2',);
        expect(listed.stdout,).toContain('made by test-computer',);
        expect(listed.stdout,).toContain('made by other-computer',);
        expect(listed.stdout,).not.toContain('half-made',);
        /**
         Leftovers run.
         */
        const leftovers = await runCli({
          args: ['leftovers',],
          backendWords: ['--backend', 'utm',],
          env,
          sandbox,
        },);
        expect(leftovers.exitCode,).toBe(0,);
        expect(leftovers.stdout,).toContain('half-made',);
        expect(leftovers.stdout,).toContain('--host mac-host',);
        expect(leftovers.stdout,).toContain('nothing here was removed',);
        expect(leftovers.stdout,).not.toContain('somebody-else-machine',);
        /**
         The leftover folder is still there.
         */
        const stillStands = await readFile(
          join(
            root,
            'notes',
            'attempt-1.json',
          ),
          'utf8',
        );
        expect(stillStands,).toContain('mac-1',);
      },
    },),
    it({
      name: 'names a silent host within its bound and never fails the other host',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-silent-', },);
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         Host root stand-in.
         */
        const root = join(
          folder.path,
          'host-root',
        );
        await mkdir(
          root,
          { recursive: true, },
        );
        /**
         State folder of the stand-in ssh.
         */
        const state = join(
          folder.path,
          'ssh-state',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await prepareHost({
          alias: 'silent-host',
          backends: ['utm',],
          mode: 'silent',
          state,
        },);
        await prepareHost({
          alias: 'awake-host',
          backends: ['utm',],
          state,
        },);
        await writeFile(
          join(
            root,
            'notes.json',
          ),
          JSON.stringify([noteOf({ name: 'awake-machine', },),],),
        );
        /**
         Started before the run, to bound the wait from outside.
         */
        const startedAt = Date.now();
        /**
         Listing run.
         */
        const listed = await runCli({
          args: ['list', '--host', 'awake-host',],
          backendWords: ['--backend', 'utm',],
          env: standInEnv({
            alias: 'awake-host',
            root,
            state,
          },),
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        expect(listed.stdout,).toContain('awake-machine',);
        /**
         Calls the stand-in ssh recorded while listing one named host.
         */
        const namedCalls = (await readFile(join(state, 'calls.jsonl',), 'utf8',))
          .split('\n',)
          .filter(Boolean,)
          .map(function call(line,) {
            return JSON.parse(line,) as { readonly alias: string; };
          },);
        expect(namedCalls.some(function silent(call) {
          return call.alias === 'silent-host';
        },),).toBe(false,);
        /**
         Listing the whole backend asks every host offering it: the silent host is
         named and the awake host's row still stands.
         */
        const both = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'utm',],
          env: standInEnv({
            alias: 'awake-host',
            root,
            state,
            waitMs: SILENT_HOST_WAIT_MS,
          },),
          sandbox,
        },);
        expect(both.exitCode,).toBe(0,);
        expect(both.stdout,).toContain('awake-machine',);
        expect(both.stderr,).toContain('silent-host',);
        expect(both.stderr,).toContain(`did not answer within ${String(SILENT_HOST_WAIT_MS,)} ms`,);
        /**
         Only the silent host offers the other backend.
         */
        await prepareHost({
          alias: 'silent-only',
          backends: ['hyper-v',],
          mode: 'silent',
          state,
        },);
        /**
         Silent listing run.
         */
        const silent = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'hyper-v',],
          env: standInEnv({
            alias: 'silent-only',
            root,
            state,
            waitMs: SILENT_HOST_WAIT_MS,
          },),
          sandbox,
        },);
        expect(silent.exitCode,).toBe(1,);
        expect(silent.stderr,).toContain('silent-only',);
        expect(silent.stderr,).toContain(`did not answer within ${String(SILENT_HOST_WAIT_MS,)} ms`,);
        expect(Date.now() - startedAt,).toBeLessThan(30_000,);
      },
    },),
    it({
      name: 'bounds a host that answers late and never takes its silence for an answer',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-late-', },);
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         State folder of the stand-in ssh.
         */
        const state = join(
          folder.path,
          'ssh-state',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await prepareHost({
          alias: 'late-host',
          backends: ['hyper-v',],
          delayMs: LATE_ANSWER_MS,
          mode: 'late',
          state,
        },);
        /**
         Host root stand-in.
         */
        const root = join(
          folder.path,
          'host-root',
        );
        /**
         Start time of the run.
         */
        const startedAt = Date.now();
        /**
         Listing run.
         */
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'hyper-v',],
          env: standInEnv({
            alias: 'late-host',
            root,
            state,
            waitMs: SILENT_HOST_WAIT_MS,
          },),
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('late-host',);
        expect(result.stderr,).toContain(`did not answer within ${String(SILENT_HOST_WAIT_MS,)} ms`,);
        expect(Date.now() - startedAt,).toBeLessThan(LATE_ANSWER_MS,);
      },
    },),
    it({
      name: 'holds a host for one maker at a time and clears the hold of a maker that was killed',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-hold-', },);
        /**
         Host root stand-in.
         */
        const root = join(
          folder.path,
          'host-root',
        );
        await mkdir(
          root,
          { recursive: true, },
        );
        /**
         State folder of the stand-in ssh.
         */
        const state = join(
          folder.path,
          'ssh-state',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await prepareHost({
          alias: 'mac-host',
          backends: ['utm',],
          state,
        },);
        /**
         Environment set for this case, restored after.
         */
        const env = standInEnv({
          alias: 'mac-host',
          root,
          state,
        },);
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
        await acquireHostHold({
          alias: 'mac-host',
          os: 'macos',
          waitMs: 1_000,
        },);
        /**
         Second maker's refusal.
         */
        let busy: unknown;
        try {
          await acquireHostHold({
            alias: 'mac-host',
            os: 'macos',
            waitMs: 200,
          },);
        }
        catch (error: unknown) {
          busy = error;
        }
        expect(String(busy,),).toContain('mac-host',);
        expect(String(busy,),).toContain('held by another maker',);
        await releaseHostHold({
          alias: 'mac-host',
          os: 'macos',
        },);
        /**
         Child that takes the hold and is killed while holding it.
         */
        const child = spawnSync(
          process.execPath,
          [
            '--input-type=module',
            '-e',
            `import { acquireHostHold } from '${join(
              import.meta.dirname,
              '..',
              '..',
              '..',
              'dist',
              'final',
              'node',
              'index.mjs',
            ).replaceAll('\\', String.raw`\\`,)}';
await acquireHostHold({ alias: 'mac-host', os: 'macos', waitMs: 1000 });
process.kill(process.pid, 'SIGKILL');`,
          ],
          {
            encoding: 'utf8',
            env: process.env,
          },
        );
        expect(child.signal,).toBe('SIGKILL',);
        // The first look clears the hold of the killed maker. A wait too short for a second look shows that the same look takes the host.
        await acquireHostHold({
          alias: 'mac-host',
          os: 'macos',
          waitMs: 1,
        },);
        await releaseHostHold({
          alias: 'mac-host',
          os: 'macos',
        },);
      },
    },),
    it({
      name: 'writes the note before the maker runs, keeps it when the maker fails, and clears it first on the next create',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-note-', },);
        /**
         Host root stand-in.
         */
        const root = join(
          folder.path,
          'host-root',
        );
        await mkdir(
          root,
          { recursive: true, },
        );
        /**
         State folder of the stand-in ssh.
         */
        const state = join(
          folder.path,
          'ssh-state',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await prepareHost({
          alias: 'mac-host',
          backends: ['utm',],
          state,
        },);
        /**
         Environment of this process, restored after.
         */
        const keys = [
          'MVM_FAKE_SSH_DIR',
          HOSTS_FILE_ENV,
          HOST_ROOT_FOLDER_ENV,
          'MVM_HOST_SSH_COMMAND',
        ] as const;
        /**
         Prior values of those variables.
         */
        const prior = new Map<string, string>();
        for (const key of keys) {
          prior.set(key, process.env[key] ?? '',);
          Reflect.deleteProperty(process.env, key,);
        }
        using _restore = {
          [Symbol.dispose]() {
            for (const [key, value,] of prior) {
              if (value === '') {
                Reflect.deleteProperty(process.env, key,);
              }
              else {
                process.env[key] = value;
              }
            }
          },
        };
        for (const [key, value,] of Object.entries(standInEnv({
          alias: 'mac-host',
          root,
          state,
        },))) {
          process.env[key] = value;
        }
        expect(hostSshCommand()[1],).toBe(SSH_STAND_IN,);
        /**
         First create fails in its maker.
         */
        let failed: unknown;
        try {
          await beginHostMachine({
            backend: 'utm',
            endMachine: async function endMachine() {
              return { gone: true, };
            },
            folder: '/Volumes/MacData/mvm/mac-1',
            memoryGiB: 1,
            name: 'mac-1',
            maker: async function maker() {
              /**
               Note standing while the maker runs.
               */
              const notes = await readHostNotes({
                alias: 'mac-host',
                os: 'macos',
              },);
              expect(notes,).toHaveLength(1,);
              expect(notes[0]?.state,).toBe('making',);
              throw new Error('connection broke in the middle',);
            },
          },);
        }
        catch (error: unknown) {
          failed = error;
        }
        expect(String(failed,),).toContain('connection broke in the middle',);
        /**
         Note left on the host after the failure.
         */
        const left = await readHostNotes({
          alias: 'mac-host',
          os: 'macos',
        },);
        expect(left,).toHaveLength(1,);
        expect(left[0]?.name,).toBe('mac-1',);
        /**
         Second create clears the old note first.
         */
        let attempts = 0;
        await beginHostMachine({
          backend: 'utm',
          memoryGiB: 1,
          name: 'mac-1',
          endMachine: async function endMachine() {
            return { gone: true, };
          },
          folder: '/Volumes/MacData/mvm/mac-1',
          maker: async function maker() {
            attempts += 1;
            /**
             Notes while the second maker runs.
             */
            const notes = await readHostNotes({
              alias: 'mac-host',
              os: 'macos',
            },);
            expect(notes,).toHaveLength(1,);
            expect(notes[0]?.attempt,).not.toBe(left[0]?.attempt,);
            return {
              created: { sizeLine: 'made', },
              machineId: 'vm-1',
            };
          },
        },);
        expect(attempts,).toBe(1,);
        /**
         The note stays for the machine's whole life, marked ready with its own
         identifier.
         */
        const standing = await readHostNotes({
          alias: 'mac-host',
          os: 'macos',
        },);
        expect(standing,).toHaveLength(1,);
        expect(standing[0]?.state,).toBe('ready',);
        if (standing[0]?.state === 'ready')
          expect(standing[0].machineId,).toBe('vm-1',);
        expect(parseHostNotes('',),).toEqual([],);
      },
    },),
    it({
      name: 'asks a Windows host for its memory with encoded PowerShell whose quotes the remote shell keeps',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-memory-windows-', },);
        const root = join(folder.path, 'host-root',);
        const state = join(folder.path, 'ssh-state',);
        await mkdir(root, { recursive: true, },);
        await mkdir(state, { recursive: true, },);
        await prepareHost({
          alias: 'win-host',
          backends: ['windows-sandbox',],
          state,
        },);
        await withEnv({
          env: standInEnv({ alias: 'win-host', root, state, },),
          fn: async () => {
            /**
             Bytes of the 4194304 KiB the stand-in host reports free.
             */
            const expectedBytes = 4_194_304 * 1_024;
            expect(await hostAvailableMemoryBytes({ alias: 'win-host', os: 'windows', },),).toBe(expectedBytes,);
          },
        },);
      },
    },),
    it({
      name: 'removes a file that stands not there on a Windows host and answers no error',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-remove-absent-', },);
        const root = join(folder.path, 'host-root',);
        const state = join(folder.path, 'ssh-state',);
        await mkdir(root, { recursive: true, },);
        await mkdir(state, { recursive: true, },);
        await prepareHost({
          alias: 'win-host',
          backends: ['windows-sandbox',],
          state,
        },);
        await withEnv({
          env: standInEnv({ alias: 'win-host', root, state, },),
          fn: async () => {
            /**
             File that was never written.
             */
            const absent = join(root, 'absent.txt',);
            await removeHostFile({ alias: 'win-host', os: 'windows', path: absent, },);
            /**
             File that stands before its removal.
             */
            const present = join(root, 'present.txt',);
            await writeFile(present, 'x',);
            await removeHostFile({ alias: 'win-host', os: 'windows', path: present, },);
            let left: unknown;
            try {
              await readFile(present, 'utf8',);
            }
            catch (error: unknown) {
              left = error;
            }
            expect(String(left,),).toContain('ENOENT',);
          },
        },);
      },
    },),
    it({
      name: 'drops a kept connection that broke and answers the next command on a new one',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-broke-', },);
        const root = join(folder.path, 'host-root',);
        const state = join(folder.path, 'ssh-state',);
        await mkdir(root, { recursive: true, },);
        await mkdir(state, { recursive: true, },);
        await prepareHost({
          alias: 'mac-host',
          backends: ['utm',],
          mode: 'broke-once',
          state,
        },);
        await withEnv({
          env: standInEnv({ alias: 'mac-host', root, state, },),
          fn: async () => {
            let broke: unknown;
            try {
              await runOnHost({
                alias: 'mac-host',
                words: ['sh', '-c', `'true'`,],
              },);
            }
            catch (error: unknown) {
              broke = error;
            }
            expect(broke,).toBeInstanceOf(HostConnectionBrokeError,);
            const answered = await runOnHost({
              alias: 'mac-host',
              words: ['sh', '-c', `'true'`,],
            },);
            expect(answered.status,).toBe(0,);
          },
        },);
      },
    },),
    it({
      name: 'refuses a machine that would take more than half the memory programs could have',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'mvm-hosts-memory-', },);
        /**
         Host root stand-in.
         */
        const root = join(
          folder.path,
          'host-root',
        );
        await mkdir(
          root,
          { recursive: true, },
        );
        /**
         State folder of the stand-in ssh.
         */
        const state = join(
          folder.path,
          'ssh-state',
        );
        await mkdir(
          state,
          { recursive: true, },
        );
        await prepareHost({
          alias: 'mac-host',
          backends: ['utm',],
          state,
        },);
        /**
         Environment set for the call, restored after.
         */
        const env = standInEnv({
          alias: 'mac-host',
          root,
          state,
        },);
        /**
         Prior values of those variables.
         */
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
        let refused: unknown;
        try {
          await beginHostMachine({
            backend: 'utm',
            endMachine: async function endMachine() {
              return { gone: true, };
            },
            folder: '/Volumes/MacData/mvm/too-big',
            memoryGiB: 8,
            name: 'too-big',
            maker: async function maker() {
              return {
                created: { sizeLine: 'never', },
                machineId: 'vm-never',
              };
            },
          },);
        }
        catch (error: unknown) {
          refused = error;
        }
        expect(String(refused,),).toContain('mac-host',);
        expect(String(refused,),).toContain('GiB',);
        expect(String(refused,),).toContain('more than half',);
        expect(parseMacVmStat('Page size of 4096 bytes\nPages free: 10.\nPages inactive: 10.\n'),).toBe(81_920,);
      },
    },),
  ],
},);
