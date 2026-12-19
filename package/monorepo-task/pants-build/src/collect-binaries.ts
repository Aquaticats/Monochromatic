/**
 Collecting executable names from one task plan.

 @module
 */

import type {
  TaskPlan,
} from './types.ts';

/**
 Add every executable a task plan names to the binary set.

 @param plan - plan to inspect

 @param into - binary set updated in place

 @example
 ```ts
 collectBinaries({ plan, into });
 ```
 */
export function collectBinaries({
  plan,
  into,
}: {
  readonly plan: TaskPlan;
  readonly into: Set<string>;
},): void {
  if ((plan.kind === 'node-inline') || (plan.kind === 'sequence')
    || (plan.kind === 'fanout')
    || (plan.kind === 'unsupported')) {
    into.add('node',);
  }
  if ((plan.argv !== undefined) && (plan.argv[0] !== undefined)) {
    into.add(plan.argv[0],);
  }
  for (const binary of plan.extraBinaries ?? []) {
    into.add(binary,);
  }
  for (const step of plan.steps ?? []) {
    if (step.argv?.[0] !== undefined) {
      into.add(step.argv[0],);
    }
    if (step.plan
      ?.kind
      === 'argv') {
      if (step.plan
        .argv?.[0]
        !== undefined) {
        into.add(step.plan
          .argv[0],);
      }
    }
    else if (step.plan
      ?.kind
      === 'node-inline') {
      into.add('node',);
    }
    for (const binary of step.plan
      ?.extraBinaries
      ?? []) {
      into.add(binary,);
    }
  }
}
