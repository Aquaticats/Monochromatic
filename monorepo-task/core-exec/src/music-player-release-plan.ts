#!/usr/bin/env node

/**
 The "Select the platforms to build" step of `.github/workflows/music-player-release.yml`: decides which platforms this
 run builds, publishes the job matrices and the job switches as outputs, and says in the log why.

 The rule, the shared-input list and the platform table are in `music-player-release-selection.ts` and
 `music-player-release-platforms.ts`; this file only moves their answer onto the runner: it reads the dispatch input and
 the event, finds what the ref changed against `main`, and appends the outputs.

 What a branch changed, and why it is read as a two-dot diff of two trees rather than a walk of history, is
 `music-player-release-git.ts` beside this file.

 Reads `PLATFORMS` (the dispatch input, empty on a push), `DRY_RUN`, `REF`, `BASE_SHA`, `REPO_URL`, `VERSION`,
 `PUSH_CHECKS_ON_GITHUB_MACHINES` and `GITHUB_STEP_SUMMARY` from the environment and appends to `GITHUB_OUTPUT`.
 Imports only `node:` modules and sibling files that do, because the workflow runs it right after checkout, before any
 dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-release-plan.ts
 ```
 */

import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  baseCommitOf,
  changedPathsSince,
  MAIN_REF,
} from './music-player-release-git.ts';
import {
  decide,
  EVERY_PLATFORM_REQUEST,
  parseRequest,
  type ReleasePlan,
  ReleasePlatformRequestError,
  type Widening,
} from './music-player-release-selection.ts';

//region What the ref changed

/**
 Every path the run's ref changed against its base, and nothing when the run has no base to compare with.

 The guard says which runs have a base, so absence here is a state this file establishes rather than a value it carries
 around: a real release, a dry run on `main`, and a run with nothing to build compare nothing.

 @param ref - The ref the run was started from
 
 @param baseSha - The event's `before` commit, empty on a dispatch
 
 @param repositoryUrl - The repository's address, to fetch `main` from
 
 @param shouldBuild - Whether the run builds anything at all

 @returns the changed paths, empty when the run compares nothing

 @throws {@link StepExitError} With status 1 when `main` cannot be fetched or the comparison fails

 @example
 ```ts
 const paths = await changedPathsOfRun({ ref, baseSha, repositoryUrl, shouldBuild, },);
 ```
 */
async function changedPathsOfRun(
  {
    ref,
    baseSha,
    repositoryUrl,
    shouldBuild,
  }: {
    readonly ref: string;
    readonly baseSha: string;
    readonly repositoryUrl: string;
    readonly shouldBuild: boolean;
  },
): Promise<readonly string[]> {
  if ((!shouldBuild) || (ref === MAIN_REF))
    return [];
  /**
   The commit to compare this run with.
   */
  const base = await baseCommitOf({
    baseSha,
    repositoryUrl,
  },);
  return await changedPathsSince(base,);
}

//endregion What the ref changed

//region The plan, and the refusal a bad request earns

/**
 Turns a refused request into the step's own error line, and lets every other failure through.

 @param build - The decision, which rejects when the request cannot be honoured

 @returns the plan

 @throws {@link StepExitError} With status 1 when the request is refused

 @example
 ```ts
 const plan = await planned(async function refuseNothing() { return decide(options); },);
 ```
 */
async function planned(build: () => Promise<ReleasePlan>,): Promise<ReleasePlan> {
  try {
    return await build();
  }
  catch (error) {
    if (error instanceof ReleasePlatformRequestError) {
      failWith({
        message: `::error::${error.message}`,
        status: 1,
      },);
    }
    throw error;
  }
}

//endregion The plan, and the refusal a bad request earns

//region Saying what the plan is

/**
 How many paths one line of the log names before it counts the rest instead.
 */
const PATHS_PER_LINE = 8;

/**
 A path list, cut to what one line of the log holds.

 @param paths - Paths to name

 @returns the paths, with the number left out when there are more than {@link PATHS_PER_LINE}

 @example
 ```ts
 const line = named(['a.md', 'b.md',],);
 ```
 */
function named(paths: readonly string[],): string {
  if (paths.length <= PATHS_PER_LINE)
    return paths.join(', ',);
  /**
   The paths one line names.
   */
  const shown = paths.slice(
    0,
    PATHS_PER_LINE,
  )
    .join(', ',);
  return `${shown} and ${String(paths.length - PATHS_PER_LINE,)} more`;
}

/**
 The reason line a widened run prints: which shared inputs changed and what every platform's build reads there.

 @param widenedBy - The shared inputs the change touched

 @returns one sentence for the log

 @example
 ```ts
 const reason = wideningSentence([{ path: 'chromapm.lock.json', reason: 'the pinned toolchain', },],);
 ```
 */
function wideningSentence(widenedBy: readonly Widening[],): string {
  /**
   One entry per shared input, naming what is read there and which changed paths touched it.
   */
  const entries = widenedBy.map(function explain(widening: Widening,): string {
    return `${widening.path} (${widening.reason}): ${widening.matched
      .join(', ',)}`;
  },)
    .join('; ',);
  return `::notice title=Every platform is built::A shared input changed, and every platform's build reads it: ${entries}. The run builds every platform, so no platform the change reaches goes unproven.`;
}

/**
 Prints the plan: what is built, and every reason this run is not what the request asked for.

 @param plan - The decision this step published

 @example
 ```ts
 announce(plan,);
 ```
 */
function announce(plan: ReleasePlan,): void {
  if (plan.onMain) {
    say(`This run is on main, whose tree a real release publishes, so it builds every platform: ${plan.selected
      .join(', ',)}`);
  }
  else {
    say(
      `${plan.dryRun ? 'Dry run' : 'Real release'}: building ${plan.selected
        .join(', ',)} (${String(plan.selected
          .length,)} of ${String(plan.requested
            .length,)} requested)`,
    );
  }
  if (plan.widenedBy
    .length
    > 0)
    say(wideningSentence(plan.widenedBy,),);
  if (plan.notBuilt
    .length
    > 0) {
    say(
      `::warning title=Platforms the change reaches are not built::This run does not build ${plan.notBuilt
        .join(', ',)}, whose build or test reads a file the change touched. Dispatch it again naming them, or with platforms=${EVERY_PLATFORM_REQUEST}, if a dry run of them is wanted.`,
    );
  }
  if (plan.unclaimed
    .length
    > 0) {
    say(
      `::notice title=Changed paths no platform is known to read::${named(plan.unclaimed,)}. Neither a platform's inputs nor a shared input covers these, so they did not change the selection; both lists are in package/monorepo-task/core-exec/src/music-player-release-selection.ts.`,
    );
  }
}

/**
 Writes the plan into the run's summary page, which is where a reader looks after the log.

 @param plan - The decision this step published

 @throws {@link StepExitError} Never: a run outside the runner has no summary to write, and that is not a failure

 @example
 ```ts
 await summarise(plan,);
 ```
 */
async function summarise(plan: ReleasePlan,): Promise<void> {
  /**
   Path of the summary the runner keeps for this step, which a run outside the runner does not have.
   */
  const summary = process.env
    .GITHUB_STEP_SUMMARY
    ?? '';
  if (summary === '')
    return;
  /**
   The lines the summary holds.
   */
  const lines = [
    `### Platforms this run builds (${plan.dryRun ? 'dry run' : 'real release'})`,
    '',
    `- requested: ${plan.requested
      .join(', ',)}`,
    `- building: ${plan.selected
      .join(', ',)}`,
    `- release files: ${String(plan.releaseFiles
      .length,)}`,
  ];
  if (plan.widenedBy
    .length
    > 0) {
    /**
     The shared inputs that widened the run.
     */
    const paths = plan.widenedBy
      .map(function pathOf(widening: Widening,): string {
        return widening.matched
          .join(', ',);
      },)
      .join(', ',);
    lines.push(`- every platform, because a shared input changed: ${paths}`);
  }
  if (plan.notBuilt
    .length
    > 0)
    lines.push(`- not built, though the change reaches them: ${plan.notBuilt
      .join(', ',)}`);
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `${lines.join('\n',)}\n`,
  },);
}

//endregion Saying what the plan is

//region The step

/**
 One line of the runner's output file, which is `name=value`.

 @param name - The output's name
 
 @param value - The text after the `=`, which the workflow reads as text

 @returns the line, with its line break

 @example
 ```ts
 const line = outputLine({ name: 'android', value: 'true', },); // 'android=true\n'
 ```
 */
function outputLine(
  {
    name,
    value,
  }: {
    readonly name: string;
    readonly value: string;
  },
): string {
  return `${name}=${value}\n`;
}

/**
 Runs the whole step: reads the request, decides, publishes the outputs, and says why.

 @throws {@link StepExitError} With status 1 when the request is refused or `git` fails

 @example
 ```ts
 await selectPlatforms();
 ```
 */
async function selectPlatforms(): Promise<void> {
  /**
   Whether this run has anything to build: a push that bumped no version, and a real dispatch whose tag already exists,
   build nothing at all.
   */
  const shouldBuild = requiredEnvironment('SHOULD_BUILD',) === 'true';
  /**
   The dispatch input, which is empty on a push.
   */
  const requestText = process.env
    .PLATFORMS
    ?? '';
  /**
   The ref this run was started from, which decides whether it is the release's own tree or a branch's proof.
   */
  const ref = requiredEnvironment('REF',);
  /**
   The plan this run's jobs decide from.

   A real release, and a dry run on `main`, build every platform: what `main` holds is what a release publishes. A run that
   builds nothing is not asked what it wants and does not read the branch, so the plan only has to be a plan the workflow
   can read.
   */
  const plan = await planned(async function buildPlan() {
    /**
     What the request named; an absent input means every platform, which is the input's own default.
     */
    const request = (shouldBuild && (requestText.trim() !== ''))
      ? parseRequest(requestText,)
      : parseRequest(EVERY_PLATFORM_REQUEST,);
    return decide({
      request,
      dryRun: requiredEnvironment('DRY_RUN',) === 'true',
      onMain: ref === MAIN_REF,
      changedPaths: await changedPathsOfRun({
        ref,
        baseSha: process.env
          .BASE_SHA
          ?? '',
        repositoryUrl: process.env
          .REPO_URL
          ?? '',
        shouldBuild,
      },),
      version: requiredEnvironment('VERSION',),
      onGitHubMachines: (process.env
        .PUSH_CHECKS_ON_GITHUB_MACHINES
        ?? '') === 'true',
    },);
  },);
  /**
   One appended line per output, which is the runner's own format.
   */
  const outputs: readonly (readonly [
    string,
    string
  ])[] = [
    [
      'platforms',
      `,${plan.selected
        .join(',',)},`,
    ],
    [
      'desktop_matrix',
      JSON.stringify(plan.matrices
        .desktop,),
    ],
    [
      'linux_x64_leg',
      JSON.stringify(plan.matrices
        .linuxX64,),
    ],
    [
      'desktop_notices',
      String(plan.desktopNotices,),
    ],
    ...Object.entries(plan.jobs,)
      .map(function switchOf([job, runs,]: readonly [
        string,
        boolean
      ]) {
        return [
          job.replaceAll(
            '-',
            '_',
          ),
          String(runs,),
        ] as const;
      },),
  ];
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: outputs.map(function lineOf(entry: readonly [
      string,
      string
    ],): string {
      return outputLine({
        name: entry[0],
        value: entry[1],
      },);
    },)
      .join('',),
  },);
  if (!shouldBuild) {
    say('Skipping the platform announcement: this run builds nothing (its version did not change, or its tag already exists).');
    return;
  }
  announce(plan,);
  await summarise(plan,);
}

await runStep(selectPlatforms,);

//endregion The step
