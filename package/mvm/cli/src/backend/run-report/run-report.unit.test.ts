/**
 Controls for the run report: the guest wrapper leaves the command's output and
 status unchanged and writes readable metrics, the parser and arithmetic turn
 those metrics into usage, the summary and advice follow the measured numbers,
 jobs normalize commit hashes and temporary names, and the record store keeps
 newest records per job whole.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import { parseSync, } from '@optique/core/parser';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { installGuestSyncStandIn, } from '../../fixture.guest-sync-stand-in.ts';

import {
  COMMIT_PLACEHOLDER,
  GUEST_METRICS_VERSION,
  LARGER_SIZE_AVERAGE_SHARE,
  MACHINE_PLACEHOLDER,
  AFTER_COMMAND_NOTABLE_SECONDS,
  RUN_METRICS_MARK_ENV,
  RUN_RECORDS_KEPT_PER_JOB,
  RUN_RECORD_VERSION,
  SMALLER_SIZE_HIGHEST_SHARE,
  buildRunReportFromUsage,
  buildRunSizeAdviceLine,
  buildRunSummaryLine,
  emitRunReport,
  formatCost,
  jobKeyOf,
  jobOfRun,
  NO_GUEST_METRICS,
  normalisedCommand,
  parseGuestMetrics,
  parser,
  RUN_METRICS_CHECKOUT_ENV,
  runCommitCommandScriptOf,
  runCommitGuestScript,
  runOneShotGuestScript,
  runUsageFromGuestMetrics,
  saveRunRecord,
  type GuestMetricsReading,
  type RunRecord,
  type RunUsage,
} from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';
import { until, } from '../gcloud/fixture.gcloud-ended-run.ts';

//region Fixtures

/**
 Commands that keep the wrapper's own exit trap from running. Each prints the sampler's process first.
 */
const COMMANDS_THAT_SKIP_THE_WRAPPERS_END = [
  {
    command: `printf '%s ' "$mvm_sampler_pid"; trap 'printf bye' EXIT; exit 5`,
    name: 'comes back, and leaves no sampler, when the command sets an exit trap of its own',
    said: 'bye',
    status: 5,
  },
  {
    command: `printf '%s ' "$mvm_sampler_pid"; exec sh -c 'printf replaced; exit 6'`,
    name: 'comes back, and leaves no sampler, when the command replaces its shell',
    said: 'replaced',
    status: 6,
  },
] as const;

/**
 Synthetic metrics text standing for a guest reading, labelled as boundary data
 made up for the arithmetic tests and not a capture of any real guest.
 */
const SYNTHETIC_METRICS = [
  `version=${String(GUEST_METRICS_VERSION,)}`,
  'start_uptime=100.00',
  'mark_uptime=105.00',
  'end_uptime=135.00',
  'cpu_usage_usec_start=1000000',
  'cpu_usage_usec_end=61000000',
  'proc_busy_start=1000',
  'proc_busy_end=61000',
  'proc_total_start=2000',
  'proc_total_end=122000',
  'proc_cpus=4',
  'highest_processors_centi=350',
  'peak_memory_bytes=536870912',
].join('\n',);

/**
 Synthetic metrics reading made up for what-if arithmetic, not a capture.
 */
const SYNTHETIC_READING: GuestMetricsReading = {
  busyEnd: 61_000,
  busyStart: 1_000,
  cpuSeconds: 60,
  endUptimeSeconds: 135,
  guestCpuCount: 4,
  highestProcessorsCenti: 350,
  markUptimeSeconds: 105,
  peakMemoryBytes: 536_870_912,
  startUptimeSeconds: 100,
  totalEnd: 122_000,
  totalStart: 2_000,
};

/**
 Usage made up for summary and advice cases, not a real measurement.
 */
function syntheticUsage(overrides: {
  readonly afterCommandSeconds?: number;
  readonly averageProcessors?: number;
  readonly checkoutSeconds?: number;
  readonly commandSeconds?: number;
  readonly cpuSeconds?: number;
  readonly highestProcessors?: number;
  readonly machineCreateSeconds?: number;
  readonly peakMemoryBytes?: number;
  readonly setupSeconds?: number;
  readonly toolsSeconds?: number;
} = {},): RunUsage {
  return {
    averageProcessors: 2,
    commandSeconds: 30,
    machineCreateSeconds: 5,
    cpuSeconds: 60,
    highestProcessors: 3.5,
    memoryKills: 0,
    peakMemoryBytes: 536_870_912,
    setupSeconds: 5,
    ...overrides,
  };
}

/**
 One shell word carrying the exact text.

 @param word - text the shell must read back unchanged

 @returns single-quoted shell word

 @example
 ```ts
 quotedShellWord(`it's`); // `'it'\\''s'`
 ```
 */
function quotedShellWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 Environment for a guest shell in one disposable home, with the stand-in
 `sync` on PATH and ``HOME`` set.

 @param home - disposable home

 @param extra - further environment entries

 @returns environment entries
 */
async function guestShellEnv(home: string, extra: Record<string, string> = {},): Promise<Record<string, string>> {
  /**
   Installed stand-in `sync`.
   */
  const standIn = await installGuestSyncStandIn({ home, });
  return {
    HOME: home,
    PATH: `${standIn.directory}:${process.env.PATH ?? ''}`,
    ...extra,
  };
}

/**
 Seconds the inner guest script sleeps, the short command the outer span must
 cover.
 */
const INNER_SLEEP_SECONDS = 1;

/**
 Narrows a parsed guest metrics result, throwing when the text was not a
 version-one metrics file.

 @param reading - parsed reading or the no-reading sentinel

 @returns the parsed reading

 @example
 ```ts
 const reading = guestReadingOf(parseGuestMetrics(text));
 ```
 */
function guestReadingOf(reading: GuestMetricsReading | typeof NO_GUEST_METRICS,): GuestMetricsReading {
  if ((typeof reading) === 'symbol')
    throw new Error('expected a version-one guest metrics reading',);
  return reading;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'guest measurement wrapper',
      children: [
        it({
          name: 'keeps stdout, stderr and exit status and writes parseable metrics',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-metrics-',),);
            /**
             Wrapped shell line whose own output and status the test compares.
             */
            const wrapper = runOneShotGuestScript('printf out; printf err >&2; exit 7',);
            /**
             Result of running the wrapper through a real POSIX shell.
             */
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path,),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(7,);
            expect(ran.stdout,).toBe('out',);
            expect(ran.stderr,).toBe('err',);
            /**
             Metrics file the wrapper wrote in its disposable home.
             */
            const metrics = await readFile(
              join(
                home.path,
                '.mvm-run-metrics',
              ),
              'utf8',
            );
            /**
             Parsed metrics reading.
             */
            const reading = guestReadingOf(parseGuestMetrics(metrics,),);
            expect(reading.endUptimeSeconds,).toBeGreaterThanOrEqual(reading.startUptimeSeconds,);
          },
        },),
        it({
          name: 'keeps stdout, stderr and status when proc and cgroup files are missing',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-no-proc-',),);
            /**
             Folder with neither proc nor cgroup files.
             */
            const empty = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-empty-',),);
            const ran = spawnSync(
              'sh',
              ['-c', runOneShotGuestScript('printf out; printf err >&2; exit 9'),],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path, {
                  MVM_RUN_METRICS_CGROUP: empty.path,
                  MVM_RUN_METRICS_PROC: empty.path,
                },),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(9,);
            expect(ran.stdout,).toBe('out',);
            expect(ran.stderr,).toBe('err',);
          },
        },),
        it({
          name: 'keeps stdout, stderr and status when the metrics file cannot be written',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-unwritable-',),);
            /**
             Regular file standing where the metrics folder should be.
             */
            const blocker = join(
              folder.path,
              'blocker',
            );
            await writeFile(
              blocker,
              '',
            );
            const wrapper = runCommitGuestScript({
              checkoutMarkPath: join(blocker, 'checkout'),
              markPath: join(blocker, 'mark'),
              metricsPath: join(blocker, 'metrics'),
              script: 'printf out; printf err >&2; exit 4',
            },);
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(folder.path,),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(4,);
            expect(ran.stdout,).toBe('out',);
            expect(ran.stderr,).toBe('err',);
          },
        },),
        ...COMMANDS_THAT_SKIP_THE_WRAPPERS_END.map(function caseOf({
          command,
          name,
          said,
          status,
        },) {
          return it({
            name,
            fn: async () => {
              await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-own-end-',),);
              const ran = spawnSync(
                'sh',
                ['-c', runOneShotGuestScript(command,),],
                {
                  encoding: 'utf8',
                  env: await guestShellEnv(home.path, {
                    MVM_RUN_METRICS_SAMPLE_SECONDS: '1',
                  },),
                  timeout: 30_000,
                },
              );
              expect(ran.status,).toBe(status,);
              const [sampler, words,] = ran.stdout
                .split(' ',);
              expect(words,).toBe(said,);
              /**
               Folder the system keeps for the sampler's process while it runs.
               */
              const samplerFolder = `/proc/${String(sampler,)}`;
              await until({
                holds: () => !existsSync(samplerFolder,),
                what: `the end of the sampler ${String(sampler,)}`,
              },);
            },
          },);
        },),
        it({
          name: 'leaves the command output and signal in place when the guest dies mid-run',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-killed-',),);
            const ran = spawnSync(
              'sh',
              ['-c', runOneShotGuestScript('printf out; kill -KILL $$'),],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path,),
                timeout: 30_000,
              },
            );
            expect(ran.stdout,).toBe('out',);
            expect(ran.signal,).toBe('SIGKILL',);
          },
        },),
        it({
          name: 'records checkout and tools spans when run-commit marks checkout end',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-checkout-',),);
            const metricsPath = join(
              folder.path,
              'metrics',
            );
            const markPath = join(
              folder.path,
              'mark',
            );
            const checkoutPath = join(
              folder.path,
              'checkout',
            );
            const wrapper = runCommitGuestScript({
              script: [
                `if [ -n "\${${RUN_METRICS_CHECKOUT_ENV}:-}" ]; then`,
                '  read -r up _ < /proc/uptime',
                `  printf '%s\\n' "$up" > "\${${RUN_METRICS_CHECKOUT_ENV}}"`,
                'fi',
                'sleep 1',
                `if [ -n "\${${RUN_METRICS_MARK_ENV}:-}" ]; then`,
                '  read -r up _ < /proc/uptime',
                `  printf '%s\\n' "$up" > "\${${RUN_METRICS_MARK_ENV}}"`,
                'fi',
                'sleep 1',
                'exit 0',
              ].join('\n',),
              checkoutMarkPath: checkoutPath,
              markPath,
              metricsPath,
            },);
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(folder.path,),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(0,);
            const metrics = await readFile(
              metricsPath,
              'utf8',
            );
            const reading = guestReadingOf(parseGuestMetrics(metrics,),);
            if ((reading.checkoutUptimeSeconds !== undefined) && (reading.markUptimeSeconds !== undefined)) {
              expect(reading.checkoutUptimeSeconds,).toBeGreaterThanOrEqual(reading.startUptimeSeconds,);
              expect(reading.checkoutUptimeSeconds,).toBeLessThan(reading.markUptimeSeconds,);
            }
          },
        },),
        it({
          name: 'keeps outer command and setup times when a run-commit command starts a one-shot script',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-nested-commit-',),);
            /**
             File the inner script writes its measured span to.
             */
            const innerTimesPath = join(
              home.path,
              'inner-times',
            );
            /**
             Copy of the metrics file the inner script wrote, taken before the outer wrapper publishes its own.
             */
            const innerMetricsPath = join(
              home.path,
              'inner-metrics',
            );
            /**
             One-shot guest script whose command sleeps and records its own measured span.
             */
            const innerWrapper = runOneShotGuestScript([
              'read -r inner_before _ < /proc/uptime',
              `sleep ${String(INNER_SLEEP_SECONDS,)}`,
              'read -r inner_after _ < /proc/uptime',
              `printf '%s %s\\n' "$inner_before" "$inner_after" > ${quotedShellWord(innerTimesPath,)}`,
            ].join('\n',),);
            /**
             Outer run-commit base script that marks checkout and command start, then starts the inner script.
             */
            const outerScript = [
              `if [ -n "\${${RUN_METRICS_CHECKOUT_ENV}:-}" ]; then`,
              '  read -r up _ < /proc/uptime',
              `  printf '%s\\n' "$up" > "\${${RUN_METRICS_CHECKOUT_ENV}}"`,
              'fi',
              `if [ -n "\${${RUN_METRICS_MARK_ENV}:-}" ]; then`,
              '  read -r up _ < /proc/uptime',
              `  printf '%s\\n' "$up" > "\${${RUN_METRICS_MARK_ENV}}"`,
              'fi',
              `sh -c ${quotedShellWord(innerWrapper,)}`,
              `cp -- ${quotedShellWord(join(home.path, '.mvm-run-metrics',),)} ${quotedShellWord(innerMetricsPath,)}`,
            ].join('\n',);
            /**
             Wrapped outer run-commit script sharing the one-shot paths in the throwaway home.
             */
            const wrapper = runCommitGuestScript({
              checkoutMarkPath: join(home.path, '.mvm-run-checkout',),
              markPath: join(home.path, '.mvm-run-command-start',),
              metricsPath: join(home.path, '.mvm-run-metrics',),
              script: outerScript,
            },);
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path,),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(0,);
            /**
             Inner span the inner script measured from the guest's uptime.
             */
            const innerTimesText = await readFile(innerTimesPath, 'utf8',);
            const innerTimes = innerTimesText.trim()
              .split(' ',)
              .map(Number,);
            const innerDuration = (innerTimes[1] ?? Number.NaN) - (innerTimes[0] ?? Number.NaN);
            expect(innerDuration,).toBeGreaterThanOrEqual(INNER_SLEEP_SECONDS - 0.05,);
            /**
             Outer metrics the run-commit wrapper published.
             */
            const outerMetricsText = await readFile(
              join(home.path, '.mvm-run-metrics',),
              'utf8',
            );
            const outerReading = guestReadingOf(parseGuestMetrics(outerMetricsText,),);
            const outerUsage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading: outerReading,
            },);
            expect(outerUsage.commandSeconds,).toBeGreaterThanOrEqual(innerDuration,);
            expect(outerUsage.setupSeconds,).toBeLessThan(outerUsage.commandSeconds,);
            /**
             Inner metrics copied before the outer wrapper published its own.
             */
            const innerMetricsText = await readFile(innerMetricsPath, 'utf8',);
            const innerReading = guestReadingOf(parseGuestMetrics(innerMetricsText,),);
            const innerUsage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading: innerReading,
            },);
            expect(innerUsage.commandSeconds,).toBeGreaterThanOrEqual(innerDuration,);
            expect((await readdir(home.path,)).filter(function isMetricsFile(name,): boolean {
              return name.startsWith('.mvm-run-',);
            },),).toEqual(['.mvm-run-metrics',],);
          },
        },),
        it({
          name: 'keeps outer command and setup times when a one-shot command starts another one-shot script',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-nested-one-shot-',),);
            /**
             File the inner script writes its measured span to.
             */
            const innerTimesPath = join(
              home.path,
              'inner-times',
            );
            /**
             Copy of the metrics file the inner script wrote, taken before the outer wrapper publishes its own.
             */
            const innerMetricsPath = join(
              home.path,
              'inner-metrics',
            );
            /**
             One-shot guest script whose command sleeps and records its own measured span.
             */
            const innerWrapper = runOneShotGuestScript([
              'read -r inner_before _ < /proc/uptime',
              `sleep ${String(INNER_SLEEP_SECONDS,)}`,
              'read -r inner_after _ < /proc/uptime',
              `printf '%s %s\\n' "$inner_before" "$inner_after" > ${quotedShellWord(innerTimesPath,)}`,
            ].join('\n',),);
            /**
             Outer one-shot wrapper whose command starts the inner script and copies its metrics.
             */
            const wrapper = runOneShotGuestScript([
              `sh -c ${quotedShellWord(innerWrapper,)}`,
              `cp -- ${quotedShellWord(join(home.path, '.mvm-run-metrics',),)} ${quotedShellWord(innerMetricsPath,)}`,
            ].join('\n',),);
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path,),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(0,);
            /**
             Inner span the inner script measured from the guest's uptime.
             */
            const innerTimesText = await readFile(innerTimesPath, 'utf8',);
            const innerTimes = innerTimesText.trim()
              .split(' ',)
              .map(Number,);
            const innerDuration = (innerTimes[1] ?? Number.NaN) - (innerTimes[0] ?? Number.NaN);
            expect(innerDuration,).toBeGreaterThanOrEqual(INNER_SLEEP_SECONDS - 0.05,);
            /**
             Outer metrics the one-shot wrapper published.
             */
            const outerMetricsText = await readFile(
              join(home.path, '.mvm-run-metrics',),
              'utf8',
            );
            const outerReading = guestReadingOf(parseGuestMetrics(outerMetricsText,),);
            const outerUsage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading: outerReading,
            },);
            expect(outerUsage.commandSeconds,).toBeGreaterThanOrEqual(innerDuration,);
            expect(outerUsage.setupSeconds,).toBeLessThan(outerUsage.commandSeconds,);
            /**
             Inner metrics copied before the outer wrapper published its own.
             */
            const innerMetricsText = await readFile(innerMetricsPath, 'utf8',);
            const innerReading = guestReadingOf(parseGuestMetrics(innerMetricsText,),);
            const innerUsage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading: innerReading,
            },);
            expect(innerUsage.commandSeconds,).toBeGreaterThanOrEqual(innerDuration,);
            expect((await readdir(home.path,)).filter(function isMetricsFile(name,): boolean {
              return name.startsWith('.mvm-run-',);
            },),).toEqual(['.mvm-run-metrics',],);
          },
        },),
        it({
          name: 'keeps both metrics variables out of the command of a run-commit command phase and a one-shot wrapper',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-variables-',),);
            /**
             Mark file outside the wrapper that the command should not see.
             */
            const markPath = join(
              home.path,
              'mark',
            );
            /**
             Checkout file outside the wrapper that the command should not see.
             */
            const checkoutPath = join(
              home.path,
              'checkout',
            );
            /**
             File the command writes what it saw in both variables to.
             */
            const seenPath = join(
              home.path,
              'seen',
            );
            /**
             Command line printing whether either variable survived to the command.
             */
            const commandLine = `printf '%s|%s' "\${${RUN_METRICS_MARK_ENV}-unset}" "\${${RUN_METRICS_CHECKOUT_ENV}-unset}" > ${quotedShellWord(seenPath,)}`;
            /**
             Command phase script of a two-phase run-commit provider.
             */
            const commandScript = runCommitCommandScriptOf({
              gitConfigPath: join(home.path, 'gitconfig',),
              home: home.path,
              repositoryDir: home.path,
              words: [commandLine,],
            },);
            const commandRan = spawnSync(
              'sh',
              ['-c', commandScript,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path, {
                  [RUN_METRICS_CHECKOUT_ENV]: checkoutPath,
                  [RUN_METRICS_MARK_ENV]: markPath,
                },),
                timeout: 30_000,
              },
            );
            expect(commandRan.status,).toBe(0,);
            expect(await readFile(seenPath, 'utf8',),).toBe('unset|unset',);
            expect((await readFile(markPath, 'utf8',)).trim(),).not.toBe('',);
            /**
             One-shot wrapper whose command prints whether either variable survived to it.
             */
            const oneShotRan = spawnSync(
              'sh',
              ['-c', runOneShotGuestScript(commandLine,),],
              {
                encoding: 'utf8',
                env: await guestShellEnv(home.path, {
                  [RUN_METRICS_CHECKOUT_ENV]: checkoutPath,
                  [RUN_METRICS_MARK_ENV]: markPath,
                },),
                timeout: 30_000,
              },
            );
            expect(oneShotRan.status,).toBe(0,);
            expect(await readFile(seenPath, 'utf8',),).toBe('unset|unset',);
          },
        },),
        it({
          name: 'measures the setup and command spans a run-commit wrapper marks',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-commit-metrics-',),);
            /**
             Metrics file path inside the test's disposable folder.
             */
            const metricsPath = join(
              folder.path,
              'metrics',
            );
            /**
             Command start mark path inside the test's disposable folder.
             */
            const markPath = join(
              folder.path,
              'mark',
            );
            /**
             Base guest script that writes the mark and exits with a status.
             */
            const base = [
              `if [ -n "\${${RUN_METRICS_MARK_ENV}:-}" ]; then`,
              '  read -r up _ < /proc/uptime',
              `  printf '%s\\n' "$up" > "\${${RUN_METRICS_MARK_ENV}}"`,
              'fi',
              'printf done',
              'exit 5',
            ].join('\n',);
            /**
             Wrapped script the test runs in a POSIX shell.
             */
            const wrapper = runCommitGuestScript({
              markPath,
              metricsPath,
              script: base,
            },);
            /**
             Result of running the wrapper.
             */
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: await guestShellEnv(folder.path,),
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(5,);
            expect(ran.stdout,).toBe('done',);
            expect(ran.stderr,).toBe('',);
            /**
             Metrics text the wrapper wrote.
             */
            const metrics = await readFile(
              metricsPath,
              'utf8',
            );
            const reading = guestReadingOf(parseGuestMetrics(metrics,),);
            if (reading.markUptimeSeconds !== undefined)
              expect(reading.markUptimeSeconds,).toBeGreaterThanOrEqual(reading.startUptimeSeconds,);
          },
        },),
        it({
          name: 'keeps a slow sync after the command out of the command span and reports it as after-command seconds',
          fn: async () => {
            await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-commit-sync-',),);
            /**
             Stand-in `sync` that stands in for a slow one.
             */
            const standIn = await installGuestSyncStandIn({
              home: home.path,
              sleepSeconds: 1,
            },);
            /**
             Metrics file path inside the test's disposable folder.
             */
            const metricsPath = join(
              home.path,
              'metrics',
            );
            /**
             Command start mark path inside the test's disposable folder.
             */
            const markPath = join(
              home.path,
              'mark',
            );
            /**
             Command phase script the wrapper runs, marking its start and its own end.
             */
            const commandScript = runCommitCommandScriptOf({
              flush: true,
              gitConfigPath: join(
                home.path,
                'gitconfig',
              ),
              home: home.path,
              repositoryDir: home.path,
              words: ['true',],
            },);
            /**
             Wrapper the test runs in a POSIX shell.
             */
            const wrapper = runCommitGuestScript({
              checkoutMarkPath: join(
                home.path,
                'checkout',
              ),
              markPath,
              metricsPath,
              script: commandScript,
            },);
            /**
             Result of running the wrapper.
             */
            const ran = spawnSync(
              'sh',
              ['-c', wrapper,],
              {
                encoding: 'utf8',
                env: {
                  HOME: home.path,
                  PATH: `${standIn.directory}:${process.env.PATH ?? ''}`,
                },
                timeout: 30_000,
              },
            );
            expect(ran.status,).toBe(0,);
            /**
             Metrics text the wrapper wrote.
             */
            const metrics = await readFile(
              metricsPath,
              'utf8',
            );
            /**
             Parsed metrics the wrapper wrote.
             */
            const reading = guestReadingOf(parseGuestMetrics(metrics,),);
            /**
             Usage the reading gives.
             */
            const usage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading,
            },);
            expect(await readFile(standIn.callsFile, 'utf8',),).toContain('called',);
            expect(reading.commandEndUptimeSeconds,).toBeDefined();
            expect(reading.syncEndUptimeSeconds,).toBeDefined();
            expect(usage.commandSeconds,).toBeLessThan(0.5,);
            expect(usage.syncSeconds,).toBeGreaterThanOrEqual(0.9,);
            expect(usage.afterCommandSeconds,).toBeGreaterThanOrEqual(usage.syncSeconds ?? Number.POSITIVE_INFINITY,);
            /**
             Summary line naming the flush before the template save.
             */
            const line = buildRunSummaryLine({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 2, },
                sizeLine: '',
              },
              provider: 'beam',
              usage,
            },);
            expect(line,).toContain('sync before template save ',);
          },
        },),
        it({
          name: 'completes command end from the end mark and names after-command seconds only when notable',
          fn: async () => {
            /**
             Synthetic metrics whose command ended two seconds before the wrapper finish.
             */
            const text = [
              `version=${String(GUEST_METRICS_VERSION,)}`,
              'start_uptime=100.00',
              'mark_uptime=105.00',
              'command_end_uptime=135.00',
              'end_uptime=137.00',
            ].join('\n',);
            /**
             Parsed synthetic reading.
             */
            const reading = guestReadingOf(parseGuestMetrics(text,),);
            /**
             Usage the reading gives.
             */
            const usage = runUsageFromGuestMetrics({
              machineCreateSeconds: 5,
              reading,
            },);
            expect(usage.commandSeconds,).toBe(30,);
            expect(usage.afterCommandSeconds,).toBe(2,);
            /**
             Summary line naming the after-command span.
             */
            const line = buildRunSummaryLine({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 2, },
                sizeLine: '',
              },
              provider: 'beam',
              usage,
            },);
            expect(line,).toContain('command 30.00 s; after command 2.00 s;',);
            /**
             Synthetic metrics whose flush before a template save took four seconds.
             */
            const flushedText = [
              `version=${String(GUEST_METRICS_VERSION,)}`,
              'start_uptime=100.00',
              'mark_uptime=105.00',
              'command_end_uptime=135.00',
              'sync_end_uptime=139.00',
              'end_uptime=139.05',
            ].join('\n',);
            /**
             Usage with that flush mark.
             */
            const flushedUsage = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading: guestReadingOf(parseGuestMetrics(flushedText,),),
            },);
            expect(flushedUsage.syncSeconds,).toBe(4,);
            /**
             Summary line naming the flush as what it is.
             */
            const flushedLine = buildRunSummaryLine({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 2, },
                sizeLine: '',
              },
              provider: 'gcloud',
              usage: flushedUsage,
            },);
            expect(flushedLine,).toContain('command 30.00 s; sync before template save 4.00 s;',);
            /**
             Summary line of a run whose after-command span is under the notable threshold.
             */
            const short = buildRunSummaryLine({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 2, },
                sizeLine: '',
              },
              provider: 'beam',
              usage: syntheticUsage({ afterCommandSeconds: AFTER_COMMAND_NOTABLE_SECONDS / 2, },),
            },);
            expect(short,).not.toContain('after command',);
          },
        },),
      ],
    },),
    describe({
      name: parseGuestMetrics.name,
      children: [
        it({
          name: 'parses the synthetic reading and rejects other text',
          fn: async () => {
            /**
             Parsed synthetic reading.
             */
            const reading = parseGuestMetrics(SYNTHETIC_METRICS,);
            expect(reading,).toEqual(SYNTHETIC_READING,);
            expect(parseGuestMetrics('version=2\nstart_uptime=1\nend_uptime=2\n',),).toBe(NO_GUEST_METRICS,);
            expect(parseGuestMetrics('',),).toBe(NO_GUEST_METRICS,);
          },
        },),
        it({
          name: 'computes setup, command, average and highest processors and falls back to proc ticks',
          fn: async () => {
            /**
             Usage the synthetic reading gives with five seconds of host create.
             */
            const usage = runUsageFromGuestMetrics({
              machineCreateSeconds: 5,
              reading: SYNTHETIC_READING,
            },);
            expect(usage.setupSeconds,).toBe(10,);
            expect(usage.commandSeconds,).toBe(30,);
            expect(usage.cpuSeconds,).toBe(60,);
            expect(usage.averageProcessors,).toBeCloseTo(60 / 35, 3,);
            expect(usage.highestProcessors,).toBe(3.5,);
            expect(usage.peakMemoryBytes,).toBe(536_870_912,);
            /**
             Reading without cgroup usage whose processor seconds come from proc ticks.
             */
            const withoutCgroup = SYNTHETIC_METRICS
              .split('\n',)
              .filter(function withoutCgroupUsage(line,): boolean {
                return !line.startsWith('cpu_usage_usec_',);
              },)
              .join('\n',);
            const procReading = guestReadingOf(parseGuestMetrics(withoutCgroup,),);
            const procOnly = runUsageFromGuestMetrics({
              machineCreateSeconds: 0,
              reading: procReading,
            },);
            expect(procOnly.cpuSeconds,).toBeCloseTo(70, 3,);
          },
        },),
      ],
    },),
    describe({
      name: 'run report lines and advice',
      children: [
        it({
          name: 'names kind, size, times, cost and processors on one line',
          fn: async () => {
            /**
             Summary line of a synthetic cloud run.
             */
            const line = buildRunSummaryLine({
              cost: {
                amount: 0.0042,
                currency: 'USD',
              },
              created: {
                machineKind: 'virtual-machine',
                size: {
                  hourlyPrice: {
                    amount: 0.036,
                    currency: 'USD',
                  },
                  memoryGiB: 8,
                  name: 'spot',
                  vcpus: 4,
                },
                sizeLine: '',
              },
              provider: 'beam',
              usage: syntheticUsage(),
            },);
            expect(line,).toContain('beam',);
            expect(line,).toContain('virtual-machine',);
            expect(line,).toContain('4 vCPUs',);
            expect(line,).toContain('8.00 GiB',);
            expect(line,).toContain('setup 5.00 s',);
            expect(line,).toContain('command 30.00 s',);
            expect(line,).toContain(formatCost({
              amount: 0.0042,
              currency: 'USD',
            },),);
            expect(line,).toContain('processors average 2.00 of 4',);
            expect(line,).toContain('highest over a minute 3.50 of 4',);
          },
        },),
        it({
          name: 'suggests a larger size when nearly all rented processors stayed busy, and says one run is no proof',
          fn: async () => {
            /**
             Advice line for a command using nearly all four rented processors.
             */
            const { line: advice, } = buildRunSizeAdviceLine({
              size: { vcpus: 4, },
              usage: syntheticUsage({ averageProcessors: 4 * LARGER_SIZE_AVERAGE_SHARE, highestProcessors: 4, },),
            },);
            expect(advice,).toContain('larger size',);
            expect(advice,).toContain('about 8 vCPUs',);
            expect(advice,).toContain('nearly all 4 rented vCPUs',);
            expect(advice,).toContain('likely cost no more',);
            expect(advice,).toContain('one run at one size is no proof',);
          },
        },),
        it({
          name: 'suggests a smaller size when at most half the rented processors were ever busy',
          fn: async () => {
            /**
             Advice line for a command whose highest use was half the rented processors.
             */
            const { line: advice, } = buildRunSizeAdviceLine({
              size: { vcpus: 4, },
              usage: syntheticUsage({ averageProcessors: 0.5, highestProcessors: 4 * SMALLER_SIZE_HIGHEST_SHARE, },),
            },);
            expect(advice,).toContain('smaller size',);
            expect(advice,).toContain('about 2 vCPUs',);
            expect(advice,).toContain('at most half of the 4 rented vCPUs',);
            expect(advice,).toContain('cost less',);
            expect(advice,).toContain('one run at one size is no proof',);
          },
        },),
        it({
          name: 'gives no size advice between the two extremes and no cost when the create knew no price',
          fn: async () => {
            expect(buildRunSizeAdviceLine({
              size: { vcpus: 4, },
              usage: syntheticUsage({ averageProcessors: 2, highestProcessors: 3, },),
            },),).toEqual({},);
            /**
             Built report of a synthetic run whose create knew no price.
             */
            const built = buildRunReportFromUsage({
              created: {
                machineKind: 'container',
                size: { vcpus: 2, },
                sizeLine: '',
              },
              job: {
                command: 'true',
                packageFolder: '.',
                repository: 'https://example.invalid/owner/repo.git',
              },
              provider: 'podman',
              status: 0,
              usage: syntheticUsage({ averageProcessors: 0.2, highestProcessors: 0.5, },),
            },);
            expect(built.summaryLine,).toContain('cost unknown',);
            expect(built.record.cost,).toBeUndefined();
            expect(built.record.kind,).toBe('container',);
            expect(built.record.version,).toBe(RUN_RECORD_VERSION,);
          },
        },),
        it({
          name: 'names the longest setup part when setup took longer than the command',
          fn: async () => {
            /**
             Summary line for a synthetic run whose tools setup was longest.
             */
            const line = buildRunSummaryLine({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 8, },
                sizeLine: '',
              },
              provider: 'gcloud',
              usage: syntheticUsage({
                machineCreateSeconds: 20,
                checkoutSeconds: 10,
                commandSeconds: 30,
                setupSeconds: 330,
                toolsSeconds: 300,
              },),
            },);
            expect(line,).toContain('longest setup part: tools 300.00 s',);
          },
        },),
        it({
          name: 'keeps the report lines off standard error when quiet while still saving the record',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-quiet-',),);
            /**
             Lines written to the stub stream.
             */
            const written: string[] = [];
            /**
             Built report of one synthetic run.
             */
            const built = buildRunReportFromUsage({
              created: {
                machineKind: 'virtual-machine',
                size: { vcpus: 4, },
                sizeLine: '',
              },
              job: {
                command: 'true',
                packageFolder: '.',
                repository: 'https://example.invalid/owner/repo.git',
              },
              provider: 'gcloud',
              status: 0,
              usage: syntheticUsage(),
            },);
            await emitRunReport({
              ...built,
              quiet: true,
              recordsDir: folder.path,
              stderr: {
                write: function writeLine(chunk: string,): boolean {
                  written.push(chunk,);
                  return true;
                },
              },
            },);
            expect(written,).toEqual([],);
            /**
             Job key of the saved record.
             */
            const key = jobKeyOf(built.record.job,);
            /**
             Saved record file contents.
             */
            const saved = JSON.parse(await readFile(
              join(
                folder.path,
                `${key}.json`,
              ),
              'utf8',
            ),) as { readonly records: readonly RunRecord[]; };
            expect(saved.records,).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: normalisedCommand.name,
      children: [
        it({
          name: 'removes full and short commit hashes and temporary machine names',
          fn: async () => {
            /**
             Full commit hash a command may mention.
             */
            const commit = 'a'.repeat(40,);
            /**
             Normalized command text.
             */
            const command = normalisedCommand({
              commit,
              temporaryNames: ['wt-e1a2b3c4',],
              words: ['git', 'show', commit, 'and', commit.slice(0, 7,), 'in', 'mvm-wt-e1a2b3c4',],
            },);
            expect(command,).not.toContain(commit,);
            expect(command,).not.toContain(commit.slice(0, 7,),);
            expect(command,).toContain(COMMIT_PLACEHOLDER,);
            expect(command,).toContain(MACHINE_PLACEHOLDER,);
            expect(command,).not.toContain('wt-e1a2b3c4',);
          },
        },),
        it({
          name: 'derives the same job key from the same repository, package folder and normalized command',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-job-',),);
            /**
             Checkout marker the job walk finds.
             */
            await mkdir(
              join(
                folder.path,
                'package',
                'mvm',
                'cli',
              ),
              { recursive: true, },
            );
            await writeFile(
              join(
                folder.path,
                '.git',
              ),
              'gitdir: elsewhere',
            );
            /**
             Job read from the nested package folder.
             */
            const job = await jobOfRun({
              cwd: join(
                folder.path,
                'package',
                'mvm',
                'cli',
              ),
              knownRemoteUrl: 'https://example.invalid/owner/repo.git',
              words: ['git', 'show', 'b'.repeat(40,),],
            },);
            expect(job.repository,).toBe('https://example.invalid/owner/repo.git',);
            expect(job.packageFolder,).toBe('package/mvm/cli',);
            expect(job.command,).toBe(`git show ${COMMIT_PLACEHOLDER}`,);
            expect(jobKeyOf(job,),).toBe(jobKeyOf(job,),);
            expect(jobKeyOf(job,),).not.toBe(jobKeyOf({ ...job, command: 'git status', },),);
          },
        },),
      ],
    },),
    describe({
      name: 'the --no-run-report option',
      children: [
        it({
          name: 'is read on run and run-commit and stays absent when not given',
          fn: async () => {
            /**
             Parsed run with the option.
             */
            const run = parseSync(
              parser,
              ['run', '--no-run-report', '--', 'true',],
            );
            expect(run.success,).toBe(true,);
            if (run.success)
              expect(run.value,).toMatchObject({ cmd: 'run', quietReport: true, words: ['true',], },);
            /**
             Parsed run-commit with the option.
             */
            const runCommit = parseSync(
              parser,
              ['run-commit', '--no-run-report', '--', 'true',],
            );
            expect(runCommit.success,).toBe(true,);
            if (runCommit.success)
              expect(runCommit.value,).toMatchObject({ cmd: 'runCommit', quietReport: true, words: ['true',], },);
            /**
             Parsed run without the option.
             */
            const plain = parseSync(
              parser,
              ['run', '--', 'true',],
            );
            expect(plain.success,).toBe(true,);
            if (plain.success)
              expect(plain.value,).not.toHaveProperty('quietReport',);
          },
        },),
      ],
    },),
    describe({
      name: saveRunRecord.name,
      children: [
        it({
          name: 'keeps only the newest records of each job and publishes a whole JSON file',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-run-records-',),);
            /**
             Job the saved records belong to.
             */
            const job = {
              command: 'true',
              packageFolder: '.',
              repository: 'https://example.invalid/owner/repo.git',
            };
            /**
             One more record than the bound the store keeps.
             */
            const count = RUN_RECORDS_KEPT_PER_JOB + 1;
            for (let index = 0; index < count; index += 1) {
              // oxlint-disable-next-line no-await-in-loop -- records of one job publish one after the other
              await saveRunRecord({
                dir: folder.path,
                record: {
                  commandSeconds: 1,
                  date: new Date(Date.UTC(2_026, 0, 1, 0, 0, index,),).toISOString(),
                  job,
                  kind: 'virtual-machine',
                  provider: 'gcloud',
                  setupSeconds: 1,
                  status: index,
                  usage: syntheticUsage(),
                  version: RUN_RECORD_VERSION,
                },
              },);
            }
            /**
             Whole record file the store published.
             */
            const saved = JSON.parse(await readFile(
              join(
                folder.path,
                `${jobKeyOf(job,)}.json`,
              ),
              'utf8',
            ),) as {
              readonly job: typeof job;
              readonly records: readonly RunRecord[];
              readonly version: number;
            };
            expect(saved.version,).toBe(RUN_RECORD_VERSION,);
            expect(saved.job,).toEqual(job,);
            expect(saved.records,).toHaveLength(RUN_RECORDS_KEPT_PER_JOB,);
            expect(saved.records[0]?.status,).toBe(count - 1,);
            expect(saved.records.at(-1,)?.status,).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
