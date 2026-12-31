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
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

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
    join(
      homedir(),
      'temp',
      'agent',
    ),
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

/**
 The variables and callback one withEnv call carries.
 */
export type WithEnvArgs<T> = {
  readonly env: Readonly<Record<string, string>>;
  readonly fn: () => Promise<T>;
};

//endregion Constants

//region World and environment

/**
 Builds stand-in environment for one world.

 @param alias - host alias in the stand-in

 @param root - host root folder on this computer

 @param state - ssh stand-in state folder

 @returns environment variables naming that world

 @example
 ```ts
 const env = envOf({ alias: 'mac-host', root, state });
 ```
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
    [HOSTS_FILE_ENV]: join(
      state,
      'hosts.jsonc',
    ),
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      SSH_STAND_IN,
    ],),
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
}: WithEnvArgs<T>,): Promise<T> {
  /**
   Variables before this call, to restore after.
   */
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(env,)) {
    prior.set(
      key,
      process.env[key] ?? '',
    );
    process.env[key] = value;
  }
  /**
   Restores the variables when the callback finished.
   */
  using _restore = {
    [Symbol.dispose](): void {
      for (const [key, value,] of prior) {
        if (value === '')
          Reflect.deleteProperty(
            process.env,
            key,
          );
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

 @returns the throwaway world folder, root and ssh state

 @example
 ```ts
 const world = await makeWorld();
 ```
 */
export async function makeWorld(): Promise<HostNoteWorld> {
  /**
   Folder holding this world's host root and ssh state.
   */
  const folder = await mkdtemp(join(
    homedir(),
    'temp',
    'agent',
    'nhw-',
  ),);
  /**
   Root folder mvm keeps its files in on the stand-in host.
   */
  const root = join(
    folder,
    'host-root',
  );
  /**
   State folder of the stand-in ssh.
   */
  const state = join(
    folder,
    'ssh-state',
  );
  await mkdir(
    root,
    { recursive: true, },
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'mac-host.json',
    ),
    JSON.stringify({ mode: 'ok', },),
  );
  await writeFile(
    join(
      state,
      'hosts.jsonc',
    ),
    JSON.stringify({ hosts: { 'mac-host': { backends: ['utm',], }, }, },),
  );
  return {
    folder,
    root,
    state,
  };
}

//endregion World and environment

//region Notes and waits

/**
 Builds one note.

 @param attempt - attempt identifier

 @param name - machine name

 @param state - note state, ready when absent

 @returns one test note

 @example
 ```ts
 const note = noteOf({ attempt: 'a-1', name: 'mac-1' });
 ```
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
    ? {
      ...base,
      state,
    }
    : {
      ...base,
      machineId: `machine-${attempt}`,
      state,
    };
}

/**
 Writes one note into the host's notes folder directly.

 @param note - note to write

 @param root - host root folder

 @example
 ```ts
 await writeNoteFile({ note, root });
 ```
 */
export async function writeNoteFile({
  note,
  root,
}: {
  readonly note: HostNote;
  readonly root: string;
},): Promise<void> {
  await mkdir(
    join(
      root,
      'notes',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'notes',
      `${note.attempt}.json`,
    ),
    `${JSON.stringify(note)}\n`,
  );
}

/**
 Whether a path stands.

 @param path - path to look at

 @returns whether it exists

 @example
 ```ts
 const there = await pathStands('/a/b');
 ```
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

 @param path - path to wait for

 @example
 ```ts
 await waitForFile(reached);
 ```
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
 Counts the stand-in ssh calls carrying a command in a state folder, leaving
 out the calls that open a kept connection.

 @param state - ssh stand-in state folder

 @returns number of logged ssh calls

 @example
 ```ts
 const calls = await hostCallCount({ state });
 ```
 */
export async function hostCallCount({ state, }: { readonly state: string; },): Promise<number> {
  try {
    /**
     Log of ssh invocations.
     */
    const callLog = await readFile(
      join(
        state,
        'calls.jsonl',
      ),
      'utf8',
    );
    /**
     Lines of the call log.
     */
    const callLines = callLog.split('\n',);
    /**
     Nonempty lines of the call log that carried a command, not an opener.
     */
    const keptLines = callLines.filter(function carriedCommand(line,) {
      if (line === '')
        return false;
      /**
       Parsed call log line.
       */
      const parsed: unknown = JSON.parse(
        line,
      );
      if (((typeof parsed) !== 'object') || (parsed === null))
        return true;
      return !('opensConnection' in parsed);
    },);
    return keptLines.length;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return 0;
  }
}

//endregion Notes and waits
