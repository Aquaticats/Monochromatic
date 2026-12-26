/**
 Each host note is a file of its own: reading ten notes is one host call, a
 damaged note is named without hiding another, an old single notes file is
 moved once, and a create and a destroy or list clearing a gone note do not
 overwrite each other's write. Every host program is a stand-in.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
  readdir,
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
  HOST_ROOT_FOLDER_ENV,
  HOSTS_FILE_ENV,
  hostNotePath,
  hostNotesFolderPath,
  hostNotesPath,
  readHostNotes,
  removeHostNote,
  writeHostNoteBeforeMachine,
  type HostNote,
} from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  'fixture.ssh-stand-in.ts',
);

await mkdir(
  join(homedir(), 'temp', 'agent',),
  { recursive: true, },
);
const SHORT_RUNTIME = await mkdtemp(join(
  homedir(),
  'temp',
  'agent',
  'nh-',
),);

/**
 One test world: throwaway host root and stand-in ssh state.
 */
type World = {
  readonly folder: string;
  readonly root: string;
  readonly state: string;
};

/**
 Builds stand-in environment for one world.
 */
function envOf({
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
 Makes a host root and ssh state folder and writes one host's world and hosts
 file entry.
 */
async function makeWorld(): Promise<World> {
  const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'nhw-',),);
  const root = join(folder, 'host-root',);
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

/**
 Builds one note.
 */
function noteOf({
  attempt,
  name,
  state = 'ready',
}: {
  readonly attempt: string;
  readonly name: string;
  readonly state?: 'making' | 'ready';
},): HostNote {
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
async function writeNoteFile({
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
 Waits for a file to stand, bounded.
 */
async function waitForFile(path: string,): Promise<void> {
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
async function hostCallCount({ state, }: { readonly state: string; },): Promise<number> {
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

//endregion Fixtures

await describe({
  name: 'each note is a file of its own',
  concurrency: 1,
  children: [
    it({
      name: 'reads ten notes with one host call',
      fn: async () => {
        const world = await makeWorld();
        for (let index = 0; index < 10; index += 1) {
          // oxlint-disable-next-line no-await-in-loop -- one note file written at a time
          await writeNoteFile({
            note: noteOf({
              attempt: `attempt-${String(index,)}`,
              name: `mac-${String(index,)}`,
            },),
            root: world.root,
          },);
        }
        await withEnv(envOf({
          alias: 'mac-host',
          root: world.root,
          state: world.state,
        },), async () => {
          const before = await hostCallCount({ state: world.state, },);
          const notes = await readHostNotes({
            alias: 'mac-host',
            os: 'macos',
          },);
          const after = await hostCallCount({ state: world.state, },);
          expect(notes,).toHaveLength(10,);
          expect(after - before,).toBe(1,);
        },);
      },
    },),
    it({
      name: 'names a note cut in the middle and still returns a whole one beside it',
      fn: async ctx => {
        const world = await makeWorld();
        const whole = noteOf({ attempt: 'whole-attempt', name: 'whole', },);
        const cut = noteOf({ attempt: 'cut-attempt', name: 'cut', },);
        await writeNoteFile({ note: whole, root: world.root, },);
        const cutText = JSON.stringify(cut,);
        await writeFile(
          join(world.root, 'notes', 'cut-attempt.json',),
          cutText.slice(
            0,
            20,
          ),
        );
        await withEnv(envOf({
          alias: 'mac-host',
          root: world.root,
          state: world.state,
        },), async () => {
          const warn = ctx.sinon.spy(console, 'warn',);
          const notes = await readHostNotes({
            alias: 'mac-host',
            os: 'macos',
          },);
          const warningText = warn.getCalls()
            .map(function callText(call,) {
              return call.args
                .map(String,)
                .join(' ',);
            },)
            .join('\n',);
          expect(notes.map(function attempt(note,) {
            return note.attempt;
          },),).toEqual(['whole-attempt',],);
          expect(warningText,).toContain('cut-attempt.json',);
        },);
      },
    },),
    it({
      name: 'reads an old notes.json once, moves its notes to their own files and removes it',
      fn: async () => {
        const world = await makeWorld();
        const first = noteOf({ attempt: 'legacy-1', name: 'legacy-one', },);
        const second = noteOf({ attempt: 'legacy-2', name: 'legacy-two', state: 'making', },);
        await writeFile(
          join(world.root, 'notes.json',),
          JSON.stringify([
            first,
            second,
          ],),
        );
        await withEnv(envOf({
          alias: 'mac-host',
          root: world.root,
          state: world.state,
        },), async () => {
          const notes = await readHostNotes({
            alias: 'mac-host',
            os: 'macos',
          },);
          expect(notes,).toEqual([
            first,
            second,
          ],);
          const entries = await readdir(hostNotesFolderPath('macos',),);
          const sortedEntries = entries.toSorted();
          expect(sortedEntries,).toEqual(['legacy-1.json', 'legacy-2.json',],);
          const legacyGone = await pathStands(hostNotesPath('macos',),);
          expect(legacyGone,).toBe(false,);
        },);
      },
    },),
    it({
      name: 'keeps a new note when a create writes between a destroy read and write',
      fn: async () => {
        const world = await makeWorld();
        const oldNote = noteOf({ attempt: 'old-attempt', name: 'old-machine', },);
        await writeFile(
          join(world.root, 'notes.json',),
          JSON.stringify([oldNote,],),
        );
        const reached = join(world.state, 'gate-reached',);
        const release = join(world.state, 'gate-release',);
        await withEnv(envOf({
          alias: 'mac-host',
          root: world.root,
          state: world.state,
        },), async () => {
          await readHostNotes({
            alias: 'mac-host',
            os: 'macos',
          },);
          await writeFile(
            join(world.state, 'mac-host.json',),
            JSON.stringify({
              mode: 'ok',
              pauseContains: 'base64 -d >',
              pauseReached: reached,
              pauseRelease: release,
            },),
          );
          const createPromise = writeHostNoteBeforeMachine({
            alias: 'mac-host',
            backend: 'utm',
            folder: join(world.root, 'new-machine-attempt',),
            name: 'new-machine',
            os: 'macos',
          },);
          await waitForFile(reached,);
          await removeHostNote({
            alias: 'mac-host',
            attempt: oldNote.attempt,
            name: oldNote.name,
            os: 'macos',
          },);
          await writeFile(release, 'go',);
          const created = await createPromise;
          const notes = await readHostNotes({
            alias: 'mac-host',
            os: 'macos',
          },);
          expect(notes.map(function attempt(note,) {
            return note.attempt;
          },),).toEqual([created.attempt,],);
        },);
      },
      timeout: 30_000,
    },),
  ],
},);
