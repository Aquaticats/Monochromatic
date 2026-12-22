/**
 Built detached-launch checks using the test's own Node runtime with
 `--version`. No terminal helper, agent program, or real parent state is
 involved, and every record lives in a disposable injected folder.
 */

import {
  lstat,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  TerminalLaunchError,
  launchTerminal,
  spawnFiles,
  type ClaudeChild,
  type PiChild,
} from '../dist/final/node/index.mjs';

//region Fixtures

const SPAWN_ID = 'terminal-launch-child';
const SESSION_ID = 'child-session';
const PARENT_SESSION_ID = 'parent-session';
const PARENT_SESSION_FILE = '/fixtures/transcripts/parent-session.jsonl';
const CHILD_CWD = '/fixtures/project';
const SIBLING_FILENAME = 'unrelated-sibling.txt';
const SIBLING_CONTENT = 'must survive another launch cleanup';

/**
 The already running test runtime is used only to report its version.
 */
const HARMLESS_COMMAND = process.execPath;
const HARMLESS_ARGS = ['--version',] as const;
const LAUNCH_ENVIRONMENT = {} as const;

/**
 Build an unclaimed running Pi record for a spawn identifier.
 */
function makePiInitial(spawnId: string,): PiChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId: '',
    status: 'running',
    lastMessage: '',
    sessionFile: '',
    parentSessionFile: PARENT_SESSION_FILE,
    cwd: CHILD_CWD,
  };
}

/**
 Build an unclaimed running Claude record for a spawn identifier.
 */
function makeClaudeInitial(spawnId: string,): ClaudeChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId: '',
    status: 'running',
    lastMessage: '',
    transcriptPath: '',
  };
}

const HOST_CASES = [
  {
    name: 'Pi',
    product: 'pi',
    makeRecord: makePiInitial,
  },
  {
    name: 'Claude',
    product: 'claude',
    makeRecord: makeClaudeInitial,
  },
] as const;

//endregion Fixtures

//region Helpers

/**
 Tell whether a path exists without following a symbolic link.
 */
async function pathPresent(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT')) return false;
    throw error;
  }
}

/**
 Capture what an operation rejects with without a mutable function binding.
 */
async function caughtBy(action: () => Promise<void>,): Promise<unknown> {
  try {
    await action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Await one refused launch and return its typed error.
 */
async function refusedLaunch(action: () => Promise<void>,): Promise<TerminalLaunchError> {
  const caught = await caughtBy(action,);
  expect(caught,).toBeInstanceOf(TerminalLaunchError,);
  if (caught instanceof TerminalLaunchError) return caught;
  throw new Error('Expected TerminalLaunchError but the launch resolved.',);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    //region Confirmed launches

    describe({
      name: launchTerminal.name,
      children: [
        it({
          name: 'launches a harmless runtime without creating an absent parent record',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'terminal-launch-absent-',),
            );
            const directory = join(fixture.path, 'spawns',);
            await launchTerminal({
              product: 'pi',
              command: HARMLESS_COMMAND,
              args: HARMLESS_ARGS,
              cwd: fixture.path,
              env: LAUNCH_ENVIRONMENT,
            },);
            expect(await pathPresent(directory,),).toBe(false,);
          },
        },),
        ...HOST_CASES.map(function mapHostSuccess(host,) {
          return it({
            name: `keeps the reserved ${host.name} record after a confirmed launch`,
            fn: async () => {
              await using fixture = await mkdtempDisposable(
                join(scratchRoot(), 'terminal-launch-confirmed-',),
              );
              const directory = join(fixture.path, 'spawns',);
              const record = host.makeRecord(SPAWN_ID,);
              const { active, } = spawnFiles({
                directory,
                spawnId: SPAWN_ID,
              },);
              await launchTerminal({
                product: host.product,
                command: HARMLESS_COMMAND,
                args: HARMLESS_ARGS,
                cwd: fixture.path,
                env: LAUNCH_ENVIRONMENT,
                pending: {
                  directory,
                  record,
                },
              },);
              expect(await readFile(active, 'utf8',),)
                .toBe(JSON.stringify(record,),);
              expect(await readdir(directory,),).toEqual([basename(active,),],);
            },
          },);
        },),
      ],
    },),

    //endregion Confirmed launches

    //region Refused launches and cleanup

    describe({
      name: 'launch refusal',
      children: [
        ...HOST_CASES.flatMap(function mapHostRefusal(host,) {
          return [
            it({
              name: `refuses a missing ${host.name} launcher without creating a parent record`,
              fn: async () => {
                await using fixture = await mkdtempDisposable(
                  join(scratchRoot(), 'terminal-launch-missing-',),
                );
                const directory = join(fixture.path, 'spawns',);
                const command = join(fixture.path, 'missing-launcher',);
                const error = await refusedLaunch(function launch() {
                  return launchTerminal({
                    product: host.product,
                    command,
                    args: ['--'],
                    cwd: fixture.path,
                    env: LAUNCH_ENVIRONMENT,
                  },);
                },);

                expect(error.name,).toBe(TerminalLaunchError.name,);
                expect(error.message,)
                  .toContain(`spawn-${host.product}: could not start ${command} in ${fixture.path}`,);
                expect(error.message,)
                  .toContain('No spawn record was created.',);
                expect(error.message,)
                  .not.toContain('The unclaimed spawn state file was removed.',);
                expect(error.cause,).toBeInstanceOf(Error,);
                expect(String(error.cause,),).toContain('ENOENT',);
                expect(await pathPresent(directory,),).toBe(false,);
              },
            },),
            it({
              name: `removes only the unclaimed ${host.name} record after launch refusal`,
              fn: async () => {
                await using fixture = await mkdtempDisposable(
                  join(scratchRoot(), 'terminal-launch-cleanup-',),
                );
                const directory = join(fixture.path, 'spawns',);
                await mkdir(directory, { recursive: true, },);
                const sibling = join(directory, SIBLING_FILENAME,);
                await writeFile(sibling, SIBLING_CONTENT, 'utf8',);
                const command = join(fixture.path, 'missing-launcher',);
                const record = host.makeRecord(SPAWN_ID,);
                const { active, } = spawnFiles({
                  directory,
                  spawnId: SPAWN_ID,
                },);

                const error = await refusedLaunch(function launch() {
                  return launchTerminal({
                    product: host.product,
                    command,
                    args: ['--'],
                    cwd: fixture.path,
                    env: LAUNCH_ENVIRONMENT,
                    pending: {
                      directory,
                      record,
                    },
                  },);
                },);

                expect(error.message,)
                  .toContain('The unclaimed spawn state file was removed.',);
                expect(error.message,)
                  .not.toContain('No spawn record was created.',);
                expect(await pathPresent(active,),).toBe(false,);
                expect(await readFile(sibling, 'utf8',),).toBe(SIBLING_CONTENT,);
                expect(await readdir(directory,),).toEqual([basename(sibling,),],);
              },
            },),
          ];
        },),
        it({
          name: 'keeps an existing record when reserving the launch state conflicts',
          fn: async () => {
            await using fixture = await mkdtempDisposable(
              join(scratchRoot(), 'terminal-launch-reserve-',),
            );
            const directory = join(fixture.path, 'spawns',);
            await mkdir(directory, { recursive: true, },);
            const existing = {
              ...makePiInitial(SPAWN_ID,),
              sessionId: SESSION_ID,
              lastMessage: SIBLING_CONTENT,
            };
            const { active, } = spawnFiles({
              directory,
              spawnId: SPAWN_ID,
            },);
            await writeFile(
              active,
              JSON.stringify(existing,),
              'utf8',
            );
            const before = await readFile(active, 'utf8',);
            const command = join(fixture.path, 'missing-launcher',);

            const caught = await caughtBy(function launch() {
              return launchTerminal({
                product: 'pi',
                command,
                args: ['--'],
                cwd: fixture.path,
                env: LAUNCH_ENVIRONMENT,
                pending: {
                  directory,
                  record: makePiInitial(SPAWN_ID,),
                },
              },);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect(caught,).not.toBeInstanceOf(TerminalLaunchError,);
            expect(caught,).toHaveProperty('code', 'EEXIST',);
            expect(await readFile(active, 'utf8',),).toBe(before,);
            expect(await readdir(directory,),).toEqual([basename(active,),],);
          },
        },),
      ],
    },),

    //endregion Refused launches and cleanup
  ],
},);
