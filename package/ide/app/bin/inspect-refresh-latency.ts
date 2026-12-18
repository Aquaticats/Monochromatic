#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Time external writes until they reach the tree rows and the displayed source, in a disposable package copy.
// Optional `package` measures another crate directory instead, with this checkout's latency test injected,
// so a polling build and a watching build run the identical fixture, trial gaps, and container bounds.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { spawnProcess } from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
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
import { gpuArguments } from './gpu-arguments.ts';
import { isLowercaseTestNamePart } from './test-name-part.ts';

/**
 Assert a parsed latency row.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertLatencyRow(value: unknown): value is LatencyRow {
  return isJsonObject(value) && ((typeof value.case) === 'string');
}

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
if (((process.env
  .usage_cache
  === undefined) || (process.env
    .usage_cache
    === ''))) throw new Error('Provide the disposable Cargo target-cache directory');
/**
 The cache value.
 */
const cache = (await realpath(process.env
  .usage_cache));
if ((!cache.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cache))
  .isDirectory())) throw new Error(`Target cache must be a disposable directory below ${  privateRoot}`);
/**
 The cargo home value.
 */
const cargoHomeOption = process.env
  .usage_cargo;
/**
 The cargo home value.
 */
const cargoHome = ((cargoHomeOption !== undefined) && (cargoHomeOption !== ''))
  ? (await realpath(cargoHomeOption))
  : 'ide-cargo';
if ((cargoHome !== 'ide-cargo') && ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
  .isDirectory()))) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
/**
 The runs value.
 */
const runs = Number(process.env
  .usage_runs
  ?? '3');
if ((!Number.isInteger(runs)) || (runs < 1)) throw new Error('runs must be a positive integer');
/**
 Another package directory, for example `git archive` of an older commit, measured with this checkout's test.
 */
const other = ((process.env
  .usage_package
  !== undefined) && (process.env
    .usage_package
    !== '')) ? (await realpath(process.env
      .usage_package)) : undefined;
if ((other !== undefined) && ((!other.startsWith((await realpath(privateRoot)) + sep)) || (!(await pathExists(join(
  other,
  'Cargo.toml'
)))))) throw new Error(`Package copy must be a crate directory below ${  privateRoot}`);
/**
 Name part of the ignored native measurement tests to run; other measurements print their own JSON lines.
 */
const filter = process.env
  .usage_filter
  ?? 'refresh_latency';
if (!isLowercaseTestNamePart(filter)) throw new Error('filter must be a test name part of lowercase letters and underscores');
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-refresh-latency-'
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
/**
 The test file value.
 */
const testFile = 'src/native/refresh_latency_tests.rs';
if (other !== undefined) {
  (await cp(
    other,
    source,
    {
      recursive: true,
      filter: function filterPath(path) { return ![
        'target',
        '.git',
        'node_modules'
      ].includes(relative(
        other,
        path
      )
        .split(sep)[0]
        ?? ''); }
    }
  ));
  (await cp(
    join(
      origin,
      testFile
    ),
    join(
      source,
      testFile
    )
  ));
  /**
   The native path value.
   */
  const nativePath = join(
    source,
    'src/native.rs'
  );
  /**
   The native value.
   */
  const native = (await readFile(
    nativePath,
    'utf8'
  ));
  if (!native.includes('mod refresh_latency_tests;')) {
    /**
     The anchor value.
     */
    const anchor = '#[cfg(test)]\nmod pointer_tests;\n';
    if (!native.includes(anchor)) throw new Error(`Cannot find the test-module anchor in ${  nativePath}`);
    (await writeFile(
      nativePath,
      native.replace(
        anchor,
        `${anchor  }#[cfg(test)]\nmod refresh_latency_tests;\n`
      )
    ));
  }
} else {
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
}
(await mkdir(
  join(
    source,
    'target'
  ),
  { recursive: true }
));
console.log(`REFRESH_LATENCY_ARTIFACT=${  artifact
   }${(other !== undefined) ? ` (package ${  other  })` : ' (working tree)'}`);

/**
 The results value.
 */
type LatencyRow = {
  readonly case: string;
  readonly expanded: boolean;
  readonly median_ms?: number;
  readonly p90_ms: number;
  readonly max_ms: number
};
/**
 The measured latency rows.
 */
const results: (LatencyRow & { readonly run: number })[] = [];
for (let run = 1; run <= runs; run++) {
  /**
   The result value.
   */
  const result = (await spawnProcess({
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
      '--volume',
      `${cargoHome  }:/cargo`,
      '--workdir',
      '/work',
      ...containerLimits.environmentArguments,
      '--env',
      'SLINT_EMIT_DEBUG_INFO=1',
      ...gpuArguments,
      '--env',
      'HELIX_RUNTIME=/work/target/debug/runtime',
      'localhost/monochromatic/ide',
      'cargo',
      'nextest',
      'run',
      '--offline',
      '--bin',
      'monochromatic-ide',
      '--run-ignored',
      'only',
      '--no-capture',
      '--filter-expr',
      `test(${  filter  })`,
    ],
    options: {
      encoding: 'utf8',
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  /**
   The output value.
   */
  const output = (result.stdout ?? '') + (result.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `run-${  run  }.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`Latency run ${  run  } failed; inspect ${  join(
    artifact,
    `run-${  run  }.log`
  )}`);
  for (const line of output.split('\n')) {
    if (line.startsWith('{"case":')) results.push({
      run,
      ...parseJsonAs({
        text: line,
        guard: assertLatencyRow
      })
    });
  }
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      {
        package: other ?? origin,
        filter,
        results
      },
      null,
      2
    )
  ));
  for (const item of results.filter(function filterEntry(entry) {
    return entry.run === run; 
  })) {
    if (item.median_ms === undefined) console.log(JSON.stringify(item));
    else console.log([
      run,
      item.case,
      `expanded=${  item.expanded}`,
      `median=${  item.median_ms}`,
      `p90=${  item.p90_ms}`,
      `max=${  item.max_ms}`
    ].join(' '));
  }
}
console.log(`Refresh latency results: ${  join(
  artifact,
  'results.json'
)}`);
/* oxlint-enable eslint/no-await-in-loop */
