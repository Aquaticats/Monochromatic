/**
 The UTM base on the Mac stand-in: its making note is written before anything
 stands, a failed build ends its machine and folder and leaves no record, each
 killed build step is ended and rebuilt by the next create, a living builder
 here is waited for, another computer's build is never judged dead, and a
 machine whose UUID is not in mvm's own base record is never touched.

 @module
 */

import { spawn, spawnSync, } from 'node:child_process';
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
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  computerMark,
  deleteBaseRows,
  devToolsLockRoot,
  devToolsRecipeOf,
  ensureUtmBase,
  HOST_HOLD_WAIT_ENV,
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  readHostNotes,
  removeOldBases,
  standingBaseForCopy,
  withHostHold,
} from '../../../dist/final/node/index.mjs';
import { CHANGE_THE_MACHINE_LIST, } from './fixture.one-change-at-a-time-of-the-utm-machine-list.ts';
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
  readonly folder: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds a fresh world folder.
 */
async function makeWorld(): Promise<World> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'ubw-',),);
  const bin = join(folder, 'local-bin',);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  await mkdir(bin, { recursive: true, },);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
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
    join(bin, 'guest-ssh',),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
${CHANGE_THE_MACHINE_LIST}
const args = process.argv.slice(2)
if (args.includes('sudo shutdown -h now')) {
  changeTheMachineList((now) => {
    for (const row of now.rows) if (row.status === 'started' && row.name === 'mvm-base') row.status = 'stopped'
    return true
  })
}
`,
    { mode: 0o755, },
  );
  await writeFile(join(state, 'mac-host.json',), JSON.stringify({ mode: 'ok', },),);
  await writeFile(
    join(state, 'hosts.jsonc',),
    JSON.stringify({ hosts: { 'mac-host': { backends: ['utm',], }, }, },),
  );
  await writeFile(join(state, 'utm.json',), JSON.stringify({ rows: [], silent: false, },),);
  return { alias: 'mac-host', bin, folder, root, state, };
}

/**
 Sets the environment for one world and restores it after.
 */
async function withWorld<T>(world: World, fn: () => Promise<T>,): Promise<T> {
  const env: Readonly<Record<string, string>> = {
    MVM_FAKE_HOST_ALIAS: world.alias,
    MVM_FAKE_SSH_DIR: world.state,
    MVM_FAKE_SSH_STATE: world.state,
    [HOST_ROOT_FOLDER_ENV]: world.root,
    [HOSTS_FILE_ENV]: join(world.state, 'hosts.jsonc',),
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '300',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    MVM_UTM_SSH_COMMAND: JSON.stringify([process.execPath, join(world.bin, 'guest-ssh',),],),
    MVM_UTMCTL_COMMAND: JSON.stringify(['utmctl',],),
    MVM_UTMCTL_TIMEOUT_MS: '30000',
    MVM_UTM_DATA_DIR: join(world.state, 'utm-data',),
    MVM_UTM_BASE_FOLDER: world.root,
    PATH: `${world.bin}:${process.env.PATH ?? ''}`,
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
async function writeUtm({
  failDelete = false,
  failStart = false,
  pauseBeforeWriteMs = 0,
  rows,
  state,
}: {
  readonly failDelete?: boolean;
  readonly failStart?: boolean;
  readonly pauseBeforeWriteMs?: number;
  readonly rows: readonly { readonly name: string; readonly status: string; readonly uuid: string; }[];
  readonly state: string;
},): Promise<void> {
  await writeFile(
    join(state, 'utm.json',),
    JSON.stringify({ failDelete, failStart, pauseBeforeWriteMs, rows, silent: false, },),
  );
}

/**
 Reads the words of each `utmctl` call the stand-in logged.
 */
async function utmctlCalls(state: string,): Promise<readonly string[][]> {
  try {
    return (await readFile(join(state, 'utmctl-calls.jsonl',), 'utf8',))
      .split('\n',)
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
 Counts host calls so far whose script reads the notes folder.
 */
async function noteReads(state: string,): Promise<number> {
  try {
    return (await readFile(join(state, 'calls.jsonl',), 'utf8',))
      .split('\n',)
      .filter(function readsNotes(line,) {
        return line.includes('/notes') && line.includes('base64 <');
      },).length;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return 0;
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
 Process number of a process that has already left.
 */
function deadPid(): number {
  return spawnSync(process.execPath, ['-e', '',],).pid ?? 999_999;
}

/**
 Writes the base's making note on the Mac.
 */
async function writeBaseNote({
  machineId = 'UUID-OLD',
  pid,
  root,
  state = 'making',
}: {
  readonly machineId?: string;
  readonly pid: number;
  readonly root: string;
  readonly state?: 'making' | 'ready';
}): Promise<void> {
  const base = {
    attempt: 'base-attempt',
    backend: 'utm',
    computer: await computerMark(),
    createdAt: new Date()
      .toISOString(),
    folder: join(root, 'base',),
    machineId,
    name: 'base',
    pid,
  };
  await writeFile(
    join(root, 'notes.json',),
    JSON.stringify([{ ...base, state, },],),
  );
}

/**
 Seed world whose machine list carries the owner's machine beside the base's.
 */
const OWNER_ROW = { name: 'mvm-owner', status: 'started', uuid: 'UUID-OWNER', } as const;

/**
 One killed build step's remains on the Mac.
 */
type KillStep = {
  readonly name: string;
  readonly noteState?: 'making' | 'ready';
  readonly rowStatus?: string;
  readonly readyRecord?: boolean;
  readonly folder: boolean;
  readonly bundle: boolean;
};

/**
 Every step of a base build where SIGKILL can strike, with what stands then.
 */
const KILL_STEPS: readonly KillStep[] = [
  { bundle: false, folder: false, name: 'record written', },
  { bundle: false, folder: true, name: 'folder made', },
  { bundle: true, folder: true, name: 'bundle copied', },
  { bundle: true, folder: true, name: 'registered in UTM', rowStatus: 'stopped', },
  { bundle: true, folder: true, name: 'started', rowStatus: 'started', },
  { bundle: true, folder: true, name: 'address read', rowStatus: 'started', },
  { bundle: true, folder: true, name: 'shut down', rowStatus: 'stopped', },
  {
    bundle: true,
    folder: true,
    name: 'marked ready',
    noteState: 'ready',
    readyRecord: true,
    rowStatus: 'stopped',
  },
];

/**
 Seeds the remains of one killed build step.
 */
async function seedKilledStep(world: World, step: KillStep,): Promise<string> {
  const baseFolder = join(world.root, 'base',);
  const bundle = join(baseFolder, 'mvm-base.utm',);
  const marker = join(baseFolder, 'old-build-marker',);
  if (step.folder) {
    await mkdir(baseFolder, { recursive: true, },);
    await writeFile(marker, 'old',);
  }
  if (step.bundle) {
    await mkdir(join(bundle, 'Data',), { recursive: true, },);
    await writeFile(join(bundle, 'config.plist',), 'old plist',);
    await writeFile(join(bundle, 'Data', 'disk.raw',), 'old disk',);
  }
  if (step.readyRecord === true) {
    /**
     Folder holding the repository lock the base recipe digest is read from.
     */
    const lockRoot = await devToolsLockRoot();
    if ((typeof lockRoot) !== 'string')
      throw new Error('the utm base test fixture needs a chromapm.lock.json',);
    /**
     Recipe digest of the Arm base the record names.
     */
    const recipe = await devToolsRecipeOf({
      architecture: 'arm64',
      root: lockRoot,
      system: 'ubuntu',
    },);
    await writeFile(
      join(baseFolder, 'base.json',),
      JSON.stringify({
        bundle,
        efiSourceSha256: 'old-efi',
        folder: baseFolder,
        imageSha256: 'old-image',
        madeAt: new Date()
          .toISOString(),
        qemuImgSourceSha256: 'old-qemu',
        recipeDigest: recipe.digest,
        state: 'ready',
        uuid: 'UUID-OLD',
      },),
    );
  }
  await writeBaseNote({
    pid: deadPid(),
    root: world.root,
    ...(step.noteState === undefined ? {} : { state: step.noteState, }),
  },);
  await writeUtm({
    rows: [
      OWNER_ROW,
      ...(step.rowStatus === undefined
        ? []
        : [{ name: 'mvm-base', status: step.rowStatus, uuid: 'UUID-OLD', },]),
    ],
    state: world.state,
  },);
  return marker;
}


/**
 Writes one ready-looking base folder on the stand-in Mac.

 @param folder - base folder path

 @param uuid - base UUID row to write

 @param digest - recipe digest the record names

 @param madeAt - time the record names
 */
async function writeBaseAt({
  digest,
  folder,
  madeAt,
  uuid,
}: {
  readonly digest: string;
  readonly folder: string;
  readonly madeAt: string;
  readonly uuid: string;
},): Promise<{
  readonly folder: string;
  readonly madeAt: string;
  readonly recipeDigest: string;
  readonly uuid: string;
}> {
  /**
   Bundle folder inside the base folder.
   */
  const bundle = join(folder, 'mvm-base.utm',);
  await mkdir(join(bundle, 'Data',), { recursive: true, },);
  await writeFile(join(bundle, 'config.plist',), 'plist',);
  /**
   Record fields the test passes to old-base removal.
   */
  const record = {
    folder,
    madeAt,
    recipeDigest: digest,
    uuid,
  };
  await writeFile(
    join(folder, 'base.json',),
    JSON.stringify({
      bundle,
      efiSourceSha256: 'efi',
      imageSha256: 'image',
      qemuImgSourceSha256: 'qemu',
      state: 'ready',
      ...record,
    },),
  );
  return record;
}

//endregion Fixtures

await describe({
  name: 'the UTM base on Mac stand-ins',
  concurrency: 1,
  children: [
    ...KILL_STEPS.map(function killedStep(step,) {
      return it({
        name: `ends a killed build after ${step.name} and builds the base anew without touching the owner's machine`,
        fn: async () => {
          const world = await makeWorld();
          await withWorld(world, async () => {
            const marker = await seedKilledStep(world, step,);
            const record = await ensureUtmBase({ alias: world.alias, },);
            expect(record.uuid,).not.toBe('UUID-OLD',);
            expect(record.uuid,).not.toBe('UUID-OWNER',);
            expect(await pathStands(marker,),).toBe(false,);
            expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toEqual([],);
            const rows = JSON.parse(await readFile(join(world.state, 'utm.json',), 'utf8',),) as {
              readonly rows: readonly { readonly uuid: string; }[];
            };
            const uuids = rows.rows.map(function id(row,) {
              return row.uuid;
            },);
            expect(uuids,).toContain('UUID-OWNER',);
            expect(uuids,).not.toContain('UUID-OLD',);
            const calls = await utmctlCalls(world.state,);
            expect(calls.some(function owner(args,) {
              return args.includes('UUID-OWNER',);
            },),).toBe(false,);
            if (step.rowStatus !== undefined) {
              expect(calls.some(function deleted(args,) {
                return (args[0] === 'delete') && (args[1] === 'UUID-OLD');
              },),).toBe(true,);
            }
            if (step.rowStatus === 'started') {
              expect(calls.some(function stopped(args,) {
                return (args[0] === 'stop') && (args[1] === 'UUID-OLD');
              },),).toBe(true,);
            }
            const base = JSON.parse(
              await readFile(join(world.root, 'base', 'base.json',), 'utf8',),
            ) as { readonly uuid: string; };
            expect(base.uuid,).toBe(record.uuid,);
          },);
        },
        timeout: 60_000,
      },);
    },),
    it({
      name: 'finishes a killed beside-base build by UTM delete before folder removal and keeps the owner row',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Folder holding the repository lock the base recipe digest is read from.
           */
          const lockRoot = await devToolsLockRoot();
          if ((typeof lockRoot) !== 'string')
            throw new Error('the utm base test fixture needs a chromapm.lock.json',);
          /**
           Recipe digest of the Arm base the kept base record names.
           */
          const recipe = await devToolsRecipeOf({
            architecture: 'arm64',
            root: lockRoot,
            system: 'ubuntu',
          },);
          await writeBaseAt({
            digest: recipe.digest,
            folder: join(world.root, 'base',),
            madeAt: new Date()
              .toISOString(),
            uuid: 'UUID-KEEP',
          },);
          /**
           Folder of the killed beside-base build.
           */
          const besideFolder = join(world.root, 'base-1798354235718-45369278',);
          await mkdir(join(besideFolder, 'mvm-base.utm', 'Data',), { recursive: true, },);
          /**
           File proving the beside folder still stands.
           */
          const marker = join(besideFolder, 'old-build-marker',);
          await writeFile(marker, 'old',);
          await writeFile(
            join(world.root, 'notes.json',),
            JSON.stringify([{
              attempt: 'beside-attempt',
              backend: 'utm',
              computer: await computerMark(),
              createdAt: new Date()
                .toISOString(),
              folder: besideFolder,
              machineId: 'UUID-BESIDE',
              name: 'base',
              pid: deadPid(),
              state: 'making',
            },],),
          );
          const besideRow = {
            name: 'mvm-base-base-1798354235718-45369278',
            status: 'started',
            uuid: 'UUID-BESIDE',
          };
          await writeUtm({
            failDelete: true,
            rows: [OWNER_ROW, besideRow,],
            state: world.state,
          },);
          let refused: unknown;
          try {
            await ensureUtmBase({ alias: world.alias, },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('could not be ended',);
          expect(String(refused,),).toContain('delete refused by stand-in',);
          expect(await pathStands(marker,),).toBe(true,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(1,);
          await writeUtm({
            rows: [OWNER_ROW, besideRow,],
            state: world.state,
          },);
          const record = await ensureUtmBase({ alias: world.alias, },);
          expect(record.uuid,).toBe('UUID-KEEP',);
          expect(await pathStands(besideFolder,),).toBe(false,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toEqual([],);
          const rows = JSON.parse(await readFile(join(world.state, 'utm.json',), 'utf8',),) as {
            readonly rows: readonly { readonly uuid: string; }[];
          };
          const uuids = rows.rows.map(function id(row,) {
            return row.uuid;
          },);
          expect(uuids,).toContain('UUID-OWNER',);
          expect(uuids,).not.toContain('UUID-BESIDE',);
          const calls = await utmctlCalls(world.state,);
          expect(calls.some(function owner(args,) {
            return args.includes('UUID-OWNER',);
          },),).toBe(false,);
          expect(calls.some(function deleted(args,) {
            return (args[0] === 'delete') && (args[1] === 'UUID-BESIDE');
          },),).toBe(true,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'ends its machine and folder itself when a build fails, naming the first failure and what clean-up did',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeUtm({ failStart: true, rows: [], state: world.state, },);
          let refused: unknown;
          try {
            await ensureUtmBase({ alias: world.alias, },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('starting the base in UTM failed: start refused by stand-in',);
          expect(String(refused,),).toContain('clean-up ended machine',);
          expect(String(refused,),).toContain('removed folder',);
          expect(String(refused,),).toContain('removed its record',);
          const baseFolder = join(world.root, 'base',);
          expect(await pathStands(baseFolder,),).toBe(false,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toEqual([],);
          const calls = await utmctlCalls(world.state,);
          expect(calls.some(function deleted(args,) {
            return args[0] === 'delete';
          },),).toBe(true,);
          const rows = JSON.parse(await readFile(join(world.state, 'utm.json',), 'utf8',),) as {
            readonly rows: readonly unknown[];
          };
          expect(rows.rows,).toEqual([],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'waits for another living process building here, says why and how long, and never ends it',
      fn: async ctx => {
        const consoleSpies = (['log', 'info', 'warn', 'error', 'debug',] as const)
          .map(function spyConsole(method,) {
            return ctx.sinon.spy(console, method,);
          },);
        const errSpy = ctx.sinon.spy(process.stderr, 'write',);
        const outSpy = ctx.sinon.spy(process.stdout, 'write',);
        const world = await makeWorld();
        await withWorld(world, async () => {
          const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)',], {
            stdio: 'ignore',
          },);
          const exited = Promise.withResolvers<void>();
          child.once('exit', function resolveExit() {
            exited.resolve();
          },);
          using _killed = {
            [Symbol.dispose]() {
              if (child.exitCode === null)
                child.kill('SIGKILL',);
            },
          };
          const marker = await seedKilledStep(world, {
            bundle: true,
            folder: true,
            name: 'live',
            rowStatus: 'started',
          },);
          await writeBaseNote({ pid: child.pid ?? 0, root: world.root, },);
          const built = ensureUtmBase({ alias: world.alias, },);
          /**
           Reads every line the process streams and console saw so far.

           @returns the lines, one below the other
           */
          function linesSeen(): string {
            return [
              ...consoleSpies.flatMap(function linesOf(spy,) {
                return spy.args.map(function oneLine(call,) {
                  return call.map(String,).join(' ',);
                },);
              },),
              ...[outSpy, errSpy,].flatMap(function chunksOf(spy,) {
                return spy.args.map(function oneChunk(call,) {
                  return String(call[0],);
                },);
              },),
            ].join('\n',);
          }
          /**
           What the build says while another living process holds the Mac.
           */
          const waitingLine = 'waiting for the Mac\'s hold for up to four minutes: a base bake holds it';
          /**
           When the look for that line ends; the line itself decides, because a busy computer takes its time to say it.
           */
          const deadline = Date.now() + 40_000;
          while ((!linesSeen().includes(waitingLine,)) && (Date.now() < deadline)) {
            // oxlint-disable-next-line no-await-in-loop -- one look at the lines per pause
            await delay(20,);
          }
          expect(linesSeen(),).toContain(waitingLine,);
          expect(linesSeen(),).toContain('about four minutes');
          /**
           Looks at the notes that show the build waits: a build that takes the
           living one for dead looks once and then touches the other machine.
           */
          const looksOfAWaitingBuild = (await noteReads(world.state,)) + 2;
          /**
           When the wait for those looks ends; reaching it is a failure, not a pass.
           */
          const looksDeadline = Date.now() + 40_000;
          while (Date.now() < looksDeadline) {
            // oxlint-disable-next-line no-await-in-loop -- one look for the build's next note read per wait step
            if ((!await pathStands(marker,)) || ((await noteReads(world.state,)) >= looksOfAWaitingBuild))
              break;
            // oxlint-disable-next-line no-await-in-loop -- wait between looks for the build's next note read
            await delay(20,);
          }
          expect(await pathStands(marker,),).toBe(true,);
          expect(await noteReads(world.state,),).toBeGreaterThanOrEqual(looksOfAWaitingBuild,);
          const notes = await readHostNotes({ alias: world.alias, os: 'macos', },);
          expect(notes,).toHaveLength(1,);
          const beforeCalls = await utmctlCalls(world.state,);
          expect(beforeCalls.some(function endedOld(args,) {
            return ((args[0] === 'delete') || (args[0] === 'stop')) && (args[1] === 'UUID-OLD');
          },),).toBe(false,);
          child.kill('SIGKILL',);
          await exited.promise;
          const record = await built;
          expect(record.uuid,).not.toBe('UUID-OLD',);
          expect(await pathStands(marker,),).toBe(false,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toEqual([],);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: "refuses another computer's build, naming whose it is, and touches nothing",
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          const marker = await seedKilledStep(world, {
            bundle: true,
            folder: true,
            name: 'other',
            rowStatus: 'started',
          },);
          const notesPath = join(world.root, 'notes.json',);
          const notes = JSON.parse(await readFile(notesPath, 'utf8',),) as Record<string, unknown>[];
          await writeFile(
            notesPath,
            JSON.stringify([{ ...notes[0], computer: 'another-computer', pid: process.pid, },],),
          );
          let refused: unknown;
          try {
            await ensureUtmBase({ alias: world.alias, },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('another-computer',);
          expect(String(refused,),).toContain(`process ${String(process.pid,)}`);
          expect(String(refused,),).toContain('does not judge another computer\'s build dead',);
          expect(await pathStands(marker,),).toBe(true,);
          expect(await readHostNotes({ alias: world.alias, os: 'macos', },),).toHaveLength(1,);
          const calls = await utmctlCalls(world.state,);
          expect(calls.some(function acts(args,) {
            return ((args[0] === 'stop') || (args[0] === 'delete')) && (args[1] === 'UUID-OLD');
          },),).toBe(false,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'removes bases of the kept recipe and bases past a day, keeping a younger base of another recipe',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Fixed current time for the age arithmetic.
           */
          const nowMs = Date.parse('2026-12-27T12:00:00.000Z',);
          /**
           Folder of the kept base.
           */
          const keepFolder = join(world.root, 'base',);
          /**
           Folder of a younger base of the kept recipe.
           */
          const sameYoungFolder = join(world.root, 'base-same-young',);
          /**
           Folder of a younger base of another recipe.
           */
          const otherYoungFolder = join(world.root, 'base-other-young',);
          /**
           Folder of an old base of another recipe.
           */
          const otherOldFolder = join(world.root, 'base-other-old',);
          const keepRecord = await writeBaseAt({
            digest: 'keep',
            folder: keepFolder,
            madeAt: new Date(nowMs - 1_000_000,).toISOString(),
            uuid: 'UUID-KEEP',
          },);
          const sameYoungRecord = await writeBaseAt({
            digest: 'keep',
            folder: sameYoungFolder,
            madeAt: new Date(nowMs - 500_000,).toISOString(),
            uuid: 'UUID-SAME',
          },);
          const otherYoungRecord = await writeBaseAt({
            digest: 'other',
            folder: otherYoungFolder,
            madeAt: new Date(nowMs - 500_000,).toISOString(),
            uuid: 'UUID-OTHER-YOUNG',
          },);
          const otherOldRecord = await writeBaseAt({
            digest: 'other',
            folder: otherOldFolder,
            madeAt: new Date(nowMs - 90_000_000,).toISOString(),
            uuid: 'UUID-OTHER-OLD',
          },);
          await writeUtm({
            rows: [
              { name: 'mvm-base', status: 'stopped', uuid: 'UUID-KEEP', },
              { name: 'mvm-base-same', status: 'stopped', uuid: 'UUID-SAME', },
              { name: 'mvm-base-other-young', status: 'stopped', uuid: 'UUID-OTHER-YOUNG', },
              { name: 'mvm-base-other-old', status: 'stopped', uuid: 'UUID-OTHER-OLD', },
            ],
            state: world.state,
          },);
          /**
           Lines the removal printed.
           */
          const lines: string[] = [];
          await removeOldBases({
            alias: world.alias,
            bases: [
              keepRecord,
              sameYoungRecord,
              otherYoungRecord,
              otherOldRecord,
            ],
            keepDigest: 'keep',
            keepFolder,
            nowMs,
            onLine: function say(line,) {
              lines.push(line,);
            },
          },);
          expect(await pathStands(keepFolder,),).toBe(true,);
          expect(await pathStands(sameYoungFolder,),).toBe(false,);
          expect(await pathStands(otherYoungFolder,),).toBe(true,);
          expect(await pathStands(otherOldFolder,),).toBe(false,);
          expect(lines.some(function kept(line,) {
            return line.includes('other-young');
          },),).toBe(false,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'removes every old base when their deletes change the machine list at the same time',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Fixed current time for the age arithmetic.
           */
          const nowMs = Date.parse('2026-12-27T12:00:00.000Z',);
          /**
           Machines of the old bases, enough that their deletes overlap.
           */
          const uuids = ['UUID-ONE', 'UUID-TWO', 'UUID-THREE', 'UUID-FOUR', 'UUID-FIVE', 'UUID-SIX',] as const;
          /**
           Records of the old bases, each with a folder of its own.
           */
          const bases = await Promise.all(uuids.map(async function writeOld(uuid,) {
            return await writeBaseAt({
              digest: 'other',
              folder: join(world.root, `base-${uuid}`,),
              madeAt: new Date(nowMs - 90_000_000,).toISOString(),
              uuid,
            },);
          },),);
          await writeUtm({
            pauseBeforeWriteMs: 50,
            rows: [
              OWNER_ROW,
              ...uuids.map(function stopped(uuid,) {
                return { name: `mvm-base-${uuid}`, status: 'stopped', uuid, };
              },),
            ],
            state: world.state,
          },);
          /**
           What was said of a base that stayed, shown when one did.
           */
          const said: string[] = [];
          await removeOldBases({
            alias: world.alias,
            bases,
            keepDigest: 'keep',
            keepFolder: join(world.root, 'base',),
            nowMs,
            onLine: function hear(line,) {
              said.push(line,);
            },
          },);
          expect(said.filter(function stayed(line,) {
            return line.startsWith('kept',);
          },),).toEqual([],);
          const standing = await Promise.all(bases.map(async function stands(base,) {
            return await pathStands(base.folder,);
          },),);
          expect(standing,).toEqual(uuids.map(function gone() {
            return false;
          },),);
          const left = JSON.parse(await readFile(join(world.state, 'utm.json',), 'utf8',),) as { readonly rows: unknown; };
          expect(left.rows,).toEqual([OWNER_ROW,],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'leaves the stand-in programs of the Mac as the first call put them',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Fixed current time for the age arithmetic.
           */
          const nowMs = Date.parse('2026-12-27T12:00:00.000Z',);
          /**
           Removes one old base, which starts the stand-in utmctl over ssh.
           */
          async function removeOne(uuid: string,): Promise<void> {
            const base = await writeBaseAt({
              digest: 'other',
              folder: join(world.root, `base-${uuid}`,),
              madeAt: new Date(nowMs - 90_000_000,).toISOString(),
              uuid,
            },);
            await writeUtm({
              rows: [{ name: `mvm-base-${uuid}`, status: 'stopped', uuid, },],
              state: world.state,
            },);
            await removeOldBases({
              alias: world.alias,
              bases: [base,],
              keepDigest: 'keep',
              keepFolder: join(world.root, 'base',),
              nowMs,
              onLine: function ignore() {},
            },);
            expect(await pathStands(base.folder,),).toBe(false,);
          }
          /**
           The stand-in program every delete starts.
           */
          const program = join(world.state, 'bin', 'utmctl',);
          await removeOne('UUID-FIRST',);
          const first = await stat(program,);
          await removeOne('UUID-SECOND',);
          const second = await stat(program,);
          expect({ changed: second.mtimeMs, file: second.ino, },).toEqual({ changed: first.mtimeMs, file: first.ino, },);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'waits for the Mac hold before removing old bases, leaving them when the hold stays taken',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Folder of the kept base.
           */
          const keepFolder = join(world.root, 'base',);
          /**
           Folder of the old base of the same recipe.
           */
          const oldFolder = join(world.root, 'base-old',);
          const keepRecord = await writeBaseAt({
            digest: 'keep',
            folder: keepFolder,
            madeAt: new Date().toISOString(),
            uuid: 'UUID-KEEP',
          },);
          const oldRecord = await writeBaseAt({
            digest: 'keep',
            folder: oldFolder,
            madeAt: new Date().toISOString(),
            uuid: 'UUID-OLD',
          },);
          await writeUtm({
            rows: [
              { name: 'mvm-base', status: 'stopped', uuid: 'UUID-KEEP', },
              { name: 'mvm-base-old', status: 'stopped', uuid: 'UUID-OLD', },
            ],
            state: world.state,
          },);
          await withHostHold({
            alias: world.alias,
            fn: async function held() {
              const prior = process.env[HOST_HOLD_WAIT_ENV];
              process.env[HOST_HOLD_WAIT_ENV] = '100';
              /**
               Attempts the removal and answers its refusal text or REMOVED.

               @returns refusal text, or REMOVED when removal did not refuse
               */
              async function tryRemoval(): Promise<string> {
                try {
                  await removeOldBases({
                    alias: world.alias,
                    bases: [keepRecord, oldRecord,],
                    keepDigest: 'keep',
                    keepFolder,
                    onLine: function ignore() {},
                  },);
                  return 'REMOVED';
                }
                catch (error: unknown) {
                  return String(error,);
                }
              }
              /**
               What the attempted removal answered.
               */
              const refused = await tryRemoval();
              if (prior === undefined)
                Reflect.deleteProperty(process.env, HOST_HOLD_WAIT_ENV,);
              else
                process.env[HOST_HOLD_WAIT_ENV] = prior;
              expect(refused,).toContain('held by another maker');
              expect(await pathStands(oldFolder,),).toBe(true,);
            },
            os: 'macos',
          },);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'chooses a standing base again when the chosen base folder left before the copy',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          /**
           Lock root the recipe digest is read from.
           */
          const lockRoot = await devToolsLockRoot();
          if ((typeof lockRoot) !== 'string')
            throw new Error('the utm base test fixture needs a chromapm.lock.json',);
          /**
           Recipe digest of the Arm base the record names.
           */
          const recipe = await devToolsRecipeOf({
            architecture: 'arm64',
            root: lockRoot,
            system: 'ubuntu',
          },);
          const recipeDigest = recipe.digest;
          /**
           Folder of the standing fresh base.
           */
          const standingFolder = join(world.root, 'base',);
          await writeBaseAt({
            digest: recipeDigest,
            folder: standingFolder,
            madeAt: new Date().toISOString(),
            uuid: 'UUID-STANDING',
          },);
          await writeUtm({
            rows: [{ name: 'mvm-base', status: 'stopped', uuid: 'UUID-STANDING', },],
            state: world.state,
          },);
          /**
           Lines the re-choice printed.
           */
          const lines: string[] = [];
          /**
           Base chosen again once its folder was found gone.
           */
          const again = await standingBaseForCopy({
            alias: world.alias,
            base: {
              bundle: join(standingFolder, 'gone.utm',),
              efiSourceSha256: 'efi',
              folder: join(standingFolder, 'gone',),
              imageSha256: 'image',
              madeAt: new Date().toISOString(),
              qemuImgSourceSha256: 'qemu',
              recipeDigest,
              state: 'ready',
              uuid: 'UUID-GONE',
            },
            onLine: function say(line,) {
              lines.push(line,);
            },
          },);
          expect(again.folder,).toBe(standingFolder,);
          expect(lines.join('\n',),).toContain('left before this machine took it');
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'deleteBaseRows removes only the exact mvm-base row, never a longer name or another row',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeUtm({
            rows: [
              { name: 'mvm-base', status: 'stopped', uuid: 'UUID-BASE', },
              { name: 'mvm-base-copy', status: 'started', uuid: 'UUID-COPY', },
              { name: 'mvm-owner', status: 'started', uuid: 'UUID-OWNER', },
            ],
            state: world.state,
          },);
          await deleteBaseRows({ alias: world.alias, },);
          const after = JSON.parse(await readFile(join(world.state, 'utm.json',), 'utf8',),) as {
            readonly rows: readonly { readonly uuid: string; }[];
          };
          expect(after.rows.map(function id(row,) {
            return row.uuid;
          },),).toEqual(['UUID-COPY', 'UUID-OWNER',],);
        },);
      },
    },),
    it({
      name: 'deleteBaseRows refuses with UTM\'s answer when a delete fails, leaving the row',
      fn: async () => {
        const world = await makeWorld();
        await withWorld(world, async () => {
          await writeFile(
            join(world.state, 'utm.json',),
            JSON.stringify({
              failDelete: true,
              rows: [{ name: 'mvm-base', status: 'stopped', uuid: 'UUID-BASE', },],
              silent: false,
            },),
          );
          let refused: unknown;
          try {
            await deleteBaseRows({ alias: world.alias, },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('deleting the stale base row UUID-BASE in UTM failed');
          expect(String(refused,),).toContain('delete refused by stand-in');
          const after = JSON.parse(await readFile(join(world.state, 'utm.json',), 'utf8',),) as {
            readonly rows: readonly { readonly uuid: string; }[];
          };
          expect(after.rows.map(function id(row,) {
            return row.uuid;
          },),).toEqual(['UUID-BASE',],);
        },);
      },
    },),
  ],
},);
