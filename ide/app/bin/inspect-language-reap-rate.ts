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
import {
  measure,
  bounded,
  artifact,
  tests,
  runs,
  parallel,
  results,
  source,
  cache,
  disposable,
  privateRoot
} from './inspect-language-reap-rate.measurement.ts';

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
    async [Symbol.asyncDispose](): Promise<void> {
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
