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

/**
 The VALUE_20 value used by this script.
 */
const VALUE_20 = 20;
/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The VALUE_60 value used by this script.
 */
const VALUE_60 = 60;
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_5_000 value used by this script.
 */
const VALUE_5_000 = 5_000;
/**
 The MILLISECONDS_PER_SECOND value used by this script.
 */
const MILLISECONDS_PER_SECOND = 1_000;
/**
 The VALUE_30 value used by this script.
 */
const VALUE_30 = 30;

/**
 The options of one stress run, from the command line.
 */
type Options = {
  readonly filter: string;
  /**
   Iterations each copy runs one after the other (`--stress-count`).
   */
  readonly count: number;
  /**
   Nextest invocations that run at the same time in the container.
   */
  readonly copies: number;
  /**
   Retries per test (`--retries`); the run proves the harness shows a pass after retry as FLAKY.
   */
  readonly retries: number;
  /**
   Test processes each copy runs at once (`--test-threads`).
   */
  readonly threads: number;
  /**
   Longest wall time of the whole run, after which the container is removed.
   */
  readonly deadlineMinutes: number;
};

/**
 The usage value.
 */
const usage = `Usage: node bin/stress-native.ts --filter <nextest filter expression> [--count 20] [--copies 4] [--retries 0] [--threads 2] [--deadline-minutes 60]
  --filter    nextest filter expression, for example 'test(rows_arriving_in_view)'; every selected test runs in each copy
  --count     iterations per copy, run one after the other
  --copies    concurrent nextest invocations in the 2-CPU container (each runs its tests in separate processes)
  --retries   nextest retries per test, 0 by default
  --threads   test processes each copy runs at once, 2 by default; copies times threads processes share 2 CPUs
  --deadline-minutes  the container is removed after this long, whatever has finished
The run never uses more than 2 CPUs and 2 GiB of memory, apart from the one build.`;

/**
 Read the command line.
 
 
 @returns The options with their defaults.
 
 @throws When an option is unknown, repeated without a value, or not a whole number where one is required.
 
 @param argv - arguments after the script name.
 */
function parse(argv: readonly string[]): Options {
  /**
   The values value.
   */
  const values = new Map<string, string>();
  for (let index = 0; index < argv.length; index += 2) {
    /**
     The name value.
     */
    const name = argv[index];
    /**
     The value value.
     */
    const value = argv[index + 1];
    if ((!name?.startsWith('--')) || (value === undefined)) {
      throw new Error(`Unreadable argument ${name ?? ''}.\n${usage}`);
    }
    values.set(
      name.slice(2),
      value
    );
  }
  /**
   The known value.
   */
  const known = new Set([
    'filter',
    'count',
    'copies',
    'retries',
    'threads',
    'deadline-minutes'
  ]);
  for (const name of values.keys()) {
    if (!known.has(name)) {
      throw new Error(`Unknown option --${name}.\n${usage}`);
    }
  }
  /**
   The whole function.
  
   @param name - The name argument.
  
   @param fallback - The fallback argument.
  
   @returns The whole result.
   */
  function whole(
    name: string,
    fallback: number
  ): number {
    /**
     The text value.
     */
    const text = values.get(name);
    if (text === undefined) {
      return fallback;
    }
    if (!/^[0-9]{1,6}$/u.test(text)) {
      throw new Error(`--${name} is "${text}", which is not a whole number.\n${usage}`);
    }
    return Number(text);
  }
  /**
   The filter value.
   */
  const filter = values.get('filter');
  if ((filter === undefined) || (filter === '')) {
    throw new Error(`--filter is required.\n${usage}`);
  }
  return {
    filter,
    count: Math.max(
      1,
      whole(
        'count',
        VALUE_20
      )
    ),
    copies: Math.max(
      1,
      whole(
        'copies',
        VALUE_4
      )
    ),
    retries: whole(
      'retries',
      0
    ),
    threads: Math.max(
      1,
      whole(
        'threads',
        2
      )
    ),
    deadlineMinutes: Math.max(
      1,
      whole(
        'deadline-minutes',
        VALUE_60
      )
    ),
  };
}

/**
 The options value.
 */
const options = parse(process.argv
  .slice(2));
/**
 The limits value.
 */
const limits = containerBounds();
console.error(limits.summary);
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
(await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: 0o700
  }
));
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) {
  throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
}
/**
 The logs value.
 */
const logs = (await mkdtemp(join(
  privateRoot,
  'stress-'
)));
/**
 The name value.
 */
const name = `ide-stress-${  process.pid}`;
/**
 The build name value.
 */
const buildName = `ide-stress-build-${  process.pid}`;
/**
 Bound of the container that runs the tests: starving the tests themselves is the only load the tool makes.
 */
const runBound = [
  '--memory=2g',
  '--cpus=2',
  '--pids-limit=2048',
  '--ulimit',
  'nofile=4096:4096',
  ...diskWeightArguments()
];
/**
 The image value.
 */
const image = 'localhost/monochromatic/ide';
/**
 The package directory value.
 */
const packageDirectory = resolve('.');
/**
 The root clippy config value.
 */
const rootClippyConfig = resolve(
  packageDirectory,
  '../../../clippy.toml'
);

/**
 The podman function.

 @param args - The args argument.

 @param inherit - The inherit argument.

 @returns The podman result.
 */
async function podman(
  args: readonly string[],
  inherit = false
) { return (await spawnProcess(
  'podman',
  args,
  {
    encoding: 'utf8',
    stdio: inherit ? 'inherit' : [
      'ignore',
      'pipe',
      'pipe'
    ],
    maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
      * BYTES_PER_KIBIBYTE
  }
)); }

/**
 Remove both containers; safe to call twice.
 */
async function cleanUp(): Promise<void> {
  (await podman([
    'rm',
    '--force',
    '--time',
    '0',
    name
  ]));
  (await podman([
    'rm',
    '--force',
    '--time',
    '0',
    buildName
  ]));
}
registerStopHandlers(cleanUp);

/**
 The video memory of the largest card, read from sysfs, or nothing when no card reports it.
 
 @returns The videoMemory result.
 */
async function videoMemory(): Promise< {
  readonly used: number;
  readonly total: number
} | undefined > {
  /**
   The best value.
   */
  let best: {
    readonly used: number;
    readonly total: number
  } | undefined;
  for (const card of (await readdir('/sys/class/drm'))
    .filter(function filterEntry(entry) { return /^card[0-9]+$/u.test(entry); })) {
    try {
      /**
       The total value.
       */
      const total = Number((await readFile(
        `/sys/class/drm/${card}/device/mem_info_vram_total`,
        'utf8'
      )));
      /**
       The used value.
       */
      const used = Number((await readFile(
        `/sys/class/drm/${card}/device/mem_info_vram_used`,
        'utf8'
      )));
      if ((best === undefined) || (total > best.total)) {
        best = {
          used,
          total
        };
      }
    } catch (error) {
      // A card without the counters is not the one the tests render on.
    }
  }
  return best;
}

/**
 Peak video memory and load average seen while sampling, so a failure can be read against the pressure it met.
 */
const pressure = {
  vramPeak: 0,
  vramTotal: 0,
  loadPeak: 0,
  samples: 0
};
/**
 The sample function.
 */
async function sample(): Promise<void> {
  /**
   The memory value.
   */
  const memory = (await videoMemory());
  if (memory !== undefined) {
    pressure.vramPeak = Math.max(
      pressure.vramPeak,
      memory.used
    );
    pressure.vramTotal = memory.total;
  }
  pressure.loadPeak = Math.max(
    pressure.loadPeak,
    loadavg()[0] ?? 0
  );
  pressure.samples += 1;
}

/**
 Run one command in a container and wait for it; output goes to `logFile`.
 
@param container - The container argument.
 
@param command - The command argument.
 
@param logFile - The logFile argument.
 
 @returns The execute result.
 */
function execute(
  container: string,
  command: readonly string[],
  logFile: string
): Promise<number> { return new Promise(function doneCallback(_resolve) {
  /**
   The child value.
   */
  const child = spawn(
    'podman',
    [
      'exec',
      ...limits.environmentArguments,
      container,
      ...command
    ],
    { stdio: [
      'ignore',
      'pipe',
      'pipe'
    ] }
  );
/**
   The log grows while the run goes on, so its progress can be read from outside.
   */
  const log = createWriteStream(logFile);
  child.stdout
    .pipe(
    log,
    { end: false }
    );
  child.stderr
    .pipe(
    log,
    { end: false }
    );
  child.on(
    'close',
    function statusCallback(status) {
      log.end(function endValue() {
        _resolve(status ?? 1); 
      });
    }
  );
}); }

/**
 Start a detached container that sleeps until the deadline; builds and tests run in it through `podman exec`.
 
@param container - The container argument.
 
@param bound - The bound argument.
 */
async function startContainer(
  container: string,
  bound: readonly string[]
): Promise<void> {
  /**
   The started value.
   */
  const started = (await podman([
    'run',
    '--detach',
    '--rm',
    '--network=none',
    '--name',
    container,
    ...gpuArguments,
    ...bound,
    '--security-opt',
    'label=disable',
    '--volume',
    `${packageDirectory  }:/work`,
    '--volume',
    'ide-cargo:/cargo',
    '--volume',
    `${rootClippyConfig  }:/clippy-conf/clippy.toml:ro`,
    '--env',
    'CLIPPY_CONF_DIR=/clippy-conf',
    '--workdir',
    '/work',
    ...limits.environmentArguments,
    '--env',
    'SLINT_EMIT_DEBUG_INFO=1',
    '--env',
    'HELIX_RUNTIME=/work/target/debug/runtime',
    image,
    'sleep',
    String(options.deadlineMinutes * VALUE_60),
  ]));
  if (started.status !== 0) {
    throw new Error(`Could not start the container: ${  started.stderr}`);
  }
}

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
