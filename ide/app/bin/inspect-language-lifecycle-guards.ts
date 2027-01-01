#!/usr/bin/env node
// Controls for the quiet-lifetime and logging regressions, run in a disposable package copy. Each case
// A red case does not stop the script; each selected case gets one JSON verdict line and changed files are restored.
// removes one guard, expects its named test to fail with the named text, then restores it and expects a pass:
// - each re-labelled helix-lsp record shape: without its re-labelling the clean-lifetime test sees it at ERROR;
// - re-labelling every transport ERROR record: the test of unknown records sees a real failure lowered;
// - a full log queue that waits for room: the stalled-output test sees the logging thread delayed;
// - the worker's shutdown request, its wait for servers to end, and its reaping of a killed server;
// - a server's last standard-error lines: kept and reported when it crashes, waited for when they arrive just
//   after the end, and never reported on a clean shutdown.
import type { RunResult } from './inspect-language-lifecycle-guards.run-result.ts';
import { spawnProcess } from './async-child-process.ts';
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
  guardPodmanArguments,
  guardRenderModeLine,
  guardRenderModeOf,
  hostHasGraphicsCard,
  resolveGuardCache
} from './guard-inspection-container.ts';
import {
  cargoTestObservation,
  runGuardCases,
  type GuardCaseRunRecord,
  type GuardTestObservation,
  type GuardTestRunRequest
} from './run-guard-cases.ts';
import {
  cases,
  type Guard,
  unknown,
  stalled,
  killed
} from './inspect-language-lifecycle-guards.cases.data.ts';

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
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Guard scratch root must exclude group and other permissions: ${  privateRoot}`);

/**
 A disposable directory below the private scratch root, or a failure that names the argument.



 @returns the real path of `value`

 @throws when `value` is not a directory below the private scratch root
 
 @param value - path the caller passed
 
 @param what - name of the argument, for the message
 */
async function disposable({
  value,
  what
}: {
  readonly value: string;
  readonly what: string;
}): Promise< string > {
  /**
   The resolved value.
   */
  const resolved = (await realpath(value));
  if ((!resolved.startsWith((await realpath(privateRoot)) + sep)) || (!(await stat(resolved))
    .isDirectory())) throw new Error(`${what  } must be a disposable directory below ${  privateRoot}`);
  return resolved;
}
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
 The render mode this script has no window test for.
 */
const renderMode = guardRenderModeOf({
  hasGraphicsCard: await hostHasGraphicsCard(),
  needsGraphics: false
});
console.log(guardRenderModeLine(renderMode));
/**
 A private Cargo home copy keeps disposable builds off the shared volume's package-cache lock.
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
 An optional comma-separated list reruns only the named cases (their baselines always run).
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
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-language-lifecycle-guard-'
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
console.log(`LANGUAGE_LIFECYCLE_GUARD_ARTIFACT=${  artifact}`);




/**
 The results value.
 */
/**
 The results value.
 */
const results: RunResult[] = [];

/**
 Records one run and writes the aggregate result list.
 
 @param record - run record to append
 */
async function recordRun(record: GuardCaseRunRecord<Guard>): Promise< void > {
  results.push({
    name: record.runName,
    test: record.test,
    expect: record.expectedFailure,
    status: record.observation
      .status,
    accepted: record.accepted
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
 Runs one test in the bounded container and reports what came out.
 
 @returns what the test run reported
 */
async function executeGuardTest({
  item,
  runName
}: GuardTestRunRequest<Guard>): Promise<GuardTestObservation> {
  /**
   The target value.
   */
  const target = item.test
    .startsWith('logging::')
    || item.test
      .startsWith('language::') ? ['--lib'] : [
        '--test',
        'language'
      ];
  /**
   The command value.
   */
  const command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    ...target,
    item.test,
    '--',
    '--exact',
    '--nocapture',
    '--include-ignored'
  ];
  /**
   The result value.
   */
  const result = (await spawnProcess({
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
      `${runName}.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  return cargoTestObservation({
    status: result.status,
    output,
    test: item.test
  });
}

for (const name of only ?? []) if (!cases.some(function someItem(item) {
  return item.name === name;
})) throw new Error(`Unknown case: ${  name}`);
/**
 The selected value.
 */
const selected = cases.filter(function filterItem(item) {
  return (!only) || only.has(item.name);
});
/**
 The result value.
 */
const result = await runGuardCases({
  cases: selected,
  source,
  runTest: executeGuardTest,
  onRun: recordRun,
  baselineOrder: 'all-first',
  failureMode: 'every',
  runNameOf: function guardRunName({
    item,
    phase,
    test
  }: {
    readonly item: Guard;
    readonly phase: 'baseline' | 'removed' | 'restored';
    readonly test: string;
  }): string {
    return phase === 'baseline'
      ? `baseline-${  test.split('::')
        .at(-1)}`
      : phase === 'removed'
        ? `${item.name}-removed`
        : `${item.name}-restored`;
  },
  summary: function guardControlsSummary({ runs }: { readonly runs: number }): string {
    return `Language lifecycle and logging guard controls passed: ${artifact} (${runs} runs)`;
  }
});
process.exitCode = result.exitStatus;
