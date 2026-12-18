#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Observe committed language-navigation regressions failing after guard removal in a disposable package copy.
// Guards: the window's reply checks (request identity, displayed text), repainting accepted hints and
// diagnostics, the popup staying above its line's virtual rows, virtual rows being over no character,
// dropping requests overtaken by a reload, a pointer hover answer never replacing the location list,
// closing surfaces whose text changed, dropping a waiting target on a later open, keeping
// outside-project files out of the history, the location list's accessible selection and names,
// explaining a refused launch, and the resting pointer explaining missing support once per file.
import {
  spawnProcess,
  type ProcessResult
} from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  relative,
  sep
} from 'node:path';
import { containerBounds } from './container-bounds.ts';
import { gpuArguments } from './gpu-arguments.ts';
import { ranOneTest } from './nextest-run-summary.ts';
import {
  cases,
  type Guard
} from './inspect-language-navigation-guards.cases.data.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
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
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Guard scratch root must exclude group and other permissions: ${  privateRoot}`);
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
 A private Cargo home copy keeps disposable builds off the shared volume's package-cache lock.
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
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-language-navigation-guard-'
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
console.log(`LANGUAGE_NAVIGATION_GUARD_ARTIFACT=${  artifact}`);


/**
 A container run recorded in `results.json` and echoed as one JSON line.
 */
type RunResult = {
  readonly name: string;
  readonly phase: string;
  readonly test: string;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
  readonly status: number | null;
  readonly accepted: boolean;
};

/**
 `text` with one occurrence of `before` replaced by `after`.





 @returns the edited text

 @throws when `before` occurs fewer than `occurrence` + 1 times
 
 @param text - source of the file to mutate
 
 @param before - anchor that the guard exists to protect; absence means the guard moved with its code
 
 @param after - replacement that removes the guard
 
 @param occurrence - zero-based match to replace, for anchors that repeat
 */
function replaceOne({
  text,
  before,
  after,
  occurrence = 0
}: {
  readonly text: string;
  readonly before: string;
  readonly after: string;
  readonly occurrence?: number;
}): string {
  /**
   The start value.
   */
  const start = (function findOccurrence(): number {
    /**
     The offset value.
     */
    let offset = 0;
    /**
     The position value.
     */
    let position = -1;
    for (let index = 0; index <= occurrence; index++) {
      position = text.indexOf(
        before,
        offset
      );
      if (position < 0) throw new Error(`Mutation source anchor is absent: ${  before}`);
      offset = position + before.length;
    }
    return position;
  })();
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
/**
 An optional comma-separated list reruns only the named guards.
 */
const only = ((process.env
  .usage_only
  === undefined) || (process.env
    .usage_only
    === '')) ? undefined : new Set((process.env
      .usage_only
      ?? '')
      .split(','));
/**
 The selected value.
 */
const selected = only ? cases.filter(function filterItem(item) {
  return only.has(item.name); 
}) : cases;
if (only && (selected.length !== only.size)) throw new Error(`Unknown guard name in: ${
   process.env
     .usage_only}`);
/**
 The results value.
 */
const results: RunResult[] = [];
/**
 The baselined value.
 */
const baselined = new Set();

/**
 Runs one command in the bounded build container over the disposable copy.

 @param command - program and arguments that run in the container's `/work` directory

 @returns the finished child process with its captured output
 */
async function podman(command: readonly string[]): Promise<ProcessResult<string>> {
  return (await spawnProcess({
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
      ...command,
    ],
    options: {
      encoding: 'utf8',
      maxBuffer: 16 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
}
/**
 The window tests start the scripted server from beside the test binary; no mutation touches it.
 */
const server = (await podman([
  'cargo',
  'build',
  '--offline',
  '--bin',
  'ide-scripted-lsp'
]));
(await writeFile(
  join(
    artifact,
    'scripted-server-build.log'
  ),
  (server.stdout ?? '') + (server.stderr ?? '')
));
if (server.error) throw server.error;
if (server.status !== 0) throw new Error(`Cannot build the scripted server; inspect ${  artifact}`);

/**
 Runs one guard test in the disposable copy, records the result, and stops the script when it is not the expected one.



 @throws when the run is not the expected result
 
 @param item - guard whose test runs
 
 @param phase - baseline (unmodified), removed (guard removed, must fail), or restored (must pass again)
 */
async function run({
  item,
  phase
}: {
  readonly item: Guard;
  readonly phase: string;
}): Promise< void > {
  /**
   The result value.
   */
  const result = (await podman([
    'cargo',
    'nextest',
    'run',
    '--offline',
    '--bin',
    'monochromatic-ide',
    '--filter-expr',
    `test(=${  item.test  })`
  ]));
  /**
   The output value.
   */
  const output = (result.stdout ?? '') + (result.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `${item.name  }-${
         phase
         }.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  /**
   The failed as expected value.
   */
  const failedAsExpected = (result.status !== 0) && output.includes(item.test)
    && output.includes(item.failure);
  /**
   The passed as expected value.
   */
  const passedAsExpected = (result.status === 0) && output.includes(item.test)
    && ranOneTest(output);
  /**
   The accepted value.
   */
  const accepted = phase === 'removed' ? failedAsExpected : passedAsExpected;
  results.push({
    name: item.name,
    phase,
    test: item.test,
    status: result.status,
    accepted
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
  if (!accepted) throw new Error(`Unexpected ${  phase  } result for ${  item.name  }; inspect ${  artifact}`);
  console.log(
    JSON.stringify(results.at(-1)),
  );
}
for (const item of selected) {
  // A restored run of an earlier case is already this test's unmodified baseline.
  if (!baselined.has(item.test)) {
    (await run({
      item,
      phase: 'baseline'
    }));
    baselined.add(item.test);
  }
  /**
   The path value.
   */
  const path = join(
    source,
    item.file
  );
  /**
   The original value.
   */
  const original = (await readFile(
    path,
    'utf8'
  ));
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose](): Promise<void> {
        (await writeFile(
          path,
          original
        )); 
      }
    };

    /**
     The changed value.
     */
    const changed = replaceOne({
      text: original,
      before: item.before,
      after: item.after,
      ...(item.occurrence === undefined ? {} : { occurrence: item.occurrence })
    });
    if (changed === original) throw new Error(`Mutation did not change ${  item.file}`);
    (await writeFile(
      path,
      changed
    ));
    (await run({
      item,
      phase: 'removed'
    }));
  
  }
  (await run({
    item,
    phase: 'restored'
  }));
}
console.log(`Language navigation guard controls passed: ${  artifact  } (${  selected.length  } of ${  cases.length  } guards)`);
/* oxlint-enable eslint/no-await-in-loop */
