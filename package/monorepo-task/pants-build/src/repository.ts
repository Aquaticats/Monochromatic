/**
 Reading the repository's mise task files and planning every generated BUILD file.

 @module
 */

/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-returns-check -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-immediate-mutation -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
  readdirSync,
  statSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  planTask,
} from './plan.ts';
import {
  sandboxConfigFor,
} from './sandbox.ts';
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
  PackageInfo,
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
 Package entries excluded from workspace invalidation.
 */
const IGNORED_PACKAGE_ENTRIES = new Set([
  'BUILD',
  'bundle',
  'node_modules',
  'dist',
  'target',
]);

/**
 Tell whether one Git ignore file names a path relative to its own folder.

 @param ignorePath - absolute Git ignore file path

 @param relativePath - path written relative to that ignore file's folder

 @returns true when a line names the path with or without edge slashes
 */
function ignoreFileNamesPath({
  ignorePath,
  relativePath,
}: {
  readonly ignorePath: string;
  readonly relativePath: string;
},): boolean {
  if (!existsSync(ignorePath,)) {
    return false;
  }
  /**
   Text the ignore file holds.
   */
  const text = readFileSync(
    ignorePath,
    'utf8',
  );
  /**
   Lines the ignore file holds.
   */
  const lines = text.split('\n',);
  /**
   Spellings that name the path in a Git ignore file.
   */
  const spellings = new Set([
    relativePath,
    `/${relativePath}`,
    `${relativePath}/`,
    `/${relativePath}/`,
  ],);
  return lines.some(function namesPath(line: string,) {
    return spellings.has(line.trim(),);
  },);
}

/**
 Tell whether a package or the root Git ignore file names its generated source folder.

 @param repoRoot - repository root

 @param packagePath - repository-relative package path

 @returns true when `src/generated` is gitignored for the package
 */
function packageIgnoresGeneratedSources({
  repoRoot,
  packagePath,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
},): boolean {
  /**
   Package ignore file path.
   */
  const packageIgnorePath = join(
    repoRoot,
    packagePath,
    '.gitignore',
  );
  /**
   Root ignore file path.
   */
  const rootIgnorePath = join(
    repoRoot,
    '.gitignore',
  );
  return ignoreFileNamesPath({
    ignorePath: packageIgnorePath,
    relativePath: 'src/generated',
  },) || ignoreFileNamesPath({
    ignorePath: rootIgnorePath,
    relativePath: `${packagePath}/src/generated`,
  },);
}

/**
 List one package's top-level entries as invalidation globs.

 @param repoRoot - repository root

 @param packagePath - package path relative to root

 @returns entry list with directories ending in 
 */
function invalidationEntries({
  repoRoot,
  packagePath,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
},): string[] {
  /**
   Value of packageRoot.
   */
  const packageRoot = join(
    repoRoot,
    packagePath
  );
  if (!existsSync(packageRoot)) {
    return [];
  }
  /**
   Collected values in output order.
   */
  const out: string[] = [];
  for (const name of readdirSync(packageRoot)
    .toSorted()) {
    if (IGNORED_PACKAGE_ENTRIES.has(name) || name.startsWith('.')) {
      continue;
    }
    /**
     Value of absolute.
     */
    const absolute = join(
      packageRoot,
      name
    );
    try {
      if (statSync(absolute)
        .isDirectory()) {
        out.push(`${name}/**`,);
      }
      else {
        out.push(name);
      }
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
        throw error;
      }
    }
  }
  return out;
}


/**
 List local Cargo path dependency packages of one Cargo package.

 @param repoRoot - repository root

 @param packagePath - repository-relative package path

 @param known - package paths present in this repository

 @returns repository-relative dependency package paths
 */
function cargoPathDependencies({
  repoRoot,
  packagePath,
  known,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
  readonly known: ReadonlySet<string>;
},): string[] {
  /**
   Absolute Cargo manifest path.
   */
  const manifestPath = join(
    repoRoot,
    packagePath,
    'Cargo.toml',
  );
  if (!existsSync(manifestPath)) {
    return [];
  }
  /**
   Parsed Cargo manifest.
   */
  const document: unknown = readToml(manifestPath,);
  /**
   Pending manifest values to inspect.
   */
  const stack: unknown[] = [document,];
  /**
   Dependency package paths found.
   */
  const found = new Set<string>();
  while (stack.length > 0) {
    /**
     Current manifest value.
     */
    const current = stack.pop();
    if ((current === null) || ((typeof current) !== 'object')) {
      continue;
    }
    if (Array.isArray(current,)) {
      for (const item of current) {
        stack.push(item,);
      }
      continue;
    }
    for (const [key, value] of Object.entries(current,)) {
      if ((key === 'path') && ((typeof value) === 'string')) {
        /**
         Resolved dependency package path relative to the repository.
         */
        const target = relative(
          repoRoot,
          resolve(
            repoRoot,
            packagePath,
            value,
          ),
        );
        if ((target !== packagePath) && known.has(target,)) {
          found.add(target,);
        }
        continue;
      }
      if ((value !== null) && ((typeof value) === 'object')) {
        stack.push(value,);
      }
    }
  }
  return [...found].toSorted();
}

/**
 Whether a manifest path names the package's dist folder.

 @param value - manifest key or value

 @returns true when the text names dist
 */
function namesDistPath(value: unknown,): boolean {
  if ((typeof value) !== 'string') {
    return false;
  }
  return (value === 'dist')
    || value.startsWith('dist/')
    || (value === './dist')
    || value.startsWith('./dist/');
}

/**
 Whether package.json names dist in its files list or exports map.

 @param manifest - parsed package.json fields

 @returns true when the package publishes a dist folder
 */
function manifestNamesDist(manifest: {
  readonly files?: unknown;
  readonly exports?: unknown
},): boolean {
  /**
   Values still to inspect for a dist path.
   */
  const stack: unknown[] = [
    manifest.files,
    manifest.exports,
  ];
  while (stack.length > 0) {
    /**
     Current manifest value.
     */
    const current = stack.pop();
    if ((typeof current) === 'string') {
      if (namesDistPath(current,)) {
        return true;
      }
      continue;
    }
    if ((current === null) || ((typeof current) !== 'object')) {
      continue;
    }
    if (Array.isArray(current,)) {
      for (const item of current) {
        stack.push(item,);
      }
      continue;
    }
    for (const [key, value] of Object.entries(current,)) {
      if (namesDistPath(key,)) {
        return true;
      }
      if (namesDistPath(value,)) {
        return true;
      }
      stack.push(value,);
    }
  }
  return false;
}

/**
 Read each package's workspace dependency closure from package.json links.

 @param repoRoot - repository root

 @param packages - active package paths

 @returns package metadata by path with hasPackageJson, hasCargo and closure
 */
function packageInfosOf({
  repoRoot,
  packages,
}: {
  readonly repoRoot: string;
  readonly packages: readonly string[];
},): Map<string, PackageInfo> {
  /**
   Value of nameToPath.
   */
  const nameToPath = new Map<string, string>();
  /**
   Value of manifests.
   */
  const manifests = new Map<string, {
    dependencies?: Record<string, string>;
    devDependencies?: Record<string, string>;
    optionalDependencies?: Record<string, string>;
    files?: unknown;
    exports?: unknown
  }>();
  for (const packagePath of packages) {
    /**
     Value of manifestPath.
     */
    const manifestPath = join(
      repoRoot,
      packagePath,
      'package.json'
    );
    if (!existsSync(manifestPath)) {
      continue;
    }
    /**
     Value of manifest.
     */
    const manifest = JSON.parse(readFileSync(
      manifestPath,
      'utf8'
    )) as {
      name?: string;
      dependencies?: Record<string, string>;
      devDependencies?: Record<string, string>;
      optionalDependencies?: Record<string, string>;
      files?: unknown;
      exports?: unknown
    };
    manifests.set(
      packagePath,
      manifest
    );
    if ((typeof manifest.name) === 'string') {
      nameToPath.set(
        manifest.name,
        packagePath
      );
    }
  }
  /**
   Value of direct.
   */
  /**
   Package paths present in this repository.
   */
  const known = new Set(packages,);
  /**
   Direct workspace dependency paths for each package.
   */
  const direct = new Map<string, string[]>();
  for (const packagePath of packages) {
    /**
     Value of paths.
     */
    const paths: string[] = [];
    /**
     Package manifest, when the package has a package.json.
     */
    const manifest = manifests.get(packagePath,);
    if (manifest !== undefined) {
      for (const table of [
        manifest.dependencies,
        manifest.devDependencies,
        manifest.optionalDependencies
      ]) {
        for (const [name, version] of Object.entries(table ?? {})) {
          if (((typeof version) === 'string') && version.startsWith('workspace:')) {
            /**
             Value of target.
             */
            const target = nameToPath.get(name);
            if ((target !== undefined) && (target !== packagePath)) {
              paths.push(target);
            }
          }
        }
      }
    }
    paths.push(...cargoPathDependencies({
      repoRoot,
      packagePath,
      known,
    },),);
    if ((paths.length > 0) || (manifest !== undefined)) {
      direct.set(
        packagePath,
        paths
      );
    }
  }
  /**
   Value of infos.
   */
  const infos = new Map<string, PackageInfo>();
  for (const packagePath of packages) {
    /**
     Value of seen.
     */
    const seen = new Set<string>();
    /**
     Value of queue.
     */
    const queue = [...(direct.get(packagePath) ?? [])];
    while (queue.length > 0) {
      /**
       Value of current.
       */
      const current = queue.pop();
      if ((current === undefined) || seen.has(current)) {
        continue;
      }
      seen.add(current);
      queue.push(...(direct.get(current) ?? []));
    }
    /**
     Top-level package entries as workspace-invalidation globs.
     */
    const entries = invalidationEntries({
      repoRoot,
      packagePath
    });
    infos.set(
      packagePath,
      {
        hasPackageJson: manifests.has(packagePath),
        hasCargo: existsSync(join(
          repoRoot,
          packagePath,
          'Cargo.toml'
        )),
        hasOpenTofu: entries.some(function isOpenTofuConfig(entry: string,): boolean {
          return entry.endsWith('.tf',);
        },),
        hasBundle: existsSync(join(
          repoRoot,
          packagePath,
          'bundle'
        )),
        buildsDist: manifestNamesDist(manifests.get(packagePath,) ?? {},),
        workspaceDeps: [...seen].toSorted(),
        entries,
      }
    );
  }
  return infos;
}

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
  const packageInfo = packageInfosOf({
    repoRoot,
    packages,
  });
  /**
   Sandbox input settings from the repository index.
   */
  const sandbox = sandboxConfigFor(repoRoot);
  /**
   Value of repo.
   */
  const repo: RepositoryTasks = {
    namesByPackage,
    packages,
    rootConfig,
    rootVars,
    templates,
    packageInfo,
    sandbox,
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
     Rendered value computed for this task.
     */
    const rendered = renderPackageBuild({
      packagePath,
      tasks,
      plans,
      repo,
      excludesGeneratedSources: packageIgnoresGeneratedSources({
        repoRoot,
        packagePath,
      },),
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
