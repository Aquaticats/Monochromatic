/**
 Starlark rendering for the Pants BUILD-file generator.

 @module
 */

/* oxlint-disable eslint/no-unused-expressions -- scoped suppression justified in README.md */
/* oxlint-disable unicorn/no-array-sort -- scoped suppression justified in README.md */

import {
  binaryTargetName,
  hasSystemBinaryTarget,
} from './words.ts';
import {
  dependsOf,
  externalInputsTargetName,
  renderTarget,
  workspaceSourcesTargetName,
} from './render-target.ts';
import {
  fingerprintArgsOf,
} from './system-binary-probes.ts';
import type {
  PackageInfo,
  RepositoryTasks,
  TaskDefinition,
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


/**
 Collect dependency addresses fanout tasks pass to their descendant targets.

 @param tasksByName - resolved tasks keyed by mise task name

 @param plans - plans keyed by mise task name

 @param repo - repository task index

 @returns inherited dependency addresses keyed by task name
 */
function inheritedFanoutDependencies({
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
       Dependencies every child target waits for.
       */
      const dependencies = [...new Set([
        ...(inherited.get(taskName,) ?? []),
        ...dependsOf({
          task,
          repo,
        },).addresses,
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

/**
 Render one package BUILD file and its notices.

 @param packagePath - repository-relative package path

 @param tasks - resolved package tasks

 @param plans - plans keyed by mise task name

 @param repo - repository task index

 @param excludesGeneratedSources - whether the package gitignores its generated source folder

 @returns BUILD text and notices

 @example
 ```ts
 renderPackageBuild({ packagePath, tasks, plans, repo });
 ```
 */
export function renderPackageBuild({
  packagePath,
  tasks,
  plans,
  repo,
  excludesGeneratedSources,
}: {
  readonly packagePath: string;
  readonly tasks: readonly TaskDefinition[];
  readonly plans: ReadonlyMap<string, TaskPlan>;
  readonly repo: RepositoryTasks;
  readonly excludesGeneratedSources: boolean;
},): {
  readonly text: string;
  readonly notices: readonly string[]
} {
  /**
   Notices value computed for this task.
   */
  const notices: string[] = [];
  /**
   Lines value computed for this task.
   */
  const hasBuildOutputs = [...plans.values()].some(function hasOutputs(plan: TaskPlan) {
    return plan.outputs
      .length
      > 0;
  },);
  /**
   Package metadata for the current package.
   */
  const packageInfo = repo.packageInfo
    ?.get(packagePath,);
  /**
   Resolved tasks by name, for resolving a sequence step's dependencies.
   */
  const tasksByName = new Map(tasks.map(function pairTask(task: TaskDefinition,) {
    return [
      task.name,
      task,
    ] as const;
  },),);
  /**
   Dependency addresses each task inherits from its fanout ancestors.
   */
  const inheritedDependencies = inheritedFanoutDependencies({
    tasksByName,
    plans,
    repo,
  },);
  /**
   Source patterns for the package, omitting a tracked bundle and generated sources.
   */
  const sourcePatterns = [...new Set([
    '**/*',
    '!dist/**',
    '!target/**',
    ...(packageInfo?.hasGradle === true
      ? [
        '!build/**',
        '!**/build/**',
      ]
      : []),
    ...(packageInfo?.hasBundle === true ? ['!bundle/**'] : []),
    ...(excludesGeneratedSources ? ['!src/generated/**'] : []),
    ...(packageInfo?.taskOutputs ?? [])
      .map(function excludeTaskOutput(output: string,): string {
        return `!${output}`;
      },),
  ],)];
  /**
   Source patterns quoted for the files target sources list.
   */
  const quotedSourcePatterns = sourcePatterns.map(function quoteSource(source: string,): string {
    return `"${source}"`;
  },);
  /**
   Comma-separated quoted source patterns.
   */
  const quotedSourceList = quotedSourcePatterns.join(', ',);
  /**
   Value of lines.
   */
  const lines: string[] = [
    '# Generated by @monochromatic-dev/monorepo-task-pants-build (mise run //package/monorepo-task/pants-build:write:builds); edit its source.',
    '',
    `files(name="sources", sources=[${quotedSourceList}])`,
    ...(packageInfo?.hasBundle === true ? ['files(name="bundle", sources=["bundle/**"])'] : []),
    ...(hasBuildOutputs ? ['files(name="build_outputs", sources=["dist/**"])'] : []),
    '',
  ];
  for (const task of tasks) {
    /**
     Plan value computed for this task.
     */
    const plan = plans.get(task.name,);
    if (plan === undefined) {
      continue;
    }
    if (plan.usage) {
      notices.push(`task //${packagePath}:${task.name}: Pants passes no arguments after -- to an adhoc_tool target, so this target runs the no-argument case only`,);
    }
    if (plan.watch) {
      notices.push(`task //${packagePath}:${task.name}: a watch task never ends, so Pants ends it at its timeout instead of keeping it alive`,);
    }
    lines.push(renderTarget({
      task,
      plan,
      packagePath,
      hasBuildOutputs,
      repo,
      plansByName: plans,
      tasksByName,
      notices,
      inheritedDependencies: inheritedDependencies.get(task.name,) ?? [],
    },),);
  }
  return {
    text: lines.join('\n',),
    notices,
  };
}

//endregion Package rendering
//region Root rendering

/**
 Render the root BUILD file with environment, gitignore input, system binaries and root tasks.

 @param rootTasks - resolved root tasks

 @param rootPlans - planned root tasks

 @param repo - repository task index

 @param binaries - every executable name used by any generated target

 @param packagePlans - planned package tasks keyed by `packagePath\0taskName`

 @returns BUILD text and notices

 @example
 ```ts
 renderRootBuild({ rootTasks: rootTasks, rootPlans: rootPlans, repo: repo, binaries: new Set(['node']), packagePlans: packagePlans, },);
 ```
 */
export function renderRootBuild({
  rootTasks,
  rootPlans,
  repo,
  binaries,
  packagePlans,
}: {
  readonly rootTasks: readonly TaskDefinition[];
  readonly rootPlans: ReadonlyMap<string, TaskPlan>;
  readonly repo: RepositoryTasks;
  readonly binaries: ReadonlySet<string>;
  readonly packagePlans: ReadonlyMap<string, TaskPlan>;
},): {
  readonly text: string;
  readonly notices: readonly string[]
} {
  /**
   Notices value computed for this task.
   */
  const notices: string[] = [];
  /**
   Lines value computed for this task.
   */
  const lines: string[] = [
    '# Generated by @monochromatic-dev/monorepo-task-pants-build (mise run //package/monorepo-task/pants-build:write:builds); edit its source.',
    '',
    'experimental_workspace_environment(name="workspace")',
    '',
    'files(name="gitignore", sources=[".gitignore"])',
    '',
  ];
  /**
   Loop binding for the surrounding operation.
   */
  const {sandbox} = repo;
  if (sandbox?.enabled === true) {
    if (sandbox.hasManifest) {
      lines.push(
        'files(name="sandbox_deps_manifest", sources=["sandbox-deps.json"])',
        ''
      );
    }
    if (sandbox.hasSetup) {
      lines.push(
        `files(name="sandbox_setup", sources=[${JSON.stringify(sandbox.setupPath,)}])`,
        ''
      );
    }
    if (sandbox.extras
      .length
      > 0) {
      lines.push(
        `files(name="sandbox_root_inputs", sources=[${sandbox.extras
          .map(function quote(path: string) { return JSON.stringify(path,); },)
          .join(', ')}])`,
        ''
      );
    }
    lines.push(
      'files(name="sandbox_tools", sources=["package/monorepo-task/core-exec/src/**", "package/monorepo-task/core-exec/package.json", "package/config/oxlint/src/**", "package/config/oxlint/package.json", "package/config/oxlint/tsconfig.json", "package/config/oxlint/rolldown.node.config.ts", "package/config/oxlint/dist/final/node/**", "package/oxlint-plugin/**"])',
      '',
    );
    /**
     Package metadata table with a typed fallback.
     */
    const packageInfos: ReadonlyMap<string, PackageInfo> = repo.packageInfo
      ?? new Map<string, PackageInfo>();
    for (const [packagePath, info] of [...packageInfos].toSorted(function comparePackages(
      left: readonly [
        string,
        PackageInfo,
      ],
      right: readonly [
        string,
        PackageInfo,
      ],
    ) { return left[0]
      .localeCompare(right[0],); },)) {
      if (info.workspaceDeps
        .length
        === 0) {
        continue;
      }
      /**
       Value of sources.
       */
      const sources: string[] = info.workspaceDeps
        .flatMap(function packageGlobs(dep: string) {
          return [`${dep}/**`];
        },);
      lines.push(
        `files(name="${workspaceSourcesTargetName(packagePath,)}", sources=[${sources.map(function quoteSource(source: string) { return JSON.stringify(source,); },)
          .join(', ')}])`,
        ''
      );
    }
    for (const [packagePath, info] of [...packageInfos].toSorted(function compareExternalPackages(
      left: readonly [
        string,
        PackageInfo,
      ],
      right: readonly [
        string,
        PackageInfo,
      ],
    ) { return left[0]
      .localeCompare(right[0],); },)) {
      if (info.externalInputs
        .length
        === 0) {
        continue;
      }
      lines.push(
        `files(name="${externalInputsTargetName(packagePath,)}", sources=[${info.externalInputs
          .map(function quoteSource(source: string) { return JSON.stringify(source,); },)
          .join(', ')}])`,
        ''
      );
    }
  }
  for (const binary of [...new Set([
    'node',
    ...binaries,
  ],)].sort()) {
    if (!hasSystemBinaryTarget(binary,)) {
      continue;
    }
    lines.push(`system_binary(name=${JSON.stringify(binaryTargetName(binary,),)}, binary_name=${JSON.stringify(binary,)}, fingerprint_args=${JSON.stringify(fingerprintArgsOf(binary,),)})`,);
  }
  /**
   Resolved root tasks by name, for resolving a sequence step's dependencies.
   */
  const rootTasksByName = new Map(rootTasks.map(function pairRootTask(task: TaskDefinition,) {
    return [
      task.name,
      task,
    ] as const;
  },),);
  lines.push('',);
  for (const task of rootTasks) {
    /**
     Plan value computed for this task.
     */
    const plan = rootPlans.get(task.name,);
    if (plan === undefined) {
      continue;
    }
    if (plan.usage) {
      notices.push(`task //:${task.name}: Pants passes no arguments after -- to an adhoc_tool target, so this target runs the no-argument case only`,);
    }
    if (plan.watch) {
      notices.push(`task //:${task.name}: a watch task never ends, so Pants ends it at its timeout instead of keeping it alive`,);
    }
    lines.push(renderTarget({
      task,
      plan,
      packagePath: '',
      hasBuildOutputs: false,
      repo,
      plansByName: rootPlans,
      tasksByName: rootTasksByName,
      notices,
      inheritedDependencies: [],
    },),);
  }
  rootTasks;
  repo;
  packagePlans;
  return {
    text: lines.join('\n',),
    notices,
  };
}

//endregion Root rendering
