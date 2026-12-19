/**
 A batch started as its own systemd user unit: the unit's name, the command that starts it, the file its output goes to, and the
 line a reader gets.

 The program is run for real against a stand-in `systemd-run` on a `PATH` of the test's own, so no test starts a unit.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  BATCH_UNIT_CPU_PERCENT,
  BATCH_UNIT_IO_WEIGHT,
  BATCH_UNIT_MEMORY,
  BATCH_UNIT_SECONDS,
  BATCH_UNIT_TASK_COUNT,
  CHECKOUT_MARKER,
  NEURALWATT_KIMI_FLEX,
  POOL_LIMITS_VARIABLE,
  batchOutputFileOf,
  batchUnitCommandOf,
  batchUnitNameOf,
  startedLineOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 A folder a test throws away, holding a stand-in `systemd-run` and `mise`.

 @returns the folder and where its programs live

 @example
 ```ts
 await using folder = await makeFolderWithPrograms();
 ```
 */
async function makeFolderWithPrograms(): Promise<{
  readonly path: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-batch-unit-',),);
  /**
   Where the stand-in programs live.
   */
  const bins = join(path, 'bin',);
  await writeFile(join(path, 'list.json',), '[]\n',);
  // The folder is a checkout of its own, which holds none of this package: the command asks the checkout it was run in whether this
  // package's own built files are the ones its commit produces, and a folder that holds no such package owes no build and says nothing.
  await mkdir(join(path, CHECKOUT_MARKER,), { recursive: true, },);
  await mkdir(bins, { recursive: true, },);
  return {
    path,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one stand-in program.

 @param folder - the folder the programs live in

 @param name - the program's name

 @param body - what it does, as a bash body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'systemd-run', body: 'exit 0', });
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
  const file = join(folder, name,);
  await writeFile(file, `#!/usr/bin/env bash\n${body}\n`,);
  await chmod(file, 0o700,);
}

/**
 Runs the batch-unit command as a program, with the test's programs ahead of node.

 @param request - the folder whose programs it uses, its words, and the log its stand-ins write to

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, words: ['--batch-file=/runs/b.json'], });
 ```
 */
async function runTheCommand({
  folder,
  words,
  log,
  environment = {},
}: {
  readonly folder: {
    readonly path: string;
    readonly bins: string;
  };
  readonly words: readonly string[];
  readonly log: string;
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The programs the command may run, then the node that runs it.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('start-a-batch-in-its-own-unit.ts', import.meta.url,).pathname,
      ...words,
    ], {
      // The command is run in the fixture's own checkout, never in the checkout this test runs in: the state of that one decides
      // nothing about the output of a test.
      cwd: folder.path,
      env: {
        PATH: path,
        HOME: folder.path,
        FAKE_LOG: log,
        ...environment,
      },
      encoding: 'utf8',
      timeout: 60_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: batchUnitNameOf.name,
      children: [
        it({
          name: 'names the unit after the list, never with the pi- prefix the slot count reads as a run',
          fn: async () => {
            expect(batchUnitNameOf({ batchFile: '/runs/agents-batch-round-231.json', },),).toBe('launch-agents-batch-round-231',);
            expect(batchUnitNameOf({ batchFile: '/runs/agents-batch-round-231.json', },).startsWith('pi-',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: batchOutputFileOf.name,
      children: [
        it({
          name: 'writes the output beside the list, under the list name and out',
          fn: async () => {
            expect(batchOutputFileOf({ batchFile: '/runs/agents-batch-round-231.json', },),).toBe('/runs/agents-batch-round-231.out',);
          },
        },),
      ],
    },),
    describe({
      name: batchUnitCommandOf.name,
      children: [
        it({
          name: 'starts the batch command as a capped unit whose both streams go to the output file, with the PATH and home it needs',
          fn: async () => {
            /**
             What the unit runs.
             */
            const command = batchUnitCommandOf({
              batchFile: '/runs/agents-batch-round-231.json',
              deadlineSeconds: 7_200,
              outputFile: '/runs/agents-batch-round-231.out',
              pathOfSession: '/bin',
              home: '/fixture/homedir',
              node: '/bin/node',
              batchEntry: '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              checkoutFolder: '/repo',
            },);
            expect(command.command,).toBe('systemd-run',);
            expect(command.words,).toEqual([
              '--user',
              '--slice=agent-work.slice',
              '--unit=launch-agents-batch-round-231',
              '--collect',
              '--expand-environment=no',
              `--property=RuntimeMaxSec=${String(BATCH_UNIT_SECONDS,)}`,
              `--property=MemoryMax=${BATCH_UNIT_MEMORY}`,
              `--property=MemorySwapMax=${BATCH_UNIT_MEMORY}`,
              `--property=CPUQuota=${String(BATCH_UNIT_CPU_PERCENT,)}%`,
              `--property=TasksMax=${String(BATCH_UNIT_TASK_COUNT,)}`,
              `--property=IOWeight=${String(BATCH_UNIT_IO_WEIGHT,)}`,
              '--property=OOMPolicy=continue',
              '--property=StandardOutput=append:/runs/agents-batch-round-231.out',
              '--property=StandardError=append:/runs/agents-batch-round-231.out',
              '--setenv=PATH=/bin',
              '--setenv=HOME=/fixture/homedir',
              '--working-directory=/repo',
              '/bin/node',
              '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              '--batch-file=/runs/agents-batch-round-231.json',
              '--deadline-seconds=7200',
            ],);
          },
        },),
        it({
          name: 'caps the batch unit\'s swap at its own memory value and keeps it running when one launcher it started is killed',
          fn: async () => {
            /**
             What the unit runs.
             */
            const command = batchUnitCommandOf({
              batchFile: '/runs/agents-batch-round-231.json',
              deadlineSeconds: 7_200,
              outputFile: '/runs/agents-batch-round-231.out',
              pathOfSession: '/bin',
              home: '/fixture/homedir',
              node: '/bin/node',
              batchEntry: '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              checkoutFolder: '/repo',
            },);
            // The swap cap follows the memory value the unit is given, so no second number exists for a caller to keep in step.
            expect(command.words,).toContain(`--property=MemorySwapMax=${BATCH_UNIT_MEMORY}`,);
            // A killed launcher is that entry's failure and is reported as one: the rest of the batch still starts.
            expect(command.words,).toContain('--property=OOMPolicy=continue',);
          },
        },),
        it({
          name: 'starts the batch unit in the slice where this machine counts agent work, beside the word that asks for the user manager',
          fn: async () => {
            /**
             The word that puts the unit in the slice, as `AGENTS.md` rule `RXI` and
             `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md` write its name.

             It is written here rather than taken from the constant the command builds it from: a test that imported a name `main`
             does not export would fail to load at all, and this case has to fail on `main` as an assertion about the words.
             */
            const SLICE_WORD = '--slice=agent-work.slice';
            /**
             What starting one batch answers, with nothing of the request changing: the slice is the unit's own, so every batch
             carries it.
             */
            const command = batchUnitCommandOf({
              batchFile: '/runs/agents-batch-round-231.json',
              deadlineSeconds: 7_200,
              outputFile: '/runs/agents-batch-round-231.out',
              pathOfSession: '/bin',
              home: '/fixture/homedir',
              node: '/bin/node',
              batchEntry: '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              checkoutFolder: '/repo',
            },);
            // A unit that names no slice lands in `app.slice` beside the desktop's applications: on 2026-11-30 every round ran there
            // while the record said the launcher put its units in `agent-work.slice` (issue 6749). The launchers a batch starts, and
            // everything they start without a scope of its own, are counted where the batch's unit is.
            expect(command.words,).toContain(SLICE_WORD,);
            expect(command.words.indexOf(SLICE_WORD,),).toBe(command.words.indexOf('--user',) + 1,);
          },
        },),
        it({
          name: 'hands a braced name, a whole bare name and a double dollar to the batch command unchanged, with the expansion switched off in front of them',
          fn: async () => {
            /**
             The three forms `systemd-run` reads as a grammar of its own, one per path a batch is started with.

             The braced name is built from the dollar sign rather than written as a plain string, because
             `no-template-curly-in-string` reads a `${NAME}` in a string as a placeholder someone forgot to interpolate, and here the
             characters themselves are the value: `systemd-run` hands a path holding them on unchanged, which is what the test asks.
             */
            const DOLLAR = '$';
            const forms = [`${DOLLAR}{NAME}`, `${DOLLAR}NAME`, `${DOLLAR}${DOLLAR}`,];
            const command = batchUnitCommandOf({
              batchFile: `/runs/${forms[0]}/agents-batch-round-231.json`,
              deadlineSeconds: 7_200,
              outputFile: `/runs/${forms[1]}/agents-batch-round-231.out`,
              pathOfSession: '/bin',
              home: '/fixture/homedir',
              node: '/bin/node',
              batchEntry: '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              checkoutFolder: `/repo/${forms[2]}`,
            },);
            expect(command.words,).toContain('--expand-environment=no',);
            expect(command.words.indexOf('--expand-environment=no',),).toBeLessThan(
              command.words.indexOf('/bin/node',),
            );
            expect(command.words,).toContain(`--batch-file=/runs/${forms[0]}/agents-batch-round-231.json`,);
            expect(command.words,).toContain(`--property=StandardOutput=append:/runs/${forms[1]}/agents-batch-round-231.out`,);
            expect(command.words,).toContain(`--working-directory=/repo/${forms[2]}`,);
          },
        }),
        it({
          name: 'carries the pool limits a caller set into the batch\'s unit, and carries none when the caller set none',
          fn: async () => {
            /**
             What the unit runs when the caller reopened a pool for this batch, which the gate inside the unit reads again.
             */
            const reopened = batchUnitCommandOf({
              batchFile: '/runs/agents-batch-round-231.json',
              deadlineSeconds: 7_200,
              outputFile: '/runs/agents-batch-round-231.out',
              pathOfSession: '/bin',
              home: '/fixture/homedir',
              poolLimits: `${NEURALWATT_KIMI_FLEX.name}=${String(NEURALWATT_KIMI_FLEX.limit,)}`,
              node: '/bin/node',
              batchEntry: '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              checkoutFolder: '/repo',
            },);
            expect(reopened.words,).toContain(`--setenv=${POOL_LIMITS_VARIABLE}=${NEURALWATT_KIMI_FLEX.name}=${String(NEURALWATT_KIMI_FLEX.limit,)}`,);
            // A caller that set no limits gets no such word, so the unit's environment is never a setting of this command's own
            // making.
            expect(batchUnitCommandOf({
              batchFile: '/runs/agents-batch-round-231.json',
              deadlineSeconds: 7_200,
              outputFile: '/runs/agents-batch-round-231.out',
              pathOfSession: '/bin',
              home: '/fixture/homedir',
              node: '/bin/node',
              batchEntry: '/pkg/src/start-pi-runs-from-a-batch-list.ts',
              checkoutFolder: '/repo',
            },).words,).not.toContain(`--setenv=${POOL_LIMITS_VARIABLE}=`,);
          },
        },),
      ],
    },),
    describe({
      name: startedLineOf.name,
      children: [
        it({
          name: 'says which unit started and where its output is, and says what systemd-run said when it started nothing',
          fn: async () => {
            expect(startedLineOf({
              unit: 'launch-b',
              outputFile: '/runs/b.out',
              status: 0,
              problem: '',
            },),).toBe('started launch-b.service; output in /runs/b.out',);
            expect(startedLineOf({
              unit: 'launch-b',
              outputFile: '/runs/b.out',
              status: 1,
              problem: 'Unit launch-b.service already exists.',
            },),).toBe('could not start launch-b: Unit launch-b.service already exists.',);
          },
        },),
      ],
    },),
    describe({
      name: 'start-a-batch-in-its-own-unit',
      children: [
        it({
          name: 'starts the unit through systemd-run and says where its output goes',
          fn: async () => {
            await using folder = await makeFolderWithPrograms();
            /**
             What the stand-in programs were asked.
             */
            const log = join(folder.path, 'asked.log',);
            await writeProgram({
              folder: folder.bins,
              name: 'systemd-run',
              body: `printf '%s\\n' "systemd-run $*" >> "$FAKE_LOG"`,
            },);
            await writeProgram({
              folder: folder.bins,
              name: 'launcher',
              body: `printf '%s\\n' '/bin:/usr/bin'`,
            },);
            /**
             What the command printed.
             */
            const ran = await runTheCommand({
              folder,
              words: [`--batch-file=${join(folder.path, 'list.json',)}`,],
              log,
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout.trim(),).toBe(`started launch-list.service; output in ${join(folder.path, 'list.out',)}`,);
            /**
             What systemd-run was asked.
             */
            const asked = await readFile(log, 'utf8',);
            expect(asked,).toContain('--unit=launch-list',);
            expect(asked,).toContain(`--batch-file=${join(folder.path, 'list.json',)}`,);
            // The unit works in the checkout the command was run in, never in the folder the list lives in: a launcher started
            // outside the checkout cannot read where a run's worktree belongs.
            expect(asked,).toContain(`--working-directory=${folder.path}`,);
          },
        },),
        it({
          name: 'gives the batch\'s unit the pool limits a caller set, and gives it none when the caller set none',
          fn: async () => {
            /**
             The limit this caller gives the pool, which is another pool's own limit rather than a number written down here.
             */
            const given = `${NEURALWATT_KIMI_FLEX.name}=${String(NEURALWATT_KIMI_FLEX.limit,)}`;
            await using reopened = await makeFolderWithPrograms();
            /**
             What the stand-in programs were asked by the command the caller set limits for.
             */
            const reopenedLog = join(reopened.path, 'asked.log',);
            await writeProgram({
              folder: reopened.bins,
              name: 'systemd-run',
              body: `printf '%s\\n' "systemd-run $*" >> "$FAKE_LOG"`,
            },);
            await writeProgram({
              folder: reopened.bins,
              name: 'launcher',
              body: `printf '%s\\n' '/bin:/usr/bin'`,
            },);
            await runTheCommand({
              folder: reopened,
              words: [`--batch-file=${join(reopened.path, 'list.json',)}`,],
              log: reopenedLog,
              environment: { [POOL_LIMITS_VARIABLE]: given, },
            },);
            // The gate the unit starts counts the pools, and a unit inherits nothing: the word is how a pool this caller reopened
            // is open to the batch at all.
            expect(await readFile(reopenedLog, 'utf8',),).toContain(`--setenv=${POOL_LIMITS_VARIABLE}=${given}`,);
            await using bare = await makeFolderWithPrograms();
            /**
             What the stood-in programs were asked by a command line that set no limits.
             */
            const bareLog = join(bare.path, 'asked.log',);
            await writeProgram({
              folder: bare.bins,
              name: 'systemd-run',
              body: `printf '%s\\n' "systemd-run $*" >> "$FAKE_LOG"`,
            },);
            await writeProgram({
              folder: bare.bins,
              name: 'launcher',
              body: `printf '%s\\n' '/bin:/usr/bin'`,
            },);
            await runTheCommand({
              folder: bare,
              words: [`--batch-file=${join(bare.path, 'list.json',)}`,],
              log: bareLog,
            },);
            expect(await readFile(bareLog, 'utf8',),).not.toContain(`--setenv=${POOL_LIMITS_VARIABLE}=`,);
          },
        },),
        it({
          name: 'refuses a line that names no list',
          fn: async () => {
            await using folder = await makeFolderWithPrograms();
            /**
             What the command answered with no list named.
             */
            const refused = await runTheCommand({
              folder,
              words: [],
              log: join(folder.path, 'asked.log',),
            },);
            expect(refused.status,).not.toBe(0,);
            expect(refused.stderr,).toContain('--batch-file is required',);
          },
        },),
      ],
    },),
  ],
},);
