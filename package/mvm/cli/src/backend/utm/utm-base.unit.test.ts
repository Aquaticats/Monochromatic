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
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  readHostNotes,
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
  'ub-',
),);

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
const args = process.argv.slice(2)
if (args.includes('sudo shutdown -h now')) {
  const file = path.join(process.env.MVM_FAKE_SSH_STATE, 'utm.json')
  const world = JSON.parse(fs.readFileSync(file, 'utf8'))
  for (const row of world.rows ?? []) if (row.status === 'started' && row.name === 'mvm-base') row.status = 'stopped'
  fs.writeFileSync(file, JSON.stringify(world))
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
    MVM_HOST_SSH_COMMAND: JSON.stringify([process.execPath, SSH_STAND_IN,],),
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
  failStart = false,
  rows,
  state,
}: {
  readonly failStart?: boolean;
  readonly rows: readonly { readonly name: string; readonly status: string; readonly uuid: string; }[];
  readonly state: string;
},): Promise<void> {
  await writeFile(
    join(state, 'utm.json',),
    JSON.stringify({ failStart, rows, silent: false, },),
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
      name: 'waits for another living process building here and never ends it',
      fn: async () => {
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
          await delay(1_000,);
          expect(await pathStands(marker,),).toBe(true,);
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
      timeout: 60_000,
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
