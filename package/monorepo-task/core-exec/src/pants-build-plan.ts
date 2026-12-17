/**
 Planning one package's mise tasks into Pants targets.

 Every task either gets one expressible plan or is refused by name with its reason. A plan that refers to another
 local task is refused when that task is refused, so a generated BUILD file never names a missing target.

 @module
 */

import {
  variablesOf,
} from './pants-build-fields.ts';
import {
  tasksOf,
} from './pants-build-extends.ts';
import {
  planTaskOf,
} from './pants-build-task-plan.ts';
import type {
  RefusedTaskPlan,
  TaskPlan,
  TomlTable,
} from './pants-build-types.ts';

export {
  directChildrenOf,
  pantsTargetName,
  variablesOf,
} from './pants-build-fields.ts';

/**
 Name the refused reference that blocks a plan, if any.

 @param current - plan being checked

 @param plansByName - plans indexed by task name

 @returns refusal reason, or an empty string when every reference is usable

 @example
 ```ts
 refusalReasonOf({ current: plan, plansByName });
 ```
 */
function refusalReasonOf({
  current,
  plansByName,
}: {
  readonly current: TaskPlan;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
},): string {
  if (current.kind === 'refused') {
    return current.reason;
  }
  for (const localName of current.localReferences) {
    /**
     The plan of the local task this plan references.
     */
    const dependency = plansByName.get(localName,);
    if (dependency === undefined) {
      return `references missing task "${localName}"`;
    }
    if (dependency.kind === 'refused') {
      return `uses refused task "${localName}": ${dependency.reason}`;
    }
  }
  return '';
}

//region Package planning

/**
 Plan every task of one package configuration.

 @param rootConfig - decoded root configuration

 @param packageConfig - decoded package configuration

 @param packagePath - package path relative to the repository

 @returns one plan per declared task, in declaration order

 @example
 ```ts
 const plans = planPackageTasks({ rootConfig, packageConfig, packagePath: 'package/a/b' });
 ```
 */
export function planPackageTasks({
  rootConfig,
  packageConfig,
  packagePath,
}: {
  readonly rootConfig: TomlTable;
  readonly packageConfig: TomlTable;
  readonly packagePath: string;
},): readonly TaskPlan[] {
  /**
   Root variables, package variables and templates.
   */
  const {
    rootVars,
    packageVars,
    templates,
  } = variablesOf({
    rootConfig,
    packageConfig,
  },);
  /**
   The package task definitions in declaration order.
   */
  const tasks = tasksOf({
    config: packageConfig,
    templates,
  },);
  /**
   Every task name in declaration order.
   */
  const taskNames = tasks.map(function nameOf(task,) {
    return task.name;
  },);
  /**
   Plans indexed by task name.
   */
  const plansByName = new Map<string, TaskPlan>();
  /**
   Task names in declaration order.
   */
  const order: string[] = [];
  for (const task of tasks) {
    plansByName.set(
      task.name,
      planTaskOf({
        task,
        packagePath,
        taskNames,
        rootVars,
        packageVars,
      },),
    );
    order.push(task.name,);
  }

  /**
   Whether the last refusal-propagation pass changed a plan.
   */
  const pass = { changed: true, };
  while (pass.changed) {
    pass.changed = false;
    for (const name of order) {
      /**
       The plan being checked in this pass.
       */
      const current = plansByName.get(name,);
      if ((current === undefined) || (current.kind === 'refused')) {
        continue;
      }
      /**
       The reason this plan must be refused, when one of its references is refused.
       */
      const refusalReason = refusalReasonOf({
        current,
        plansByName,
      });
      if (refusalReason !== '') {
        plansByName.set(
          name,
          {
            kind: 'refused',
            taskName: name,
            reason: refusalReason,
          },
        );
        pass.changed = true;
      }
    }
  }

  return order.map(function planOf(name,) {
    /**
     The plan stored for this task name.
     */
    const plan = plansByName.get(name,);
    if (plan === undefined) {
      return {
        kind: 'refused',
        taskName: name,
        reason: 'task plan was not produced',
      } satisfies RefusedTaskPlan;
    }
    return plan;
  },);
}

//endregion Package planning
