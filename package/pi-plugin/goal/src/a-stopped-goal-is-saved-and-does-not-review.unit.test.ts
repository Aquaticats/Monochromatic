/**
 Built-artifact tests for settlement behavior after an explicit user stop.

 @module
 */

import type {
  ExtensionAPI,
  ExtensionContext,
} from '@earendil-works/pi-coding-agent';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  reduceGoalEvents,
  registerGoalSettlementReview,
  type ActiveGoalState,
  type GoalControllerState,
  type GoalLifecycleHandle,
} from '../dist/final/node/index.mjs';

/** Stable start timestamp. */
const STARTED_AT = '2026-08-26T00:00:00.000Z';

/** Stable completion timestamp. */
const COMPLETED_AT = '2026-08-26T00:01:00.000Z';

/**
 Build active settlement-test goal.

 @returns active goal state
 */
function activeGoal(): ActiveGoalState {
  /** Reduced active fixture. */
  const goal = reduceGoalEvents([{
    kind: 'run_started',
    runId: 'run-1',
    generationId: 'generation-1',
    objective: 'Explain why 67 is prime in five ways',
    startedAt: STARTED_AT,
    startBoundary: 'leaf-before-start',
    continuationSequence: 0,
    transitionedAt: STARTED_AT,
  },],);
  if (goal.phase !== 'active')
    throw new Error('expected active completion fixture',);
  return goal;
}

/**
 Build active controller fixture.

 @returns active controller
 */
function activeController(): GoalControllerState {
  return {
    goal: activeGoal(),
    runtimeEpoch: 'runtime-1',
    settlementSequence: 0,
    shutdown: false,
  };
}

await describe({
  name: registerGoalSettlementReview.name,
  children: [
    it({
      name: 'suppresses review when the settled event itself reports an abort',
      fn: async () => {
        /** Captured handlers by event name. */
        const handlers = new Map<string, ((event: unknown, context: ExtensionContext) => unknown)[]>();
        /** Fake Pi registration seam. */
        const pi = {
          on(event: string, handler: (event: unknown, context: ExtensionContext) => unknown,) {
            handlers.set(event, [...(handlers.get(event,) ?? []), handler,],);
          },
        } as unknown as ExtensionAPI;
        /** Mutable controller state observed by lifecycle. */
        const state = { value: activeController(), };
        /** Review call count. */
        const reviews = { value: 0, };
        /** Fake lifecycle seam. */
        const lifecycle: GoalLifecycleHandle = {
          currentController() {
            return state.value;
          },
          applyTransition({ transition, }) {
            state.value = transition.controller;
          },
          deliverPendingKickoff() {
            return false;
          },
        };
        registerGoalSettlementReview({
          pi,
          lifecycle,
          async reviewer() {
            reviews.value += 1;
            return {
              verdict: {
                approved: true,
                rationale: 'Complete.',
                remainingWork: '',
              },
              reviewerIdentity: 'review/model',
              attemptedReviewerIdentities: ['review/model',],
              transcriptTruncated: false,
            };
          },
          async handleReviewerUnavailable() {
            throw new Error('unexpected unavailable fallback',);
          },
          createId() {
            return 'fixture-id';
          },
          now() {
            return COMPLETED_AT;
          },
        },);
        /** Focused final-settlement context. */
        const context = {
          isIdle() {
            return true;
          },
          hasPendingMessages() {
            return false;
          },
          signal: undefined,
          ui: {
            notify() {},
          },
          sessionManager: {
            getLeafId() {
              return 'leaf-current';
            },
          },
        } as unknown as ExtensionContext;
        const settled = handlers.get('agent_settled',)?.[0];
        if (settled === undefined)
          throw new Error('goal settlement handler missing',);
        await settled({
          type: 'agent_settled',
          aborted: true,
        }, context,);
        expect(reviews.value,).toBe(0,);
        expect(state.value.goal.phase,).toBe('active',);
      },
    },),
    it({
      name: 'suppresses review on settled abort, names live processes, and keeps the goal saved',
      fn: async () => {
        /** Captured handlers by event name. */
        const handlers = new Map<string, ((event: unknown, context: ExtensionContext) => unknown)[]>();
        /** Fake Pi registration seam. */
        const pi = {
          on(event: string, handler: (event: unknown, context: ExtensionContext) => unknown,) {
            handlers.set(event, [...(handlers.get(event,) ?? []), handler,],);
          },
        } as unknown as ExtensionAPI;
        /** Mutable controller state observed by lifecycle. */
        const state = { value: activeController(), };
        /** Review call count. */
        const reviews = { value: 0, };
        /** Notifications shown to the person. */
        const notifications: string[] = [];
        /** Fake lifecycle seam. */
        const lifecycle: GoalLifecycleHandle = {
          currentController() {
            return state.value;
          },
          applyTransition({ transition, }) {
            state.value = transition.controller;
          },
          deliverPendingKickoff() {
            return false;
          },
        };
        registerGoalSettlementReview({
          pi,
          lifecycle,
          async reviewer() {
            reviews.value += 1;
            return {
              verdict: {
                approved: true,
                rationale: 'Complete.',
                remainingWork: '',
              },
              reviewerIdentity: 'review/model',
              attemptedReviewerIdentities: ['review/model',],
              transcriptTruncated: false,
            };
          },
          async handleReviewerUnavailable() {
            throw new Error('unexpected unavailable fallback',);
          },
          createId() {
            return 'fixture-id';
          },
          now() {
            return COMPLETED_AT;
          },
        },);
        /** Focused final-settlement context. */
        const context = {
          isIdle() {
            return true;
          },
          hasPendingMessages() {
            return false;
          },
          signal: undefined,
          ui: {
            notify(message: string,) {
              notifications.push(message,);
            },
          },
          sessionManager: {
            getLeafId() {
              return 'leaf-current';
            },
          },
        } as unknown as ExtensionContext;
        const toolResult = handlers.get('tool_result',)?.[0];
        const settled = handlers.get('agent_settled',)?.[0];
        if ((toolResult === undefined) || (settled === undefined))
          throw new Error('goal settlement handlers missing',);
        await toolResult({
          type: 'tool_result',
          toolName: 'process',
          details: {
            action: 'start',
            success: true,
            process: {
              id: 'proc_build',
              name: 'build',
              status: 'running',
            },
          },
        }, context,);
        await settled({
          type: 'agent_settled',
          aborted: true,
        }, context,);
        expect(reviews.value,).toBe(0,);
        expect(state.value.goal.phase,).toBe('active',);
        expect(notifications,).toHaveLength(1,);
        expect(notifications[0],).toContain('build (proc_build)',);
        await settled({
          type: 'agent_settled',
          aborted: false,
        }, context,);
        expect(reviews.value,).toBe(0,);
      },
    },),
  ],
},);
