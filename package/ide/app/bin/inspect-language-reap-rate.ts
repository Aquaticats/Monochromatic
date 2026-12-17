#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Measure how often a Language lifetime test finds a server process left behind (running or as a zombie)
// after the worker handle was dropped, with the worker's reaping step and with the fixed pause it replaced.
// Everything runs in a disposable package copy. Each measurement starts RUNS test processes, PARALLEL at a
// time, inside one container bounded by bin/container-bounds.ts's shared computed share of the host (or the
// caller's IDE_CONTAINER_* values) with no network; the parallel processes share the container's CPUs, which
// is the contention that makes a killed process slow to end.
// The two variants alternate for ROUNDS rounds, so a change in machine load during the task reaches both.
// Compare rounds with each other before comparing variants: on a machine whose disk stalls, one round
// differed from the next by more than the variants did.
import {
  spawnProcess,
  type ProcessResult
} from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { homedir } from 'node:os';
import {
  join,
  relative,
  sep
} from 'node:path';
import { containerBounds } from './container-bounds.ts';
import {
  cargoLanguageTestExecutable,
  reportedLeftoverChildren
} from './language-reap-records.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_600 value used by this script.
 */
const VALUE_600 = 600;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_MINUS_7 value used by this script.
 */
const VALUE_MINUS_7 = -7;

/**
 The bound of every container this script starts: the shared computed share of the host, or the caller's IDE_CONTAINER_* values.
 */
const containerLimits = containerBounds();

/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The disposable function.

 @returns The disposable result.
 */
async function disposable({
  value,
  what
}: {
  readonly value: string;
  readonly what: string
}): Promise< string > {
  /**
   The resolved value.
   */
  const resolved = (await realpath(value));
  if ((!resolved.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(resolved))
    .isDirectory())) throw new Error(`${what  } must be a disposable directory below ${
       privateRoot}`);
  return resolved;
}
if (!process.env
  .usage_cache) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
const cache = (await disposable({
  value: process.env
    .usage_cache,
  what: 'Target cache'
}));
/**
 The cargo home value.
 */
const cargoHome = process.env
  .usage_cargo ? (await disposable({
    value: process.env
      .usage_cargo,
    what: 'Cargo home copy'
  })) : 'ide-cargo';
/**
 The runs value.
 */
const runs = Number(process.env
  .usage_runs
  ?? VALUE_600);
/**
 The parallel value.
 */
const parallel = Number(process.env
  .usage_parallel
  ?? 16);
/**
 The rounds value.
 */
const rounds = Number(process.env
  .usage_rounds
  ?? 2);
if (![
  runs,
  parallel,
  rounds
].every(function everyValue(value) { return Number.isInteger(value) && (value >= 1); })) throw new Error('runs, parallel, and rounds must be positive whole numbers');
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-language-reap-rate-'
)));
/**
 The source value.
 */
const source = join(
  artifact,
  'package'
);
/**
 The origin value.
 */
const origin = process.cwd();
(await cp(
  origin,
  source,
  {
    recursive: true,
    filter: function filterPath(path) { return ![
      'target',
      '.git',
      'node_modules'
    ].includes(relative(
      origin,
      path
    )
      .split(sep)[0]
      ?? ''); }
  }
));
(await mkdir(
  join(
    source,
    'target'
  ),
  { recursive: true }
));
console.log(`LANGUAGE_REAP_RATE_ARTIFACT=${  artifact}`);

/**
 The bounded function.

 @returns The bounded result.
 */
async function bounded({
  volumes,
  command
}: {
  readonly volumes: readonly string[];
  readonly command: readonly string[]
}): Promise<ProcessResult<string>> { return (await spawnProcess(
  'podman',
  [
    'run',
    '--rm',
    '--network=none',
    ...containerLimits.limitArguments,
    '--security-opt',
    'label=disable',
    '--volume',
    `${source  }:/work`,
    '--volume',
    `${cache  }:/work/target`,
    ...volumes,
    '--workdir',
    '/work',
    ...containerLimits.environmentArguments,
    '--env',
    'HELIX_RUNTIME=/work/target/debug/runtime',
    'localhost/monochromatic/ide',
    ...command,
  ],
  {
    encoding: 'utf8',
    maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
      * BYTES_PER_KIBIBYTE
  }
)); }
/**
 The tests whose last step is "no child process is left": two servers that end by themselves, and one that must be killed.
 */
const tests = [
  'lifecycle::shutdown::dropping_the_worker_leaves_no_child_process',
  'lifecycle::shutdown::server_that_ignores_exit_is_killed_and_reaped_before_the_drop_returns'
];
/**
 The ReapResult type.
 */
type ReapResult = {
  readonly label: string;
  readonly test: string;
  readonly runs: number;
  readonly parallel: number;
  readonly zombie: number;
  readonly running: number;
  readonly other: number;
  readonly ioPressure: string
};
/**
 The results value.
 */
const results: ReapResult[] = [];
/**
 The measure function.

 @param label - The label argument.
 */
async function measure(label: string): Promise< void > {
  /**
   The build value.
   */
  const build = (await bounded({
    volumes: [
      '--volume',
      `${cargoHome  }:/cargo`
    ],
    command: [
      'cargo',
      'test',
      '--offline',
      '--no-default-features',
      '--test',
      'language',
      '--no-run'
    ]
  }));
  (await writeFile(
    join(
      artifact,
      `${label  }-build.log`
    ),
    (build.stdout ?? '') + (build.stderr ?? '')
  ));
  if (build.status !== 0) throw new Error(`The test binary did not build for ${  label
     }; inspect ${
     artifact}`);
/**
   Cargo names the executable it just built in its last "Executable" line.
   */
  const binary = cargoLanguageTestExecutable(build.stderr ?? '');
  if (!binary) throw new Error(`Cargo did not name the language test executable for ${  label}`);
  for (const test of tests) {
    /**
     The out value.
     */
    const out = join(
      artifact,
      `${label  }-${
         test.split('::')[1]}`
    );
    (await mkdir(
      join(
        out,
        'runs'
      ),
      { recursive: true }
    ));
/**
     xargs replaces {} with the run number; a failed run leaves a marker beside its log.
     */
    const one = `/work/${  binary
       } ${
       test
       } --exact --nocapture > /out/runs/{}.log 2>&1 || touch /out/runs/{}.failed`;
    /**
     The loop value.
     */
    const loop = (await bounded({
      volumes: [
        '--volume',
        `${out  }:/out`
      ],
      command: [
        'bash',
        '-c',
        `seq ${  runs
           } | xargs --max-procs=${
           parallel
           } -I{} bash -c '${
           one
           }'`
      ]
    }));
    if (loop.error) throw loop.error;
    /**
     The failed value.
     */
    const failed = (await readdir(join(
      out,
      'runs'
    )))
      .filter(function filterName(name) { return name.endsWith('.failed'); })
      .map(function mapName(name) { return name.slice(
        0,
        VALUE_MINUS_7
      ); });
/**
     What a failed run left behind decides who can do something about it:
     - zombie: the process ended and nobody collected it, which is the worker's reaping;
     - running: the kernel had not ended the killed process when the test stopped waiting (state D or R);
     - other: no leftover child, for example a server that was not ready in time under the load.
     */
    const kinds = {
      zombie: 0,
      running: 0,
      other: 0
    };
    for (const run of failed) {
      /**
       The left value.
       */
      const left = reportedLeftoverChildren((await readFile(
        join(
          out,
          'runs',
          `${run  }.log`
        ),
        'utf8'
      )));
      kinds[left === undefined ? 'other' : (left.includes("'Z'") ? 'zombie' : 'running')] += 1;
    }
/**
     Machine-wide I/O pressure when the loop ended: stalls there keep a killed process from ending.
     */
    const pressure = (await pathExists('/proc/pressure/io')) ? (await readFile(
      '/proc/pressure/io',
      'utf8'
    ))
      .split('\n')[0]
      ?? '' : 'unavailable';
    results.push({
      label,
      test,
      runs,
      parallel,
      ...kinds,
      ioPressure: pressure
    });
    (await writeFile(
      join(
        artifact,
        'results.json'
      ),
      JSON.stringify(
        results,
        null,
        2
      )
    ));
    console.log(
      JSON.stringify(results.at(-1)),
    );
  }
}
/**
 The replaceOne function.

 @returns The replaceOne result.
 */
function replaceOne({
  text,
  before,
  after
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string
}): string {
  /**
   The start value.
   */
  const start = text.indexOf(before);
  if (start === (-1)) throw new Error(`Mutation source anchor is absent: ${  before}`);
  if (text.includes(
    before,
    start + before.length
  )) throw new Error(`Mutation source anchor is ambiguous: ${  before}`);
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
/**
 The shutdown as it was: a fixed 50 ms pause inside the worker's runtime, and no reaping after it.
 */
const worker = join(
  source,
  'src/language/worker.rs'
);
/**
 The current value.
 */
const current = (await readFile(
  worker,
  'utf8'
));
/**
 The former value.
 */
const former = replaceOne({
  text: replaceOne({
    text: current,
    before: '            drop(runtime);\n            reap::finish(REAP_GRACE);\n',
    after: ''
  }),
  before: '        drop(self.session);\n        drop(self.registry);\n    }',
  after: '        drop(self.session);\n        drop(self.registry);\n        tokio::time::sleep(Duration::from_millis(50)).await;\n    }',
});
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose]() {
      (await writeFile(
        worker,
        current
      )); 
    }
  };

  for (let round = 1; round <= rounds; round += 1) {
    (await writeFile(
      worker,
      current
    ));
    (await measure(`reaping-${  round}`));
    (await writeFile(
      worker,
      former
    ));
    (await measure(`fixed-pause-${  round}`));
  }

}
/**
 The total function.

 @returns The total result.
 */
function total({
  prefix,
  test,
  kind
}: {
  readonly prefix: string;
  readonly test: string;
  readonly kind: 'zombie' | 'running' | 'other'
}): number {
  return results.filter(function filterItem(item) {
    return item.label
      .startsWith(prefix)
      && (item.test === test);
  })
    .reduce(
    function reduceSum(
      sum,
      item
    ) { return sum + item[kind]; },
    0
    );
}
for (const test of tests) {
  for (const variant of [
    'fixed-pause',
    'reaping'
  ]) console.log(`${test
     } with ${
     variant
     }, of ${
     runs
      * rounds
     } runs: ${
     ([
      'zombie',
      'running',
      'other'
    ] as const).map(function mapKind(kind) { return `${total({
      prefix: variant,
      test,
      kind
    })  } ${  kind}`; })
       .join(', ')}`);
}
console.log(`Language reap rates: ${  join(
  artifact,
  'results.json'
)}`);
/* oxlint-enable eslint/no-await-in-loop */
