/**
 Reading the repository's mise task files and planning every generated BUILD file.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-returns-check -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-immediate-mutation -- scoped suppression justified in README.md */

import {
  existsSync,
} from 'node:fs';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  planTask,
} from './plan.ts';
import {
  collectBinaries,
  renderPackageBuild,
  renderRootBuild,
} from './render.ts';
import {
  activePackages,
  readToml,
  tasksOf,
} from './toml.ts';
import type {
  RepositoryTasks,
  TaskDefinition,
  TaskPlan,
  TomlTable,
} from './types.ts';

//region Repository generation

/**
 Locate the repository root from a starting directory.

 @param start - absolute directory inside the repository

 @returns absolute repository root

 @example
 ```ts
 findRepositoryRoot('/repo/package/logger/core');
 ```
 */
export function findRepositoryRoot(start: string): string {
  /**
   Current value computed for this task.
   */
  const current = resolve(start,);
  if (existsSync(join(
    current,
    'pants.toml',
  ),) && existsSync(join(
    current,
    'mise.toml',
  ),)) {
    return current;
  }
  /**
   Parent value computed for this task.
   */
  const parent = dirname(current,);
  return parent === current ? current : findRepositoryRoot(parent,);
}

/**
 Generation output for one repository root.
 */
export type Generation = {
  /**
   Files keyed by repository-relative path.
   */
  readonly files: ReadonlyMap<string, string>;
  /**
   Notices naming every restricted or unsupported task.
   */
  readonly notices: readonly string[];
  /**
   Counts of tasks and emitted targets.
   */
  readonly counts: {
    readonly tasks: number;
    readonly emitted: number;
    readonly unsupported: number;
    readonly rootTasks: number;
    readonly rootEmitted: number;
  };
  /**
   Plans by package and task name, for tests and reports.
   */
  readonly packagePlans: ReadonlyMap<string, TaskPlan>;
  /**
   Planned root tasks.
   */
  readonly rootPlans: ReadonlyMap<string, TaskPlan>;
};

/**
 Generate every BUILD file for a repository root.

 @param rootDir - repository root

 @returns generated files, notices and counts

 @example
 ```ts
 const result = generateRepository('/repo');
 result.files.get('BUILD');
 ```
 */
export function generateRepository(rootDir: string,): Generation {
  /**
   RepoRoot value computed for this task.
   */
  const repoRoot = resolve(rootDir,);
  /**
   RootConfig value computed for this task.
   */
  const rootConfig = readToml(join(
    repoRoot,
    'mise.toml',
  ),);
  /**
   Templates value computed for this task.
   */
  const templates = (rootConfig.task_templates ?? {}) as TomlTable;
  /**
   RootVars value computed for this task.
   */
  const rootVars = (rootConfig.vars ?? {}) as TomlTable;
  /**
   Packages value computed for this task.
   */
  const packages = activePackages(repoRoot,);
  /**
   RootTasks value computed for this task.
   */
  const rootTasks = tasksOf({
    config: rootConfig,
    templates,
    rootVars,
    packagePath: '',
  },);
  /**
   NamesByPackage value computed for this task.
   */
  const namesByPackage = new Map<string, Set<string>>();
  namesByPackage.set(
    '',
    new Set(rootTasks.map(function taskName(task: TaskDefinition,) {
      return task.name;
    },),),
  );
  /**
   PackageTasks value computed for this task.
   */
  const packageTasks = new Map<string, TaskDefinition[]>();
  /**
   PackageConfigs value computed for this task.
   */
  const packageConfigs = new Map<string, TomlTable>();
  for (const packagePath of packages) {
    /**
     Config value computed for this task.
     */
    const config = readToml(join(
      repoRoot,
      packagePath,
      'mise.toml',
    ),);
    packageConfigs.set(
      packagePath,
      config,
    );
    /**
     Tasks value computed for this task.
     */
    const tasks = tasksOf({
      config,
      templates,
      rootVars,
      packagePath,
    },);
    packageTasks.set(
      packagePath,
      tasks,
    );
    namesByPackage.set(
      packagePath,
      new Set(tasks.map(function taskName(task: TaskDefinition,) {
        return task.name;
      },),),
    );
  }
  /**
   Repo value computed for this task.
   */
  const repo: RepositoryTasks = {
    namesByPackage,
    packages,
    rootConfig,
    rootVars,
    templates,
  };
  /**
   Files value computed for this task.
   */
  const files = new Map<string, string>();
  /**
   Notices value computed for this task.
   */
  const notices: string[] = [];
  /**
   Binaries value computed for this task.
   */
  const binaries = new Set<string>(['node',],);
  /**
   PackagePlans value computed for this task.
   */
  const packagePlans = new Map<string, TaskPlan>();
  /**
   PlansByPackage value computed for this task.
   */
  const plansByPackage = new Map<string, Map<string, TaskPlan>>();
  /**
   TaskCount value computed for this task.
   */
  let taskCount = 0;
  /**
   EmittedCount value computed for this task.
   */
  let emittedCount = 0;
  /**
   UnsupportedCount value computed for this task.
   */
  let unsupportedCount = 0;
  for (const packagePath of packages) {
    /**
     Tasks value computed for this task.
     */
    const tasks = packageTasks.get(packagePath) ?? [];
    /**
     ConfigEnv value computed for this task.
     */
    const configEnv = (packageConfigs.get(packagePath,)
      ?.env
      ?? {}) as TomlTable;
    /**
     Plans value computed for this task.
     */
    const plans = new Map<string, TaskPlan>();
    for (const task of tasks) {
      /**
       Plan value computed for this task.
       */
      const plan = planTask({
        task,
        repo,
        configEnv,
      },);
      plans.set(
        task.name,
        plan,
      );
      packagePlans.set(
        `${packagePath}\0${task.name}`,
        plan,
      );
      collectBinaries({
        plan,
        into: binaries,
      },);
      taskCount += 1;
      if (plan.kind === 'unsupported') {
        unsupportedCount += 1;
      }
      else {
        emittedCount += 1;
      }
    }
    plansByPackage.set(
      packagePath,
      plans,
    );
    /**
     Whether every task of this package runs in the workspace because its
     checkout already holds the installed dependencies and build outputs that
     Node or Cargo tasks read and write.
     */
    const workspaceForNode = existsSync(join(
      repoRoot,
      packagePath,
      'package.json',
    ),) || existsSync(join(
      repoRoot,
      packagePath,
      'Cargo.toml',
    ),);
    /**
     Rendered value computed for this task.
     */
    const rendered = renderPackageBuild({
      packagePath,
      tasks,
      plans,
      repo,
      workspaceForNode,
    },);
    files.set(
      `${packagePath}/BUILD`,
      rendered.text,
    );
    notesInto({
      target: notices,
      additions: rendered.notices,
    },);
  }
  /**
   RootPlans value computed for this task.
   */
  const rootPlans = new Map<string, TaskPlan>();
  /**
   RootConfigEnv value computed for this task.
   */
  const rootConfigEnv = (rootConfig.env ?? {}) as TomlTable;
  for (const task of rootTasks) {
    /**
     Plan value computed for this task.
     */
    const plan = planTask({
      task,
      repo,
      configEnv: rootConfigEnv,
    },);
    rootPlans.set(
      task.name,
      plan,
    );
    collectBinaries({
      plan,
      into: binaries,
    },);
  }
  /**
   RenderedRoot value computed for this task.
   */
  const renderedRoot = renderRootBuild({
    rootTasks,
    rootPlans,
    repo,
    binaries,
    packagePlans,
  },);
  files.set(
    'BUILD',
    renderedRoot.text,
  );
  notesInto({
    target: notices,
    additions: renderedRoot.notices,
  },);
  /**
   RootEmitted value computed for this task.
   */
  let rootEmitted = 0;
  for (const plan of rootPlans.values()) {
    if (plan.kind !== 'unsupported') {
      rootEmitted += 1;
    }
  }
  return {
    files,
    notices,
    counts: {
      tasks: taskCount,
      emitted: emittedCount,
      unsupported: unsupportedCount,
      rootTasks: rootTasks.length,
      rootEmitted,
    },
    packagePlans,
    rootPlans,
  };
}

/**
 Append notices without duplicates, keeping first-seen order.

 @param target - notice list

 @param additions - notices to append

 @returns nothing
 */
function notesInto({
  target,
  additions,
}: {
  readonly target: string[];
  readonly additions: readonly string[];
},): void {
  for (const notice of additions) {
    if (!target.includes(notice,)) {
      target.push(notice,);
    }
  }
}

//endregion Repository generation
