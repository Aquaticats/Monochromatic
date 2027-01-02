/**
 The UTM backend on stand-ins for ssh and the Mac's programs: identity by note
 and UUID, the timeout sentence, real states, leftovers, destroy and delete-after
 agents. No real Mac is reached.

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
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  basePrepareCommand,
  DEFAULT_LINUX_DISK_GIB,
  devToolsLockRoot,
  devToolsRecipeOf,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  makeUtmMachine,
  NETPLAN_HARDWARE_ADDRESS_SED_ARGS,
  parseUtmList,
  readHostNotes,
  registryHonoursDeleteAfter,
  scheduleUtmDeleteAfter,
  spawn,
  UtmNoAnswerError,
  utmAgentPlist,
  utmBackend,
  utmScreenshot,
  utmBaseBuildScript,
  UTM_COPY_RESIZE_COMMAND,
  utmCopyMakerScript,
  runUtmctl,
  utmDataDir,
  UTM_QEMU_IMG_HELPER_RPATH,
  writeHostNoteBeforeMachine,
} from '../../../dist/final/node/index.mjs';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.utm-ssh-stand-in.ts',
);

/**
 Stand-in ssh program for a Linux guest's screenshot command.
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
 One test world: throwaway root, stand-in ssh state, short runtime.
 */
type World = {
  readonly alias: string;
  readonly bin: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds a fresh world folder.
 */
async function makeWorld(): Promise<World> {
  /**
   Folder holding this world's state and host root.
   */
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'utw-',),);
  /**
   This computer's stand-in programs folder.
   */
  const bin = join(folder, 'local-bin',);
  /**
   Host root folder on the stand-in Mac.
   */
  const root = join(folder, 'host-root',);
  /**
   State folder of the stand-in ssh.
   */
  const state = join(folder, 'ssh-state',);
  await mkdir(bin, { recursive: true, },);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  // ssh-keygen writes a disposable keypair at the requested path, so a create
  // runs without the host's OpenSSH client.
  await writeFile(
    join(bin, 'ssh-keygen',),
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
    bin,
    root,
    state,
  };
}

/**
 Longest the Mac and its UTM are waited for where they answer, in milliseconds:
 long, so that a busy computer under the test is never taken for a silent Mac.
 */
const ANSWERING_MAC_WAIT_MS = 30_000;

/**
 The same where the case is about their silence.
 */
const SILENT_MAC_WAIT_MS = 400;

/**
 The file of a world's state that holds every call of the SSH command, each ended by a zero byte.
 */
const STARTED_CALLS_FILE = 'started-calls';

/**
 The SSH stand-in behind a shell that notes the call first and then becomes the stand-in.
 Node needs longer to start than the silent wait lasts when a computer is busy, and is then ended before it could note
 anything (GitHub run 52260136006); a shell has noted the call by then.
 */
const SSH_NOTED_BEFORE_NODE_STARTS = JSON.stringify([
  'sh',
  '-c',
  `printf '%s\\0' "$*" >> "$MVM_FAKE_SSH_DIR/${STARTED_CALLS_FILE}"; exec "$0" "$@"`,
  STAND_IN_RUNTIME,
  SSH_STAND_IN,
],);

/**
 Sets the process environment for one world and restores it after.
 */
async function withWorld<T>(
  world: World,
  fn: () => Promise<T>,
  waitMs: number = ANSWERING_MAC_WAIT_MS,
  extraEnv: Readonly<Record<string, string>> = {},
): Promise<T> {
  const env: Readonly<Record<string, string>> = {
    MVM_FAKE_HOST_ALIAS: world.alias,
    MVM_FAKE_SSH_DIR: world.state,
    [HOST_ROOT_FOLDER_ENV]: world.root,
    [HOSTS_FILE_ENV]: join(world.state, 'hosts.jsonc',),
    MVM_HOST_COMMAND_TIMEOUT_MS: String(waitMs,),
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '300',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    MVM_UTM_SSH_COMMAND: JSON.stringify([process.execPath, '-e', 'process.exit(0)', '--',],),
    MVM_UTMCTL_COMMAND: JSON.stringify(['utmctl',],),
    MVM_UTMCTL_TIMEOUT_MS: String(waitMs,),
    MVM_UTM_DATA_DIR: join(world.state, 'utm-data',),
    PATH: `${world.bin}:${process.env.PATH ?? ''}`,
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
 Writes UTM's stand-in list.
 */
async function writeUtmRows({
  failDelete = false,
  rows,
  state,
  silent = false,
}: {
  readonly state: string;
  readonly rows: readonly { readonly failDelete?: boolean; readonly uuid: string; readonly status: string; readonly name: string; }[];
  readonly silent?: boolean;
  readonly failDelete?: boolean;
},): Promise<void> {
  await writeFile(
    join(state, 'utm.json',),
    JSON.stringify({ failDelete, rows, silent, },),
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
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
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

/**
 Reads the lines of each host call the stand-in logged.
 */
async function hostCalls({ state, }: { readonly state: string; },): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(state, 'calls.jsonl',),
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
 Whether a path stands on this computer.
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
 Writes a finished base record and bundle folder into a world.
 */
async function writeBaseReady(world: World,): Promise<void> {
  /**
   Folder holding the repository lock the base recipe digest is read from.
   */
  const lockRoot = await devToolsLockRoot();
  if ((typeof lockRoot) !== 'string')
    throw new Error('the UTM test fixture needs a chromapm.lock.json',);
  /**
   Recipe digest of the Arm base the record names.
   */
  const recipe = await devToolsRecipeOf({
    architecture: 'arm64',
    root: lockRoot,
    system: 'ubuntu',
  },);
  /**
   Base folder on the stand-in Mac.
   */
  const baseFolder = join(world.root, 'base',);
  /**
   Base bundle folder.
   */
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

/**
 Path of one machine's key folder on this computer.
 */
function machineKeyFolderPath(uuid: string,): string {
  return join(
    utmDataDir(),
    'keys',
    uuid,
  );
}

/**
 Writes a machine key folder on this computer.
 */
async function writeMachineKeyFolder({ uuid, }: { readonly uuid: string; },): Promise<void> {
  /**
   Folder holding this machine's keypair.
   */
  const dir = machineKeyFolderPath(uuid,);
  await mkdir(dir, { recursive: true, },);
  await writeFile(join(dir, 'id_ed25519',), 'private',);
}

/**
 Writes the Mac stand-in's clock and time zone answer.
 */
async function writeMacDate({
  epochSeconds,
  offsetSeconds = 0,
  state,
}: {
  readonly state: string;
  readonly epochSeconds: number;
  readonly offsetSeconds?: number;
},): Promise<void> {
  await writeFile(
    join(state, 'date.json',),
    JSON.stringify({ epochSeconds, offsetSeconds, },),
  );
}

/**
 Reads the Minute field of a launch agent plist.

 @param plist - plist XML

 @returns the minute number as text, or empty text when absent
 */
function minuteOfPlist(plist: string,): string {
  return plist.split('<key>Minute</key>\n    <integer>',)[1]
    ?.split('</integer>',)[0]
    ?? '';
}

/**
 Reads one launch agent plist written into the stand-in Mac home.
 */
async function readAgentPlist({
  alias,
  label,
  state,
}: {
  readonly alias: string;
  readonly state: string;
  readonly label: string;
},): Promise<string> {
  return await readFile(
    join(
      state,
      alias,
      'home',
      'Library',
      'LaunchAgents',
      `${label}.plist`,
    ),
    'utf8',
  );
}

//endregion Fixtures

/**
 Success of one list call in the gone-note create control.
 */
type ListingSucceeded = {
  readonly failed: false;
};

/**
 Failure of one list call in the gone-note create control.
 */
type ListingFailed = {
  readonly error: unknown;
  readonly failed: true;
};

/**
 Answer of one list call in the gone-note create control.
 */
type ListingResult = ListingSucceeded | ListingFailed;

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
          const calls = await readFile(join(world.state, STARTED_CALLS_FILE,), 'utf8');
          expect(calls.split('\0',)
            .filter(Boolean,),).toHaveLength(1,);
          expect(calls,).not.toContain('quit',);
        }, SILENT_MAC_WAIT_MS, { MVM_HOST_SSH_COMMAND: SSH_NOTED_BEFORE_NODE_STARTS, },);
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
            failDelete: true,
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
      name: 'writes delete-after agents that name utmctl itself, no wrapper, and no Year key',
      fn: async () => {
        const plist = utmAgentPlist({
          args: ['stop', 'UUID-1',],
          calendar: {
            Day: 26,
            Hour: 21,
            Minute: 30,
            Month: 12,
          },
          label: 'com.mvm.utm.stop.UUID-1',
        },);
        expect(plist,).toContain('<string>/opt/homebrew/bin/utmctl</string>',);
        expect(plist,).toContain('<string>stop</string>',);
        expect(plist,).toContain('<key>StartCalendarInterval</key>',);
        expect(plist,).toContain('<key>Month</key>',);
        expect(plist,).toContain('<key>Day</key>',);
        expect(plist,).toContain('<key>Hour</key>',);
        expect(plist,).toContain('<key>Minute</key>',);
        expect(plist,).not.toContain('<key>Year</key>',);
        expect(plist,).not.toContain('sh',);
      },
    },),
    it({
      name: 'rounds a create in the last second of a minute up to the next whole minute and deletes a whole minute later',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Instant 2026-01-01 12:00:59 UTC, the last second of a minute.
           */
          const madeAtSeconds = 1_767_268_859;
          await writeMacDate({
            epochSeconds: madeAtSeconds,
            state: world.state,
          },);
          /**
           Whole-minute times and notice of the scheduled agents.
           */
          const ending = await scheduleUtmDeleteAfter({
            alias: world.alias,
            deleteAfter: '1m',
            uuid: 'UUID-DELAY',
          },);
          expect(ending.stopAt.getTime(),).toBeGreaterThanOrEqual((madeAtSeconds + 60) * 1_000,);
          expect(ending.stopAt.getTime() % 60_000,).toBe(0,);
          expect(ending.deleteAt.getTime() - ending.stopAt.getTime(),).toBe(60_000,);
          expect(ending.notice,).toContain(ending.stopAt.toISOString(),);
          expect(ending.notice,).toContain(ending.deleteAt.toISOString(),);
          /**
           Stop agent's plist.
           */
          const stopPlist = await readAgentPlist({
            alias: world.alias,
            label: 'com.mvm.utm.stop.UUID-DELAY',
            state: world.state,
          },);
          /**
           Delete agent's plist.
           */
          const deletePlist = await readAgentPlist({
            alias: world.alias,
            label: 'com.mvm.utm.delete.UUID-DELAY',
            state: world.state,
          },);
          expect(stopPlist,).not.toContain('<key>Year</key>',);
          expect(stopPlist,).toContain('<key>Hour</key>\n    <integer>12</integer>',);
          expect(stopPlist,).toContain('<key>Minute</key>\n    <integer>2</integer>',);
          expect(deletePlist,).toContain('<key>Minute</key>\n    <integer>3</integer>',);
        },);
      },
    },),
    it({
      name: 'puts the stop and the delete never in one minute',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Instant 2026-01-01 12:00:30 UTC.
           */
          const madeAtSeconds = 1_767_268_830;
          await writeMacDate({
            epochSeconds: madeAtSeconds,
            state: world.state,
          },);
          await scheduleUtmDeleteAfter({
            alias: world.alias,
            deleteAfter: '1m',
            uuid: 'UUID-SPLIT',
          },);
          /**
           Stop agent's plist.
           */
          const stopPlist = await readAgentPlist({
            alias: world.alias,
            label: 'com.mvm.utm.stop.UUID-SPLIT',
            state: world.state,
          },);
          /**
           Delete agent's plist.
           */
          const deletePlist = await readAgentPlist({
            alias: world.alias,
            label: 'com.mvm.utm.delete.UUID-SPLIT',
            state: world.state,
          },);
          expect(minuteOfPlist(stopPlist,),).toBe('2',);
          expect(minuteOfPlist(deletePlist,),).toBe('3',);
        },);
      },
    },),
    it({
      name: 'takes the calendar fields from the Mac time zone, not this computer',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Five and a half hours ahead of UTC, as a Mac in another time zone.
           */
          const offsetSeconds = 19_800;
          await writeMacDate({
            epochSeconds: 1_767_268_830,
            offsetSeconds,
            state: world.state,
          },);
          await scheduleUtmDeleteAfter({
            alias: world.alias,
            deleteAfter: '1m',
            uuid: 'UUID-ZONE',
          },);
          /**
           Stop agent's plist.
           */
          const stopPlist = await readAgentPlist({
            alias: world.alias,
            label: 'com.mvm.utm.stop.UUID-ZONE',
            state: world.state,
          },);
          /**
           Delete agent's plist.
           */
          const deletePlist = await readAgentPlist({
            alias: world.alias,
            label: 'com.mvm.utm.delete.UUID-ZONE',
            state: world.state,
          },);
          expect(stopPlist,).toContain('<key>Hour</key>\n    <integer>17</integer>',);
          expect(stopPlist,).toContain('<key>Minute</key>\n    <integer>32</integer>',);
          expect(deletePlist,).toContain('<key>Hour</key>\n    <integer>17</integer>',);
          expect(deletePlist,).toContain('<key>Minute</key>\n    <integer>33</integer>',);
        },);
      },
    },),
    it({
      name: 'refuses a delete-after longer than the calendar can tell apart',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeMacDate({
            epochSeconds: 1_767_268_830,
            state: world.state,
          },);
          let refused: unknown;
          try {
            await scheduleUtmDeleteAfter({
              alias: world.alias,
              deleteAfter: '400d',
              uuid: 'UUID-LONG',
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('no Year key',);
          expect(String(refused,),).toContain('repeat every year',);
        },);
      },
    },),
    it({
      name: 'names leftovers on every Mac the hosts file names',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeFile(
            join(world.state, 'hosts.jsonc',),
            JSON.stringify({
              hosts: {
                'mac-one': { backends: ['utm',], },
                'mac-two': { backends: ['utm',], },
              },
            },),
          );
          await mkdir(join(world.root, 'stray-attempt',), { recursive: true, },);
          await writeFile(join(world.root, 'notes.json',), '[]',);
          /**
           Leftovers of every Mac in the hosts file.
           */
          const left = await utmBackend.leftovers({},);
          expect(left.map(function place(entry,) {
            return {
              host: entry.host,
              name: entry.name,
            };
          },),).toEqual([
            { host: 'mac-one', name: 'stray-attempt', },
            { host: 'mac-two', name: 'stray-attempt', },
          ],);
          /**
           Leftovers of the one Mac the call names.
           */
          const one = await utmBackend.leftovers({ host: 'mac-two', },);
          expect(one.map(function place(entry,) {
            return entry.host;
          },),).toEqual(['mac-two',],);
        },);
      },
    },),
    it({
      name: 'links the qemu-img helper to UTM frameworks so dlopen finds its dylibs',
      fn: async () => {
        /**
         Build script the Mac runs for the base.
         */
        const script = utmBaseBuildScript({
          bundle: '/Volumes/MacData/mvm/base/mvm-base.utm',
          efiSourceSha256: 'efi-source',
          folder: '/Volumes/MacData/mvm/base',
          imageName: 'resolute-server-cloudimg-arm64.img',
          qemuImgSourceSha256: 'qimg-source',
        },);
        expect(script,).toContain('https://cloud-images.ubuntu.com/resolute/current/resolute-server-cloudimg-arm64.img',);
        expect(script,).toContain(`clang -o qimg qemu-img-helper.c -Wl,-rpath,${UTM_QEMU_IMG_HELPER_RPATH}`,);
        expect(script,).toContain('truncate -s "$wanted_bytes" "$disk"',);
        expect(UTM_QEMU_IMG_HELPER_RPATH,).toBe('/Applications/UTM.app/Contents/Frameworks',);
      },
    },),
    it({
      name: 'removes netplan match, macaddress and set-name lines so a copy gets its own address',
      fn: async () => {
        const world = await makeWorld();
        /**
         Netplan file as the cloud image ships it, with its hardware-address match.
         */
        const netplanPath = join(world.root, '50-cloud-init.yaml',);
        await writeFile(
          netplanPath,
          `network:\n  version: 2\n  ethernets:\n    enp0s1:\n      dhcp4: true\n      dhcp6: false\n      match:\n        macaddress: "02:6d:76:6d:00:01"\n      set-name: enp0s1\n`,
        );
        await spawn({
          args: [
            '-i',
            ...NETPLAN_HARDWARE_ADDRESS_SED_ARGS,
            netplanPath,
          ],
          command: 'sed',
        },);
        /**
         Netplan file after the guest command's edit.
         */
        const after = await readFile(netplanPath, 'utf8',);
        expect(after,).not.toContain('match:',);
        expect(after,).not.toContain('macaddress:',);
        expect(after,).not.toContain('set-name:',);
        expect(after,).toContain('dhcp4: true',);
        expect(basePrepareCommand(),).toContain('/etc/netplan/50-cloud-init.yaml',);
      },
    },),
    it({
      name: 'removes the copied seed.iso before hdiutil writes the copy own seed',
      fn: async () => {
        /**
         Maker script the Mac runs for one copy.
         */
        const script = utmCopyMakerScript({
          baseBundle: '/Volumes/MacData/mvm/base/mvm-base.utm',
          bundle: '/Volumes/MacData/mvm/mac-1-attempt/mac-1.utm',
          encodedPlist: 'cGxpc3Q=',
          encodedUserData: 'dXNlcg==',
          folder: '/Volumes/MacData/mvm/mac-1-attempt',
          name: 'mac-1',
        },);
        /**
         Position of the removal of the copied seed ISO.
         */
        const removedAt = script.indexOf('rm -f -- \'/Volumes/MacData/mvm/mac-1-attempt/mac-1.utm/Data/seed.iso\'',);
        /**
         Position where hdiutil makes the copy's own seed ISO.
         */
        const hdiutilAt = script.indexOf('hdiutil makehybrid',);
        expect(removedAt,).toBeGreaterThanOrEqual(0,);
        expect(hdiutilAt,).toBeGreaterThan(removedAt,);
        expect(script,).toContain('mkdir -p "$folder/seed"',);
        expect(script,).toContain('> "$folder/seed/user-data"',);
        /**
         Line that makes the seed ISO, which names the folder it is made of.
         */
        const [hdiutilLine,] = script.slice(hdiutilAt,)
          .split('\n',);
        expect(hdiutilLine,).toContain('"$folder/seed"',);
      },
    },),
    it({
      name: 'grows each copy to the shared default disk, leaves the base as it was, and grows the guest partition and filesystem',
      fn: async () => {
        /**
         Guest stand-in program path, shared with the Hyper-V run-commit tests.
         */
        const guestStandIn = join(
          import.meta.dirname,
          '../host-run-commit/fixture.run-commit-guest-ssh-stand-in.ts',
        );
        /**
         World with the base ready and the guest stand-in logging its calls.
         */
        const world = await makeWorld();
        await writeBaseReady(world,);
        /**
         Base disk path on the stand-in Mac.
         */
        const baseDisk = join(world.root, 'base', 'mvm-base.utm', 'Data', 'disk.raw',);
        /**
         Base disk size before the create.
         */
        const baseBefore = await readFile(baseDisk,);
        /**
         Guest calls the stand-in logged.
         */
        const guestLog = join(world.state, 'guest-calls.jsonl',);
        await withWorld(world, async () => {
          await utmBackend.create({
            host: world.alias,
            name: 'grown',
          },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const note = notes.find(function named(entry,) {
            return entry.name === 'grown';
          },);
          expect(note,).toBeDefined();
          /**
           Directory entries of the attempt folder, naming the bundle folder.
           */
          const copiedDisk = await stat(
            join(note?.folder ?? '', 'grown.utm', 'Data', 'disk.raw',),
          );
          /**
           Bytes in one gibibyte.
           */
          const bytesPerGibibyte = 1_073_741_824;
          expect(copiedDisk.size,).toBe(DEFAULT_LINUX_DISK_GIB * bytesPerGibibyte,);
          const baseAfter = await readFile(baseDisk,);
          expect(baseAfter.equals(baseBefore,),).toBe(true,);
          const guestCalls = (await readFile(guestLog, 'utf8',))
            .split('\n',)
            .filter(Boolean,)
            .map(function parsed(line,) {
              return JSON.parse(line,) as { readonly remoteCommand: string; };
            },);
          const grewPartition = guestCalls.some(function resized(call,) {
            return call.remoteCommand.includes('growpart');
          },);
          const grewFilesystem = guestCalls.some(function resized(call,) {
            return call.remoteCommand.includes('resize2fs');
          },);
          expect(grewPartition,).toBe(true,);
          expect(grewFilesystem,).toBe(true,);
          expect(UTM_COPY_RESIZE_COMMAND,).toContain('growpart /dev/vda 1',);
        }, ANSWERING_MAC_WAIT_MS, {
          MVM_GUEST_SSH_LOG: guestLog,
          MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, guestStandIn,],),
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'reports a failed maker script and never starts the half-made copy',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Attempt folder the maker records its process in.
           */
          const folder = join(world.root, 'mac-1-attempt',);
          let refused: unknown;
          try {
            await makeUtmMachine({
              alias: world.alias,
              baseBundle: join(world.root, 'missing-base.utm',),
              bundle: join(folder, 'mac-1.utm',),
              cpus: 2,
              folder,
              key: {
                privateKeyPath: join(world.state, 'keys', 'id_ed25519',),
                publicKey: 'ssh-ed25519 AAAA test',
              },
              macAddress: '02:6d:76:6d:00:03',
              memoryMiB: 2_048,
              name: 'mac-1',
              network: 'shared',
              uuid: 'UUID-COPY',
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('failed with status',);
          /**
           Calls the stand-in utmctl logged.
           */
          const calls = await utmctlCalls({ state: world.state, },);
          expect(calls.some(function starts(args,) {
            return args[0] === 'start';
          },),).toBe(false,);
        },);
      },
    },),
    it({
      name: 'passes delete-after through the registry to utm and refuses it where no setting exists',
      fn: async () => {
        expect(registryHonoursDeleteAfter({ kind: 'utm', },),).toBe(true,);
        expect(registryHonoursDeleteAfter({ kind: 'hetzner', },),).toBe(false,);
      },
    },),
    it({
      name: 'clears a ready note whose machine UTM no longer lists',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeNote({
            note: {
              attempt: 'a-gone',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-25T20:00:00.000Z',
              folder: join(world.root, 'gone-attempt',),
              machineId: 'UUID-GONE',
              name: 'gone',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          await writeMachineKeyFolder({ uuid: 'UUID-GONE', },);
          await writeUtmRows({ rows: [], state: world.state, },);
          await utmBackend.list({ host: world.alias, },);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(0,);
          const goneKey = await pathStands(machineKeyFolderPath('UUID-GONE',),);
          expect(goneKey,).toBe(false,);
        },);
      },
    },),
    it({
      name: 'chooses a standing base again when its chosen base leaves before the copy',
      fn: async () => {
        const world = await makeWorld();
        await writeBaseReady(world,);
        /**
         Record of the first base, read for its recipe digest.
         */
        const firstBase = JSON.parse(
          await readFile(join(world.root, 'base', 'base.json',), 'utf8',),
        ) as { readonly recipeDigest: string; };
        /**
         Folder of a second fresh base that stays beside the first because a
         machine note stands.
         */
        const otherFolder = join(world.root, 'base-other',);
        /**
         Bundle inside the second base.
         */
        const otherBundle = join(otherFolder, 'mvm-base.utm',);
        await mkdir(join(otherBundle, 'Data',), { recursive: true, },);
        await writeFile(join(otherBundle, 'Data', 'disk.raw',), 'other disk',);
        await writeFile(
          join(otherFolder, 'base.json',),
          JSON.stringify({
            bundle: otherBundle,
            efiSourceSha256: 'efi',
            folder: otherFolder,
            imageSha256: 'image',
            madeAt: new Date(Date.now() - 5_000,).toISOString(),
            qemuImgSourceSha256: 'qemu',
            recipeDigest: firstBase.recipeDigest,
            state: 'ready',
            uuid: 'UUID-OTHER',
          },),
        );
        await writeNote({
          note: {
            attempt: 'old-machine',
            backend: 'utm',
            computer: 'test',
            createdAt: new Date().toISOString(),
            folder: join(world.root, 'old-machine-attempt',),
            machineId: 'UUID-OTHER-MACHINE',
            name: 'old-machine',
            pid: 1,
            state: 'ready',
          },
          root: world.root,
          state: world.state,
        },);
        /**
         File the paused host call writes when it reaches the gate.
         */
        const reached = join(world.state, 'gate-reached',);
        /**
         File whose writing releases the paused host call.
         */
        const release = join(world.state, 'gate-release',);
        await writeFile(
          join(world.state, 'mac-host.json',),
          JSON.stringify({
            mode: 'ok',
            pauseContains: 'vm_stat',
            pauseReached: reached,
            pauseRelease: release,
          },),
        );
        await withWorld(world, async () => {
          const creating = utmBackend.create({
            host: world.alias,
            name: 'base-gone',
          },);
          // oxlint-disable-next-line no-await-in-loop -- one look for the pause gate per wait step, within the test's own timeout
          while (!await pathStands(reached,))
            // oxlint-disable-next-line no-await-in-loop -- one look for the pause gate per wait step
            await delay(20,);
          const goneBase = join(world.root, 'base',);
          await rm(goneBase, { force: true, recursive: true, },);
          await writeFile(release, 'go',);
          await creating;
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const note = notes.find(function named(entry,) {
            return entry.name === 'base-gone';
          },);
          expect(note,).toBeDefined();
          expect(note?.state,).toBe('ready',);
          const machineBundle = join(note?.folder ?? '', 'base-gone.utm',);
          expect(await pathStands(machineBundle,),).toBe(true,);
          expect(await pathStands(goneBase,),).toBe(false,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'keeps a new note when a list clears a gone note while a create writes',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const goneNote = {
            attempt: 'a-gone',
            backend: 'utm',
            computer: 'test',
            createdAt: '2026-12-25T20:00:00.000Z',
            folder: join(world.root, 'gone-attempt',),
            machineId: 'UUID-GONE',
            name: 'gone',
            pid: 1,
            state: 'ready',
          };
          await writeNote({
            note: goneNote,
            root: world.root,
            state: world.state,
          },);
          await mkdir(join(world.root, 'notes',), { recursive: true, },);
          await writeFile(
            join(world.root, 'notes', 'a-gone.json',),
            `${JSON.stringify(goneNote)}\n`,
          );
          await writeMachineKeyFolder({ uuid: 'UUID-GONE', },);
          await writeUtmRows({ rows: [], state: world.state, },);
          const reached = join(world.state, 'gate-reached',);
          const release = join(world.state, 'gate-release',);
          await writeFile(
            join(world.state, 'mac-host.json',),
            JSON.stringify({
              mode: 'ok',
              pauseContains: 'utmctl',
              pauseReached: reached,
              pauseRelease: release,
            },),
          );
          const listingState = { settled: false, };
          const listing = (async function runListing(): Promise<ListingResult> {
            /**
             Answer of the listing.
             */
            let result: ListingResult;
            try {
              await utmBackend.list({ host: world.alias, },);
              result = { failed: false, };
            }
            catch (error: unknown) {
              result = { error, failed: true, };
            }
            listingState.settled = true;
            return result;
          })();
          const gateDeadline = Date.now() + 20_000;
          while (Date.now() < gateDeadline) {
            // oxlint-disable-next-line no-await-in-loop -- one look for the pause gate per wait step
            if (listingState.settled || await pathStands(reached,))
              break;
            // oxlint-disable-next-line no-await-in-loop -- wait between looks at the pause gate
            await delay(20,);
          }
          // Without the pause the create would not fall into the listing, and the case would prove nothing.
          expect(await pathStands(reached,),).toBe(true,);
          const created = await writeHostNoteBeforeMachine({
            alias: world.alias,
            backend: 'utm',
            folder: join(world.root, 'new-machine-attempt',),
            name: 'new-machine',
            os: 'macos',
          },);
          await writeFile(release, 'go',);
          const listed = await listing;
          expect(listed.failed,).toBe(false,);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes.map(function attempt(note,) {
            return note.attempt;
          },),).toEqual([created.attempt,],);
        },);
      },
      timeout: 30_000,
    },),
    it({
      name: 'removes the machine key folder when destroy proves the machine and folder gone',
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
              machineId: 'UUID-DESTROY',
              name: 'mac-1',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          await writeMachineKeyFolder({ uuid: 'UUID-DESTROY', },);
          await writeUtmRows({
            rows: [{ name: 'mvm-mac-1', status: 'stopped', uuid: 'UUID-DESTROY', },],
            state: world.state,
          },);
          await utmBackend.destroy({ by: 'name', word: 'mac-1', },);
          const goneKey = await pathStands(machineKeyFolderPath('UUID-DESTROY',),);
          expect(goneKey,).toBe(false,);
        },);
      },
    },),
    it({
      name: 'destroy --all ends the other two machines, fails, and names da-02 with UTM\'s reason',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           This checkout, as the notes record it.
           */
          let checkout = process.cwd();
          for (let current = process.cwd(); ; current = dirname(current,)) {
            try {
              // oxlint-disable-next-line no-await-in-loop -- one folder at a time up the tree
              await access(join(current, 'chromapm.lock.json',),);
              checkout = current;
              break;
            }
            catch (error: unknown) {
              if (!Error.isError(error,))
                throw error;
            }
            if (dirname(current,) === current)
              break;
          }
          const notes = [
            'da-01',
            'da-02',
            'da-03',
          ].map(function note(name,) {
            return {
              attempt: `${name}-attempt`,
              backend: 'utm',
              checkout,
              computer: 'test',
              createdAt: '2026-12-25T20:00:00.000Z',
              folder: join(world.root, `${name}-attempt`,),
              machineId: `UUID-${name}`,
              name,
              pid: 1,
              state: 'ready',
            };
          },);
          for (const note of notes) {
            // oxlint-disable-next-line no-await-in-loop -- one short folder, each named
            await mkdir(note.folder, { recursive: true, },);
          }
          await writeFile(join(world.root, 'notes.json',), JSON.stringify(notes,),);
          await writeUtmRows({
            rows: [
              { name: 'mvm-da-01', status: 'started', uuid: 'UUID-da-01', },
              { failDelete: true, name: 'mvm-da-02', status: 'started', uuid: 'UUID-da-02', },
              { name: 'mvm-da-03', status: 'started', uuid: 'UUID-da-03', },
            ],
            state: world.state,
          },);
          let refused: unknown;
          try {
            await utmBackend.destroyAll();
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('da-02',);
          expect(String(refused,),).toContain('delete refused by stand-in',);
          const left = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(left.map(function named(entry,) {
            return entry.name;
          },),).toStrictEqual(['da-02',],);
          expect(
            await pathStands(join(world.root, 'da-01-attempt',),),
          ).toBe(false,);
          expect(
            await pathStands(join(world.root, 'da-03-attempt',),),
          ).toBe(false,);
        },);
      },
      timeout: 30_000,
    },),
    it({
      name: 'keeps the machine key folder while the machine still stands',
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
          },);
          await writeMachineKeyFolder({ uuid: 'UUID-1', },);
          await writeUtmRows({
            failDelete: true,
            rows: [{ name: 'mvm-mac-1', status: 'stopped', uuid: 'UUID-1', },],
            state: world.state,
          },);
          let refused: unknown;
          try {
            await utmBackend.destroy({ by: 'name', word: 'mac-1', },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('the note stays',);
          const keptKey = await pathStands(machineKeyFolderPath('UUID-1',),);
          expect(keptKey,).toBe(true,);
        },);
      },
    },),
    it({
      name: 'clears an old key folder no note names on list and keeps a fresh one',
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
              machineId: 'UUID-NAMED',
              name: 'mac-1',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          await writeUtmRows({
            rows: [{ name: 'mvm-mac-1', status: 'stopped', uuid: 'UUID-NAMED', },],
            state: world.state,
          },);
          await writeMachineKeyFolder({ uuid: 'UUID-NAMED', },);
          await writeMachineKeyFolder({ uuid: 'UUID-OLD', },);
          await writeMachineKeyFolder({ uuid: 'UUID-NEW', },);
          await utimes(
            join(utmDataDir(), 'keys', 'UUID-OLD',),
            new Date(0,),
            new Date(0,),
          );
          await utmBackend.list({ host: world.alias, },);
          // A listing of one named Mac cannot know whose the unnamed folder is, so it leaves it.
          const leftByOneMac = await pathStands(machineKeyFolderPath('UUID-OLD',),);
          expect(leftByOneMac,).toBe(true,);
          await utmBackend.list();
          const oldKey = await pathStands(machineKeyFolderPath('UUID-OLD',),);
          const newKey = await pathStands(machineKeyFolderPath('UUID-NEW',),);
          const namedKey = await pathStands(machineKeyFolderPath('UUID-NAMED',),);
          expect(oldKey,).toBe(false,);
          expect(newKey,).toBe(true,);
          expect(namedKey,).toBe(true,);
        },);
      },
    },),
    it({
      name: 'refuses a name with a quote, space, dollar sign or newline before any host call',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeBaseReady(world,);
          /**
           Refusals of every bad name, in the order tried.
           */
          const refusals = await Promise.all(["mac'1", 'mac 1', 'mac$1', 'mac\n1',].map(async function attempt(name,): Promise<string> {
            try {
              await utmBackend.create({
                host: world.alias,
                name,
              },);
              return '';
            }
            catch (error: unknown) {
              return String(error,);
            }
          },),);
          for (const refusal of refusals) {
            expect(refusal,).toContain('invalid VM name',);
          }
          expect(await hostCalls({ state: world.state, },),).toEqual([],);
        },);
      },
    },),
    it({
      name: 'leaves the note unfinished when the timed end fails, naming the reason, and the next create ends it',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeBaseReady(world,);
          await writeFile(
            join(world.state, 'date.json',),
            JSON.stringify({ epochSeconds: 'not-a-number', },),
          );
          let refused: unknown;
          try {
            await utmBackend.create({
              deleteAfter: '5m',
              host: world.alias,
              name: 'mac-1',
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('scheduling the timed end of machine mac-1',);
          expect(String(refused,),).toContain('the Mac clock on host mac-host answered "not-a-number"',);
          const unfinished = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(unfinished,).toHaveLength(1,);
          expect(unfinished[0]?.state,).toBe('making',);
          expect(unfinished[0]?.machineId,).toBeDefined();
          await writeMacDate({
            epochSeconds: 1_767_268_830,
            state: world.state,
          },);
          await utmBackend.create({
            deleteAfter: '5m',
            host: world.alias,
            name: 'mac-1',
          },);
          const standing = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(standing,).toHaveLength(1,);
          expect(standing[0]?.state,).toBe('ready',);
          expect(standing[0]?.machineId,).not.toBe(unfinished[0]?.machineId,);
        },);
      },
    },),
    it({
      name: 'adds a Linux display only when the create asks for a screen',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeBaseReady(world,);
          await utmBackend.create({
            host: world.alias,
            name: 'noscreen',
          },);
          const withoutScreen = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const offNote = withoutScreen.find(function named(entry,) {
            return entry.name === 'noscreen';
          },);
          /**
           Config plist of the machine made without a screen.
           */
          const offPlist = await readFile(
            join(offNote?.folder ?? '', 'noscreen.utm', 'config.plist',),
            'utf8',
          );
          expect(offPlist,).toContain('<key>Display</key>\n  <array/>',);
          await utmBackend.create({
            host: world.alias,
            name: 'withscreen',
            screen: 'on',
          },);
          const withScreen = await readHostNotes({ alias: world.alias, os: 'macos', },);
          const onNote = withScreen.find(function named(entry,) {
            return entry.name === 'withscreen';
          },);
          /**
           Config plist of the machine made with a screen.
           */
          const onPlist = await readFile(
            join(onNote?.folder ?? '', 'withscreen.utm', 'config.plist',),
            'utf8',
          );
          expect(onPlist,).toContain('<key>WidthPixels</key><integer>1920</integer>',);
          expect(onPlist,).not.toContain('<key>Display</key>\n  <array/>',);
        },);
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
    it({
      name: 'saves a Linux machine screen as PNG from its guest framebuffer',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const folder = join(world.root, 'linux-shot-1',);
          await mkdir(folder, { recursive: true, },);
          await writeNote({
            note: {
              attempt: 'linux-shot-attempt',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-26T20:00:00.000Z',
              folder,
              machineId: 'UUID-LINUX-SHOT',
              name: 'linux-shot',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          const out = join(world.state, 'linux-shot.png',);
          expect(await utmScreenshot({ file: out, name: 'linux-shot', },),).toBe(out,);
          const bytes = await readFile(out,);
          expect([...bytes.subarray(0, 8,),],).toEqual([137, 80, 78, 71, 13, 10, 26, 10,],);
          expect([...bytes.subarray(- 8,),],).toEqual([73, 69, 78, 68, 174, 66, 96, 130,],);
        }, ANSWERING_MAC_WAIT_MS, {
          MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
        },);
      },
    },),
    it({
      name: 'refuses a Linux screen with no display, naming mvm exec on its serial console',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const folder = join(world.root, 'linux-nofb-1',);
          await mkdir(folder, { recursive: true, },);
          await writeNote({
            note: {
              attempt: 'linux-nofb-attempt',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-26T20:00:00.000Z',
              folder,
              machineId: 'UUID-LINUX-NOFB',
              name: 'linux-nofb',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          await writeFile(join(world.state, 'guest-screenshot-mode',), 'nofb\n',);
          const out = join(world.state, 'linux-nofb.png',);
          let refused: unknown;
          try {
            await utmScreenshot({ file: out, name: 'linux-nofb', },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('has no display to picture',);
          expect(String(refused,),).toContain('mvm exec linux-nofb -- <command>',);
          expect(await pathStands(out,),).toBe(false,);
        }, ANSWERING_MAC_WAIT_MS, {
          MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
        },);
      },
    },),
    it({
      name: 'refuses a Linux screen whose guest command fails and quotes its words',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const folder = join(world.root, 'linux-fail-1',);
          await mkdir(folder, { recursive: true, },);
          await writeNote({
            note: {
              attempt: 'linux-fail-attempt',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-26T20:00:00.000Z',
              folder,
              machineId: 'UUID-LINUX-FAIL',
              name: 'linux-fail',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          await writeFile(join(world.state, 'guest-screenshot-mode',), 'failed\n',);
          const out = join(world.state, 'linux-fail.png',);
          let failed: unknown;
          try {
            await utmScreenshot({ file: out, name: 'linux-fail', },);
          }
          catch (error: unknown) {
            failed = error;
          }
          expect(String(failed,),).toContain('failed with status 1',);
          expect(String(failed,),).toContain('python3: no such file',);
          expect(await pathStands(out,),).toBe(false,);
        }, ANSWERING_MAC_WAIT_MS, {
          MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
        },);
      },
    },),
    it({
      name: 'refuses a cut-off Linux PNG without writing a file',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const folder = join(world.root, 'linux-cut-1',);
          await mkdir(folder, { recursive: true, },);
          await writeNote({
            note: {
              attempt: 'linux-cut-attempt',
              backend: 'utm',
              computer: 'test',
              createdAt: '2026-12-26T20:00:00.000Z',
              folder,
              machineId: 'UUID-LINUX-CUT',
              name: 'linux-cut',
              pid: 1,
              state: 'ready',
            },
            root: world.root,
            state: world.state,
          },);
          await writeFile(join(world.state, 'guest-screenshot-mode',), 'badpng\n',);
          const out = join(world.state, 'linux-cut.png',);
          let cut: unknown;
          try {
            await utmScreenshot({ file: out, name: 'linux-cut', },);
          }
          catch (error: unknown) {
            cut = error;
          }
          expect(String(cut,),).toContain('is not a whole PNG',);
          expect(String(cut,),).toContain('so no file was written',);
          expect(await pathStands(out,),).toBe(false,);
        }, ANSWERING_MAC_WAIT_MS, {
          MVM_UTM_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
        },);
      },
    },),
    it({
      name: 'refuses --network none on a Linux machine, naming what utmctl answered',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          let net: unknown;
          try {
            await utmBackend.create({
              host: world.alias,
              image: 'ubuntu',
              name: 'linux-none',
              network: 'none',
            },);
          }
          catch (error: unknown) {
            net = error;
          }
          expect(String(net,),).toContain('does not make a Linux machine with --network none',);
          expect(String(net,),).toContain('Operation not supported by the backend.',);
          expect(String(net,),).toContain('no machine was made',);
        },);
      },
    },),
  ],
},);
