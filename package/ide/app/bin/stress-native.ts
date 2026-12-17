/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable eslint/no-await-in-loop -- The runner starts containers and samples pressure in step order, each step waiting for the one before. */
// Run a filtered set of the IDE's native tests many times at once on two starved CPUs and count failures per test.
// What: builds the test binary once in a container with the normal build bound, then starts a second GPU container
// that is limited to 2 CPUs and 2 GiB of memory, runs several `cargo nextest run --stress-count` invocations inside it
// at the same time (each test is its own process, as in `test:native`), and prints for every test how often it passed,
// was flaky (passed after a retry) and failed, with the first failure's panic text and the log files.
// Why: the native flakes appear only when tests contend for CPU and the GPU; the tests contend with each other inside
// the 2-CPU cap, so the run never loads the machine it runs on, and a rate means nothing without the runs behind it.
// A filtered `test:native` runs one test at a time (it passes --no-capture), which is why this tool exists.
// The pure helpers are tested in stress-native-report.test.ts; the containers are the only side effects.

import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { createWriteStream } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  stat
} from 'node:fs/promises';
import {
  homedir,
  loadavg
} from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import {
  containerBounds,
  diskWeightArguments
} from './container-bounds.ts';
import { gpuArguments } from './gpu-arguments.ts';
import {
  summarize,
  type Tally
} from './stress-native-report.ts';
import { registerStopHandlers } from './stress-native-signals.ts';
import { VALUE_5_000, options, MILLISECONDS_PER_SECOND, VALUE_30 } from './stress-native.options.ts';
import { cleanUp, startContainer, buildName, limits, execute, logs, podman, name, runBound, sample, pressure } from './stress-native.containers.ts';


{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose]() {

      (await cleanUp());

    }
  };

  // One build of the test binary and the scripted language server, with the normal build bound (the only run that may
  // use more than 2 CPUs), so the copies below only run it.
  (await startContainer(
    buildName,
    limits.limitArguments
  ));
  for (const build of [
    [
      'cargo',
      'build',
      '--bin',
      'ide-scripted-lsp'
    ],
    [
      'cargo',
      'nextest',
      'run',
      '--bin',
      'monochromatic-ide',
      '--no-run'
    ]
  ]) {
    /**
     The status value.
     */
    const status = await execute(
      buildName,
      build,
      join(
        logs,
        'build.log'
      )
    );
    if (status !== 0) {
      process.stderr
        .write((await readFile(join(
          logs,
          'build.log'
        ))));
      throw new Error(`The build failed: ${  build.join(' ')}`);
    }
  }
  (await podman([
    'rm',
    '--force',
    '--time',
    '0',
    buildName
  ]));
  (await startContainer(
    name,
    runBound
  ));
  console.error('Run bound: 2 CPUs, 2g memory, 2048 processes; tests contend with each other, nothing else loads the host');
  /**
   The began value.
   */
  const began = Date.now();
  (await sample());
  /**
   The sampler value.
   */
  const sampler = setInterval(
    function sampleTick() { void sample(); },
    VALUE_5_000
  );
  /**
   The runs value.
   */
  const runs = Array.from(
    { length: options.copies },
    function _Callback(
      _,
      copy
    ) { return execute(
      name,
      [
        'cargo',
        'nextest',
        'run',
        '--bin',
        'monochromatic-ide',
        '--filter-expr',
        options.filter,
        '--no-fail-fast',
        '--stress-count',
        String(options.count),
        '--retries',
        String(options.retries),
        '--test-threads',
        String(options.threads),
        '--status-level',
        'pass',
        '--final-status-level',
        'none',
        '--failure-output',
        'immediate',
      ],
      join(
        logs,
        `copy-${copy}.log`
      )
    ); }
  );
  await Promise.all(runs);
  clearInterval(sampler);
  (await sample());
  /**
   The tally value.
   */
  const tally: Tally = summarize(
    await Promise.all(Array.from(
      { length: options.copies },
      async function _Callback(
        _,
        copy
      ) { return (await readFile(
        join(
          logs,
          `copy-${copy}.log`
        ),
        'utf8'
      )); }
    )),
  );
  console.log(`Stress run: filter ${options.filter}, ${options.copies} copies x ${options.count} iterations, 2 CPUs, retries ${options.retries}, threads ${options.threads} per copy, ${Math.round((Date.now() - began) / MILLISECONDS_PER_SECOND)} s`);
  console.log(`Logs: ${logs}`);
  console.log(`Pressure: video memory peak ${(pressure.vramPeak / (2
    ** VALUE_30)).toFixed(2)} of ${(pressure.vramTotal / (2
      ** VALUE_30)).toFixed(2)} GiB (all programs), load average peak ${pressure.loadPeak
        .toFixed(1)}, ${pressure.samples} samples`);
  console.log(tally.report);
  process.exitCode = tally.failures > 0 ? 1 : 0;

}
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
