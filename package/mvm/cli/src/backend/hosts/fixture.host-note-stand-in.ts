/**
 Stand-in host world and helpers shared by the host note tests. Every host
 program is a stand-in; no real host is reached.

 @module
 */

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
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  type HostNote,
} from '../../../dist/final/node/index.mjs';

//region Constants

/**
 Stand-in ssh program path.
 */
export const SSH_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.ssh-stand-in.ts',
);

/**
 Short runtime folder a hold socket path fits in.
 */
export const SHORT_RUNTIME: string = await (async function makeShortRuntime(): Promise<string> {
  await mkdir(
    join(homedir(), 'temp', 'agent',),
    { recursive: true, },
  );
  return await mkdtemp(join(
    homedir(),
    'temp',
    'agent',
    'nh-',
  ),);
})();

/**
 One test world: throwaway host root and stand-in ssh state.
 */
export type HostNoteWorld = {
  readonly folder: string;
  readonly root: string;
  readonly state: string;
};

//endregion Constants

//region World and environment

/**
 Builds stand-in environment for one world.
 */
export function envOf({
  alias,
  root,
  state,
}: {
  readonly alias: string;
  readonly root: string;
  readonly state: string;
},): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_HOST_ALIAS: alias,
    MVM_FAKE_SSH_DIR: state,
    [HOST_ROOT_FOLDER_ENV]: root,
    [HOSTS_FILE_ENV]: join(state, 'hosts.jsonc',),
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_SSH_COMMAND: JSON.stringify([process.execPath, SSH_STAND_IN,],),
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
  };
}

/**
 Installs environment variables for the callback and restores them after.

 @param env - variables to set while the callback runs

 @param fn - callback to run with those variables

 @returns what the callback answered

 @example
 ```ts
 await withEnv({ env: envOf({ alias: 'mac-host', root, state }), fn: async () => work() });
 ```
 */
export async function withEnv<T>({
  env,
  fn,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly fn: () => Promise<T>;
},): Promise<T> {
  /**
   Variables before this call, to restore after.
   */
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(env,)) {
    prior.set(key, process.env[key] ?? '',);
    process.env[key] = value;
  }
  /**
   Restores the variables when the callback finished.
   */
  using _restore = {
    [Symbol.dispose](): void {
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
 Makes a host root and ssh state folder and writes one host's world and hosts
 file entry.
 */
export async function makeWorld(): Promise<HostNoteWorld> {
  /**
   Folder holding this world's host root and ssh state.
   */
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'nhw-',),);
  /**
   Root folder mvm keeps its files in on the stand-in host.
   */
  const root = join(folder, 'host-root',);
  /**
   State folder of the stand-in ssh.
   */
  const state = join(folder, 'ssh-state',);
  await mkdir(root, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  await writeFile(
    join(state, 'mac-host.json',),
    JSON.stringify({ mode: 'ok', },),
  );
  await writeFile(
    join(state, 'hosts.jsonc',),
    JSON.stringify({ hosts: { 'mac-host': { backends: ['utm',], }, }, },),
  );
  return { folder, root, state, };
}

//endregion World and environment

//region Notes and waits

/**
 Builds one note.
 */
export function noteOf({
  attempt,
  name,
  state = 'ready',
}: {
  readonly attempt: string;
  readonly name: string;
  readonly state?: 'making' | 'ready';
},): HostNote {
  /**
   Fields every test note carries.
   */
  const base = {
    attempt,
    backend: 'utm',
    computer: 'test-computer',
    createdAt: '2026-12-25T20:00:00.000Z',
    folder: `/Volumes/MacData/mvm/${name}-${attempt}`,
    name,
    pid: 1,
  };
  return state === 'making'
    ? { ...base, state, }
    : { ...base, machineId: `machine-${attempt}`, state, };
}

/**
 Writes one note into the host's notes folder directly.
 */
export async function writeNoteFile({
  note,
  root,
}: {
  readonly note: HostNote;
  readonly root: string;
}): Promise<void> {
  await mkdir(
    join(root, 'notes',),
    { recursive: true, },
  );
  await writeFile(
    join(root, 'notes', `${note.attempt}.json`,),
    `${JSON.stringify(note)}\n`,
  );
}

/**
 Whether a path stands.
 */
export async function pathStands(path: string,): Promise<boolean> {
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
 Waits for a file to stand, bounded.
 */
export async function waitForFile(path: string,): Promise<void> {
  /**
   When this wait began.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < 10_000) {
    // oxlint-disable-next-line no-await-in-loop -- one look at the marker per wait step
    if (await pathStands(path,))
      return;
    // oxlint-disable-next-line no-await-in-loop -- wait between looks at the marker
    await delay(10,);
  }
  throw new Error(`the test waited for ${path} and it did not stand`,);
}

/**
 Counts the stand-in ssh calls in a state folder.
 */
export async function hostCallCount({ state, }: { readonly state: string; },): Promise<number> {
  try {
    return (await readFile(join(state, 'calls.jsonl',), 'utf8',))
      .split('\n',)
      .filter(Boolean,).length;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return 0;
  }
}

//endregion Notes and waits
