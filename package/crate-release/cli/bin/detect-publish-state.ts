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
  cratesIoIndexBase,
  curlProgram,
  defaultCurlMaxTimeSeconds,
  defaultUserAgent,
  detectionFailedAnnotation,
  detectionOutputFields,
  failureExitCode,
  gitCatFileExistsOption,
  gitProgram,
  originRemote,
  registryFileName,
} from '../src/constants.ts';
import {
  type DetectionEffects,
  type DetectionInputs,
  detectPublishState,
  indexPathOf,
} from '../src/detect-publish-state.ts';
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
import { spawnProgram } from '../src/run-program.ts';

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
 Environment variable that names the event the run was started by.
 */
const eventVariable = 'EVENT_NAME';

/**
 Environment variable that names the commit a push started from.
 */
const beforeShaVariable = 'BEFORE_SHA';

/**
 Environment variable that names the crate a manual dispatch selected.
 */
const inputCrateVariable = 'INPUT_CRATE';

/**
 Read a variable the workflow step passes, as an empty text when it is not set.

 @param name - variable name

 @returns the value, or an empty text

 @example
 ```ts
 environment(eventVariable);
 ```
 */
function environment(name: string): string {
  return process.env[name] ?? '';
}

/**
 Read a repository file of the working tree.

 @param manifest - repository-relative path

 @returns the file's text

 @throws Error when the file does not exist, which the decision reports as that crate's failure
 */
async function readWorkingManifest({ manifest }: { readonly manifest: string }): Promise<string> {
  return await readFile(
    resolve(
      root,
      manifest
    ),
    'utf8',
  );
}

/**
 The text `git show` printed for one file at one commit.

 @param commit - commit to read the file at

 @param manifest - repository-relative path of the file

 @returns the file's text, or a miss when that commit holds no such file, which is what a package move looks like

 @throws CrateReleaseError when git could not be started at all
 */
async function readManifestAtCommit({
  commit,
  manifest,
}: {
  readonly commit: string;
  readonly manifest: string;
}): Promise<Lookup<string>> {
  /**
   How `git show` ended.
   */
  const result = await spawnProgram({
    program: gitProgram,
    args: [
      'show',
      `${commit}:${manifest}`,
    ],
    cwd: root,
    capture: true,
  });
  return result.status === 0
    ? foundValue(result.stdout)
    : missingValue(`commit ${commit} holds no ${manifest}`);
}

/**
 Make a commit readable in the checkout, fetching it when a shallow checkout lacks it.

 @param commit - commit to fetch, which the push reported as its pre-push head

 @throws CrateReleaseError when the commit is still unreadable, because no crate's version could then be compared
 */
async function ensureCommit(commit: string): Promise<void> {
  /**
   Whether the checkout already holds the commit.
   */
  const present = await spawnProgram({
    program: gitProgram,
    args: [
      'cat-file',
      gitCatFileExistsOption,
      `${commit}^{commit}`,
    ],
    cwd: root,
    capture: true,
  });
  if (present.status === 0)
    return;
  /**
   A depth-limited fetch writes shallow boundaries shared by all worktrees.
   Keep that optimization for shallow CI checkouts only.
   */
  const {
    status,
    stdout,
    stderr: historyError,
  } = await spawnProgram({
    program: gitProgram,
    args: [
      'rev-parse',
      '--is-shallow-repository',
    ],
    cwd: root,
    capture: true,
  });
  if (status !== 0)
    throw new CrateReleaseError(`Could not check the local repository history: ${historyError.trim()}`);
  /**
   How the fetch of that one commit ended.
   */
  const fetched = await spawnProgram({
    program: gitProgram,
    args: [
      'fetch',
      '--no-tags',
      '--no-write-fetch-head',
      ...(stdout.trim() === 'true' ? ['--depth=1'] : []),
      originRemote,
      commit,
    ],
    cwd: root,
    capture: true,
  });
  if (fetched.status !== 0) {
    /**
     Git's explanation can include a trailing line break.
     */
    const { stderr } = fetched;
    throw new CrateReleaseError(`git fetch could not bring ${commit}: ${stderr.trim()}`);
  }
}

/**
 Ask the crates.io index whether it lists a version of a crate.

 The sparse index answers one line per published version, each a JSON object whose `vers` field is the version.

 @param crate - crate name, which is also its name on crates.io

 @param version - version text

 @returns true when the index lists the version; false when it does not, and also when the query could not be made,
 because a version the index does not list is the one crates.io accepts

 @throws CrateReleaseError when curl could not be started at all
 */
async function indexListsVersion({
  crate,
  version,
}: {
  readonly crate: string;
  readonly version: string;
}): Promise<boolean> {
  /**
   How curl ended.
   */
  const result = await spawnProgram({
    program: curlProgram,
    args: [
      '--silent',
      '--show-error',
      '--fail',
      '--max-time',
      String(defaultCurlMaxTimeSeconds),
      '--user-agent',
      defaultUserAgent,
      `${cratesIoIndexBase}/${indexPathOf(crate)}`,
    ],
    cwd: root,
    capture: true,
  });
  if (result.status !== 0)
    return false;
  return result.stdout
    .split('\n')
    .some(function listsVersion(line) {
      if (line.trim() === '')
        return false;
      try {
        /**
         One entry of the index, whose fields this program only partly reads.
         */
        const entry: unknown = JSON.parse(line);
        return ((typeof entry) === 'object') && (entry !== null)
          && (Reflect.get(
            entry,
            'vers',
          ) === version);
      }
      catch (error) {
        console.log(`the index answered a line this program cannot read, so it is not counted: ${caughtValueText(error)}`);
        return false;
      }
    });
}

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
  const effects: DetectionEffects = {
    readWorkingManifest,
    ensureCommit,
    readManifestAtCommit,
    indexListsVersion,
  };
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
