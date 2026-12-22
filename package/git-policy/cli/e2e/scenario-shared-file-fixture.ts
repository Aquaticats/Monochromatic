/**
 Two agents editing one file:
 far-apart hunks must both land;
 overlapping hunks fail as a reported replay conflict.

 Each agent prepares its own hunk against the base while the wrapper holds it at the service-prepared phase,
 so the first agent lands first and the second agent's captured change is replayed onto the branch:
 far-apart independent hunks merge cleanly,
 and overlapping independent hunks conflict.

 @module
 */

import {
  joinLines,
  splitLines,
} from './content-fixture.ts';
import {
  releasePreparedAttempt,
  startPreparedAttempt,
} from './prepared-commit-barrier-fixture.ts';
import { realGit, } from './repository-fixture.ts';
import { repositoryOptions, } from './scenario-helper-fixture.ts';
import { settleServiceWork, } from './service-settle-fixture.ts';
import type {
  ScenarioContext,
  ScenarioDefinition,
} from './scenario-model-fixture.ts';
import {
  FAR_HUNK,
  FIRST_AGENT_LABEL,
  FIRST_HUNK,
  LINE_SUFFIX_MAX,
  SECOND_AGENT_LABEL,
  SHARED_LINES,
  SHARED_PATH,
  overlappingSecondStart,
  sharedHunkContent,
} from './shared-file-hunk-fixture.ts';
import {
  type SharedHunkRun,
  sharedNonOverlappingExpectations,
  sharedOverlapExpectations,
} from './shared-file-hunk-expectations-fixture.ts';
import {
  readWorktree,
  writeWorktree,
} from './worker-fixture.ts';

//region Workload

/**
 Prepares both agents independently against the base while both are held before the service,
 releases the first and awaits its landing, then releases the second to replay onto the branch.

 @param context - scenario context

 @param firstFrom - first line the first agent edits

 @param secondFrom - first line the second agent edits

 @returns both finished attempts, their marker waits, the tip text, and intended content

 @example
 ```ts
 await runSharedFilePair({ context, firstFrom: 6, secondFrom: 44 });
 ```
 */
async function runSharedFilePair({
  context,
  firstFrom,
  secondFrom,
}: Readonly<{
  context: ScenarioContext;
  firstFrom: number;
  secondFrom: number;
}>,): Promise<SharedHunkRun> {
  /**
   Base bytes before either agent edits.
   */
  const base = (await readWorktree({
    repository: context.repository,
    path: SHARED_PATH,
  },)).bytes ?? Buffer.from('\n',);
  /**
   Intended content of both agents.
   */
  const content = sharedHunkContent({
    baseLines: splitLines(base,),
    firstFrom,
    secondFrom,
  },);
  await writeWorktree({
    ...context,
    path: SHARED_PATH,
    bytes: Buffer.from(content.first,),
  },);
  /**
   First agent, prepared against the base and held before the service.
   */
  const first = await startPreparedAttempt({
    context,
    label: FIRST_AGENT_LABEL,
    paths: [SHARED_PATH,],
  },);
  await writeWorktree({
    ...context,
    path: SHARED_PATH,
    bytes: Buffer.from(content.second,),
  },);
  /**
   Second agent, prepared against the same base and held behind the first.
   */
  const second = await startPreparedAttempt({
    context,
    label: SECOND_AGENT_LABEL,
    paths: [SHARED_PATH,],
  },);
  await releasePreparedAttempt(first.directory,);
  /**
   First agent, landed.
   */
  const firstRecord = await first.attempt
    .finished;
  /**
   The scenario repository's Git directory and commit service.
   */
  const {
    gitDir,
    service,
  } = context.repository;
  // The first landing's after-commit records settle before its service ends.
  await settleServiceWork(gitDir,);
  // The agents prepared independently, so the second is treated as captured from elsewhere:
  // a restarted service remembers no landed capture stamp, and replay decides by subsumption and merge.
  await service.restart();
  await releasePreparedAttempt(second.directory,);
  /**
   Second agent, replayed onto the branch the first landed on.
   */
  const secondRecord = await second.attempt
    .finished;
  /**
   `shared.txt` at the branch tip.
   */
  const tip = await realGit({
    repository: context.repository,
    args: [
      'cat-file',
      'blob',
      `HEAD:${SHARED_PATH}`,
    ],
  },);
  return {
    attempts: [
      firstRecord,
      secondRecord,
    ],
    arrivals: [
      {
        label: FIRST_AGENT_LABEL,
        arrival: first.arrival,
      },
      {
        label: SECOND_AGENT_LABEL,
        arrival: second.arrival,
      },
    ],
    tip,
    content,
  };
}

/**
 Shared-file repository setup.

 @param random - seeded source

 @returns options with the shared file

 @example
 ```ts
 sharedRepository(random);
 ```
 */
function sharedRepository(random: Parameters<ScenarioDefinition['repository']>[0],): ReturnType<ScenarioDefinition['repository']> {
  return repositoryOptions({
    seedFiles: [{
      path: SHARED_PATH,
      bytes: joinLines(Array.from(
        { length: SHARED_LINES, },
        function line(
          _unused,
          index,
        ) {
          return `shared base line ${String(index,)} ${String(random.integer({
          min: 0,
          max: LINE_SUFFIX_MAX,
        },),)}`;
        },
      ),),
    },],
  },);
}

//endregion Workload

//region Scenarios

/**
 Non-overlapping hunks in one file.
 */
const sharedNonOverlapping: ScenarioDefinition = {
  name: 'shared-file-non-overlapping-hunks',
  group: 'concurrency',
  summary: 'two agents independently prepare far-apart hunks in one file and the second replays onto the first landing',
  repository: sharedRepository,
  async run(context,) {
    /**
     First agent's hunk start.
     */
    const firstFrom = context.random
      .integer(FIRST_HUNK,);
    /**
     Second agent's far-apart hunk start.
     */
    const secondFrom = context.random
      .integer(FAR_HUNK,);
    /**
     Finished pair run.
     */
    const run = await runSharedFilePair({
      context,
      firstFrom,
      secondFrom,
    },);
    return sharedNonOverlappingExpectations(run,);
  },
};

/**
 Overlapping hunks in one file.
 */
const sharedOverlapping: ScenarioDefinition = {
  name: 'shared-file-overlapping-hunks',
  group: 'concurrency',
  summary: 'two agents independently prepare overlapping hunks in one file; the first lands and the second reports a replay conflict',
  repository: sharedRepository,
  async run(context,) {
    /**
     First agent's hunk start.
     */
    const firstFrom = context.random
      .integer(FIRST_HUNK,);
    /**
     Finished pair run.
     */
    const run = await runSharedFilePair({
      context,
      firstFrom,
      secondFrom: overlappingSecondStart(firstFrom,),
    },);
    return sharedOverlapExpectations(run,);
  },
};

/**
 Shared-file scenarios in report order.
 */
export const SHARED_FILE_SCENARIOS: readonly ScenarioDefinition[] = [
  sharedNonOverlapping,
  sharedOverlapping,
];

//endregion Scenarios
