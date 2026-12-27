#!/usr/bin/env node
// Observe committed language-navigation regressions failing after guard removal in a disposable package copy.
// A red case does not stop the script; each selected case gets one JSON verdict line and changed files are restored.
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
  nextestObservation,
  runGuardCases,
  type GuardCaseRunRecord,
  type GuardTestObservation,
  type GuardTestRunRequest
} from './run-guard-cases.ts';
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
/**
 The results value.
 */
const results: RunResult[] = [];
/**
 Runs one command in the bounded build container over the disposable copy.

 @param command - program and arguments that run in the container's `/work` directory

 @returns the finished child process with its captured output
 */
async function podman(command: readonly string[]): Promise<ProcessResult<string>> {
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
 Runs one test in the disposable copy and reports what came out.
 
 @returns what the test run reported
 */
async function executeGuardTest({
  item,
  phase,
  runName
}: GuardTestRunRequest<Guard>): Promise<GuardTestObservation> {
  /**
   The result value.
   */
  const result = (await podman([
    'cargo',
    'nextest',
    'run',
    '--offline',
    ...featureArguments,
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
      `${runName}-${phase}.log`
    ),
    output
  ));
  if (result.error) throw result.error;
  return nextestObservation({
    status: result.status,
    output,
    test: item.test
  });
}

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
 The result value.
 */
const result = await runGuardCases({
  cases: selected,
  source,
  runTest: executeGuardTest,
  onRun: recordRun,
  summary: function guardControlsSummary(): string {
    return `Language navigation guard controls passed: ${artifact} (${selected.length} of ${cases.length} guards)`;
  }
});
process.exitCode = result.exitStatus;
