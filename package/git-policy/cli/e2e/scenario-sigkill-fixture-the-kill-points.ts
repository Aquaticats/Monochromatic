/**
 The kill points and victim outcomes of the SIGKILL scenario.
 */

import { setTimeout as sleep, } from 'node:timers/promises';
import {
  holdAt,
  reached,
} from './barrier-fixture.ts';
import { editorOptions, } from './editor-attempt-fixture.ts';
import { killWhenLanded, } from './landing-kill-fixture.ts';
import type { AttemptRecord, } from './ledger-fixture.ts';
import { landedCommit, } from './landed-commit-fixture.ts';
import type {
  Expectations,
  ScenarioContext,
} from './scenario-model-fixture.ts';
import {
  queuedExpectation,
  startQueued,
} from './scenario-queue-fixture.ts';
import { planFaultOffset, } from './seeded-schedule-fixture.ts';
import { readBranchTip, } from './work-record-fixture.ts';
import {
  type StartedAttempt,
  startAttempt,
} from './worker-fixture.ts';

//region Constants

/**
 Seeded kill window after start, in milliseconds.
 */
const KILL_WINDOW = {
  minMs: 20,
  maxMs: 600,
} as const;

/**
 The points a client is killed at.
 */
export type KillPoint = 'after-landing' | 'editor-open' | 'editor-written' | 'offset' | 'queued';

/**
 What the kill leaves of the victim's commit.
 `nothing` for a point before the commit reaches the service,
 `landed` for a point after it landed,
 `either` for a time offset.
 */
type VictimOutcome = 'either' | 'landed' | 'nothing';

/**
 Outcome each point leaves.
 */
export const OUTCOMES: Readonly<Record<KillPoint, VictimOutcome>> = {
  'after-landing': 'landed',
  'editor-open': 'nothing',
  'editor-written': 'nothing',
  offset: 'either',
  queued: 'nothing',
};

//endregion Constants

//region Workload

/**
 Starts the victim and brings it to the kill point.

 @param context - scenario context

 @param point - where the victim is killed

 @returns the victim, a bystander start, and what the wait for the point came to

 @example
 ```ts
 await reachPoint({ context, point: 'editor-open' });
 ```
 */
export async function reachPoint({
  context,
  point,
}: Readonly<{
  context: ScenarioContext;
  point: KillPoint;
}>,): Promise<Readonly<{
  victim: StartedAttempt;
  bystander: () => Promise<StartedAttempt>;
  expectations: Expectations;
}>> {
  /**
   Starts the bystander, a plain explicit-path commit of its own file.

   @returns the started bystander
   */
  async function startBystander(): Promise<StartedAttempt> {
    return await startAttempt({
      ...context,
      label: 'bystander',
      paths: ['bystander.txt',],
      mode: 'explicit',
    },);
  }
  if ((point === 'editor-open') || (point === 'editor-written')) {
    /**
     Victim that opens the scripted editor.
     */
    const victim = await startAttempt({
      ...context,
      label: 'victim',
      paths: ['victim.txt',],
      mode: 'explicit',
      ...editorOptions({ repository: context.repository, },),
    },);
    await holdAt({
      repository: context.repository,
      token: victim.token,
      event: point,
    },);
    /**
     Whether the editor reached the point.
     */
    const arrival = await reached({
      repository: context.repository,
      token: victim.token,
      running: victim.running,
      event: point,
    },);
    return {
      victim,
      bystander: startBystander,
      expectations: [{
        name: 'victim-reached-point',
        holds: arrival === 'marker',
        detail: `victim ${arrival} before its editor reached ${point}`,
      },],
    };
  }
  if (point === 'queued') {
    context.repository
      .service
      .stall();
    /**
     Victim prepared and connected to the frozen service.
     */
    const victim = await startQueued({
      context,
      label: 'victim',
      paths: ['victim.txt',],
    },);
    return {
      victim: victim.attempt,
      // The bystander queues behind the victim, so both are accepted before the service runs again.
      bystander: async function queueBystander(): Promise<StartedAttempt> {
        return (await startQueued({
          context,
          label: 'bystander',
          paths: ['bystander.txt',],
        },)).attempt;
      },
      expectations: [queuedExpectation([victim,],),],
    };
  }
  /**
   Tip of the branch before the victim starts.
   */
  const head = await readBranchTip(context.repository,);
  /**
   Victim that commits plainly.
   */
  const victim = await startAttempt({
    ...context,
    label: 'victim',
    paths: ['victim.txt',],
    mode: 'explicit',
  },);
  if (point === 'offset') {
    await sleep(planFaultOffset({
      random: context.random
        .fork('kill',),
      ...KILL_WINDOW,
    },),);
    return {
      victim,
      bystander: startBystander,
      expectations: [],
    };
  }
  /**
   Whether the branch moved before the victim settled; the service stays frozen until the caller resumes it.
   */
  const arrival = await killWhenLanded({
    context,
    victim,
    from: head,
  },);
  return {
    victim,
    bystander: startBystander,
    expectations: [{
      name: 'victim-reached-point',
      holds: arrival === 'moved',
      detail: `victim ${arrival} before its commit landed`,
    },],
  };
}

/**
 Expectation that the victim's commit is on the branch exactly as often as its kill point allows.

 @param context - scenario context

 @param outcome - what the point leaves

 @param victim - the finished victim

 @returns the expectation record

 @example
 ```ts
 await victimOutcome({ context, outcome: 'nothing', victim });
 ```
 */
export async function victimOutcome({
  context,
  outcome,
  victim,
}: Readonly<{
  context: ScenarioContext;
  outcome: VictimOutcome;
  victim: AttemptRecord;
}>,): Promise<Expectations[number]> {
  /**
   Commits carrying the victim's token.
   */
  const landed = (await landedCommit({
    context,
    attempt: victim,
  },)).split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },);
  return {
    name: `victim-commit-${outcome}`,
    holds: outcome === 'either'
      ? landed.length <= 1
      : landed.length === (outcome === 'landed' ? 1 : 0),
    detail: `${String(landed.length,)} commits carry the victim's token`,
  };
}
