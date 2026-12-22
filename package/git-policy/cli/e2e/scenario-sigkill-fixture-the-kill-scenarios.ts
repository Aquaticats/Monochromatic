/**
 The kill-and-recover scenario and its catalog entries.
 */

import { synthesizeText, } from './content-fixture.ts';
import {
  ageAbandonedScratchTrees,
  waitForScratchTreesCollected,
} from './leftover-fixture.ts';
import {
  repositoryOptions,
  seedTexts,
} from './scenario-helper-fixture.ts';
import type { RepositoryOptions, } from './repository-fixture.ts';
import {
  allSucceeded,
  type Expectations,
  type ScenarioContext,
  type ScenarioDefinition,
} from './scenario-model-fixture.ts';
import {
  runWrapper,
  startAttempt,
  writeWorktree,
} from './worker-fixture.ts';
import {
  type KillPoint,
  OUTCOMES,
  reachPoint,
  victimOutcome,
} from './scenario-sigkill-fixture-the-kill-points.ts';

/**
 Kills the victim at a point,
 lets a bystander finish,
 recovers,
 and commits again.

 @param context - scenario context

 @param point - where the victim is killed

 @returns expectations

 @example
 ```ts
 await killAndRecover({ context, point: 'editor-open' });
 ```
 */
async function killAndRecover({
  context,
  point,
}: Readonly<{
  context: ScenarioContext;
  point: KillPoint;
}>,): Promise<Expectations> {
  await Promise.all([
    'victim.txt',
    'bystander.txt',
  ].map(async function rewrite(path,) {
    await writeWorktree({
      ...context,
      path,
      bytes: synthesizeText({
        random: context.random
          .fork(path,),
        size: 800,
      },),
    },);
  },),);
  /**
   Victim at its kill point.
   */
  const {
    victim,
    bystander: startBystander,
    expectations,
  } = await reachPoint({
    context,
    point,
  },);
  /**
   Bystander started while the victim is at the point.
   */
  const bystander = await startBystander();
  // The victim's kill is already done at the points that freeze the service; the caller runs it again at the others.
  victim.kill();
  if ((point === 'queued') || (point === 'after-landing'))
    context.repository
      .service
      .resume();
  /**
   Settled victim and bystander.
   */
  const [victimRecord, bystanderRecord,] = await Promise.all([
    victim.finished,
    bystander.finished,
  ],);
  // A killed client leaves its scratch tree until the age sweep collects it; age it so the follow-up commit's landing sweeps it.
  await ageAbandonedScratchTrees(context.repository,);
  await runWrapper({
    ...context,
    label: 'recovery status',
    args: [
      'status',
      '--short',
    ],
    mustSucceed: true,
  },);
  await writeWorktree({
    ...context,
    path: 'follow-up.txt',
    bytes: synthesizeText({
      random: context.random
        .fork('follow-up',),
      size: 400,
    },),
  },);
  /**
   Follow-up after recovery.
   */
  const followUp = await (await startAttempt({
    ...context,
    label: 'follow-up',
    paths: ['follow-up.txt',],
    mode: 'explicit',
  },)).finished;
  await waitForScratchTreesCollected(context.repository,);
  return [
    ...expectations,
    allSucceeded({
      name: 'bystander-succeeds',
      attempts: [bystanderRecord,],
    },),
    allSucceeded({
      name: 'follow-up-commit-succeeds',
      attempts: [followUp,],
    },),
    await victimOutcome({
      context,
      outcome: OUTCOMES[point],
      victim: victimRecord,
    },),
    ...point === 'offset' ? [] : [{
      name: 'victim-was-killed',
      holds: victimRecord.killed,
      detail: `the victim exited ${String(victimRecord.outcome
        .exitCode,)} before the kill reached it`,
    },],
  ];
}

/**
 Builds the kill scenario for one point.

 @param point - where the victim is killed

 @param summary - one-line description for the report

 @returns scenario definition

 @example
 ```ts
 killScenario({ point: 'editor-written', summary: 'kill with the message final' });
 ```
 */
function killScenario({
  point,
  summary,
}: Readonly<{
  point: KillPoint;
  summary: string;
}>,): ScenarioDefinition {
  return {
    name: `sigkill-${point}`,
    group: 'concurrency',
    // Before the service owns the victim's commit it never lands, and the bystander never loses a race to it;
    // a seeded offset can kill during the exchange with the service after the bystander started.
    replayPlumbing: 'unused',
    summary,
    repository(random,): RepositoryOptions {
      return repositoryOptions({
        seedFiles: seedTexts({
          random,
          paths: [
            'victim.txt',
            'bystander.txt',
            'follow-up.txt',
          ],
        },),
        afterCommitRecords: true,
      },);
    },
    async run(context,): Promise<Expectations> {
      return await killAndRecover({
        context,
        point,
      },);
    },
  };
}

//endregion Workload

/**
 Client kill scenarios in the order a commit passes the points.
 */
export const SIGKILL_SCENARIOS: readonly ScenarioDefinition[] = [
  killScenario({
    point: 'editor-open',
    summary: 'SIGKILL one agent while its message editor is open, before anything reaches the service, while another commits, then recover',
  },),
  killScenario({
    point: 'editor-written',
    summary: 'SIGKILL one agent after its editor wrote the final message, before anything reaches the service, while another commits, then recover',
  },),
  killScenario({
    point: 'queued',
    summary: 'SIGKILL one agent whose prepared commit waits at a frozen service while another queues behind it, then recover',
  },),
  killScenario({
    point: 'after-landing',
    summary: 'SIGKILL one agent the instant its commit landed, while another commits, then recover',
  },),
  killScenario({
    point: 'offset',
    summary: 'SIGKILL one committing agent at a seeded offset while another commits, then recover',
  },),
];
