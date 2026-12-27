#!/usr/bin/env node
// Observe committed Language regressions failing after guard removal in a disposable package copy.
// A red case does not stop the script; each selected case gets one JSON verdict line and changed files are restored.
// Guards: stale-result fencing (file, revision, server process), the readiness gate in front of
// every helix-lsp call, the refusal of server-initiated workspace edits, the helix-lsp embedder
// workarounds (root spelling and the stop tombstone), asking again for hints and pull diagnostics a
// server left unanswered and catching up after superseded retries, hint windows, the diagnostics
// hold, the failure entry kept and cleared, the start allowance with its request bound, the
// TypeScript lookup, the entry that says why features are missing and its failure cause, the
// scratch directory's lifecycle (kept in place, one per process, locked, and removed after its
// process ends), and the naming of a sandbox stop.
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
  type Guard
} from './inspect-language-guards.cases.data.ts';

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
  'ide-language-guard-'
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
console.log(`LANGUAGE_GUARD_ARTIFACT=${  artifact}`);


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
 An optional comma-separated list reruns only the named guards, for example after adding one.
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
 Records one run and writes the aggregate result list.
 
 @param record - run record to append
 */
async function recordRun(record: GuardCaseRunRecord<Guard>): Promise< void > {
  results.push({
    name: record.runName,
    phase: record.phase,
    test: record.test,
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
  const command = [
    'cargo',
    'test',
    '--offline',
    '--no-default-features',
    ...(((item.integration !== undefined) && (item.integration !== '')) ? [
      '--test',
      item.integration
    ] : ['--lib']),
    item.test,
    '--',
    '--exact',
    '--nocapture'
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
      `${runName}-${phase}.log`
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

/**
 The result value.
 */
const result = await runGuardCases({
  cases: selected,
  source,
  runTest: executeGuardTest,
  onRun: recordRun,
  baselineKeyOf: function guardBaselineKey(item: Guard): string {
    return `${item.integration ?? 'lib'}:${item.test}`;
  },
  summary: function guardControlsSummary(): string {
    return `Language guard controls passed: ${artifact} (${selected.length} of ${cases.length} guards)`;
  }
});
process.exitCode = result.exitStatus;
