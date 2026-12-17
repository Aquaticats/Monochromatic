#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Observe committed source-view reading regressions failing after guard removal in a disposable package copy.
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
import { homedir } from 'node:os';
import {
  join,
  relative,
  sep
} from 'node:path';
import { containerBounds } from './container-bounds.ts';
import { gpuArguments } from './gpu-arguments.ts';
import { ranOneTest } from './nextest-run-summary.ts';
import { cases, type Guard } from './inspect-source-guards.cases.data.ts';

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
if (!process.env
  .usage_cache) throw new Error('Provide the disposable Cargo target-cache directory');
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
let cargoHome = 'ide-cargo';
if (process.env
  .usage_cargo) {
  cargoHome = (await realpath(process.env
    .usage_cargo));
  if ((!cargoHome.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(cargoHome))
    .isDirectory())) throw new Error(`Cargo home copy must be a disposable directory below ${  privateRoot}`);
}
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-source-guard-'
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
console.log(`SOURCE_GUARD_ARTIFACT=${  artifact}`);



/**
 A container run recorded in `results.json` and echoed as one JSON line.
 */
type RunResult = {
  readonly name: string;
  readonly phase: string;
  readonly test: string;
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
  readonly occurrence?: number | undefined;
}): string {
  /**
   The offset value.
   */
  let offset = 0;
  /**
   The start value.
   */
  let start = -1;
  for (let index = 0; index <= occurrence; index++) {
    start = text.indexOf(
      before,
      offset
    );
    if (start < 0) throw new Error(`Mutation source anchor is absent: ${  before}`);
    offset = start + before.length;
  }
  return text.slice(
    0,
    start
  ) + after
    + text.slice(start + before.length);
}
/**
 An optional comma-separated list reruns only the named guards, for example after adding one.
 */
const only = process.env
  .usage_only ? new Set(process.env
    .usage_only
    .split(',')) : undefined;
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
const baselined = new Set<string>();

/**
 Runs one guard test in the disposable copy, records the result, and stops the script when it is not the expected one.



 @throws when the guard names no test kind or the run is not the expected result
 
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
  if ((!item.native) && (!item.lib)
    && (item.integration === undefined)) throw new Error(`Guard ${item.name} names no native, library, or integration test`);
/**
   A case names a native test, a unit test of the library (`lib`), or an integration test file.
   */
  let command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    '--test',
    item.integration ?? '',
    item.test,
    '--',
    '--nocapture'
  ];
  if (item.native) command = [
    'cargo',
    'nextest',
    'run',
    '--offline',
    '--bin',
    'monochromatic-ide',
    '--filter-expr',
    `test(${  item.test
       })`
  ];
  if (item.lib) command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    '--lib',
    item.test,
    '--',
    '--nocapture'
  ];
  /**
   The result value.
   */
  const result = (await spawnProcess(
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
    {
      encoding: 'utf8',
      maxBuffer: 16 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  ));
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
  const failedAsExpected = (result.status !== 0)
    && output.includes(item.test)
    && [item.failure].flat()
      .some(function someExpected(expected) { return output.includes(expected); });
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
   A guard whose rule is enforced at two places names the second place in `also`, and both are removed together.
   */
  const edits = await Promise.all([
    item,
    ...(item.also ?? [])
  ].map(async function mapEdit(edit) { return ({
    path: join(
      source,
      edit.file
    ),
    original: (await readFile(
      join(
        source,
        edit.file
      ),
      'utf8'
    )),
    edit
  }); }));
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {
        for (const {
          path,
          original
        } of edits) (await writeFile(
          path,
          original
        )); 
      }
    };

    for (const {
      path,
      edit
    } of edits) {
      /**
       The current value.
       */
      const current = (await readFile(
        path,
        'utf8'
      ));
      /**
       The changed value.
       */
      const changed = replaceOne({
        text: current,
        before: edit.before,
        after: edit.after,
        occurrence: edit.occurrence
      });
      if (changed === current) throw new Error(`Mutation did not change ${  edit.file}`);
      (await writeFile(
        path,
        changed
      ));
    }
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
console.log(`Source guard controls passed: ${  artifact  } (${  selected.length  } of ${  cases.length  } guards)`);
/* oxlint-enable eslint/no-await-in-loop */
