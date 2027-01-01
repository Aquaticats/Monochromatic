#!/usr/bin/env node
/**
 Decide what every job of a publish run does, and write it as the outputs of that workflow's `detect` job: one job
 matrix per kind of job (the publish jobs by stage, the builds, the GitHub releases) and the speed checks to run.

 One job runs this program for the whole registry, so a trigger bills one job's minute however many crates there are.

 The event, the commit a push started from, the crate a dispatch names and whether the run is a rehearsal arrive in the
 environment the workflow step passes (`EVENT_NAME`, `BEFORE_SHA`, `INPUT_CRATE`, `DRY_RUN`), and the outputs are appended
 to the step's output file (`GITHUB_OUTPUT`). A crate whose state cannot be computed publishes nothing, a crate whose
 release tag cannot be looked up builds and releases nothing, both are named in the `detection_errors` output, and the
 workflow's own job for that fails the run, so one crate's defect never ends another crate's work.

 Run it from the repository root: a crate manifest is read at its repository-relative path below the working directory,
 and the registry is this package's `releasable-crates.json`.
 */
import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { resolve } from 'node:path';

import { caughtValueText } from '@monochromatic-dev/caught-value-core/ts';

import {
  type CrateRegistry,
  loadCrateRegistry,
} from '../src/crate-registry.ts';
import {
  detectionFailedAnnotation,
  dryRunVariable,
  failureExitCode,
  registryFileName,
  repositoryVariable,
} from '../src/constants.ts';
import {
  type DetectionEffects,
  type DetectionInputs,
  detectPublishState,
} from '../src/detect-publish-state.ts';
import {
  beforeShaVariable,
  createDetectionEffects,
  environment,
  eventVariable,
  inputCrateVariable,
  releaseTagExists,
} from '../src/detect-publish-state-readers.ts';
import {
  describeCrateState,
  emptyPlanOutputs,
  outputFileText,
  planOutputs,
} from '../src/detect-publish-outputs.ts';
import { CrateReleaseError } from '../src/error.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from '../src/lookup.ts';
import { verifyReleaseRunFromEnvironment } from '../src/release-run-guard-step.ts';
import { readRepositoryReleaseFiles } from '../src/repository-release-files.ts';
import {
  planPublish,
  type PublishPlan,
} from '../src/publish-plan.ts';

/**
 The repository root, which every repository-relative path of this program is read below.

 The workflow runs the program in the workspace root, and a test runs it in a fixture directory.
 */
const root = process.cwd();

/**
 Environment variable a step appends its outputs to, which the workflow reads back as job outputs.
 */
const outputFileVariable = 'GITHUB_OUTPUT';

/**
 Write one text to the output file this step was given, which the workflow reads back as job outputs.

 @param text - the lines to append

 @throws CrateReleaseError when the step was given no output file, because the decision would then reach no job
 */
async function writeOutputs(text: string): Promise<void> {
  /**
   Path of the output file the workflow made for this step.
   */
  const path = environment(outputFileVariable);
  if (path === '')
    throw new CrateReleaseError(`No ${outputFileVariable} is set, so the detected state would reach no job; run this program as a workflow step.`);
  await appendFile(
    resolve(
      root,
      path
    ),
    text,
  );
}

/**
 Write every output that says nothing is to be done, for a run whose whole detection or plan could not be made.

 Every job matrix is empty, so every job is skipped, and the workflow's own job for a failed detection names the reason
 and fails the run.

 @param registry - the registry the run has already read

 @param reason - why nothing could be decided
 */
async function writeFailedDetection({
  registry,
  reason,
}: {
  readonly registry: CrateRegistry;
  readonly reason: string;
}): Promise<void> {
  /**
   Outputs that name every crate, because none of them has a state the run could act on.
   */
  const pairs = emptyPlanOutputs({ errors: [...registry.keys()] });
  await writeOutputs(outputFileText(pairs));
  console.error(`::error::${reason}`);
}

/**
 Read the registry's UTF-8 text without depending on the selected event.

 @param path - absolute registry path

 @returns contents for the shared registry parser
 */
async function readRegistryText(path: string): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Read the registry of releasable crates that sits in this package.

 @returns the registry, or the reason it could not be read
 */
async function readRegistry(): Promise<Lookup<CrateRegistry>> {
  try {
    return foundValue(await loadCrateRegistry({
      packageDirectory: resolve(
        import.meta.dirname,
        '..',
      ),
      readText: readRegistryText,
    }));
  }
  catch (error) {
    return missingValue(`${registryFileName} could not be read, so no crate's state could be computed: ${caughtValueText(error)}`);
  }
}

/**
 Log what the plan decided: its notes, what it holds back and why, and the jobs of each kind.

 @param plan - the jobs the run does
 */
function logPlan(plan: PublishPlan): void {
  for (const note of plan.notes)
    console.log(`::notice::${note}`);
  for (const {
    crate,
    unread,
  } of plan.held) {
    /**
     The unread crates as one list.
     */
    const names = unread.join(', ');
    console.log(`::notice::${crate} publishes and releases nothing: the state of ${names}, which it builds on, could not be computed.`);
  }
  for (const {
    crate,
    reason,
  } of plan.failedTagLookups)
    console.error(`::error::${crate} builds and releases nothing: ${reason}`);
  for (const [index, legs] of plan.publishStages
    .entries()) {
    /**
     The crates of this stage.
     */
    const crates = legs.map(function nameOf(leg) {
      return leg.crate;
    });
    console.log(`publish stage ${String(index + 1)}: ${crates.join(', ')}`);
  }
  /**
   Every archive the run builds, as crate and target.
   */
  const builds = plan.builds
    .map(function nameOf(leg) {
      return `${leg.crate} ${leg.target}`;
    });
  console.log(`builds: ${builds.join(', ')}`);
  /**
   The crate of every speed test job the run starts.
   */
  const speedTests = plan.speedTests
    .map(function nameOf(leg) {
      return leg.crate;
    });
  console.log(`speed tests: ${speedTests.join(', ')}`);
  /**
   The tag of every release the run makes.
   */
  const tags = plan.releases
    .map(function nameOf(leg) {
      return leg.tag;
    });
  console.log(`releases: ${tags.join(', ')}`);
}

/**
 Run the detection for the event this step was started by.

 @returns the exit status: zero when the outputs were written, the failure status when they could not be
 */
async function execute(): Promise<number> {
  /**
   The registry, or the reason it could not be read; without it no crate has a name to write an output for.
   */
  const registry = await readRegistry();
  if (!registry.found) {
    console.error(`::error::${registry.reason}`);
    /**
     Outputs that give no job anything to do.
     */
    const pairs = emptyPlanOutputs({ errors: [`${registryFileName} could not be read`] });
    await writeOutputs(outputFileText(pairs));
    return 0;
  }
  /**
   The event, the pre-push head and the selected crate, as the workflow step passes them.
   */
  const inputs: DetectionInputs = {
    eventName: environment(eventVariable),
    beforeSha: environment(beforeShaVariable),
    selectedCrate: environment(inputCrateVariable),
  };
  /**
   The repository snapshot the guard and the plan both ask.
   */
  const repositoryFiles = await readRepositoryReleaseFiles({ root });
  await verifyReleaseRunFromEnvironment({
    root,
    registry: registry.value,
    crate: inputs.selectedCrate,
    repositoryFiles,
  });
  /**
   The readers and the index query the decision uses.
   */
  const effects: DetectionEffects = createDetectionEffects({ root, });
  /**
   The event summary includes the size of the checked registry.
   */
  const { size } = registry.value;
  /**
   Whether the run uploads, attests and releases nothing. A push gives no input, so it is no rehearsal.
   */
  const dryRun = environment(dryRunVariable) === 'true';
  console.log(`detect: ${eventVariable}=${inputs.eventName} ${beforeShaVariable}=${inputs.beforeSha === '' ? '(none)' : inputs.beforeSha} ${inputCrateVariable}=${inputs.selectedCrate === '' ? '(none)' : inputs.selectedCrate} ${dryRunVariable}=${String(dryRun)} crates=${String(size)}`);
  try {
    /**
     What the detection decided for the whole registry.
     */
    const detection = await detectPublishState({
      registry: registry.value,
      inputs,
      effects,
    });
    for (const [crate, state] of detection.crates) {
      console.log(describeCrateState({
        crate,
        state,
      }));
      if (state.note !== undefined)
        console.log(`::notice::${state.note}`);
    }
    /**
     The jobs the run does.
     */
    const plan = await planPublish({
      registry: registry.value,
      detection,
      dryRun,
      repositoryFiles,
      tagExists: function tagExists(tag) {
        return releaseTagExists({
          root,
          repository: environment(repositoryVariable),
          tag,
        });
      },
    });
    logPlan(plan);
    /**
     Validate every output before writing the file.
     */
    const pairs = planOutputs({
      detection,
      plan,
    });
    await writeOutputs(outputFileText(pairs));
    /**
     The annotation names the same crates the failure output lists.
     */
    const { failedCrates } = detection;
    if (failedCrates.length > 0)
      console.error(`::error::${detectionFailedAnnotation} for ${failedCrates.join(', ')}`);
    return 0;
  }
  catch (error) {
    if (!(error instanceof CrateReleaseError))
      throw error;
    await writeFailedDetection({
      registry: registry.value,
      reason: error.message,
    });
    return 0;
  }
}

try {
  process.exitCode = await execute();
}
catch (error) {
  if (!(error instanceof CrateReleaseError))
    throw error;
  console.error(`::error::${error.message}`);
  process.exitCode = failureExitCode;
}
