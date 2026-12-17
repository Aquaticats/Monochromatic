/**
 In-container entrypoint for one catalog-tighten matrix scenario.
 
 Runs inside a podman container with the monorepo mounted read-only at `/repo`
 and a writable tmpfs at `/work`. Reads a {@link Scenario} from argv, writes the
 fixture workspace into `/work`, installs it with pnpm (via corepack) under the
 scenario's layout, provisions pnpm on PATH, applies the scenario's post-install
 mutation, runs catalog-tighten against the fixture, and asserts the tool
 tightens, reports a MISS or an UNDCL, or fails cleanly as the scenario expects.
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import spawn from 'nano-spawn';

import {
  assertOutcome,
} from './assert-outcome.ts';
import {
  buildRootPackageJson,
  buildWorkspaceYaml,
  CONSUMER_DIRS,
  consumerPackageJson,
  FIXTURE_PNPM_ENV,
  type Scenario,
} from './combos.ts';
import {
  PNPM_BIN_DIR,
  TOOL_ENTRY,
  WORK_DIR,
} from './container-paths.ts';
import {
  applyMutation,
} from './mutations.ts';
import {
  type ToolResult,
  toolResultFromSpawnError,
} from './tool-result.ts';

//region Setup steps

/**
 Writes the fixture workspace for `scenario` into {@link WORK_DIR}: the
 workspace file built by {@link buildWorkspaceYaml}, the root manifest pinned
 to `fixturePnpm` via {@link buildRootPackageJson}, and both consumer packages
 written via {@link consumerPackageJson}.
 
 @param scenario - scenario whose settings shape the workspace file
 
 @param fixturePnpm - `pnpm@<version>` spec the monorepo resolved, written into `packageManager`
 
 @example
 ```ts
 await writeFixture({ scenario: SCENARIOS[0], fixturePnpm: "pnpm\@11.11.0" });
 ```
 */
async function writeFixture(
  {
    scenario,
    fixturePnpm,
  }: {
    readonly scenario: Scenario;
    readonly fixturePnpm: string;
  },
): Promise<void> {
  await writeFile(
    join(
      WORK_DIR,
      'pnpm-workspace.yaml',
    ),
    buildWorkspaceYaml(scenario,),
  );
  await writeFile(
    join(
      WORK_DIR,
      'package.json',
    ),
    buildRootPackageJson(fixturePnpm,),
  );
  await Promise.all(CONSUMER_DIRS.map(async function writeConsumer(dir,): Promise<void> {
    /**
     Absolute consumer directory; created before its manifest is written.
     */
    const absoluteDir = join(
      WORK_DIR,
      dir,
    );
    await mkdir(
      absoluteDir,
      { recursive: true, },
    );
    await writeFile(
      join(
        absoluteDir,
        'package.json',
      ),
      consumerPackageJson(dir,),
    );
  },),);
}

/**
 Installs the fixture with `fixturePnpm` via corepack. Layout settings live in
 the workspace file, so this is a plain install; corepack caches pnpm under
 `HOME` (tmpfs) and the download prompt is disabled for non-interactive runs.
 
 @param fixturePnpm - `pnpm@<version>` spec the monorepo resolved
 
 @example
 ```ts
 await installFixture("pnpm\@11.11.0");
 ```
 */
async function installFixture(fixturePnpm: string,): Promise<void> {
  await spawn(
    'corepack',
    [
      fixturePnpm,
      'install',
      '--ignore-scripts',
      '--config.confirmModulesPurge=false',
    ],
    {
      cwd: WORK_DIR,
      env: {
        ...process.env,
        COREPACK_ENABLE_DOWNLOAD_PROMPT: '0',
        HOME: '/tmp',
      },
    },
  );
}

/**
 Installs the corepack `pnpm` shim into {@link PNPM_BIN_DIR}, so the tool's
 `pnpm config get modules-dir` finds `pnpm` on PATH under the read-only rootfs.
 The shim resolves the pinned version from the fixture's `packageManager`
 field, reusing the cached install offline.
 
 @example
 ```ts
 await enablePnpm();
 ```
 */
async function enablePnpm(): Promise<void> {
  await mkdir(
    PNPM_BIN_DIR,
    { recursive: true, },
  );
  await spawn(
    'corepack',
    [
      'enable',
      '--install-directory',
      PNPM_BIN_DIR,
      'pnpm',
    ],
    {
      env: {
        ...process.env,
        COREPACK_ENABLE_DOWNLOAD_PROMPT: '0',
        HOME: '/tmp',
      },
    },
  );
}

//endregion Setup steps

//region Run

/**
 Runs catalog-tighten `--dry-run` from {@link TOOL_ENTRY} against the
 fixture, prepending the pnpm shim directory to PATH. Captures a non-zero
 exit as `ok: false` rather than throwing, so the caller can assert the
 error scenarios; a run that never reached an exit status throws, because it
 says nothing about catalog-tighten.
 
 @returns whether the tool exited zero, and its stdout
 
 @example
 ```ts
 const result = await runTool();
 ```
 */
async function runTool(): Promise<ToolResult> {
  /**
   Current container PATH value; may be unset.
   */
  const { PATH: rawPath, } = process.env;
  /**
   PATH defaulted to empty when unset.
   */
  const basePath = rawPath
    ?? '';
  /**
   PATH with the pnpm shim directory prepended, so the tool finds `pnpm`.
   */
  const toolPath = `${PNPM_BIN_DIR}:${basePath}`;
  try {
    /**
     Tool result on a zero exit; stdout carries the per-entry status lines.
     */
    const result = await spawn(
      'node',
      [
        TOOL_ENTRY,
        '--dry-run',
      ],
      {
        cwd: WORK_DIR,
        env: {
          ...process.env,
          PATH: toolPath,
        },
      },
    );
    return {
      ok: true,
      output: `${result.stdout}\n${result.stderr}`,
    };
  }
  catch (error) {
    return toolResultFromSpawnError(error,);
  }
}

//endregion Run

//region Main

/**
 argv index of the scenario JSON the orchestrator passes.
 */
const SCENARIO_ARG_INDEX = 2;

/**
 Raw scenario JSON argument; absent only on misuse.
 */
const scenarioJson = process.argv[SCENARIO_ARG_INDEX];
if (scenarioJson === undefined)
  throw new Error('Usage: in-container.ts <scenario-json>',);

/**
 Scenario to run, deserialised from the orchestrator's argument.
 */
// oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the orchestrator serialises a Scenario it owns
const scenario = JSON.parse(scenarioJson,) as Scenario;

/**
 Monorepo `pnpm@<version>` spec the orchestrator resolved and passed in, so the
 fixture installs with the pnpm the repo actually runs.
 */
const fixturePnpm = process.env[FIXTURE_PNPM_ENV];
if (fixturePnpm === undefined) {
  throw new Error(
    `${FIXTURE_PNPM_ENV} not set; the orchestrator must pass the monorepo pnpm spec into the container`,
  );
}

await writeFixture({
  scenario,
  fixturePnpm,
},);
await installFixture(fixturePnpm,);
await enablePnpm();
await applyMutation(scenario,);

/**
 Tool outcome to assert against the scenario's expectation.
 */
const result = await runTool();
assertOutcome({
  scenario,
  result,
},);
console.info(`[${scenario.label}] PASS (${scenario.expect})`,);



//endregion Main
