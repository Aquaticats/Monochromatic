/**
 Rendering one Pants target from its task plan.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  binaryTargetName,
  resolveAddress,
  targetName,
} from './words.ts';
import {
  adhocBlock,
  envList,
  stringList,
  taskComment,
} from './starlark.ts';
import type {
  RepositoryTasks,
  SequenceStep,
  TaskDefinition,
  TaskPlan,
} from './types.ts';

/**
 Resolve a task depends list to Pants addresses and report unknown entries.

 @param task - task whose depends list is resolved

 @param repo - repository task index

 @returns addresses and the unknown dependency names
 */
function dependsOf({
  task,
  repo,
}: {
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
},): {
  readonly addresses: string[];
  readonly unknown: string[]
} {
  /**
   Raw value computed for this task.
   */
  const raw = task.merged
    .depends;
  if (!Array.isArray(raw,)) {
    return {
      addresses: [],
      unknown: [],
    };
  }
  /**
   Addresses value computed for this task.
   */
  const addresses: string[] = [];
  /**
   Unknown value computed for this task.
   */
  const unknown: string[] = [];
  for (const entry of raw) {
    if ((typeof entry) !== 'string') {
      continue;
    }
    /**
     Address value computed for this task.
     */
    const address = resolveAddress({
      reference: entry,
      packagePath: task.packagePath,
      repo,
    },);
    if (address === null) {
      unknown.push(entry,);
    }
    else if (!addresses.includes(address,)) {
      addresses.push(address,);
    }
  }
  return {
    addresses,
    unknown,
  };
}

/**
 Addresses of an inline fanout step.

 @param step - fanout sequence step

 @returns package target addresses
 */
function addressesOfStep(step: SequenceStep,): string[] {
  return step.address === undefined ? [] : step.address
    .split(' ',)
    .filter(Boolean,);
}

/**
 Find a local plan by its target name or its mise task name.

 @param name - target name without the leading colon

 @param plans - plans keyed by mise task name

 @returns matching plan, when present
 */
function planForAddress({
  name,
  plans,
}: {
  readonly name: string;
  readonly plans: ReadonlyMap<string, TaskPlan>;
},): TaskPlan | undefined {
  /**
   Direct value computed for this task.
   */
  const direct = plans.get(name,);
  if (direct !== undefined) {
    return direct;
  }
  for (const [taskName, plan] of plans) {
    if (targetName(taskName,) === name) {
      return plan;
    }
  }
  return undefined;
}

/**
 Collect executable names a plan runs.

 @param plan - plan to inspect

 @param into - binary set updated in place
 */
//region Package rendering

/**
 Emit one package target from its plan.

 @param task - owning task

 @param plan - planned target

 @param packagePath - repository-relative package path

 @param workspaceForNode - whether every task of this package runs in the workspace

 @param repo - repository task index

 @param plansByName - local task plans for inlining sequence steps

 @param notices - notice sink for unknown dependencies

 @returns Starlark text
 */
export function renderTarget({
  task,
  plan,
  packagePath,
  workspaceForNode,
  repo,
  plansByName,
  notices,
}: {
  readonly task: TaskDefinition;
  readonly plan: TaskPlan;
  readonly packagePath: string;
  readonly workspaceForNode: boolean;
  readonly repo: RepositoryTasks;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
  readonly notices: string[];
},): string {
  /**
   Name value computed for this task.
   */
  const name = targetName(task.name,);
  /**
   Comment value computed for this task.
   */
  const comment = taskComment({
    task,
    packagePath,
  },);
  /**
   SourceDeps value computed for this task.
   */
  const sourceDeps = packagePath === '' ? [] : [':sources',];
  /**
   BaseDeps value computed for this task.
   */
  const baseDeps = [
    ...sourceDeps,
    '//:gitignore',
  ];
  /**
   Workspace value computed for this task.
   */
  const workspace = (packagePath === '') || workspaceForNode
    || plan.writer;
  /**
   Environment value computed for this task.
   */
  const environment = workspace ? 'workspace' : undefined;
  /**
   CacheScope value computed for this task.
   */
  const cacheScope = workspace ? 'session' : 'success';
  /**
   ExtraEnv value computed for this task.
   */
  const extraEnv = envList(plan.extraEnv,);
  /**
   Depends value computed for this task.
   */
  const depends = dependsOf({
    task,
    repo,
  },);
  for (const unknown of depends.unknown) {
    notices.push(`task ${packagePath === '' ? '//' : `//${packagePath}`}:${task.name}: depends on unknown task ${unknown}, which Pants cannot follow`,);
  }
  if (plan.kind === 'unsupported') {
    notices.push(`task ${packagePath === '' ? '//' : `//${packagePath}`}:${task.name}: ${plan.reason ?? 'unsupported'}`,);
    /**
     Message value computed for this task.
     */
    const message = `task ${packagePath === '' ? `//:${task.name}` : `//${packagePath}:${task.name}`} cannot run under Pants: ${plan.reason ?? 'unsupported'}`;
    return [
      comment,
      `# Unsupported: ${plan.reason ?? 'unsupported'}`,
      adhocBlock({
        name,
        runnable: '//:node',
        args: [
          '-e',
          `throw new Error(${JSON.stringify(message,)})`,
        ],
        dependencies: [
          ...baseDeps,
          ...depends.addresses,
        ],
        workdir: '.',
        environment: 'workspace',
        cacheScope: 'session',
        extraEnv,
        timeout: plan.timeout,
        outputs: [],
      },),
    ].join('\n',);
  }
  if (plan.kind === 'fanout') {
    /**
     Children value computed for this task.
     */
    const children = (plan.children ?? []).map(function childAddress(child: string,) {
      /**
       Address value computed for this task.
       */
      const address = resolveAddress({
        reference: child,
        packagePath,
        repo,
      },);
      return address ?? `:${targetName(child,)}`;
    },);
    return [
      comment,
      adhocBlock({
        name,
        runnable: '//:node',
        args: [
          '-e',
          '',
        ],
        dependencies: [
          ...baseDeps,
          ...depends.addresses,
          ...children,
        ],
        workdir: plan.workdir,
        environment,
        cacheScope,
        extraEnv,
        timeout: plan.timeout,
        outputs: [],
      },),
    ].join('\n',);
  }
  if (plan.kind === 'sequence') {
    /**
     Parts value computed for this task.
     */
    const parts: string[] = [comment,];
    /**
     Previous value computed for this task.
     */
    let previous: string | null = null;
    /**
     First value computed for this task.
     */
    let first = true;
    for (const [index, step,] of (plan.steps ?? []).entries()) {
      /**
       StepName value computed for this task.
       */
      const stepName = `_${name}_step_${String(index,)}`;
      /**
       Ordered value computed for this task.
       */
      const ordered = previous === null ? [] : [`:${previous}`,];
      /**
       StepBase value computed for this task.
       */
      const stepBase = first ? depends.addresses : [];
      first = false;
      if ((step.kind === 'argv') || (step.kind === 'node-inline')) {
        /**
         Argv value computed for this task.
         */
        const argv = step.argv ?? [];
        /**
         Runnable value computed for this task.
         */
        const runnable = step.kind === 'node-inline'
          ? '//:node'
          : `//:${binaryTargetName(argv[0] ?? '',)}`;
        /**
         Args value computed for this task.
         */
        const args = step.kind === 'node-inline' ? argv : argv.slice(1,);
        parts.push(adhocBlock({
          name: stepName,
          runnable,
          args,
          dependencies: [
            ...baseDeps,
            ...stepBase,
            ...ordered,
          ],
          workdir: plan.workdir,
          environment,
          cacheScope,
          extraEnv,
          timeout: plan.timeout,
          outputs: [],
        },),);
      }
      else if (step.kind === 'fanout') {
        parts.push(adhocBlock({
          name: stepName,
          runnable: '//:node',
          args: [
            '-e',
            '',
          ],
          dependencies: [
            ...baseDeps,
            ...stepBase,
            ...ordered,
            ...addressesOfStep(step,),
          ],
          workdir: plan.workdir,
          environment,
          cacheScope,
          extraEnv,
          timeout: plan.timeout,
          outputs: [],
        },),);
      }
      else {
        /**
         Address value computed for this task.
         */
        const address = step.address ?? '';
        /**
         InlinePlan value computed for this task.
         */
        const inlinePlan = address.startsWith(':',)
          ? planForAddress({
            name: address.slice(1,),
            plans: plansByName,
          },)
          : undefined;
        if ((inlinePlan !== undefined) && ((inlinePlan.kind === 'argv') || (inlinePlan.kind === 'node-inline'))) {
          /**
           Argv value computed for this task.
           */
          const argv = inlinePlan.kind === 'argv' ? inlinePlan.argv ?? [] : inlinePlan.args ?? [];
          /**
           Runnable value computed for this task.
           */
          const runnable = inlinePlan.kind === 'node-inline'
            ? '//:node'
            : `//:${binaryTargetName(argv[0] ?? '',)}`;
          /**
           Args value computed for this task.
           */
          const args = inlinePlan.kind === 'node-inline' ? argv : argv.slice(1,);
          parts.push(adhocBlock({
            name: stepName,
            runnable,
            args,
            dependencies: [
              ...baseDeps,
              ...stepBase,
              ...ordered,
            ],
            workdir: inlinePlan.workdir,
            environment: ((packagePath === '') || workspaceForNode
              || inlinePlan.writer) ? 'workspace' : undefined,
            cacheScope: ((packagePath === '') || workspaceForNode
              || inlinePlan.writer) ? 'session' : 'success',
            extraEnv: envList(inlinePlan.extraEnv,),
            timeout: inlinePlan.timeout,
            outputs: inlinePlan.outputs,
          },),);
        }
        else {
          parts.push(adhocBlock({
            name: stepName,
            runnable: '//:node',
            args: [
              '-e',
              '',
            ],
            dependencies: [
              ...baseDeps,
              ...stepBase,
              ...ordered,
              ...(address === '' ? [] : [address,]),
            ],
            workdir: plan.workdir,
            environment,
            cacheScope,
            extraEnv,
            timeout: plan.timeout,
            outputs: [],
          },),);
        }
      }
      previous = stepName;
    }
    parts.push(adhocBlock({
      name,
      runnable: '//:node',
      args: [
        '-e',
        '',
      ],
      dependencies: [
        ...baseDeps,
        ...depends.addresses,
        ...(previous === null ? [] : [`:${previous}`,]),
      ],
      workdir: plan.workdir,
      environment,
      cacheScope,
      extraEnv,
      timeout: plan.timeout,
      outputs: [],
    },),);
    return parts.join('\n',);
  }
  /**
   Argv value computed for this task.
   */
  const argv = plan.kind === 'node-inline' ? (plan.args ?? []) : (plan.argv ?? []);
  /**
   Runnable value computed for this task.
   */
  const runnable = plan.kind === 'node-inline'
    ? '//:node'
    : `//:${binaryTargetName(argv[0] ?? '',)}`;
  /**
   Args value computed for this task.
   */
  const args = plan.kind === 'node-inline' ? argv : argv.slice(1,);
  return [
    comment,
    adhocBlock({
      name,
      runnable,
      args,
      dependencies: [
        ...baseDeps,
        ...depends.addresses,
      ],
      workdir: plan.workdir,
      environment,
      cacheScope,
      extraEnv,
      timeout: plan.timeout,
      outputs: plan.kind === 'node-inline' ? plan.outputs : plan.outputs,
    },),
  ].join('\n',);
}

/**
 Render one package BUILD file.

 @param packagePath - repository-relative package path

 @param tasks - resolved package tasks

 @param plans - planned tasks keyed by task name

 @param repo - repository task index

 @param workspaceForNode - whether package tasks run in the workspace

 @returns BUILD text and notices

 @example
 ```ts
 renderPackageBuild({ packagePath: 'package/config/pnpr', tasks: tasks, plans: plans, repo: repo, workspaceForNode: true, },);
 ```
 */
