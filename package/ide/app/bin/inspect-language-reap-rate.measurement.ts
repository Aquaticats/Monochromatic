/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// measurement for inspect-language-reap-rate.
import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import {
  join,
  sep
} from 'node:path';
import {
  cargoLanguageTestExecutable,
  NO_EXECUTABLE,
  NO_LEFTOVER_CHILDREN,
  reportedLeftoverChildren
} from './language-reap-records.ts';
import { pathExists } from './async-file-system.ts';
import {
  spawnProcess,
  type ProcessResult
} from './async-child-process.ts';
import { containerBounds } from './container-bounds.ts';
import { homedir } from 'node:os';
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
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The private root value.
 */
export const privateRoot: string = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
if (((process.env
  .usage_cache
  === undefined) || (process.env
    .usage_cache
    === ''))) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The disposable function.

 @returns The disposable result.

 @internal
 */
export async function disposable({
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
/**
 The cache value.
 */
export const cache: string = (await disposable({
  value: process.env
    .usage_cache,
  what: 'Target cache'
}));
/**
 The cargo home value.
 */
const cargoHome = ((process.env
  .usage_cargo
  !== undefined) && (process.env
    .usage_cargo
    !== '')) ? (await disposable({
      value: process.env
        .usage_cargo,
      what: 'Cargo home copy'
    })) : 'ide-cargo';
/**
 The runs value.
 */
export const runs: number = Number(process.env
  .usage_runs
  ?? VALUE_600);
/**
 The parallel value.
 */
export const parallel: number = Number(process.env
  .usage_parallel
  ?? 16);
/**
 The artifact value.
 */
export const artifact: string = (await mkdtemp(join(
  privateRoot,
  'ide-language-reap-rate-'
)));
/**
 The source value.
 */
export const source: string = join(
  artifact,
  'package'
);
/**
 The bounded function.

 @returns The bounded result.

 @internal
 */
export async function bounded({
  volumes,
  command
}: {
  readonly volumes: readonly string[];
  readonly command: readonly string[]
}): Promise<ProcessResult<string>> { return (await spawnProcess({
  program: 'podman',
  args: [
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
  options: {
    encoding: 'utf8',
    maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
      * BYTES_PER_KIBIBYTE
  }
})); }
/**
 The tests whose last step is "no child process is left": two servers that end by themselves, and one that must be killed.
 */
export const tests: readonly string[] = [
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
export const results: ReapResult[] = [];
/**
 The measure function.

 @param label - The label argument.

 @internal
 */
export async function measure(label: string): Promise< void > {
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
  if ((binary === NO_EXECUTABLE) || (binary === '')) throw new Error(`Cargo did not name the language test executable for ${  label}`);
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
      kinds[left === NO_LEFTOVER_CHILDREN ? 'other' : (left.includes("'Z'") ? 'zombie' : 'running')] += 1;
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
