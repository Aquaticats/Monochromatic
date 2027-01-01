/**
 The lines the check chooser writes into `GITHUB_OUTPUT` for the workflow, one per answer.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import {
  NIGHTLY_FIRST_SLOT,
  nightlySlotCountOf,
  slottedMatrixOf,
} from './ci-push-checks-nightly-machines.ts';
import { QUICK_JOB, } from './ci-push-checks-status-logic.ts';
import type {
  CheckDecision,
  WorkflowEventName,
} from './ci-push-checks-types.ts';

//region The quick checks

/**
 The checks the quick job runs.
 */
const QUICK_CHECK_IDS: ReadonlySet<string> = new Set(CHECK_CATALOGUE
  .filter(function isQuick(check,): boolean {
    return check.job === QUICK_JOB;
  },)
  .map(function idOf(check,): string {
    return check.id;
  },),);

//endregion The quick checks

//region The lines a workflow step writes

/**
 Every line the check chooser writes into `GITHUB_OUTPUT`, one per line, each in the `name=value` form a workflow reads.

 The lines are per check and hold no newline: a check's reason is one sentence, so a step that appends these lines needs
 no heredoc. `checks-run` and `checks-failed` gather the ids, so the one Linux job can read the selected tasks from one
 value instead of twenty. `quick-runs` says whether the quick job has a check to run at all: 36 of the 55 quick jobs of one
 afternoon, 2026-12-31, had none and only set up a machine.

 @param event - the event that started the run

 @param headCommit - the commit this run validates

 @param decisions - each check's answer

 @param recordsDetail - the store's own line, or why this run read none

 @param bounded - whether this run's jobs share the numbered nightly slots

 @returns the lines, in a stable order: the run's own facts, then each check's

 @example
 ```ts
 outputLinesOf({ event: 'push', headCommit, decisions, recordsDetail: '2 run(s) read', bounded: false });
 ```
 */
export function outputLinesOf({
  event,
  headCommit,
  decisions,
  recordsDetail,
  bounded,
}: {
  readonly event: WorkflowEventName;
  readonly headCommit: string;
  readonly decisions: readonly CheckDecision[];
  readonly recordsDetail: string;
  readonly bounded: boolean;
},): readonly string[] {
  /**
   The checks the workflow must run, in catalogue order.
   */
  const running = decisions.filter(function runs(decision: CheckDecision,): boolean {
    return decision.run;
  },);
  /**
   The checks that must be reported as failed without running.
   */
  const failing = decisions.filter(function fails(decision: CheckDecision,): boolean {
    return decision.fail;
  },);
  /**
   The run's own facts, which a workflow reads once, and then each check's answer.
   */
  const lines = [
    `event=${event}`,
    `head=${headCommit}`,
    `records=${recordsDetail}`,
    `bounded=${String(bounded,)}`,
    `checks-run=${idsOf(running,)}`,
    `checks-failed=${idsOf(failing,)}`,
    `quick-runs=${
      String(running.some(function isQuick(decision: CheckDecision,): boolean {
        return QUICK_CHECK_IDS.has(decision.id,);
      },),)
    }`,
  ];
  /**
   How many numbered concurrency slots this run's jobs share.
   */
  const slotCount = nightlySlotCountOf({ decisions, },);
  /**
   The next slot number a matrix leg takes.
   */
  let nextSlot = NIGHTLY_FIRST_SLOT;
  for (const decision of decisions) {
    lines.push(
      `check-${decision.id}-runs=${String(decision.run,)}`,
      `check-${decision.id}-since=${decision.start}`,
      `check-${decision.id}-record=${decision.record}`,
      `check-${decision.id}-carry=${decision.carry ?? ''}`,
      `check-${decision.id}-fail=${String(decision.fail,)}`,
      `check-${decision.id}-reason=${decision.reason}`,
    );
    if (decision.packages !== undefined) {
      lines.push(`check-${decision.id}-packages=${decision.packages}`,);
    }
    if (decision.testFiles !== undefined) {
      lines.push(`check-${decision.id}-test-files=${decision.testFiles}`,);
    }
    if (decision.matrix !== undefined) {
      /**
       The matrix with a slot number on each running leg that holds a GitHub machine.
       */
      const slotted = decision.run
        ? slottedMatrixOf({
          matrix: decision.matrix,
          firstSlot: nextSlot,
          slotCount,
        },)
        : undefined;
      /**
       The matrix text with its slots, and the next slot number after it.
       */
      const {
        matrix: slottedMatrix,
        nextSlot: afterSlot,
      } = slotted ?? {
        matrix: decision.matrix,
        nextSlot,
      };
      nextSlot = afterSlot;
      lines.push(`check-${decision.id}-matrix=${slottedMatrix}`,);
    }
  }
  return lines;
}

/**
 The ids of some checks, as one space-separated value.

 @param decisions - the checks whose ids are named

 @returns each check's id, space-separated

 @example
 ```ts
 idsOf(decisions); // 'unit-logger-core unit-toml-edit-core'
 ```
 */
function idsOf(decisions: readonly CheckDecision[],): string {
  return decisions.map(function idOf(decision: CheckDecision,): string {
    return decision.id;
  },)
    .join(' ',);
}

//endregion The lines a workflow step writes
