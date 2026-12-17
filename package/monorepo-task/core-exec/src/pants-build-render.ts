/**
 Starlark rendering for the Pants BUILD-file generator.

 @module
 */

import {
  GENERATOR_PATH,
  starlarkString,
  starlarkStringList,
} from './pants-build-starlark.ts';
import type {
  ArgvTaskPlan,
  FanoutTaskPlan,
  NodeInlineTaskPlan,
  NoopTaskPlan,
  PackageGeneration,
  RefusedTask,
  SequenceTaskPlan,
  TaskPlan,
  TaskReference,
} from './pants-build-types.ts';

export {
  GENERATOR_PATH,
  renderRootBuild,
  runnablesOf,
} from './pants-build-starlark.ts';

//region One adhoc_tool target

/**
 Render the path from the package folder to the repository root.

 @param workdir - target workdir relative to the package folder

 @returns path to the repository root from that workdir

 @example
 ```ts
 monorepoRelativeOf('.'); // '../../..'
 ```
 */
function monorepoRelativeOf(workdir: string,): string {
  /**
   The workdir's path segments, when it is not the package folder itself.
   */
  const segments = workdir === '.' ? [] : workdir.split('/').filter(function notEmpty(segment,) {
    return segment !== '';
  },);
  /**
   The parent steps from the workdir to the repository root.
   */
  const ups = ['..', '..', '..', ...segments.map(function parentStep() {
    return '..';
  },),];
  return ups.join('/',);
}

/**
 Render one adhoc_tool target.

 @param name - target name

 @param runnable - runnable address

 @param args - argv words

 @param dependencies - execution dependencies

 @param workdir - workdir relative to the package folder

 @param extraEnvVars - extra environment entries

 @param timeout - timeout in seconds

 @returns Starlark target text

 @example
 ```ts
 renderAdhocTool({ name: 'build', runnable: '//:node', args: ['-e', ''], dependencies: [':sources'], workdir: '.', extraEnvVars: [], timeout: 900 });
 ```
 */
function renderAdhocTool({
  name,
  runnable,
  args,
  dependencies,
  workdir,
  extraEnvVars,
  timeout,
}: {
  readonly name: string;
  readonly runnable: string;
  readonly args: readonly string[];
  readonly dependencies: readonly string[];
  readonly workdir: string;
  readonly extraEnvVars: readonly string[];
  readonly timeout: number;
},): string {
  /**
   The three shared environment entries.
   */
  const baseEnv = [
    'PATH',
    `MISE_MONOREPO_ROOT=${monorepoRelativeOf(workdir,)}`,
    'MISE_CONFIG_ROOT=.',
  ];
  /**
   Every environment entry the target receives.
   */
  const environmentEntries = [...baseEnv, ...extraEnvVars,];
  /**
   Lines of the target block.
   */
  const lines = [
    'adhoc_tool(',
    `    name=${starlarkString(name,)},`,
    `    runnable=${starlarkString(runnable,)},`,
    `    args=${starlarkStringList(args,)},`,
  ];
  if (dependencies.length > 0) {
    lines.push(`    execution_dependencies=${starlarkStringList(dependencies,)},`,);
  }
  lines.push(
    `    workdir=${starlarkString(workdir,)},`,
    '    environment="workspace",',
    '    outputs_match_mode="allow_empty",',
    `    extra_env_vars=${starlarkStringList(environmentEntries,)},`,
    `    timeout=${String(timeout,)},`,
    '    log_output=True,',
    ')',
    '',
  );
  return lines.join('\n',);
}

/**
 Render a noop target that only orders or fans out other targets.

 @param name - target name

 @param dependencies - execution dependencies

 @param workdir - workdir relative to the package folder

 @param extraEnvVars - extra environment entries

 @param timeout - timeout in seconds

 @returns Starlark target text

 @example
 ```ts
 renderNoopTarget({ name: 'lint', dependencies: [':lint.types'], workdir: '.', extraEnvVars: [], timeout: 900 });
 ```
 */
function renderNoopTarget({
  name,
  dependencies,
  workdir,
  extraEnvVars,
  timeout,
}: {
  readonly name: string;
  readonly dependencies: readonly string[];
  readonly workdir: string;
  readonly extraEnvVars: readonly string[];
  readonly timeout: number;
},): string {
  return renderAdhocTool({
    name,
    runnable: '//:node',
    args: ['-e', '',],
    dependencies,
    workdir,
    extraEnvVars,
    timeout,
  },);
}

//endregion One adhoc_tool target

//region Plan emission

/**
 Dependency addresses of a task plan.

 @param references - resolved references

 @returns addresses in order

 @example
 ```ts
 addressesOf([{ address: ':build.js' }]); // [':build.js']
 ```
 */
function addressesOf(references: readonly TaskReference[],): readonly string[] {
  return references.map(function addressOf(reference,) {
    return reference.address;
  },);
}

/**
 Emit a leaf plan's executable fields.

 @param name - target name

 @param plan - argv or node-inline plan

 @param dependencies - execution dependencies

 @param binaries - binary set updated with every runnable named

 @returns target text

 @example
 ```ts
 emitLeaf({ name: 'build.js.node', plan: argvPlan, dependencies: [':sources'], binaries });
 ```
 */
function emitLeaf({
  name,
  plan,
  dependencies,
  binaries,
}: {
  readonly name: string;
  readonly plan: ArgvTaskPlan | NodeInlineTaskPlan;
  readonly dependencies: readonly string[];
  readonly binaries: Set<string>;
},): string {
  if (plan.kind === 'argv') {
    /**
     The executable word and its arguments.
     */
    const [binary, ...rest] = plan.argv;
    if (binary === undefined) {
      throw new Error(`task "${plan.taskName}" has an empty argv`,);
    }
    binaries.add(binary,);
    return renderAdhocTool({
      name,
      runnable: `//:${binary}`,
      args: rest,
      dependencies,
      workdir: plan.workdir,
      extraEnvVars: plan.extraEnvVars,
      timeout: plan.timeout,
    },);
  }
  binaries.add('node',);
  return renderAdhocTool({
    name,
    runnable: '//:node',
    args: plan.args,
    dependencies,
    workdir: plan.workdir,
    extraEnvVars: plan.extraEnvVars,
    timeout: plan.timeout,
  },);
}

/**
 Emit a sequence plan, its hidden step targets and its wrapper.

 @param plan - sequence plan

 @param plansByName - every plan of the package, for inlining leaf steps

 @param binaries - binary set updated with every runnable named

 @returns Starlark targets in order

 @example
 ```ts
 emitSequence({ plan: lintPlan, plansByName, binaries });
 ```
 */
function emitSequence({
  plan,
  plansByName,
  binaries,
}: {
  readonly plan: SequenceTaskPlan;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
  readonly binaries: Set<string>;
},): string {
  /**
   Target texts collected so far and the state of the previous step.
   */
  const state: { readonly parts: string[]; previousStep: string; hasStep: boolean; } = {
    parts: [],
    previousStep: '',
    hasStep: false,
  };
  for (const [index, step,] of plan.steps.entries()) {
    /**
     The hidden target name for this step.
     */
    const stepName = `_${plan.targetName}_step_${String(index,)}`;
    /**
     Task dependencies that must finish before the first step runs.
     */
    const firstDependencies = state.hasStep ? [] : addressesOf(plan.dependencies,);
    /**
     The dependency edge that keeps this step after the previous one.
     */
    const ordering = state.previousStep === '' ? [] : [`:${state.previousStep}`,];
    if (step.kind === 'command') {
      /**
       The executable word and its arguments.
       */
      const [binary, ...rest] = step.argv;
      if (binary === undefined) {
        throw new Error(`task "${plan.taskName}" has an empty command step`,);
      }
      binaries.add(binary,);
      state.parts.push(renderAdhocTool({
        name: stepName,
        runnable: `//:${binary}`,
        args: rest,
        dependencies: [':sources', ...firstDependencies, ...ordering,],
        workdir: plan.workdir,
        extraEnvVars: plan.extraEnvVars,
        timeout: plan.timeout,
      },),);
    }
    else if (step.kind === 'tasks') {
      state.parts.push(renderNoopTarget({
        name: stepName,
        dependencies: [...firstDependencies, ...addressesOf(step.references,), ...ordering,],
        workdir: plan.workdir,
        extraEnvVars: plan.extraEnvVars,
        timeout: plan.timeout,
      },),);
    }
    else {
      /**
       The local task name this step references, when it names one.
       */
      const localName = step.reference.localName;
      /**
       The referenced local plan, when this step names a local task.
       */
      const childPlan = localName === undefined ? undefined : plansByName.get(localName,);
      if ((childPlan !== undefined)
        && ((childPlan.kind === 'argv') || (childPlan.kind === 'node-inline'))) {
        state.parts.push(emitLeaf({
          name: stepName,
          plan: childPlan,
          dependencies: [
            ':sources',
            ...addressesOf(childPlan.dependencies,),
            ...firstDependencies,
            ...ordering,
          ],
          binaries,
        },),);
      }
      else {
        state.parts.push(renderNoopTarget({
          name: stepName,
          dependencies: [step.reference.address, ...firstDependencies, ...ordering,],
          workdir: plan.workdir,
          extraEnvVars: plan.extraEnvVars,
          timeout: plan.timeout,
        },),);
      }
    }
    state.previousStep = stepName;
    state.hasStep = true;
  }
  state.parts.push(renderNoopTarget({
    name: plan.targetName,
    dependencies: state.previousStep === ''
      ? addressesOf(plan.dependencies,)
      : [`:${state.previousStep}`,],
    workdir: plan.workdir,
    extraEnvVars: plan.extraEnvVars,
    timeout: plan.timeout,
  },),);
  return state.parts.join('\n',);
}

/**
 Emit one non-sequence plan.

 @param plan - argv, node-inline, fanout or noop plan

 @param binaries - binary set updated with every runnable named

 @returns Starlark text

 @example
 ```ts
 emitSimplePlan({ plan: buildPlan, binaries });
 ```
 */
function emitSimplePlan({
  plan,
  binaries,
}: {
  readonly plan: ArgvTaskPlan | NodeInlineTaskPlan | FanoutTaskPlan | NoopTaskPlan;
  readonly binaries: Set<string>;
},): string {
  if (plan.kind === 'argv' || plan.kind === 'node-inline') {
    return emitLeaf({
      name: plan.targetName,
      plan,
      dependencies: [':sources', ...addressesOf(plan.dependencies,),],
      binaries,
    },);
  }
  binaries.add('node',);
  return renderNoopTarget({
    name: plan.targetName,
    dependencies: addressesOf(plan.dependencies,),
    workdir: plan.workdir,
    extraEnvVars: plan.extraEnvVars,
    timeout: plan.timeout,
  },);
}

/**
 Render one package BUILD file from its plans.

 @param packagePath - package path relative to the repository

 @param plans - plans in declaration order

 @returns generation result with BUILD text, refusals and runnable binaries

 @example
 ```ts
 renderPackageBuild({ packagePath: 'package/a/b', plans });
 ```
 */
export function renderPackageBuild({
  packagePath,
  plans,
}: {
  readonly packagePath: string;
  readonly plans: readonly TaskPlan[];
},): PackageGeneration {
  /**
   Emitted plans indexed by task name, for inline sequence steps.
   */
  const plansByName = new Map<string, TaskPlan>();
  for (const plan of plans) {
    if (plan.kind !== 'refused') {
      plansByName.set(plan.taskName, plan,);
    }
  }
  /**
   Runnable binaries named so far.
   */
  const binaries = new Set<string>();
  /**
   Refused tasks in declaration order.
   */
  const refused: RefusedTask[] = [];
  /**
   Lines of the BUILD file.
   */
  const lines = [
    `# Generated by ${GENERATOR_PATH}; do not edit by hand.`,
    '',
    'files(name="sources", sources=["**/*"])',
    '',
  ];
  for (const plan of plans) {
    if (plan.kind === 'refused') {
      refused.push({ taskName: plan.taskName, reason: plan.reason, },);
      lines.push(`# Refused task ${starlarkString(plan.taskName,)}: ${plan.reason.replaceAll('\n', ' ',)}`, '');
      continue;
    }
    if (plan.kind === 'sequence') {
      lines.push(emitSequence({
        plan,
        plansByName,
        binaries,
      },),);
      continue;
    }
    lines.push(emitSimplePlan({ plan, binaries, },),);
  }
  return {
    packagePath,
    text: lines.join('\n',),
    plans,
    refused,
    binaries: [...binaries,].sort(),
  };
}

//endregion Plan emission
