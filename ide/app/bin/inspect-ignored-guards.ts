#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The podman storage lock retry restarts the identical command in a loop. */
// Observe committed ignored-entry regressions failing after guard removal in a disposable package copy.
// A red case does not stop the script; each selected case gets one JSON verdict line and changed files are restored.
// Guards: the dimmed name and its 0.8 opacity, the row label that names the entry as ignored, the flag on the row
// model, nested .gitignore files, negation across files, an ignored directory's contents, the top of the work tree,
// info/exclude and the global excludes file, the entry bound, the stale-answer drop, the stamps that raise a reread
// of the shown directories, the recompile of an edited rule file, and the path outside any work tree.
// A case with `lib` runs a library unit test, `integration` an integration test, `native` a window test.
import type { RunResult } from './inspect-ignored-guards.run-result.ts';
import { selected } from './inspect-ignored-guards.selected-cases.ts';
import {
  spawnProcess,
  type ProcessResult
} from './async-child-process.ts';
import {
  cp,
  mkdir,
  mkdtemp,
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
import {
  guardFeatureArguments,
  guardPodmanArguments,
  guardRenderModeLine,
  guardRenderModeOf,
  hostHasGraphicsCard,
  resolveGuardCache
} from './guard-inspection-container.ts';
import {
  cargoTestObservation,
  nextestObservation,
  runGuardCases,
  type GuardCaseRunRecord,
  type GuardTestObservation,
  type GuardTestRunRequest
} from './run-guard-cases.ts';
import {
  cases,
  type Guard,
  tree
} from './inspect-ignored-guards.cases.data.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
/**
 The VALUE_125 value used by this script.
 */
const VALUE_125 = 125;
/**
 The VALUE_300 value used by this script.
 */
const VALUE_300 = 300;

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
/**
 The cache value, defaulting to a folder under the package's target folder.
 */
const cache = (await resolveGuardCache({
  value: process.env
    .usage_cache
    ?? '',
  privateRoot,
  packageFolder: process.cwd()
}));
/**
 Whether the container renders through the hardware GPU or the CPU test feature.
 */
const renderMode = guardRenderModeOf({
  hasGraphicsCard: await hostHasGraphicsCard(),
  needsGraphics: true
});
console.log(guardRenderModeLine(renderMode));
/**
 The cargo feature arguments added only when the CPU Vulkan adapter is used.
 */
const featureArguments = guardFeatureArguments(renderMode);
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
  'ide-ignored-guard-'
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
console.log(`IGNORED_GUARD_ARTIFACT=${  artifact}`);








/**
 The results value.
 */
const results: RunResult[] = [];

/**
 Records one run and writes the aggregate result list.
 
 @param record - run record to append
 */
async function recordRun(record: GuardCaseRunRecord<Guard>): Promise< void > {
  /**
   The line value.
   */
  const line = record.observation
    .output
    .split('\n')
    .find(function findText(text) {
      return ((record.item
        .failure
        ?? '') !== '') && text.includes(record.item
          .failure
          ?? '');
    });
  results.push({
    name: record.runName,
    phase: record.phase,
    test: record.test,
    status: record.observation
      .status,
    accepted: record.accepted,
    ...(record.phase === 'removed' ? { failureText: (line ?? '').trim()
      .slice(
      0,
      VALUE_300
      ) } : {})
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

/**
 Runs one test in the disposable copy and reports what came out.
 
 @returns what the test run reported
 */
async function executeGuardTest({
  item,
  phase,
  runName
}: GuardTestRunRequest<Guard>): Promise<GuardTestObservation> {
  /**
   The command value.
   */
  const command = (item.native === true)
    ? [
      'cargo',
      'nextest',
      'run',
      '--offline',
      ...featureArguments,
      '--bin',
      'monochromatic-ide',
      '--filter-expr',
      `test(${  item.test  })`
    ]
    : item.lib
      ? [
        'cargo',
        'test',
        '--offline',
        '--no-default-features',
        '--lib',
        item.test,
        '--',
        '--nocapture'
      ]
      : [
        'cargo',
        'test',
        '--offline',
        '--no-default-features',
        '--test',
        item.integration,
        item.test,
        '--',
        '--nocapture'
      ];
  /**
   Starts one container command.

   @returns the finished child process with its captured output
   */
  async function start(): Promise<ProcessResult<string>> {
    return (await spawnProcess({
      program: 'podman',
      args: guardPodmanArguments({
        source,
        cache,
        cargoHome,
        packageFolder: origin,
        containerLimits,
        renderMode,
        command,
      }),
      options: {
        encoding: 'utf8',
        maxBuffer: 16 * BYTES_PER_KIBIBYTE
          * BYTES_PER_KIBIBYTE
      }
    }));
  }
  /**
   The result value.
   */
  const result = await (async function startWithRetries(): Promise<ProcessResult<string>> {
    /**
     The current result value.
     */
    let current = (await start());
    // Concurrent podman sessions can briefly lock podman's own storage database before the container exists;
    // that is not a test outcome, so the identical command is started again.
    for (let attempt = 1; (attempt <= VALUE_3) && (current.status === VALUE_125)
      && (current.stderr ?? '').includes('database is locked'); attempt++) {
      console.log(`podman storage was locked; starting ${  item.name
       } ${phase} again (${attempt})`);
      current = (await start());
    }
    return current;
  })();
  /**
   The output value.
   */
  const output = (result.stdout ?? '') + (result.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `${runName}-${phase}.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  return item.native === true
    ? nextestObservation({
      status: result.status,
      output,
      test: item.test
    })
    : cargoTestObservation({
      status: result.status,
      output,
      test: item.test,
      nameInOutput: item.test
        .split('::')
        .at(-1)
        ?? ''
    });
}

/**
 The result value.
 */
const result = await runGuardCases({
  cases: selected,
  source,
  runTest: executeGuardTest,
  onRun: recordRun,
  summary: function guardControlsSummary(): string {
    return `Ignored-entry guard controls passed: ${artifact} (${selected.length} of ${cases.length} guards)`;
  }
});
process.exitCode = result.exitStatus;
