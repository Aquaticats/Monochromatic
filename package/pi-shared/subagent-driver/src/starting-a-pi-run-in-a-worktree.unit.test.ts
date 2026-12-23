/**
 The start sequence is one exported function: `startAPiRunInAWorktree` takes one run's typed settings and gives the unit command
 the command line gives for the same values.

 The command is run as the built program a coordinator runs, and the function is then called directly with the same settings under
 the same environment, so both start through the same build and the same stand-ins.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';
import { execFile, } from 'node:child_process';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { withEnvironmentVariables, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { startAFlexFloorStandIn, } from './flex-floor-endpoint-standing-in-fixture.ts';
import {
  FLEX_FLOOR_ENDPOINT_VARIABLE,
  FLEX_FLOOR_READ_MILLISECONDS_VARIABLE,
  FLEX_LANE_MARGIN,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KEY_VARIABLE,
  OPENCODE_GO,
  POOL_LIMITS_VARIABLE,
  WRAPPER_COMMAND,
  parseWorktreeLauncherOptions,
  startAPiRunInAWorktree,
} from '../dist/final/node/index.mjs';

/**
 The policy wrapper's help line, which is the one identity signal the preflight reads, built from the package's own word for that
 command.
 */
const WRAPPER_HELP_LINE = `Usage: git ${WRAPPER_COMMAND} <command> [options]`;

/**
 The stand-in key the launcher reads the flex floor with, which no real account holds and which nothing may print.
 */
const A_STAND_IN_KEY = 'sk-stand-in-of-this-test-do-not-print';

/**
 The bound this file gives a read, in milliseconds.
 */
const THE_BOUND_THIS_FILE_GIVES = 60_000;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Writes an executable stand-in program.

 @param request - where it goes, its name, and what it does

 @returns the path of the program written

 @example
 ```ts
 const git = await writeProgram({ folder: bin, name: 'git', body: 'exit 0\n', },);
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
}): Promise<void> {
  /**
   The program's file.
   */
  const file = join(
    folder,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(file, `#!/bin/sh\n${body}`,);
  await chmod(file, 0o700,);
}

/**
 The floor the stand-in endpoint publishes, which is the room the flex lane ships at plus the owner's margin.
 */
const FLEX_FLOOR_OF_THE_SHIPPED_ROOM = NEURALWATT_DEEPSEEK_FLEX.limit + FLEX_LANE_MARGIN;

/**
 A folder for one test, removed when the test ends.

 @returns the folder's path, and the disposer that removes it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  const path = await mkdtemp(join(scratchRoot(), 'pi-start-sequence-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
      },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: startAPiRunInAWorktree.name,
      children: [
        it({
          name: 'gives the unit command the command line gives for the same settings',
          fn: async (ctx) => {
            await using folder = await makeFolder();
            /**
             Where the stand-ins of the launcher's own search path live.
             */
            const launcherBin = join(
              folder.path,
              'launcher-bin',
            );
            /**
             Where the stand-ins of the session's search path live.
             */
            const sessionBin = join(
              folder.path,
              'session-bin',
            );
            /**
             The checkout the run works in.
             */
            const checkout = join(
              folder.path,
              'checkout',
            );
            /**
             The folder the run's folder goes in.
             */
            const runs = join(
              folder.path,
              'runs',
            );
            /**
             The prompt of the run.
             */
            const prompt = join(
              folder.path,
              'prompt.md',
            );
            /**
             The folder the process table is read from.
             */
            const processes = join(
              folder.path,
              'processes',
            );
            /**
             The file the stand-in unit manager writes the words it was asked with to.
             */
            const unitWords = join(
              folder.path,
              'unit-words',
            );
            await mkdir(
              checkout,
              { recursive: true, },
            );
            await mkdir(
              runs,
              { recursive: true, },
            );
            await mkdir(
              processes,
              { recursive: true, },
            );
            await writeFile(prompt, 'do the work',);
            /**
             The git the launcher itself uses.
             */
            await writeProgram({
              folder: launcherBin,
              name: 'git',
              body: `case "$*" in\n  'rev-parse --show-toplevel')\n    printf '%s\\n' '${checkout}'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --absolute-git-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --path-format=absolute --git-common-dir'*)\n    mkdir --parents '${checkout}/.git'\n    printf '%s\\n' '${checkout}/.git'\n    exit 0 ;;\n  *'rev-parse --verify'*)\n    printf '%s\\n' 'a-commit'\n    exit 0 ;;\nesac\nexit 1\n`,
            },);
            /**
             The environment launcher the launcher itself uses, which answers the session's `PATH`.
             */
            await writeProgram({
              folder: launcherBin,
              name: 'launcher',
              body: `case "$*" in\n  'exec -- printenv PATH')\n    printf '%s\\n' '${sessionBin}${delimiter}/usr/bin'\n    exit 0 ;;\nesac\nexit 1\n`,
            },);
            /**
             The manager this test reads a unit's state from, which answers slowly enough that the unit's waiter has ended by the
             time the launcher looks again.
             */
            await writeProgram({
              folder: launcherBin,
              name: 'systemctl',
              body: `sleep 0.2\nprintf '%s\\n' 'not-found'\nexit 0\n`,
            },);
            /**
             The unit manager, which records the words it was asked with, writes what a driver writes for a run whose Pi left, and
             ends with a failing status.
             */
            await writeProgram({
              folder: launcherBin,
              name: 'systemd-run',
              body: `case "$*" in\n  *-manager-check*)\n    exit 0 ;;\nesac\nfor word in "$@"; do\n  case "$word" in\n    --run-folder=*)\n      runFolder="\${word#--run-folder=}"\n      ;;\n  esac\ndone\nprintf '%s\\n' "$@" > '${unitWords}'\nprintf '%s\\n' '{"endReason":"pi-exited","piExit":{"code":1}}' > "$runFolder/summary.json"\nprintf '%s\\n' 'Pi left before it took the prompt' > "$runFolder/stderr.log"\nexit 1\n`,
            },);
            /**
             The git the session would find, which answers the policy namespace help as the wrapper does.
             */
            await writeProgram({
              folder: sessionBin,
              name: 'git',
              body: `printf '%s\\n' '${WRAPPER_HELP_LINE}'\nexit 0\n`,
            },);
            /**
             The Pi the session would find, which prints its help.
             */
            await writeProgram({
              folder: sessionBin,
              name: 'pi',
              body: `printf '%s\\n' 'Usage: pi [options]'\nexit 0\n`,
            },);
            /**
             The stand-in Neuralwatt endpoint the launcher reads a flex floor from.
             */
            await using standIn = await startAFlexFloorStandIn({ floor: FLEX_FLOOR_OF_THE_SHIPPED_ROOM, },);
            /**
             The environment both starts run with.
             */
            const environment: Record<string, string> = {
              PATH: [
                launcherBin,
                dirname(process.execPath,),
                '/usr/bin',
              ].join(delimiter,),
              HOME: folder.path,
              PI_RUNS_PROCESS_FOLDER: processes,
              [FLEX_FLOOR_ENDPOINT_VARIABLE]: standIn.url,
              [FLEX_FLOOR_READ_MILLISECONDS_VARIABLE]: String(THE_BOUND_THIS_FILE_GIVES,),
              [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY,
              [POOL_LIMITS_VARIABLE]: `${OPENCODE_GO.name}=4`,
            };
            /**
             The words of the launch both starts are given.
             */
            const words = [
              '--name=refused',
              '--branch=none',
              `--prompt=${prompt}`,
              '--cpu-percent=100',
              '--memory=1G',
              '--tasks=100',
              '--wall=60',
              '--turn-cap=10',
              `--runs-folder=${runs}`,
              `--checkout-folder=${checkout}`,
              `--provider=${OPENCODE_GO.provider}`,
              `--model=${OPENCODE_GO.model}`,
              '--run=1',
            ];
            /**
             The built launcher command on the `PATH` the fixture writes for the session, which is what a coordinator runs.
             */
            const command = new URL('../dist/final/node/start-pi-run-in-a-worktree.mjs', import.meta.url,).pathname;
            /**
             What the command line ended with.
             */
            let ran: {
              readonly code: number;
              readonly stdout: string;
              readonly stderr: string;
            };
            try {
              /**
               What the command printed and how it ended.
               */
              const answered = await execFileAsync(process.execPath, [
                command,
                ...words,
              ], {
                env: environment,
                encoding: 'utf8',
                timeout: 60_000,
                killSignal: 'SIGKILL',
              },);
              ran = {
                code: 0,
                stdout: answered.stdout,
                stderr: answered.stderr,
              };
            }
            catch (error) {
              /**
               What the command's own failure reported, read field by field because a refusal carries the status it exited with.
               */
              const failure = error as {
                readonly code?: unknown;
                readonly stdout?: unknown;
                readonly stderr?: unknown;
              };
              ran = {
                code: ((typeof failure.code) === 'number') ? failure.code : (-1),
                stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
                stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
              };
            }
            /**
             The unit command the command line asked the unit manager for.
             */
            const fromTheCommandLine = (await readFile(unitWords, 'utf8',)).split('\n',)
              .filter(function isAWord(line,) {
                return line !== '';
              },);
            expect(fromTheCommandLine.length,).toBeGreaterThan(0,);
            // The first start left its run folder's records, which the next start refuses as an earlier attempt's: the folder is
            // cleared so both starts claim the same folder and give the same unit command.
            await rm(join(
              runs,
              'refused-1',
            ), {
              recursive: true,
              force: true,
            },);
            await rm(unitWords, { force: true, },);
            ctx.sinon.stub(console, 'log',);
            ctx.sinon.stub(console, 'error',);
            using _environment = withEnvironmentVariables({
              changes: [
                // The command runs with only the fixture's own environment, so the variables this process holds that a start
                // reads are absent here too.
                { name: 'XDG_RUNTIME_DIR', },
                { name: 'PI_RUN_WAKES', },
                ...Object.entries(environment,)
                  .map(function changeOf([name, value,],) {
                    return { name, value, };
                  },),
              ],
            },);
            /**
             What calling the function directly answered.
             */
            const parsed = parseWorktreeLauncherOptions({
              commandLine: words,
              checkoutFolder: checkout,
            },);
            const {
              session,
              ...options
            } = parsed;
            const result = await startAPiRunInAWorktree({
              options,
              ...(session === undefined ? {} : { session, }),
              launcher: {
                entry: command,
                commandLine: words,
              },
            },);
            /**
             The unit command the function asked the unit manager for.
             */
            const fromTheFunction = (await readFile(unitWords, 'utf8',)).split('\n',)
              .filter(function isAWord(line,) {
                return line !== '';
              },);
            expect(fromTheFunction,).toEqual(fromTheCommandLine,);
            expect(result.status,).toBe(ran.code,);
          },
          timeout: 120_000,
        },),
      ],
    },),
  ],
},);
