/**
 The first way a task's `files` lists and its build steps can disagree: a list named beside a step that writes what it
 holds, which can end the task while the folder is being built. Test support of the suite beside it.

 @module
 */

import type { PantsTarget, } from './pants-build-file-targets-fixture.ts';
import { listHolds, } from './what-a-step-writes-fixture.ts';
import {
  listsOf,
  type Checkout,
} from './what-each-pants-target-writes-and-runs-fixture.ts';

//region A list beside the step that writes it

/**
 One list named beside a step that writes what it holds.
 */
export type ListedWhileWritten = {
  /**
   The target that names the list.
   */
  readonly task: string;
  /**
   The step that writes.
   */
  readonly step: string;
  readonly list: string;
  readonly written: string;
  /**
   A task that runs both: the naming target itself, or one above it that runs the step beside it.
   */
  readonly within: string;
};

/**
 Every list named in one invocation beside a step that writes what it holds. A step the naming target runs itself counts
 in every task; a step another part of the task runs counts in the tasks of packages. The repository root's aggregate tasks
 run many packages' tasks side by side and are not judged for that.

 A step that runs the naming target first is left out: its process starts after the list was read.

 One pairing beside is left out too: a `lint.types` task builds nothing (the owner's answer of 2026-11-29), and a step that
 builds the shared Oxlint configuration writes it only when it is missing or older than its sources, renaming each file
 into place. In `package/config/oxlint:lint` the type check can then still meet the removal of a file the build no longer
 makes.

 @param checkout - the checkout

 @returns one finding for each naming target, step, list and written glob

 @example
 ```ts
 listedWhileWritten(checkout,); // [] when no task lists what a step beside it writes
 ```
 */
export function listedWhileWritten(checkout: Checkout,): readonly ListedWhileWritten[] {
  /**
   Whether each list holds each written glob, worked out once.
   */
  const held = new Map<string, boolean>();
  /**
   Whether a list holds a written glob.

   @param list - list

   @param written - glob

   @returns the remembered answer
   */
  function holds({
    list,
    written,
  }: {
    readonly list: PantsTarget;
    readonly written: string;
  },): boolean {
    /**
     The pair asked about.
     */
    const pair = `${list.address} ${written}`;
    /**
     The answer, worked out now when nobody asked before.
     */
    const answer = held.get(pair,) ?? listHolds({
      list,
      written,
    },);
    held.set(
      pair,
      answer,
    );
    return answer;
  }
  /**
   One finding for each naming target, step, list and written glob, the naming target's own run read first.
   */
  const found = new Map<string, ListedWhileWritten>();
  /**
   Tasks to read: each one's own run first, so a finding names the smallest task that holds it.
   */
  const tasks = [...checkout.run
    .keys(),].toSorted(function smallestFirst(
      one: string,
      another: string,
    ) {
      return (checkout.run
        .get(one,)
        ?.length
        ?? 0)
        - (checkout.run
          .get(another,)
          ?.length
          ?? 0);
    },);
  for (const within of tasks) {
    /**
     Everything this task runs.
     */
    const run = checkout.run
      .get(within,)
      ?? [];
    /**
     Steps of this task that write something a list could hold.
     */
    const writers = run.filter(function writes(step,) {
      return (checkout.written
        .get(step.address,)
        ?? []).length > 0;
    },);
    if (writers.length === 0) continue;
    for (const task of run) {
      /**
       The lists this target names.
       */
      const lists = listsOf({
        task,
        targets: checkout.targets,
      },);
      if (lists.length === 0) continue;
      /**
       What this target runs itself.
       */
      const own = new Set((checkout.run
        .get(task.address,)
        ?? []).map(function addressOfStep(step,) {
          return step.address;
        },),);
      for (const step of writers) {
        if ((step.address === task.address)
          // Only packages' tasks are judged for a step that another part of the task runs.
          || ((!own.has(step.address,)) && within.startsWith(':',))
          || (checkout.run
            .get(step.address,)
            ?? []).includes(task,)
          || ((!own.has(step.address,))
            && (task.name === 'lint.types')
            && step.block
              .includes('ensureOxlintConfig()',))) continue;
        for (const written of checkout.written
          .get(step.address,)
          ?? []) {
          for (const list of lists) {
            /**
             What tells this finding from another.
             */
            const key = `${task.address} ${step.address} ${list.address} ${written}`;
            if ((!found.has(key,)) && holds({
              list,
              written,
            },)) {
              found.set(
                key,
                {
                  task: task.address,
                  step: step.address,
                  list: list.address,
                  written,
                  within,
                },
              );
            }
          }
        }
      }
    }
  }
  return [...found.values(),];
}

//endregion A list beside the step that writes it
