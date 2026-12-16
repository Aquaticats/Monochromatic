#!/usr/bin/env node
/**
 Compute the state of every crate the publish workflow releases, and write it as that workflow's `detect` job outputs.

 One job runs this program for the whole registry, where one job per crate ran a script of its own with its own
 checkout: a trigger bills one job's minute instead of one per crate, and every publish chain reads its answer here.

 The event, the commit a push started from and the crate a dispatch names arrive in the environment the workflow step
 passes (`EVENT_NAME`, `BEFORE_SHA`, `INPUT_CRATE`), and each crate's three facts are appended to the step's output file
 (`GITHUB_OUTPUT`). A crate whose state cannot be computed publishes nothing, is named in the `detection_errors` output,
 and fails the run through the workflow's own job for that, so one crate's defect never ends another crate's chain.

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
  detectionOutputFields,
  failureExitCode,
  registryFileName,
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
} from '../src/detect-publish-state-readers.ts';
import {
  describeCrateState,
  outputFileText,
  publishStateOutputs,
} from '../src/detect-publish-outputs.ts';
import { CrateReleaseError } from '../src/error.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from '../src/lookup.ts';
import { verifyPublishCommitIfRequested } from '../src/publish-commit-guard-step.ts';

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
 Write every output that says nothing published, for a run whose whole detection could not be made.

 The crate names are still known, so every chain gets an answer and is skipped, and the workflow's own job for a failed
 detection names the reason and fails the run.

 @param registry - the registry the run has already read

 @param reason - why no crate's state could be computed
 */
async function writeFailedDetection({
  registry,
  reason,
}: {
  readonly registry: CrateRegistry;
  readonly reason: string;
}): Promise<void> {
  /**
   One state per crate, each publishing nothing.
   */
  const detection = {
    crates: new Map([...registry.keys()].map(function failedCrate(crate) {
      return [
        crate,
        {
          shouldPublish: false,
          version: '',
          goesToCratesIo: false,
          beforeVersion: '',
          error: reason,
        },
      ] as const;
    })),
    failedCrates: [...registry.keys()],
  };
  /**
   Each output must fit on one line before anything reaches the workflow.
   */
  const pairs = publishStateOutputs(detection);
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
    await writeOutputs(outputFileText([
      [
        detectionOutputFields.failed,
        'true',
      ],
      [
        detectionOutputFields.errors,
        `${registryFileName} could not be read`,
      ],
    ]));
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
  await verifyPublishCommitIfRequested({
    root,
    registry: registry.value,
    crate: inputs.selectedCrate,
  });
  /**
   The readers and the index query the decision uses.
   */
  const effects: DetectionEffects = createDetectionEffects({ root, });
  /**
   The event summary includes the size of the checked registry.
   */
  const { size } = registry.value;
  console.log(`detect: ${eventVariable}=${inputs.eventName} ${beforeShaVariable}=${inputs.beforeSha === '' ? '(none)' : inputs.beforeSha} ${inputCrateVariable}=${inputs.selectedCrate === '' ? '(none)' : inputs.selectedCrate} crates=${String(size)}`);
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
     Validate every output before writing the file.
     */
    const pairs = publishStateOutputs(detection);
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
