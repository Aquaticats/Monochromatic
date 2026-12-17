/**
 Planning one task into its Pants target.

 @module
 */

import {
  parseShellWords,
} from './pants-build-argv.ts';
import {
  directChildrenOf,
  pantsTargetName,
  taskFieldsOf,
} from './pants-build-fields.ts';
import {
  commandErrorOf,
  dependsOf,
  miseRunReferenceOf,
  referenceOf,
  stepOf,
} from './pants-build-references.ts';
import {
  expandVariables,
  trimTrailingLineBreaks,
} from './pants-build-template.ts';
import {
  NODE_INLINE_SHELL,
  type ArgvTaskPlan,
  type FanoutTaskPlan,
  type NodeInlineTaskPlan,
  type RefusedTaskPlan,
  type TaskDefinition,
  type TaskPlan,
  type TaskReference,
  type TaskStep,
  type TomlTable,
} from './pants-build-types.ts';

//region Task planning

/**
 Classify one resolved task into its Pants plan.

 @param task - task definition

 @param packagePath - package path relative to the repository

 @param taskNames - sibling task names

 @param rootVars - root variables

 @param packageVars - package variables

 @returns the task plan

 @example
 ```ts
 planTaskOf({ task, packagePath: 'package/a/b', taskNames: ['build'], rootVars: {}, packageVars: {} });
 ```
 */
export function planTaskOf({
  task,
  packagePath,
  taskNames,
  rootVars,
  packageVars,
}: {
  readonly task: TaskDefinition;
  readonly packagePath: string;
  readonly taskNames: readonly string[];
  readonly rootVars: TomlTable;
  readonly packageVars: TomlTable;
},): TaskPlan {
  /**
   Build one refusal plan for this task.

   @param reason - why the task is refused

   @returns the refusal plan
   */
  function refuse(reason: string,): RefusedTaskPlan {
    return {
      kind: 'refused',
      taskName: task.name,
      reason,
    };
  }
  if (task.resolutionError !== undefined) {
    return refuse(task.resolutionError,);
  }
  /**
   Task fields after resolving `extends`.
   */
  const {merged} = task;
  /**
   This task's Pants target name.
   */
  const targetName = pantsTargetName(task.name,);
  /**
   The resolved simple fields.
   */
  const fields = taskFieldsOf({
    merged,
    packagePath,
    rootVars,
    packageVars,
  },);
  if ((fields.timeout === undefined) || (fields.workdir === undefined)
    || (fields.extraEnvVars === undefined)
    || (fields.hidden === undefined)
    || (fields.error !== undefined)) {
    return refuse(fields.error ?? 'task fields could not be read',);
  }
  /**
   The resolved `depends` list.
   */
  const depends = dependsOf({
    value: merged.depends,
    packagePath,
    taskNames,
    rootVars,
    packageVars,
  },);
  if ((depends.references === undefined) || (depends.error !== undefined)) {
    return refuse(depends.error ?? 'depends could not be read',);
  }
  /**
   Fields shared by every emitted plan.
   */
  const base = {
    taskName: task.name,
    targetName,
    timeout: fields.timeout,
    workdir: fields.workdir,
    extraEnvVars: fields.extraEnvVars,
    hidden: fields.hidden,
    dependencies: depends.references,
    localReferences: depends.references
      .map(function nameOf(reference,) {
        return reference.localName;
      },)
      .filter(function present(name,): name is string {
        return name !== undefined;
      },),
  };

  /**
   The task body as declared.
   */
  const rawRun = merged.run;
  if ((rawRun === undefined) || (rawRun === null)) {
    return {
      ...base,
      kind: 'noop',
    };
  }
  /**
   The task shell specifier, when one is declared.
   */
  const {shell} = merged;
  if (((typeof shell) === 'string') && (shell !== NODE_INLINE_SHELL)) {
    return refuse(`unsupported shell "${shell}"`,);
  }

  if (((typeof rawRun) === 'string') && rawRun.includes('{{vars.fanout}}',)) {
    /**
     Direct child task names of this fanout task.
     */
    const children = directChildrenOf({
      name: task.name,
      names: taskNames,
    },);
    if (children.length === 0) {
      return refuse('fanout task has no direct child task',);
    }
    /**
     The child references as Pants dependencies.
     */
    const references: TaskReference[] = children.map(function childReference(child,) {
      return {
        address: `:${pantsTargetName(child,)}`,
        localName: child,
      };
    },);
    /**
     The fanout plan.
     */
    const fanout: FanoutTaskPlan = {
      ...base,
      kind: 'fanout',
      children,
      localReferences: [
        ...base.localReferences,
        ...children,
      ],
      dependencies: [
        ...base.dependencies,
        ...references,
      ],
    };
    return fanout;
  }

  if (Array.isArray(rawRun,)) {
    /**
     Sequence steps in order.
     */
    const steps: TaskStep[] = [];
    /**
     Local tasks this sequence reaches.
     */
    const localReferences = [...base.localReferences,];
    for (const item of rawRun) {
      /**
       The step produced for one item.
       */
      const step = stepOf({
        item,
        packagePath,
        taskNames,
        rootVars,
        packageVars,
      },);
      if ((step.step === undefined) || (step.error !== undefined)) {
        return refuse(step.error ?? 'run step could not be read',);
      }
      steps.push(step.step,);
      if (step.step
        .kind
        === 'task') {
        if (step.step
          .reference
          .localName
          !== undefined) {
          localReferences.push(step.step
            .reference
            .localName,);
        }
      }
      else if (step.step
        .kind
        === 'tasks') {
        for (const reference of step.step
          .references) {
          if (reference.localName !== undefined) {
            localReferences.push(reference.localName,);
          }
        }
      }
    }
    return {
      ...base,
      kind: 'sequence',
      steps,
      localReferences,
    };
  }

  if ((typeof rawRun) !== 'string') {
    return refuse('run is not a string or array',);
  }

  /**
   The run text with variables expanded.
   */
  const expanded = expandVariables({
    text: rawRun,
    rootVars,
    packageVars,
  },);
  if (!expanded.ok) {
    return refuse(expanded.reason,);
  }
  if ((shell === undefined) || (shell === null)) {
    /**
     The `mise run` reference the body names, when it is one.
     */
    const miseRun = miseRunReferenceOf({ text: expanded.text, },);
    if (miseRun.isMiseRun) {
      if (miseRun.reference === undefined) {
        return refuse(miseRun.error ?? 'mise run command names no task',);
      }
      /**
       The resolved reference for the mise task.
       */
      const resolved = referenceOf({
        reference: miseRun.reference,
        packagePath,
        taskNames,
      },);
      if (resolved.reference === undefined) {
        return refuse(resolved.error ?? 'mise run reference could not be resolved',);
      }
      /**
       Local tasks this sequence reaches.
       */
      const localReferences = [...base.localReferences,];
      if (resolved.reference
        .localName
        !== undefined) {
        localReferences.push(resolved.reference
          .localName,);
      }
      return {
        ...base,
        kind: 'sequence',
        steps: [{
          kind: 'task',
          reference: resolved.reference,
        },],
        localReferences,
      };
    }
    if (expanded.text
      .includes('{{',)) {
      return refuse('run has an unresolved template placeholder',);
    }
    /**
     The argv words of the shell text.
     */
    const split = parseShellWords(expanded.text,);
    if (!split.ok) {
      return refuse(split.reason,);
    }
    /**
     The refusal reason when the command names a shell, mise or a path.
     */
    const commandError = commandErrorOf({ argv: split.words, },);
    if (commandError !== '') {
      return refuse(commandError,);
    }
    /**
     The argv plan.
     */
    const argv: ArgvTaskPlan = {
      ...base,
      kind: 'argv',
      argv: split.words,
    };
    return argv;
  }

  if (expanded.text
    .includes('{{',)) {
    return refuse('node body has an unresolved template placeholder',);
  }
  /**
   The node body without mise's trailing newline.
   */
  const body = trimTrailingLineBreaks(expanded.text,);
  /**
   The inline node plan.
   */
  const nodeInline: NodeInlineTaskPlan = {
    ...base,
    kind: 'node-inline',
    body,
    args: [
      '--input-type=module-typescript',
      '-e',
      body,
    ],
  };
  return nodeInline;
}

//endregion Task planning
