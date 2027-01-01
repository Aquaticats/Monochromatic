/**
 Tests of the guided runner: the stage engine against stand-in stages (a failing stage, a failing check, an answer
 that is missing, a timeout, the window clock), the internal computations, the consistency of the stage data (every
 root stage marked and every unmarked stage free of `sudo`), and a dry run of every command through the built bin. No
 test runs `sudo` or touches a real disk.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  childFailureOf,
  createGuidedConfig,
  STOP_PATH_MARKER,
  FIXTURE_COPY_SETS_KEPT,
  FIXTURE_GUARD_MIN_GIB,
  FIXTURE_MAIN_DATA_MIB,
  FIXTURE_SUBVOLUME_COUNT,
  cutoverStages,
  execFileAsync,
  footprintOf,
  type GuidedConfig,
  GuidedStopError,
  holderPatterns,
  parseGuidedFlags,
  preflight,
  prepareStages,
  prepareUnitEdit,
  rollbackStages,
  runGuided,
  runPhase,
  selectVerify,
  type Stage,
  thawStages,
  windowMaximum,
} from '../dist/final/node/index.mjs';

const BIN = new URL('../dist/final/node/run-repository-move.mjs', import.meta.url,).pathname;
/** Milliseconds the window test waits so a one-second window is over (a little more than one second). */
const WINDOW_PAUSE_MILLISECONDS = 2_100;
/** Mode of the stand-in `sudo` script: readable and executable by everyone, writable by its owner. */
const EXECUTABLE_MODE = 0o755;
const TOOLS_FOLDER = dirname(new URL(import.meta.url,).pathname,);
/** Free bytes stated for a filesystem with room for every minimum of the plan. */
const ROOMY_BYTES = Number.MAX_SAFE_INTEGER;

type HomeFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

async function makeHome(): Promise<HomeFolder> {
  const path = await mkdtemp(join(scratchRoot(), 'guided-home-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

async function withConfig(
  fn: (args: { config: GuidedConfig; home: string; },) => Promise<void>,
  extraEnv: Record<string, string> = {},
): Promise<void> {
  await using home = await makeHome();
  const config = await createGuidedConfig({ env: { HOME: home.path, ...extraEnv, }, nodePath: process.execPath, },);
  await fn({ config, home: home.path, },);
}

type StageInput = Omit<Stage, 'title' | 'says' | 'root' | 'unprivileged'>;

function stage(input: StageInput,): Stage {
  return { title: input.id, says: 'says', root: 'no', unprivileged: 'not needed: test', ...input, };
}

type FlagOverrides = {
  readonly dryRun?: boolean;
  readonly redo?: string[];
  readonly asserted?: string[];
};

/** The words of a shell command, split at spaces, newlines and the characters that end a word. */
function commandWords(command: string,): readonly string[] {
  return ['\n', ';', '|', '&', '(', ')', '\t',].reduce((text, separator,) => text.replaceAll(separator, ' ',), command,)
    .split(' ',).filter((word,) => word !== '');
}

type ResolvedStage = { readonly stage: Stage; readonly command: string; };

/** Pairs every stage with the command text it runs once its internal step has written what the command reads. */
async function withCommands({ stages, config, }: { stages: readonly Stage[]; config: GuidedConfig; },): Promise<readonly ResolvedStage[]> {
  return await Promise.all(stages.map(async (candidate,) => ({ stage: candidate, command: await resolvedCommand({ stage: candidate, config, },), }),),);
}

async function exists(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error)) return false;
    throw error;
  }
}

/** Where the stand-ins for the privileged and mount-reading commands of a fixture run keep their records. */
type StandIns = {
  readonly folder: string;
  readonly log: string;
  readonly mounts: string;
};

/**
 Writes stand-ins for `sudo`, `findmnt` and `mountpoint` that change nothing real: `sudo` records its arguments, runs
 only `mkdir` for real, pretends `mkfs.btrfs`, `mount` and `umount`, and refuses the rest; `findmnt` and `mountpoint`
 answer from the list of folders the pretend `mount` was given, after resolving links the way the real tools do.
 */
async function writeStandIns(home: string,): Promise<StandIns> {
  const folder = join(home, 'stand-in-bin',);
  const log = join(home, 'stand-in-sudo.log',);
  const mounts = join(home, 'stand-in-mounts.txt',);
  await mkdir(folder, { recursive: true, },);
  const scripts: Record<string, string> = {
    sudo: [
      '#!/bin/sh',
      String.raw`printf '%s\n' "$*" >> "$STAND_IN_SUDO_LOG"`,
      'case "$1" in',
      '  --non-interactive|mkfs.btrfs|umount) exit 0 ;;',
      String.raw`  mount) for last; do :; done; printf '%s\n' "$(realpath "$last")" >> "$STAND_IN_MOUNTS"; exit 0 ;;`,
      '  mkdir) exec "$@" ;;',
      'esac',
      'echo "stand-in sudo refuses: $*" >&2',
      'exit 1',
      '',
    ].join('\n',),
    findmnt: [
      '#!/bin/sh',
      'for last; do :; done',
      'resolved=$(realpath "$last" 2>/dev/null) || exit 1',
      'grep --fixed-strings --line-regexp --quiet "$resolved" "$STAND_IN_MOUNTS" 2>/dev/null || exit 1',
      String.raw`printf '/dev/loop0 %s\n' "$resolved"`,
      '',
    ].join('\n',),
    mountpoint: [
      '#!/bin/sh',
      'for last; do :; done',
      'resolved=$(realpath "$last" 2>/dev/null) || exit 1',
      'grep --fixed-strings --line-regexp --quiet "$resolved" "$STAND_IN_MOUNTS" 2>/dev/null',
      '',
    ].join('\n',),
  };
  await Promise.all(Object.entries(scripts,).map(async ([name, text,],) => {
    await writeFile(join(folder, name,), text,);
    await chmod(join(folder, name,), EXECUTABLE_MODE,);
  },),);
  return { folder, log, mounts, };
}

/**
 A stand-in `systemctl` whose behavior `STAND_IN_SYSTEMCTL` picks: `fail` answers every call with a bus error, `running`
 lists one renamed commit socket as still loaded, `idle` lists none; `show` reads every unit as inactive, `is-active`
 says no, and `stop` and `start` record their arguments in `STAND_IN_SYSTEMCTL_LOG`.
 */
const SYSTEMCTL_STAND_IN = [
  '#!/bin/sh',
  'if [ "$STAND_IN_SYSTEMCTL" = fail ]; then echo "Failed to connect to bus" >&2; exit 1; fi',
  'case "$*" in',
  '  *list-units*) if [ "$STAND_IN_SYSTEMCTL" = running ]; then echo "monochromatic-git-policy-cli@0123.socket loaded active listening stand-in"; fi; exit 0 ;;',
  '  *show*) echo inactive; exit 0 ;;',
  '  *is-active*) exit 3 ;;',
  String.raw`  *stop*|*start*) printf '%s\n' "$*" >> "$STAND_IN_SYSTEMCTL_LOG"; exit 0 ;;`,
  'esac',
  'exit 0',
  '',
].join('\n',);

/** Runs stage shell text the way the runner does, with the stand-in `systemctl` first on the path; resolves to the exit status and output. */
async function runWithSystemctlStandIn(
  { text, mode, home, }: { text: string; mode: string; home: string; },
): Promise<{ status: number; output: string; }> {
  const folder = join(home, 'systemctl-stand-in',);
  await mkdir(folder, { recursive: true, },);
  await writeFile(join(folder, 'systemctl',), SYSTEMCTL_STAND_IN,);
  await chmod(join(folder, 'systemctl',), EXECUTABLE_MODE,);
  try {
    const result = await execFileAsync('bash', ['--noprofile', '--norc', '-e', '-o', 'pipefail', '-c', text,], {
      encoding: 'utf8',
      env: {
        ...process.env,
        PATH: `${folder}:${process.env.PATH ?? ''}`,
        STAND_IN_SYSTEMCTL: mode,
        STAND_IN_SYSTEMCTL_LOG: join(home, 'systemctl-stand-in.log',),
      },
    },);
    return { status: 0, output: result.stdout, };
  }
  catch (error) {
    const failed = error as { code?: number; stdout?: string; };
    return { status: failed.code ?? Number.NaN, output: failed.stdout ?? '', };
  }
}

/**
 Runs stage shell text the way the runner does, with stand-in commands (name to script) first on the path; resolves
 to the exit status and both outputs.
 */
async function runWithStandInCommands(
  { text, home, scripts, }: { text: string; home: string; scripts: Readonly<Record<string, string>>; },
): Promise<{ status: number; output: string; errors: string; }> {
  const folder = join(home, 'command-stand-ins',);
  await mkdir(folder, { recursive: true, },);
  await Promise.all(Object.entries(scripts,).map(async ([name, script,],) => {
    await writeFile(join(folder, name,), script,);
    await chmod(join(folder, name,), EXECUTABLE_MODE,);
  },),);
  try {
    const result = await execFileAsync('bash', ['--noprofile', '--norc', '-e', '-o', 'pipefail', '-c', text,], {
      encoding: 'utf8',
      env: { ...process.env, PATH: `${folder}:${process.env.PATH ?? ''}`, },
    },);
    return { status: 0, output: result.stdout, errors: result.stderr, };
  }
  catch (error) {
    const failed = error as { code?: number; stdout?: string; stderr?: string; };
    return { status: failed.code ?? Number.NaN, output: failed.stdout ?? '', errors: failed.stderr ?? '', };
  }
}

/** Marks stages of the prepare phase done, as a completed earlier run would have. */
async function markPrepareDone({ config, ids, }: { config: GuidedConfig; ids: readonly string[]; },): Promise<void> {
  await mkdir(join(config.wiz, 'done', 'prepare',), { recursive: true, },);
  await Promise.all(ids.map((id,) => writeFile(join(config.wiz, 'done', 'prepare', id,), '2026-01-01T00:00:00.000Z\n',)),);
}

/** Runs the real prepare command through the built bin with the stand-ins first on the path. */
async function runPrepareWithStandIns(
  { home, standIns, flags = [], extraEnv = {}, }: {
    home: string;
    standIns: StandIns;
    flags?: readonly string[];
    extraEnv?: Record<string, string>;
  },
): Promise<string> {
  try {
    const result = await execFileAsync(process.execPath, [BIN, 'prepare', ...flags,], {
      encoding: 'utf8',
      env: {
        ...process.env,
        HOME: home,
        MOVE_TOOLS_DIR: TOOLS_FOLDER,
        PATH: `${standIns.folder}:${process.env.PATH ?? ''}`,
        STAND_IN_SUDO_LOG: standIns.log,
        STAND_IN_MOUNTS: standIns.mounts,
        ...extraEnv,
      },
      cwd: '/',
    },);
    return result.stdout;
  }
  catch (error) {
    return (error as { stdout: string; }).stdout;
  }
}

async function runStages(
  { config, stages, flags = {}, }: {
    config: GuidedConfig;
    stages: readonly Stage[];
    flags?: FlagOverrides;
  },
): Promise<{ error: unknown; output: string; }> {
  const lines: string[] = [];
  try {
    await runPhase({
      config,
      flags: { command: 'prepare', dryRun: false, redo: [], asserted: [], ...flags, },
      phase: 'prepare',
      stages,
      out: (text,) => {
        lines.push(text,);
      },
    },);
    return { error: undefined, output: lines.join('',), };
  }
  catch (error) {
    return { error, output: lines.join('',), };
  }
}

/** The stop block of the 860 mount unit as it is today (`systemctl cat mount-860.service`, 2026-11-07). */
const OLD_STOP_BLOCK = `ExecStop=/bin/bash -c '\\
  umount /var/mnt/encrypted 2>/dev/null; \\
  cryptsetup luksClose crypt_sda 2>/dev/null'
`;

/** The script inside the new unit's `ExecStop=/bin/bash -c '...'` line, its continuation lines joined the way systemd joins them. */
function stopScriptOf(unit: string,): string {
  const start = unit.indexOf("ExecStop=/bin/bash -c '",) + "ExecStop=/bin/bash -c '".length;
  const end = unit.indexOf("'\n", start,);
  return unit.slice(start, end,).replaceAll('\\\n', ' ',);
}

/** The whole number at the start of a text, or NaN when it starts with no digit. */
function leadingNumber(text: string,): number {
  const firstOther = Array.from(text,).findIndex((character,) => (character < '0') || (character > '9'),);
  const digits = firstOther === (-1) ? text : text.slice(0, firstOther,);
  return digits === '' ? Number.NaN : Math.trunc(Number(digits,),);
}

/** The whole number that follows each occurrence of a marker in a text, in order; an occurrence with no digits after it is skipped. */
function numbersAfter({ text, marker, }: { text: string; marker: string; },): number[] {
  const found: number[] = [];
  for (const part of text.split(marker,).slice(1,)) {
    const value = leadingNumber(part,);
    if (!Number.isNaN(value,)) {
      found.push(value,);
    }
  }
  return found;
}

async function resolvedCommand({ stage: s, config, }: { stage: Stage; config: GuidedConfig; },): Promise<string> {
  return (typeof s.command) === 'string' ? s.command : await s.command({ config, },);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: runPhase.name,
      children: [
        it({
          name: 'runs stages in order, records each, and skips a recorded stage on a rerun',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const stages = [
                stage({ id: 'one', command: `echo one >> ${home}/trace`, },),
                stage({ id: 'two', command: `echo two >> ${home}/trace`, },),
              ];
              expect((await runStages({ config, stages, },)).error,).toBeUndefined();
              expect((await runStages({ config, stages, },)).output,).toContain('already done',);
              expect(await readFile(join(home, 'trace',), 'utf8',),).toBe('one\ntwo\n',);
              expect((await runStages({ config, stages, flags: { redo: ['one',], }, },)).error,).toBeUndefined();
              expect(await readFile(join(home, 'trace',), 'utf8',),).toBe('one\ntwo\none\n',);
            },);
          },
        },),
        it({
          name: 'stops at a failing stage with its status, keeps earlier records and runs nothing after it',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const stages = [
                stage({ id: 'ok', command: 'true', },),
                stage({ id: 'bad', command: 'exit 7', rollback: 'undo bad', },),
                stage({ id: 'never', command: `touch ${home}/never`, },),
              ];
              const { error, } = await runStages({ config, stages, },);
              expect(error,).toBeInstanceOf(GuidedStopError,);
              expect((error as GuidedStopError).status,).toBe(1,);
              expect((error as GuidedStopError).rollback,).toBe('undo bad',);
              expect(
                await exists(join(config.wiz, 'done', 'prepare', 'ok',),),
              ).toBe(true,);
              expect(
                await exists(join(config.wiz, 'done', 'prepare', 'bad',),),
              ).toBe(false,);
              expect(
                await exists(join(home, 'never',),),
              ).toBe(false,);
            },);
          },
        },),
        it({
          name: 'stops when a check fails after a command that succeeded, and accepts a listed non-zero status',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const failedCheck = await runStages({ config, stages: [stage({ id: 'c', command: 'true', check: 'false', checkText: 'the thing', },),], },);
              expect((failedCheck.error as GuidedStopError).message,).toContain('its check failed: the thing',);
              const accepted = await runStages({ config, stages: [stage({ id: 'k', command: 'exit 1', okCodes: [1,], },),], },);
              expect(accepted.error,).toBeUndefined();
              expect(await readFile(join(config.wiz, 'done', 'prepare', 'k',), 'utf8',),).toContain('exit status 1',);
              const stoppedFor = await runStages({ config, stages: [stage({ id: 'two', command: 'exit 2', okCodes: [0, 1,], },),], },);
              expect((stoppedFor.error as GuidedStopError).message,).toContain('exited 2',);
              const finished = await runStages({ config, stages: [stage({ id: 'ok', command: 'true', okCodes: [0, 1,], },),], },);
              expect(finished.error,).toBeUndefined();
              expect(await readFile(join(config.wiz, 'done', 'prepare', 'ok',), 'utf8',),).toContain('exit status 0',);
              const refusedZero = await runStages({ config, stages: [stage({ id: 'z', command: 'true', okCodes: [1,], },),], },);
              expect((refusedZero.error as GuidedStopError).status,).toBe(1,);
            },);
          },
        },),
        it({
          name: 'stops with status 2 and runs nothing when a stage needs an assertion that was not passed, and runs with it',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const stages = [stage({ id: 'ask', command: `touch ${home}/ran`, assertion: 'no agent works.', },),];
              const refused = await runStages({ config, stages, },);
              expect((refused.error as GuidedStopError).status,).toBe(2,);
              expect((refused.error as GuidedStopError).message,).toContain('--assert=ask',);
              expect(
                await exists(join(home, 'ran',),),
              ).toBe(false,);
              expect((await runStages({ config, stages, flags: { asserted: ['ask',], }, },)).error,).toBeUndefined();
              expect(
                await exists(join(home, 'ran',),),
              ).toBe(true,);
            },);
          },
        },),
        it({
          name: 'reports a stage past its timeout as a failure',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const { error, } = await runStages({ config, stages: [stage({ id: 'slow', command: 'sleep 20', timeoutSeconds: 1, },),], },);
              expect((error as GuidedStopError).status,).toBe(1,);
              expect((error as GuidedStopError).message,).toContain('exited 124',);
            },);
          },
        },),
        it({
          name: 'a dry run shows every stage and runs, records and creates nothing',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const { error, output, } = await runStages({
                config,
                stages: [stage({ id: 'touch', command: `touch ${home}/touched`, assertion: 'x', },),],
                flags: { dryRun: true, },
              },);
              expect(error,).toBeUndefined();
              expect(output,).toContain('dry run: this stage is shown',);
              expect(
                await exists(join(home, 'touched',),),
              ).toBe(false,);
              expect(await exists(config.wiz,),).toBe(false,);
            },);
          },
        },),
        it({
          name: 'shows the internal step output to the check, repeats a stage marked noMark, and adds a timer',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = [
                stage({
                  id: 'internal',
                  command: 'true',
                  internal: async () => 'internal said hello',
                  check: 'grep --fixed-strings "internal said hello" "$OUTPUT_FILE"',
                  timer: { file: 'seconds', mode: 'add', },
                },),
                stage({ id: 'always', command: 'true', noMark: true, },),
              ];
              expect((await runStages({ config, stages, },)).error,).toBeUndefined();
              expect((await runStages({ config, stages, },)).output,).toContain('stage 2/2 always',);
              expect(
                Number((await readFile(join(config.wiz, 'seconds',), 'utf8',)).trim(),),
              ).toBeGreaterThanOrEqual(0,);
              expect(
                await exists(join(config.wiz, 'done', 'prepare', 'always',),),
              ).toBe(false,);
            },);
          },
        },),
        it({
          name: 'keeps the window clock: the first window stage starts it, and a stage after the maximum is refused with status 3',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'window-max-seconds',), '1\n',);
              const stages = [
                stage({ id: 'start', command: 'true', windowStart: true, window: true, },),
                stage({ id: 'later', command: `touch ${home}/later`, window: true, },),
              ];
              const first = await runStages({ config, stages: [stages[0] as Stage,], },);
              expect(first.error,).toBeUndefined();
              await wait(WINDOW_PAUSE_MILLISECONDS,);
              const { error, } = await runStages({ config, stages, },);
              expect((error as GuidedStopError).status,).toBe(3,);
              expect(
                await exists(join(home, 'later',),),
              ).toBe(false,);
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'internal computations',
      children: [
        it({
          name: 'footprintOf adds exclusive and set shared of the last row',
          fn: async () => {
            expect(footprintOf('Total Exclusive Set shared Filename\n300 100 50 /x\n',),).toBe(150,);
          },
        },),
        it({
          name: 'preflight passes with the sizes small and refuses when the 860 would be left under the minimum',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'main-du.txt',), 'Total Exclusive Set shared Filename\n1000 1000 1000 /x\n',);
              await writeFile(join(config.wiz, 'external-du.txt',), '2000\t/y\n',);
              // The free space is stated, not read: the drive the runner names is this repository owner's, and how
              // full a computer's disks are says nothing about the rule.
              const passed = await preflight({
                config,
                freeBytesOf: async function roomy() {
                  return ROOMY_BYTES;
                },
              },);
              expect(passed,).toContain('pre-flight passed',);
              expect(passed,).toContain('clone-limit allowance: 13038362624 bytes',);
              expect(passed,).toContain('estimate: 12 GiB',);
              const tight = await createGuidedConfig({
                env: { HOME: home, MOVE_DRIVE: home, MOVE_MIN_FREE_GIB: '99999999', },
                nodePath: process.execPath,
              },);
              // Read from the folder itself: no filesystem holds the minimum asked for.
              let caught: unknown;
              try {
                await preflight({ config: tight, },);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain('REFUSED: the 860',);
            },);
          },
        },),
        it({
          name: 'preflight refuses when the NVMe is under its minimum, however much the 860 has free',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'main-du.txt',), 'Total Exclusive Set shared Filename\n1000 1000 1000 /x\n',);
              await writeFile(join(config.wiz, 'external-du.txt',), '2000\t/y\n',);
              let caught: unknown;
              try {
                await preflight({
                  config,
                  freeBytesOf: async function fullHome(path: string,) {
                    return path === config.homeDir ? 0 : ROOMY_BYTES;
                  },
                },);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain('REFUSED: the NVMe',);
            },);
          },
        },),
        it({
          name: 'windowMaximum derives the maximum, allows a shorter override and refuses a longer one',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'first-pass-seconds',), '100\n',);
              await writeFile(join(config.wiz, 'scan-seconds',), '10\n',);
              await writeFile(join(config.wiz, 'du-seconds',), '5\n',);
              expect(await windowMaximum(config,),).toContain('stated maximum of the window: 230 s',);
              const shorter = await createGuidedConfig({ env: { HOME: home, MOVE_WINDOW_MAX_SECONDS: '60', }, nodePath: process.execPath, },);
              expect(await windowMaximum(shorter,),).toContain('stated maximum of the window: 60 s',);
              expect((await readFile(join(config.wiz, 'window-max-seconds',), 'utf8',)).trim(),).toBe('60',);
              const longer = await createGuidedConfig({ env: { HOME: home, MOVE_WINDOW_MAX_SECONDS: '999', }, nodePath: process.execPath, },);
              let caught: unknown;
              try {
                await windowMaximum(longer,);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain('never lengthened',);
            },);
          },
        },),
        it({
          name: 'selectVerify picks the checkout, dirty worktrees, and the extremes by size',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              await mkdir(config.wiz, { recursive: true, },);
              await mkdir(config.moveState, { recursive: true, },);
              const paths = Array.from({ length: 20, }, (_, index,) => `/r/wt${String(index,).padStart(2, '0',)}`);
              await Promise.all(['/r', ...paths,].map(async (path, index,) => {
                await writeFile(join(config.moveState, `f${String(index,).padStart(3, '0',)}.snapshot.json`,), JSON.stringify({ path, },),);
              },),);
              await writeFile(join(config.wiz, 'baseline-frozen.tsv',), [
                'path\tstate\tchanged\tuntracked\tunfinished\tindexLock\thead\tindexSha256',
                '/r/wt07\tok\t2\t0\t\tfalse\th\ts',
                '/r/wt08\tok\t0\t0\t\tfalse\th\ts',
              ].join('\n',),);
              await writeFile(join(config.wiz, 'subvolume-sizes.txt',), paths.map((path, index,) => `${String(index + 1,)}\t${path}`).join('\n',),);
              expect(await selectVerify(config,),).toBe('content checks cover 14 of 21 subvolumes',);
              const set = await readFile(join(config.wiz, 'verify-set.tsv',), 'utf8',);
              expect(set,).toContain('/r/wt07',);
              expect(set,).not.toContain('/r/wt08',);
              expect(set.split('\n',)[0],).toBe('f000\t/r',);
            },);
          },
        },),
        it({
          name: 'prepareUnitEdit appends the option to the one mount line, keeps the unit, and refuses anything unexpected',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const unit = join(home, 'mount-860.service',);
              const configured = await createGuidedConfig({ env: { HOME: home, MOVE_MOUNT_UNIT: unit, }, nodePath: process.execPath, },);
              await writeFile(unit, `ExecStart=/bin/bash -c 'mount -o compress=zstd:3,noatime /dev/x /y'\n${OLD_STOP_BLOCK}`,);
              expect(await prepareUnitEdit(configured,),).toContain('compress=zstd:3,noatime,user_subvol_rm_allowed',);
              expect(await readFile(join(configured.wiz, 'mount-860.service.new',), 'utf8',),).toContain('noatime,user_subvol_rm_allowed /dev/x',);
              expect(await readFile(join(configured.wiz, 'mount-860.service.before',), 'utf8',),).not.toContain('user_subvol_rm_allowed',);
              await writeFile(unit, `mount -o compress=zstd:3,noatime a\nmount -o compress=zstd:3,noatime b\n${OLD_STOP_BLOCK}`,);
              let caught: unknown;
              try {
                await prepareUnitEdit(configured,);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain('exactly one',);
              await writeFile(unit, `mount -o compress=zstd:3,noatime,user_subvol_rm_allowed a\nExecStop=/bin/bash -c 'echo ${STOP_PATH_MARKER}'\n`,);
              expect(await prepareUnitEdit(configured,),).toContain('already holds',);
              expect(config.unitPath,).toBe('/etc/systemd/system/mount-860.service',);
            },);
          },
        },),
        it({
          name: 'the edited unit stops the drive only when nothing holds it: it lists the holders, never closes the drive after a failed unmount, and never forces one',
          fn: async () => {
            await withConfig(async ({ home, },) => {
              const unit = join(home, 'mount-860.service',);
              const configured = await createGuidedConfig({ env: { HOME: home, MOVE_MOUNT_UNIT: unit, }, nodePath: process.execPath, },);
              await writeFile(unit, `ExecStart=/bin/bash -c 'mount -o compress=zstd:3,noatime /dev/x /y'\n${OLD_STOP_BLOCK}`,);
              await prepareUnitEdit(configured,);
              const edited = await readFile(join(configured.wiz, 'mount-860.service.new',), 'utf8',);
              expect(edited,).toContain(STOP_PATH_MARKER,);
              expect(edited,).not.toContain('2>/dev/null',);
              // The script runs on stand-ins and on a scratch mount point and mapper name, never on the real drive: `bash -c` started
              // over a socket (the way Node starts it) reads ~/.bashrc and gets the real PATH back, so it runs with --norc too.
              const mountPoint = join(home, 'mount-point',);
              const mapper = 'crypt_stand_in';
              const script = stopScriptOf(edited,).replaceAll('/var/mnt/encrypted', mountPoint,)
                .replaceAll('crypt_sda', mapper,);
              for (const afterUmount of script.split('umount ',).slice(1,)) {
                expect(afterUmount.startsWith('-',),).toBe(false,);
              }
              expect(script,).not.toContain('--lazy',);
              expect(script,).not.toContain('--force',);
              const fakes = join(home, 'fakes',);
              await mkdir(fakes, { recursive: true, },);
              const log = join(home, 'calls.log',);
              const fake = async ({ name, body, }: { name: string; body: string; },) => {
                await writeFile(join(fakes, name,), `#!/bin/sh\necho "${name} $*" >> ${log}\n${body}\n`,);
                await chmod(join(fakes, name,), EXECUTABLE_MODE,);
              };
              await fake({ name: 'mountpoint', body: 'test "$MOUNTED" = yes', },);
              await fake({ name: 'umount', body: 'test "$HELD" != yes', },);
              await fake({ name: 'cryptsetup', body: 'true', },);
              await fake({ name: 'fuser', body: 'echo "USER PID ACCESS COMMAND: shell 1234 c"', },);
              const stop = async (state: { MOUNTED: string; HELD: string; },) => {
                await writeFile(log, '',);
                try {
                  const done = await execFileAsync('bash', ['--noprofile', '--norc', '-c', script,], { env: { PATH: `${fakes}:/usr/bin:/bin`, ...state, }, encoding: 'utf8', },);
                  return { code: 0, out: `${done.stdout}${done.stderr}`, calls: await readFile(log, 'utf8',), };
                }
                catch (error) {
                  const failure = childFailureOf(error,);
                  return { code: failure.code, out: `${failure.stdout}${failure.stderr}`, calls: await readFile(log, 'utf8',), };
                }
              };
              const held = await stop({ MOUNTED: 'yes', HELD: 'yes', },);
              expect(held.code,).toBe(1,);
              expect(held.out,).toContain('held open',);
              expect(held.out,).not.toContain('pcloudcc',);
              expect(held.out,).toContain('shell 1234',);
              expect(held.calls,).toContain(`umount ${mountPoint}`,);
              expect(held.calls,).not.toContain('cryptsetup',);
              const free = await stop({ MOUNTED: 'yes', HELD: 'no', },);
              expect(free.code,).toBe(0,);
              expect(free.calls,).toContain(`cryptsetup luksClose ${mapper}`,);
              const unmounted = await stop({ MOUNTED: 'no', HELD: 'no', },);
              expect(unmounted.code,).toBe(0,);
              expect(unmounted.calls,).not.toContain('umount',);
              expect(unmounted.calls,).toContain(`cryptsetup luksClose ${mapper}`,);
            },);
          },
        },),
        it({
          name: 'holderPatterns covers the repository, the external worktrees, and worktrees elsewhere with their 860 spelling',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'porcelain-start.txt',), [
                `worktree ${config.repo}`,
                `worktree ${config.repo}/.claude/worktrees/x`,
                'worktree /somewhere/else',
                `worktree ${home}/temp/agent/w`,
              ].join('\n',),);
              const patterns = await holderPatterns(config,);
              expect(patterns,).toContain(`${config.repo}*`,);
              expect(patterns,).toContain('/somewhere/else*',);
              expect(patterns,).toContain(`${config.drive}/temp/agent/w*`,);
              expect(patterns.filter((pattern,) => pattern.includes('.claude/worktrees/x',),),).toHaveLength(0,);
            },);
          },
        },),
        it({
          name: 'parseGuidedFlags reads the command and flags and refuses an unknown command',
          fn: async () => {
            expect(parseGuidedFlags(['cutover', '--dry-run', '--redo=a', '--assert=b', '--assert=c',],),).toEqual({
              command: 'cutover',
              dryRun: true,
              redo: ['a',],
              asserted: ['b', 'c',],
            },);
            expect(() => parseGuidedFlags(['sideways',],),).toThrow(GuidedStopError,);
          },
        },),
        it({
          name: 'parseGuidedFlags refuses every flag it does not know, an empty value, and extra words, naming them and the valid flags',
          fn: async () => {
            for (const bad of [['--log-file=/x',], ['--redo=',], ['--assert=',], ['--dryrun',], ['extra',], ['--redo',],]) {
              let caught: unknown;
              try {
                parseGuidedFlags(['prepare', ...bad,],);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(GuidedStopError,);
              expect((caught as GuidedStopError).message,).toContain(bad[0] ?? '',);
              expect((caught as GuidedStopError).message,).toContain('--dry-run',);
            }
          },
        },),
        it({
          name: 'runGuided refuses a --redo or --assert that names no stage of the command, listing the stage ids',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const outcomes = await Promise.all([{ redo: ['no-such-stage',], asserted: [], }, { redo: [], asserted: ['no-such-stage',], },].map(async (flags,) => {
                const lines: string[] = [];
                const status = await runGuided({
                  config,
                  flags: { command: 'prepare', dryRun: true, ...flags, },
                  out: (text,) => {
                    lines.push(text,);
                  },
                },);
                return { status, text: lines.join('',), };
              },),);
              for (const { status, text, } of outcomes) {
                expect(status,).toBe(64,);
                expect(text,).toContain('no-such-stage',);
                expect(text,).toContain('f1-images',);
              }
            },);
          },
        },),
        it({
          name: 'createGuidedConfig refuses a path with a character the shown commands would not quote',
          fn: async () => {
            await withConfig(async ({ home, },) => {
              let caught: unknown;
              try {
                await createGuidedConfig({ env: { HOME: home, MOVE_SNAPSHOTS: '/a b', }, nodePath: process.execPath, },);
              }
              catch (error) {
                caught = error;
              }
              expect((caught as Error).message,).toContain('snapshots=/a b',);
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'stage data',
      children: [
        it({
          name: 'every stage names its root use and unprivileged route, ids are unique, and root stages and only root stages use sudo',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const sets: Record<string, readonly Stage[]> = {
                prepare: await prepareStages({ c: config, fixtureFolder: `${config.fixtureParent}/send-fixture.X`, },),
                cutover: await cutoverStages({ c: config, stamp: '20260101T000000Z', },),
                thaw: thawStages(config,),
                rollback: rollbackStages({ c: config, stamp: '20260101T000000Z', },),
              };
              const resolved = await Promise.all(Object.entries(sets,).map(async ([phase, stages,],) => ({
                phase,
                stages,
                withCommands: await withCommands({ stages, config, },),
              }),),);
              for (const { phase, stages, withCommands: pairs, } of resolved) {
                expect(new Set(stages.map((s,) => s.id),).size,).toBe(stages.length,);
                for (const { stage: s, command, } of pairs) {
                  expect(s.unprivileged.length,).toBeGreaterThan(10,);
                  // The one stage that only prints the removals for a person to run names sudo in text it echoes.
                  const usesSudo = s.id === 'f8-cleanup-printed' ? false : commandWords(command,).includes('sudo',);
                  expect([phase, s.id, usesSudo,],).toEqual([phase, s.id, s.root === 'yes',],);
                  expect(commandWords(command,).includes('node',),).toBe(false,);
                  for (const line of command.split('\n',).filter((row,) => row.includes('sudo',) && (row.includes(config.copyTool,) || row.includes(config.scanTool,)))) {
                    expect(line,).toContain(`sudo ${config.nodePath} `,);
                  }
                }
              }
            },);
          },
        },),
        it({
          name: 'every fixture snapshot folder is inside the source filesystem, made by a rerun-safe stage after the source tree',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const ids = stages.map((s,) => s.id,);
              const made = stages.find((s,) => s.id === 'f2b-snapshot-folder',) as Stage;
              expect(ids.indexOf('f2-populate',),).toBeLessThan(ids.indexOf('f2b-snapshot-folder',),);
              expect(ids.indexOf('f2b-snapshot-folder',),).toBeLessThan(ids.indexOf('f3a-print',),);
              expect(made.root,).toBe('yes',);
              expect(made.command,).toContain('sudo mkdir --parents /x/source/snap',);
              for (const { stage: s, command, } of await withCommands({ stages, config, },)) {
                const texts = [command, s.check ?? '', s.rollback ?? '',].join('\n',);
                expect([s.id, texts.includes('/x/snap',),],).toEqual([s.id, false,],);
              }
            },);
          },
        },),
        it({
          name: 'the fixture images are sized from what the fixture stages write, and every stage that guards free space uses the one guard minimum',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const images = await resolvedCommand({ stage: stages.find((s,) => s.id === 'f1-images',) as Stage, config, },);
              const sizes = numbersAfter({ text: images, marker: 'truncate --size=', },);
              const bytesWrittenMiB = FIXTURE_MAIN_DATA_MIB * FIXTURE_SUBVOLUME_COUNT * FIXTURE_COPY_SETS_KEPT;
              const mibPerGib = 1_024;
              expect(sizes.length,).toBeGreaterThan(0,);
              for (const size of sizes) {
                expect(size * mibPerGib,).toBeGreaterThanOrEqual(bytesWrittenMiB + (FIXTURE_GUARD_MIN_GIB * mibPerGib),);
              }
              const populate = await resolvedCommand({ stage: stages.find((s,) => s.id === 'f2-populate',) as Stage, config, },);
              expect(populate,).toContain(`head --bytes=${String(FIXTURE_MAIN_DATA_MIB,)}M`,);
              const guards: number[] = [];
              for (const s of stages) {
                // oxlint-disable-next-line eslint/no-await-in-loop -- the stages are resolved in order and each resolution is cheap
                guards.push(...numbersAfter({ text: await resolvedCommand({ stage: s, config, },), marker: '--min-free-gib=', },),);
              }
              expect(guards.length,).toBeGreaterThan(0,);
              for (const guard of guards.filter((value,) => value !== config.minFreeGiB,)) {
                expect(guard,).toBe(FIXTURE_GUARD_MIN_GIB,);
              }
            },);
          },
        },),
        it({
          name: 'the footprint of the checkout is measured by the tool that measures again when a worktree vanishes, and the preflight still reads its output',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const footprint = stages.find((s,) => s.id === 'p3a-footprint',) as Stage;
              const command = await resolvedCommand({ stage: footprint, config, },);
              expect(command,).toContain(`${config.nodePath} ${config.measureTool} ${config.repo}`,);
              expect(command,).not.toContain('btrfs filesystem du',);
              expect(footprint.check,).toContain('measured: attempt',);
              expect(footprintOf('measured: attempt 2 of 3; removed during the measurement: x\n     Total   Exclusive  Set shared  Filename\n300 100 50 /tree\n',),).toBe(150,);
            },);
          },
        },),
        it({
          name: 'the deadline stage declares the statuses it accepts instead of swallowing them in its shell text, and works in fresh folders so a rerun never meets its own partial receive',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const deadline = stages.find((s,) => s.id === 'f5a-deadline',) as Stage;
              expect(deadline.okCodes,).toEqual([0, 1,],);
              const command = await resolvedCommand({ stage: deadline, config, },);
              expect(command,).not.toContain('$?',);
              expect(command,).not.toContain('script exit status',);
              expect(command,).toContain('mktemp --directory /x/dest/recv-f5a.',);
              expect(deadline.check,).toContain('exited 124',);
              expect((stages.find((s,) => s.id === 'f5b-leftover',) as Stage).okCodes,).toEqual([1,],);
            },);
          },
        },),
        it({
          name: 'the cut-over runs the freeze before the baseline and the final pass, and the swap only after the verification',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const ids = (await cutoverStages({ c: config, stamp: 'S', },)).map((s,) => s.id);
              const at = (id: string,) => ids.indexOf(id,);
              expect(at('c07-freeze',),).toBeLessThan(at('c09-baseline',),);
              expect(at('c09-baseline',),).toBeLessThan(at('c10-final-pass',),);
              expect(at('c17-externals',),).toBeLessThan(at('c19-swap',),);
              expect(at('c19-swap',),).toBeLessThan(at('c20b-record-after',),);
              expect(at('c20b-record-after',),).toBeLessThan(at('c21-release',),);
              expect(at('c06-stop-units',),).toBeLessThan(at('c07-freeze',),);
            },);
          },
        },),
        it({
          name: 'the mountpoint guard resolves the drive path, binds the filesystem that holds its parent folder rather than /var, and compares filesystems by device number',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await cutoverStages({ c: config, stamp: 'S', },);
              const guard = stages.find((s,) => s.id === 'c18-guard',) as Stage;
              const command = await resolvedCommand({ stage: guard, config, },);
              // Bazzite kept the 860 inside /var; on CachyOS the folder under /mnt/encrypted sits on the root filesystem.
              expect(command,).not.toContain('mount --bind /var ',);
              expect(command,).toContain(`drive=$(realpath --canonicalize-existing ${config.drive})`,);
              expect(command,).toContain('holder=$(findmnt --noheadings --output TARGET --target "$(dirname "$drive")")',);
              expect(command,).toContain('mount --bind "$holder" "$alias_dir"',);
              // A ZFS dataset reports no UUID, so a UUID comparison would compare two empty texts.
              expect(command,).not.toContain('--output UUID',);
              expect(command,).toContain('--output MAJ:MIN',);
            },);
          },
        },),
        it({
          name: 'the window stops and checks the commit units under the earlier cli-git name and the renamed name, and the wrapper-state stage reads both state folders',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await cutoverStages({ c: config, stamp: 'S', },);
              const stop = stages.find((s,) => s.id === 'c06-stop-units',) as Stage;
              const stopCommand = await resolvedCommand({ stage: stop, config, },);
              // The earlier units keep listening after the rename, so the window must stop both kinds.
              for (const pattern of ["'cli-git@*'", "'monochromatic-git-policy-cli@*'",]) {
                expect(stopCommand,).toContain(pattern,);
                expect(stop.check,).toContain(pattern,);
              }
              const state = stages.find((s,) => s.id === 'c04-wrapper-state',) as Stage;
              const stateCommand = await resolvedCommand({ stage: state, config, },);
              expect(config.earlierWrapperState.endsWith('/cli-git/service',),).toBe(true,);
              expect(config.wrapperState.endsWith('/monochromatic-git-policy-cli/service',),).toBe(true,);
              expect(stateCommand,).toContain(config.earlierWrapperState,);
              expect(stateCommand,).toContain(config.wrapperState,);
            },);
          },
        },),
        it({
          name: 'the window stop check fails when the service manager cannot be asked or a commit unit still runs, a rerun of the stop keeps what the first attempt listed, and release names each socket that did not come back',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const stages = await cutoverStages({ c: config, stamp: 'S', },);
              const stop = stages.find((s,) => s.id === 'c06-stop-units',) as Stage;
              const check = stop.check ?? '';
              expect((await runWithSystemctlStandIn({ text: check, mode: 'fail', home, },)).status,).not.toBe(0,);
              expect((await runWithSystemctlStandIn({ text: check, mode: 'running', home, },)).status,).not.toBe(0,);
              expect((await runWithSystemctlStandIn({ text: check, mode: 'idle', home, },)).status,).toBe(0,);
              const earlier = 'cli-git@aaaa.socket';
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'stopped-units.txt',), `${earlier}\n`,);
              const stopRun = await runWithSystemctlStandIn({ text: await resolvedCommand({ stage: stop, config, },), mode: 'running', home, },);
              expect(stopRun.status,).toBe(0,);
              const listed = (await readFile(join(config.wiz, 'stopped-units.txt',), 'utf8',)).trim().split('\n',);
              expect(listed,).toContain(earlier,);
              expect(listed,).toContain('monochromatic-git-policy-cli@0123.socket',);
              // One call per unit: systemctl refuses a whole list when any unit in it is not loaded.
              const stopCalls = (await readFile(join(home, 'systemctl-stand-in.log',), 'utf8',)).trim().split('\n',);
              expect(stopCalls,).toContain(`--user stop ${earlier}`,);
              expect(stopCalls,).toContain('--user stop monochromatic-git-policy-cli@0123.socket',);
              const release = stages.find((s,) => s.id === 'c21-release',) as Stage;
              await writeFile(join(config.wiz, 'window-start',), '0\n',);
              const releaseRun = await runWithSystemctlStandIn({ text: await resolvedCommand({ stage: release, config, },), mode: 'idle', home, },);
              expect(releaseRun.status,).toBe(0,);
              expect(releaseRun.output,).toContain(`not listening again: ${earlier}`,);
            },);
          },
        },),
        it({
          name: 'the content compare in the window skips and names each placeholder folder whose live path holds a placeholder or nothing, compares one whose live path holds a real folder, and matches a name with pattern characters only itself',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const stages = await cutoverStages({ c: config, stamp: 'S', },);
              const compare = stages.find((s,) => s.id === 'c13b-rsync',) as Stage;
              const name = 's000';
              const snapshot = join(config.snapshots, name,);
              const target = join(home, 'placed', name,);
              const live = join(home, 'live', name,);
              // Placeholders in the snapshot: a[1] and back\slash] are gone from the live tree, still-placeholder is a
              // placeholder there too, live-real is a real folder there. a1 is a real folder the copy lacks, which an
              // unescaped a[1] would match.
              const placeholders = ['a[1]', String.raw`back\slash]`, 'still-placeholder', 'live-real',];
              await Promise.all([...placeholders, 'a1', 'kept',].map((folder,) => mkdir(join(snapshot, folder,), { recursive: true, },)),);
              await Promise.all(['still-placeholder', 'live-real',].map((folder,) => mkdir(join(live, folder,), { recursive: true, },)),);
              await mkdir(join(target, 'kept',), { recursive: true, },);
              await mkdir(config.wiz, { recursive: true, },);
              await mkdir(config.moveState, { recursive: true, },);
              await writeFile(join(config.wiz, 'verify-set.tsv',), `${name}\t${live}\n`,);
              await writeFile(join(config.moveState, `${name}.placed.json`,), `{"target":"${target}"}\n`,);
              const findLog = join(home, 'find-arguments.log',);
              const realStat = (await execFileAsync('sh', ['-c', 'command -v stat',], { encoding: 'utf8', },)).stdout.trim();
              const run = await runWithStandInCommands({
                text: await resolvedCommand({ stage: compare, config, },),
                home,
                scripts: {
                  sudo: '#!/bin/sh\nexec "$@"\n',
                  // What the real find prints for the placeholders with the stage's -printf format.
                  find: `#!/bin/sh\nprintf '%s\\n' "$*" >> ${findLog}\nprintf '%s\\0' ${placeholders.map((folder,) => `'${folder}'`).join(' ',)}\n`,
                  // A test cannot make a real placeholder, so the live still-placeholder answers with the placeholder inode.
                  stat: `#!/bin/sh\ncase "$*" in *still-placeholder*) echo 2 ;; *) exec ${realStat} "$@" ;; esac\n`,
                },
              },);
              expect(run.status,).toBe(0,);
              expect(await readFile(findLog, 'utf8',),).toContain('-inum 2 -type d',);
              const report = await readFile(join(config.wiz, 'rsync-compare.txt',), 'utf8',);
              expect(report,).toContain('a1/',);
              expect(report,).toContain('live-real/',);
              expect(report,).not.toContain('a[1]',);
              expect(report,).not.toContain('back',);
              expect(report,).not.toContain('still-placeholder',);
              for (const excused of ['a[1]', String.raw`back\slash]`, 'still-placeholder',]) {
                expect(run.errors,).toContain(`${name}: not compared, an empty placeholder folder of a subvolume: ${excused}\n`,);
              }
              expect(run.errors,).not.toContain('live-real',);
              expect(compare.check,).toContain('rsync-compare.txt',);
            },);
          },
        },),
        it({
          name: 'the fresh-inventory check counts the real send of each subvolume and not the no-data comparison beside it, and fails when a real send is missing',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const stages = await cutoverStages({ c: config, stamp: 'S', },);
              const inventory = stages.find((s,) => s.id === 'c05-fresh-inventory',) as Stage;
              const subvolumes = ['s000', 's001',];
              const realSend = (name: string,): string => `scope bash -c 'btrfs send -p /snap/${name} /snap/f${name} | btrfs receive /dest'\n`;
              const comparison = (name: string,): string => `scope bash -c 'btrfs send --no-data -p /snap/${name} /snap/f${name} | btrfs receive --dump'\n`;
              const outputFile = join(home, 'inventory-output.txt',);
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(outputFile, 'inventory agrees: 1 nested subvolumes\n',);
              await writeFile(join(config.wiz, 'freeze-print.txt',), subvolumes.map((name,) => `btrfs property set -ts /tree/${name} ro true\n`).join('',),);
              const statusWith = async (plan: string,): Promise<number> => {
                await writeFile(join(config.wiz, 'final-pass-print.txt',), plan,);
                return (await runWithStandInCommands({ text: `export OUTPUT_FILE=${outputFile}\n${inventory.check}`, home, scripts: {}, },)).status;
              };
              const correctPlan = subvolumes.map((name,) => `${comparison(name,)}${realSend(name,)}`).join('',);
              expect(await statusWith(correctPlan,),).toBe(0,);
              // The comparison of the last subvolume stays, so a count of every send line would still see three.
              expect(await statusWith(`${comparison('s000',)}${realSend('s000',)}${comparison('s001',)}`,),).not.toBe(0,);
              // As many send lines as subvolumes, but one of them only a comparison.
              expect(await statusWith(`${realSend('s000',)}${comparison('s001',)}`,),).not.toBe(0,);
            },);
          },
        },),
        it({
          name: 'the footprint of the checkout is measured by the tool that measures again when a worktree vanishes, and the preflight still reads its output',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const footprint = stages.find((s,) => s.id === 'p3a-footprint',) as Stage;
              const command = await resolvedCommand({ stage: footprint, config, },);
              expect(command,).toContain(`${config.nodePath} ${config.measureTool} ${config.repo}`,);
              expect(command,).not.toContain('btrfs filesystem du',);
              expect(footprint.check,).toContain('measured: attempt',);
              expect(footprintOf('measured: attempt 2 of 3; removed during the measurement: x\n     Total   Exclusive  Set shared  Filename\n300 100 50 /tree\n',),).toBe(150,);
            },);
          },
        },),
        it({
          name: 'the checks after the cut-over (W12 to W15) come after the release, each with its own check, and none uses sudo',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await cutoverStages({ c: config, stamp: 'S', },);
              const ids = stages.map((s,) => s.id,);
              const after = ['c23-link-check', 'c25-pnpm-links', 'c26-kopia-snapshot', 'c27-container-bind', 'c28-ide-through-link',];
              for (const id of after) {
                expect(ids.indexOf(id,),).toBeGreaterThan(ids.indexOf('c21-release',),);
              }
              expect(ids.some(function namesMise(id,) {
                return id.includes('mise',);
              },),).toBe(false,);
              const stageOf = (id: string,) => stages.find((s,) => s.id === id,) as Stage;
              const text = async (id: string,) => await resolvedCommand({ stage: stageOf(id,), config, },);
              expect(await text('c23-link-check',),).toContain('check.mjs',);
              expect(stageOf('c23-link-check',).check,).toContain('ready (on the 860)',);
              expect(await text('c25-pnpm-links',),).toContain('find node_modules -xtype l',);
              expect(stageOf('c25-pnpm-links',).check,).toContain('test ! -s',);
              expect(await text('c26-kopia-snapshot',),).toContain('kopia snapshot create',);
              expect(await text('c27-container-bind',),).toContain('--mount type=bind',);
              // The repository's own containers all run this way, and a private SELinux label on the folder denies any other.
              expect(await text('c27-container-bind',),).toContain('--security-opt label=disable',);
              expect(stageOf('c28-ide-through-link',).assertion,).toBeDefined();
              const texts = await Promise.all(after.map(async (id,) => await text(id,),),);
              for (const [index, id,] of after.entries()) {
                expect(stageOf(id,).check,).toBeDefined();
                expect(stageOf(id,).root,).toBe('no',);
                expect(texts[index],).not.toContain('sudo',);
              }
            },);
          },
        },),
        it({
          name: 'the link-check install uses Pants targets and the checkout refresh starts pnpm directly',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const prepare = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const install = prepare.find((s,) => s.id === 'i1-install-link-check') as Stage;
              const installCommand = await resolvedCommand({ stage: install, config, },);
              expect(installCommand,).toContain('pants --no-pantsd export-codegen //package/repository-link/check:build',);
              expect(installCommand,).toContain('pants --no-pantsd export-codegen //package/repository-link/check:install.outside-repository',);
              const cutover = await cutoverStages({ c: config, stamp: 'S', },);
              const refresh = cutover.find((s,) => s.id === 'c20c-refresh-checkouts') as Stage;
              const refreshCommand = await resolvedCommand({ stage: refresh, config, },);
              expect(refreshCommand,).toContain('pnpm install --offline --frozen-lockfile',);
              expect(refreshCommand,).not.toContain('mise',);
            },);
          },
        },),
        it({
          name: 'the 860 mount option has a stage that prepares the edit, then applies it and checks the unit and the live options',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const stages = await prepareStages({ c: config, fixtureFolder: '/x', },);
              const apply = stages.find((s,) => s.id === 'm1b-mount-option',) as Stage;
              expect(stages.map((s,) => s.id,).indexOf('m1a-unit-edit',),).toBeLessThan(stages.map((s,) => s.id,).indexOf('m1b-mount-option',),);
              expect(apply.root,).toBe('yes',);
              expect(apply.command,).toContain('mount -o remount,user_subvol_rm_allowed',);
              expect(apply.check,).toContain('findmnt',);
              expect(apply.check,).toContain('systemctl cat mount-860.service',);
            },);
          },
        },),
      ],
    },),
    describe({
      name: runGuided.name,
      children: [
        it({
          name: 'a dry run of every command through the built bin exits 0, lists its stages and creates no state',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const results = await Promise.all(['prepare', 'cutover', 'thaw', 'rollback',].map(async (command,) => ({
                command,
                result: await execFileAsync(process.execPath, [BIN, command, '--dry-run',], {
                  encoding: 'utf8',
                  env: { ...process.env, HOME: home, },
                  cwd: '/',
                },),
              }),),);
              for (const { command, result, } of results) {
                expect(result.stdout,).toContain(`${command} finished (dry run`,);
                expect(result.stdout,).toContain('== stage 1/',);
              }
              expect(await exists(config.wiz,),).toBe(false,);
              expect(await exists(config.moveState,),).toBe(false,);
            },);
          },
        },),
        it({
          name: 'a real prepare run gives the fixture folder that f1a made to the later fixture stages, not the dry-run placeholder',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const standIns = await writeStandIns(home,);
              await markPrepareDone({ config, ids: ['i1-install-link-check', 'i2-record-before',], },);
              const output = await runPrepareWithStandIns({ home, standIns, },);
              const fixture = (await readFile(join(config.wiz, 'fixture-path',), 'utf8',)).trim();
              const sudoLog = await readFile(standIns.log, 'utf8',);
              expect(output,).toContain('f1a-folder',);
              expect(sudoLog,).toContain(`mkfs.btrfs --quiet --force ${fixture}/source.img.partial`,);
              expect(sudoLog,).not.toContain('DRYRUN',);
              const imageExists = await exists(join(fixture, 'source.img',),);
              expect(imageExists,).toBe(true,);
            },);
          },
        },),
        it({
          name: 'a resumed prepare run with f1a already recorded done uses the folder f1a recorded',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const standIns = await writeStandIns(home,);
              const fixture = join(config.fixtureParent, 'send-fixture.RESUMED',);
              await mkdir(fixture, { recursive: true, },);
              await mkdir(config.wiz, { recursive: true, },);
              await writeFile(join(config.wiz, 'fixture-path',), `${fixture}\n`,);
              await markPrepareDone({ config, ids: ['i1-install-link-check', 'i2-record-before', 'f1a-folder',], },);
              await runPrepareWithStandIns({ home, standIns, },);
              const sudoLog = await readFile(standIns.log, 'utf8',);
              expect(sudoLog,).toContain(`mkfs.btrfs --quiet --force ${fixture}/source.img.partial`,);
              expect(sudoLog,).not.toContain('DRYRUN',);
            },);
          },
        },),
        it({
          name: 'f1a records the fixture folder with its links resolved, so every later path text equals what the mount table holds',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const standIns = await writeStandIns(home,);
              const realParent = join(home, 'real-parent',);
              const linkedParent = join(home, 'via-link',);
              await mkdir(realParent, { recursive: true, },);
              await symlink(realParent, linkedParent,);
              await markPrepareDone({ config, ids: ['i1-install-link-check', 'i2-record-before',], },);
              await runPrepareWithStandIns({ home, standIns, extraEnv: { MOVE_FIXTURE_PARENT: linkedParent, }, },);
              const recorded = (await readFile(join(config.wiz, 'fixture-path',), 'utf8',)).trim();
              expect(recorded,).toBe(await realpath(recorded,),);
              expect(recorded.startsWith(`${await realpath(realParent,)}/`,),).toBe(true,);
            },);
          },
        },),
        it({
          name: 'f1-images can be run again after it finished or stopped part way: it reuses what it made and both loop mounts are found',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              const standIns = await writeStandIns(home,);
              await markPrepareDone({ config, ids: ['i1-install-link-check', 'i2-record-before',], },);
              const first = await runPrepareWithStandIns({ home, standIns, },);
              expect(first,).toContain('both mount lines are loop devices',);
              expect(
                await exists(join(config.wiz, 'done', 'prepare', 'f1-images',),),
              ).toBe(true,);
              const again = await runPrepareWithStandIns({ home, standIns, flags: ['--redo=f1-images',], },);
              expect(again,).not.toContain('cannot overwrite',);
              expect(again,).not.toContain('File exists',);
              expect(again.split('both mount lines are loop devices',).length - 1,).toBeGreaterThanOrEqual(1,);
            },);
          },
        },),
        it({
          name: 'no stage runs findmnt with two operands, which findmnt reads as one source and one target that must both match',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const sets = [
                await prepareStages({ c: config, fixtureFolder: '/x', },),
                await cutoverStages({ c: config, stamp: 'S', },),
                thawStages(config,),
                rollbackStages({ c: config, stamp: 'S', },),
              ];
              const resolvedSets = await Promise.all(sets.map(async (stages,) => await withCommands({ stages, config, },),),);
              for (const pairs of resolvedSets) {
                for (const { stage: s, command, } of pairs) {
                  const texts = [command, s.check ?? '', s.rollback ?? '',];
                  for (const text of texts) {
                    for (const line of ['\n', ';', '|', '&', '(', ')',].reduce((joined, separator,) => joined.replaceAll(separator, '\n',), text,).split('\n',).filter((row,) => row.includes('findmnt',))) {
                      const words = commandWords(line,);
                      const after = words.slice(words.indexOf('findmnt',) + 1,);
                      const operands: string[] = [];
                      let skipValue = false;
                      for (const word of after) {
                        if (skipValue) {
                          skipValue = false;
                        }
                        else if (['--output', '--target', '--mountpoint', '--source', '--types', '-o', '-T', '-M',].includes(word,)) {
                          skipValue = true;
                        }
                        else if (!word.startsWith('-',)) {
                          operands.push(word,);
                        }
                      }
                      expect([s.id, operands.length <= 1,],).toEqual([s.id, true,],);
                    }
                  }
                }
              }
            },);
          },
        },),
        it({
          name: 'status says not to delete the old tree after the swap until the checksum verification of the final copies is done',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              await mkdir(join(config.wiz, 'done', 'cutover',), { recursive: true, },);
              await writeFile(join(config.wiz, 'swap-timestamp',), '20260101T000000Z\n',);
              const before: string[] = [];
              await runGuided({ config, flags: { command: 'status', dryRun: false, redo: [], asserted: [], }, out: (text,) => {
                before.push(text,);
              }, },);
              expect(before.join('',),).toContain('DO NOT DELETE the old tree',);
              await writeFile(join(config.wiz, 'done', 'cutover', 'c22-verify-final-checksum',), 'done\n',);
              const after: string[] = [];
              await runGuided({ config, flags: { command: 'status', dryRun: false, redo: [], asserted: [], }, out: (text,) => {
                after.push(text,);
              }, },);
              expect(after.join('',),).toContain('may be deleted by you',);
            },);
          },
        },),
        it({
          name: 'the cut-over verifies the final copies inside the window after the final pass and by checksum after the release',
          fn: async () => {
            await withConfig(async ({ config, },) => {
              const ids = (await cutoverStages({ c: config, stamp: 'S', },)).map((s,) => s.id);
              const at = (id: string,) => ids.indexOf(id,);
              expect(at('c10-final-pass',),).toBeLessThan(at('c10b-verify-final',),);
              expect(at('c10b-verify-final',),).toBeLessThan(at('c19-swap',),);
              expect(at('c21-release',),).toBeLessThan(at('c22-verify-final-checksum',),);
            },);
          },
        },),
        it({
          name: 'status lists nothing completed on a fresh home, and an unknown command exits 64',
          fn: async () => {
            await withConfig(async ({ home, },) => {
              const status = await execFileAsync(process.execPath, [BIN, 'status',], { encoding: 'utf8', env: { ...process.env, HOME: home, }, cwd: '/', },);
              expect(status.stdout,).toContain('Nothing in phase prepare has completed yet.',);
              let code = 0;
              try {
                await execFileAsync(process.execPath, [BIN, 'sideways',], { encoding: 'utf8', env: { ...process.env, HOME: home, }, cwd: '/', },);
              }
              catch (error) {
                code = Number(childFailureOf(error,).code,);
              }
              expect(code,).toBe(64,);
            },);
          },
        },),
        it({
          name: 'a real run refuses to start from a folder inside the repository',
          fn: async () => {
            await withConfig(async ({ config, home, },) => {
              await mkdir(config.repo, { recursive: true, },);
              let code = 0;
              let stderr = '';
              try {
                await execFileAsync(process.execPath, [BIN, 'prepare',], {
                  encoding: 'utf8',
                  env: { ...process.env, HOME: home, },
                  cwd: config.repo,
                },);
              }
              catch (error) {
                const failure = childFailureOf(error,);
                code = Number(failure.code,);
                stderr = failure.stdout;
              }
              expect(code,).toBe(64,);
              expect(stderr,).toContain('inside the repository',);
            },);
          },
        },),
      ],
    },),
  ],
},);
