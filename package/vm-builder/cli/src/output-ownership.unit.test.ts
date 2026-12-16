/**
 The ownership change that makes the account's own cache folder the account's to list and delete, checked against a
 runner that records the command instead of changing ownership of a real tree.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { CommandRunner, } from '../dist/final/node/exec.mjs';
import {
  handBackCacheFolder,
  resolveCurrentUser,
} from '../dist/final/node/output-ownership.mjs';

//region Fixtures

/**
 One command a step ran, as the recording runner saw it.
 */
type RecordedCommand = {
  readonly cmd: string;
  readonly args: readonly string[];
};

/**
 Builds a runner that records every command and can refuse one.

 @param failOn - Predicate naming the command that must fail; none means every command succeeds

 @returns The recorded calls, filled as the step runs, and the runner to pass it
 */
function recordCommands(
  {
    failOn,
  }: {
    readonly failOn?: (command: RecordedCommand,) => boolean;
  } = {},
): {
  readonly commands: RecordedCommand[];
  readonly runner: CommandRunner;
} {
  const commands: RecordedCommand[] = [];
  const runner: CommandRunner = async ({ cmd, args = [], },) => {
    const command = {
      cmd,
      args: [...args,],
    };
    commands.push(command,);
    if (failOn?.(command,) === true) {
      throw new Error(`${cmd} refused by the recording runner`,);
    }
    return '';
  };
  return {
    commands,
    runner,
  };
}

/**
 Cache folder a rootful container is imagined to have written into, spelled as the account's own cache folder.
 */
const FIXTURE_CACHE_DIRECTORY = '/fixture/home/.cache/monochromatic-dev/vm-builder';

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: resolveCurrentUser.name,
      children: [
        it({
          name: 'reads the login name from the environment',
          fn: async () => {
            expect(resolveCurrentUser({ env: { USER: 'fixture-user', }, },),).toBe('fixture-user',);
          },
        },),
        it({
          name: 'falls back to user when the environment names no account',
          fn: async () => {
            expect(resolveCurrentUser({ env: {}, },),).toBe('user',);
          },
        },),
      ],
    },),
    describe({
      name: handBackCacheFolder.name,
      children: [
        it({
          name: 'hands the whole cache folder to the account, recursively, as root',
          fn: async () => {
            const { commands, runner, } = recordCommands();
            await handBackCacheFolder({
              cacheDirectory: FIXTURE_CACHE_DIRECTORY,
              owner: 'fixture-user',
              runner,
            },);
            expect(commands,).toStrictEqual([
              {
                cmd: 'sudo',
                args: [
                  'chown',
                  '--recursive',
                  'fixture-user:fixture-user',
                  FIXTURE_CACHE_DIRECTORY,
                ],
              },
            ],);
          },
        },),
        it({
          name: 'lets a refused ownership change stop the run instead of reporting a folder handed back',
          fn: async () => {
            const { runner, } = recordCommands({ failOn: () => true, },);
            /**
             Why the ownership change refused.
             */
            let caught: unknown;
            try {
              await handBackCacheFolder({
                cacheDirectory: FIXTURE_CACHE_DIRECTORY,
                owner: 'fixture-user',
                runner,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toBe('sudo refused by the recording runner',);
          },
        },),
      ],
    },),
  ],
},);
