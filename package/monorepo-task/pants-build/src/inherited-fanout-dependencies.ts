/**
 Dependency addresses a fanout task passes to its descendant targets.

 @module
 */

import {
  dependsOf,
} from './render-target.ts';
import type {
  RepositoryTasks,
  TaskDefinition,
  TaskPlan,
} from './types.ts';

/**
 Collect dependency addresses fanout tasks pass to their descendant targets.

 @param tasksByName - resolved tasks keyed by mise task name

 @param plans - plans keyed by mise task name

 @param repo - repository task index

 @returns inherited dependency addresses keyed by task name

 @example
 ```ts
 inheritedFanoutDependencies({ tasksByName, plans, repo });
 ```
 */
export function inheritedFanoutDependencies({
  tasksByName,
  plans,
  repo,
}: {
  readonly tasksByName: ReadonlyMap<string, TaskDefinition>;
  readonly plans: ReadonlyMap<string, TaskPlan>;
  readonly repo: RepositoryTasks;
},): Map<string, string[]> {
  /**
   Inherited dependency addresses keyed by task name.
   */
  const inherited = new Map<string, string[]>();
  /**
   Whether one propagation round added a dependency.
   */
  let changed = true;
  while (changed) {
    changed = false;
    for (const [taskName, task] of tasksByName) {
      /**
       Plan of the fanout parent, when this task is a fanout.
       */
      const plan = plans.get(taskName,);
      if (plan?.kind !== 'fanout') {
        continue;
      }
      /**
       Dependencies the task itself declares.
       */
      const ownDependencies = dependsOf({
        task,
        repo,
      },);
      /**
       Dependencies every child target waits for.
       */
      const dependencies = [...new Set([
        ...(inherited.get(taskName,) ?? []),
        ...ownDependencies.addresses,
      ],)];
      if (dependencies.length === 0) {
        continue;
      }
      for (const childName of plan.children ?? []) {
        if (!tasksByName.has(childName,)) {
          continue;
        }
        /**
         Dependencies already inherited by the child.
         */
        const current = inherited.get(childName,) ?? [];
        /**
         Dependencies inherited by the child after this round.
         */
        const next = [...current];
        for (const address of dependencies) {
          if (!next.includes(address,)) {
            next.push(address,);
          }
        }
        if (next.length !== current.length) {
          inherited.set(
            childName,
            next,
          );
          changed = true;
        }
      }
    }
  }
  return inherited;
}
