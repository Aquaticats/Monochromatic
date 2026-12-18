/**
 Planning how each mise task maps onto Pants targets.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-destructuring -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable typescript/strict-boolean-expressions -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-base-to-string -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-unused-expressions -- scoped suppression justified in README.md */
/* oxlint-disable stylistic/max-statements-per-line -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  expandTemplate,
} from './toml.ts';
import type {
  RepositoryTasks,
  SequenceStep,
  TaskDefinition,
  TaskPlan,
  TomlTable,
} from './types.ts';
import {
  expandEnv,
  relativeDir,
  settingsOf,
} from './workdir.ts';
import {
  binaryTargetName,
  expandWildcard,
  forwardedUsageArgv,
  resolveAddress,
  simpleArgv,
  targetName,
} from './words.ts';

export {
  binaryTargetName,
  resolveAddress,
  targetName,
} from './words.ts';

//region Classification

/**
 Name the direct children a mise fanout template addresses.

 @param taskName - fanout task name

 @param names - task names in the same config

 @returns direct child task names
 */
function directFanoutChildren({
  taskName,
  names,
}: {
  readonly taskName: string;
  readonly names: readonly string[];
},): string[] {
  /**
   Prefix value computed for this task.
   */
  const prefix = `${taskName}:`;
  /**
   Depth value computed for this task.
   */
  const depth = prefix.split(':',)
    .length;
  return names.filter(function directChild(name: string,) {
    return name.startsWith(prefix,) && (name.split(':',)
      .length
      === depth);
  },);
}

/**
 Whether a task writes into the checkout or has side effects outside it.

 @param task - resolved task

 @returns true for formatters, generators and other side-effect tasks
 */
export function isWriterTask(task: TaskDefinition,): boolean {
  /**
   Segments value computed for this task.
   */
  const segments = task.name
    .split(':',);
  if (segments.some(function isWriterSegment(segment: string,) {
    return [
      'format',
      'generate',
      'sync',
      'write',
      'fix',
    ].includes(segment,);
  },)) {
    return true;
  }
  /**
   Task body fields, omitting prose that names a flag the default run never passes.
   */
  const text = JSON.stringify({
    ...task.merged,
    description: undefined,
    usage: undefined,
  },);
  return /\bfile-enforcer write\b|--fix\b|--write\b|--lockfile-only\b|writeFile(?:Sync)?\(\s*(?:new URL\(\s*)?['"]\.?\/?src\/|cargo fmt\b|dprint fmt\b/u.test(text,);
}

/**
 Repository-relative directory a Pants target runs in.

 @param packagePath - package directory relative to repository root

 @param workdir - Pants working directory from settings

 @returns directory path relative to repository root
 */
function workdirRepoPathOf({
  packagePath,
  workdir,
}: {
  readonly packagePath: string;
  readonly workdir: string;
},): string {
  if ((workdir === '') || (workdir === '.')) {
    return packagePath;
  }
  if (workdir === '/') {
    return '';
  }
  if (workdir.startsWith('/',)) {
    return workdir.slice(1,);
  }
  if (packagePath === '') {
    return workdir;
  }
  return `${packagePath}/${workdir}`;
}

/**
 Value of `{{config_root}}` relative to a task's working directory.

 @param packagePath - package directory relative to repository root

 @param workdir - Pants working directory from settings

 @returns path from the working directory to package directory, prefixed with `./` when a bare relative path would be read as a module name
 */
function runConfigRootOf({
  packagePath,
  workdir,
}: {
  readonly packagePath: string;
  readonly workdir: string;
},): string {
  /**
   Relative path from the task directory to the package directory.
   */
  const relative = relativeDir({
    from: workdirRepoPathOf({
      packagePath,
      workdir,
    },),
    to: packagePath,
  },);
  if ((relative === '.') || relative.startsWith('..',)) {
    return relative;
  }
  return `./${relative}`;
}

/**
 Decide how one task maps onto Pants.

 @param task - resolved task

 @param repo - repository task index

 @param configEnv - package-level `[env]` table

 @returns plan

 @example
 ```ts
 planTask({ task: task, repo: repo, configEnv: {}, },);
 ```
 */
export function planTask({
  task,
  repo,
  configEnv = {},
}: {
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
  readonly configEnv?: TomlTable;
},): TaskPlan {
  /**
   Settings value computed for this task.
   */
  const settings = settingsOf({
    ...task,
    merged: {
      ...task.merged,
      __configEnv: expandEnv({
        table: configEnv,
        vars: task.vars,
        configRoot: task.packagePath === '' ? '.' : task.packagePath,
      },),
    },
  },);
  if ('error' in settings) {
    return {
      kind: 'unsupported',
      reason: settings.error,
      workdir: '.',
      timeout: 900,
      extraEnv: {},
      writer: isWriterTask(task,),
      usage: task.merged
        .usage
        !== undefined,
      watch: task.name
        .startsWith('watch:',),
      outputs: [],
    };
  }
  /**
   Base value computed for this task.
   */
  const base = {
    ...settings,
    writer: isWriterTask(task,),
    usage: task.merged
      .usage
      !== undefined,
    watch: task.name
      .startsWith('watch:',),
    outputs: [] as string[],
  };
  /**
   Build the unsupported plan for this task with the given reason.

   @param reason - sentence saying why the task cannot be expressed

   @returns an unsupported plan carrying the reason
   */
  function unsupported(reason: string,): TaskPlan { return {
    ...base,
    kind: 'unsupported',
    reason,
  }; }
  /**
   LocalNames value computed for this task.
   */
  const localNames = [...repo.namesByPackage
    .get(task.packagePath,)
    ?? []];
  /**
   ConfigRoot value computed for this task.
   */
  const configRoot = runConfigRootOf({
    packagePath: task.packagePath,
    workdir: settings.workdir,
  },);
  /**
   Whether the package manifest names dist as a published folder.
   */
  const packageBuildsDist = packageBuildsDistFor({
    repo,
    packagePath: task.packagePath,
  },);
  /**
   Anonymous value computed for this task.
   */
  const {merged} = task;
  if (merged.run === undefined) {
    /**
     Depends value computed for this task.
     */
    const depends = Array.isArray(merged.depends,)
      ? merged.depends
        .filter(function isStringItem(item: unknown,): item is string {
          return (typeof item) === 'string';
        },)
      : [];
    /**
     Steps value computed for this task.
     */
    const steps: SequenceStep[] = [];
    for (const dep of depends) {
      /**
       Address value computed for this task.
       */
      const address = resolveAddress({
        reference: dep,
        packagePath: task.packagePath,
        repo,
      },);
      if (address === null) {
        return unsupported(`depends on unknown task ${dep}, which Pants cannot follow`,);
      }
      steps.push({
        kind: 'task',
        address,
      },);
    }
    if (steps.length === 0) {
      return unsupported('task has no run body and no depends entry, so no target work exists',);
    }
    return {
      ...base,
      kind: 'sequence',
      steps,
    };
  }
  if ((merged.shell !== undefined)
    && (merged.shell !== 'node --input-type=module-typescript -e')) {
    return unsupported(`shell "${String(merged.shell)}" is shell text Pants cannot run as argv`,);
  }
  /**
   Anonymous value computed for this task.
   */
  const {run} = merged;
  if (Array.isArray(run,)) {
    /**
     Steps value computed for this task.
     */
    const steps: SequenceStep[] = [];
    for (const item of run) {
      if ((typeof item) === 'string') {
        if (item.includes('{{vars.fanout_packages}}',)) {
          /**
           Suffix value computed for this task.
           */
          const suffix = suffixForFanout({
            task,
            repo,
          },);
          /**
           Children value computed for this task.
           */
          const children = fanoutPackages({
            suffix,
            repo,
          },);
          if (children.length === 0) {
            return unsupported(`repository-wide fanout finds no package task ${suffix}`,);
          }
          steps.push({
            kind: 'fanout',
            address: children.join(' ',),
          },);
          continue;
        }
        /**
         Parsed value computed for this task.
         */
        const parsed = classifyRunString({
          raw: item,
          task,
          repo,
          localNames,
          configRoot,
        },);
        if ((typeof parsed) === 'string') {
          return unsupported(parsed,);
        }
        steps.push(parsed,);
        continue;
      }
      if (((typeof item) === 'object') && (item !== null)) {
        /**
         TasksField value computed for this task.
         */
        const tasksField = (item as TomlTable).tasks;
        if (!Array.isArray(tasksField,)) {
          return unsupported('run array object has no tasks list',);
        }
        for (const entry of tasksField) {
          if ((typeof entry) !== 'string') {
            return unsupported('run array tasks list has a non-string entry',);
          }
          /**
           Addresses value computed for this task.
           */
          const addresses = expandWildcard({
            reference: entry,
            packagePath: task.packagePath,
            repo,
          },);
          if (addresses.length === 0) {
            return unsupported(`run array names missing task ${entry}`,);
          }
          for (const address of addresses) {
            steps.push({
              kind: 'task',
              address,
            },);
          }
        }
        continue;
      }
      return unsupported('run array item is neither a command string nor a tasks object',);
    }
    return {
      ...base,
      kind: 'sequence',
      steps,
    };
  }
  if ((typeof run) !== 'string') {
    return unsupported('run is neither a string nor an array',);
  }
  if (run.includes('{{vars.fanout_packages}}',)) {
    /**
     Suffix value computed for this task.
     */
    const suffix = suffixForFanout({
      task,
      repo,
    },);
    /**
     Children value computed for this task.
     */
    const children = fanoutPackages({
      suffix,
      repo,
    },);
    if (children.length === 0) {
      return unsupported(`repository-wide fanout finds no package task ${suffix}`,);
    }
    return {
      ...base,
      kind: 'fanout',
      children,
    };
  }
  if (run.includes('{{vars.fanout}}',)) {
    /**
     Children value computed for this task.
     */
    const children = directFanoutChildren({
      taskName: task.name,
      names: localNames,
    },);
    if (children.length === 0) {
      return unsupported('fanout task has no direct child task',);
    }
    return {
      ...base,
      kind: 'fanout',
      children,
    };
  }
  /**
   Expanded value computed for this task.
   */
  const expanded = expandTemplate({
    text: run,
    vars: task.vars,
    configRoot,
  },);
  if ((expanded === null) || expanded.includes('{{',)) {
    /**
     Placeholder value computed for this task.
     */
    const placeholder = /\{\{[^}]*\}\}/u.exec(expanded ?? run,)?.[0] ?? '{{...}}';
    return unsupported(`placeholder ${placeholder} is not a build-time variable Pants can expand`,);
  }
  if (merged.shell === 'node --input-type=module-typescript -e') {
    /**
     Body value computed for this task.
     */
    const body = expanded.replace(
      /\n+$/u,
      '',
    );
    /**
     Outputs value computed for this task.
     */
    const outputs = task.name
      .includes('build',)
      && (body.includes('rolldown',) || packageBuildsDist) ? ['dist'] : [];
    return {
      ...base,
      kind: 'node-inline',
      args: [
        '--input-type=module-typescript',
        '-e',
        body,
      ],
      outputs,
    };
  }
  /**
   Trimmed value computed for this task.
   */
  const trimmed = expanded.trim();
  /**
   MiseWords value computed for this task.
   */
  const miseWords = simpleArgv(trimmed,);
  if ((miseWords !== null) && (miseWords[0] === 'mise')
    && (miseWords[1] === 'run')) {
    if (miseWords.length > 3) {
      return unsupported('mise run with forwarded arguments cannot become one Pants dependency',);
    }
    /**
     Target value computed for this task.
     */
    const target = miseWords[2];
    if (target === undefined) {
      return unsupported('mise run names no task',);
    }
    /**
     Address value computed for this task.
     */
    const address = resolveAddress({
      reference: target,
      packagePath: task.packagePath,
      repo,
    },);
    if (address === null) {
      return unsupported(`mise run names missing task ${target}`,);
    }
    return {
      ...base,
      kind: 'sequence',
      steps: [{
        kind: 'task',
        address,
      }],
    };
  }
  /**
   BareTask value computed for this task.
   */
  const bareTask = localNames.includes(trimmed,);
  if (bareTask) {
    return {
      ...base,
      kind: 'sequence',
      steps: [{
        kind: 'task',
        address: `:${targetName(trimmed,)}`,
      }],
    };
  }
  /**
   Argv value computed for this task.
   */
  const argv = simpleArgv(trimmed,) ?? forwardedUsageArgv(trimmed,);
  if (argv === null) {
    return unsupported('run body uses shell syntax that cannot become an argv list',);
  }
  /**
   Command value computed for this task.
   */
  const command = commandOf({
    argv,
    base,
    taskName: task.name,
    packageBuildsDist,
  },);
  if ((typeof command) === 'string') {
    return unsupported(command,);
  }
  return command;
}

/**
 Choose the target suffix a repository-wide fanout uses.

 @param task - fanout task

 @param repo - repository task index

 @returns task name suffix
 */
function suffixForFanout({
  task,
  repo,
}: {
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
},): string {
  repo;
  /**
   Anonymous value computed for this task.
   */
  const {env} = task.merged;
  if (((typeof env) === 'object') && (env !== null)) {
    /**
     FanoutTask value computed for this task.
     */
    const fanoutTask = (env as TomlTable).FANOUT_TASK;
    if ((typeof fanoutTask) === 'string') {
      return fanoutTask;
    }
  }
  return task.name;
}

/**
 List package target addresses whose task suffix matches a root fanout.

 @param suffix - task name suffix

 @param repo - repository task index

 @returns target addresses

 @example
 ```ts
 fanoutPackages({ suffix: 'build', repo: repo, },);
 ```
 */
export function fanoutPackages({
  suffix,
  repo,
}: {
  readonly suffix: string;
  readonly repo: RepositoryTasks;
},): string[] {
  /**
   Out value computed for this task.
   */
  const out: string[] = [];
  for (const packagePath of repo.packages) {
    if (repo.namesByPackage
      .get(packagePath,)
      ?.has(suffix,)) {
      out.push(`//${packagePath}:${targetName(suffix,)}`,);
    }
  }
  return out;
}

/**
 Classify a string item of a run array as a task reference or command.

 @param raw - raw array entry

 @param task - owning task

 @param repo - repository task index

 @param localNames - sibling task names

 @param configRoot - value of `{{config_root}}`

 @returns sequence step, or an unsupported reason
 */
function classifyRunString({
  raw,
  task,
  repo,
  localNames,
  configRoot,
}: {
  readonly raw: string;
  readonly task: TaskDefinition;
  readonly repo: RepositoryTasks;
  readonly localNames: readonly string[];
  readonly configRoot: string;
},): SequenceStep | string {
  if (raw.includes('{{vars.fanout}}',)) {
    /**
     Children value computed for this task.
     */
    const children = directFanoutChildren({
      taskName: task.name,
      names: localNames,
    },);
    if (children.length === 0) {
      return 'fanout task has no direct child task';
    }
    /**
     OnlyChild value computed for this task.
     */
    const onlyChild = children[0];
    if ((children.length === 1) && (onlyChild !== undefined)) {
      return {
        kind: 'task',
        address: `:${targetName(onlyChild,)}`,
      };
    }
    return {
      kind: 'fanout',
      address: children.map(function childAddress(child: string,) {
        return `:${targetName(child,)}`;
      },)
        .join(' ',),
    };
  }
  /**
   Expanded value computed for this task.
   */
  const expanded = expandTemplate({
    text: raw.trim(),
    vars: task.vars,
    configRoot,
  },);
  if ((expanded === null) || expanded.includes('{{',)) {
    /**
     Placeholder value computed for this task.
     */
    const placeholder = /\{\{[^}]*\}\}/u.exec(expanded ?? raw,)?.[0] ?? '{{...}}';
    return `placeholder ${placeholder} is not a build-time variable Pants can expand`;
  }
  if (expanded.includes('mise run ',)) {
    /**
     Words value computed for this task.
     */
    const words = simpleArgv(expanded,);
    if ((words !== null) && (words[0] === 'mise')
      && (words[1] === 'run')
      && (words.length === 3)) {
      /**
       Target value computed for this task.
       */
      const target = words[2];
      if (target === undefined) {
        return 'mise run names no task';
      }
      /**
       Address value computed for this task.
       */
      const address = resolveAddress({
        reference: target,
        packagePath: task.packagePath,
        repo,
      },);
      if (address === null) {
        return `mise run names missing task ${target}`;
      }
      return {
        kind: 'task',
        address,
      };
    }
    if ((words !== null) && (words[0] === 'mise')
      && (words[1] === 'run')) {
      return 'mise run with forwarded arguments cannot become one Pants dependency';
    }
  }
  if (localNames.includes(expanded,)) {
    return {
      kind: 'task',
      address: `:${targetName(expanded,)}`,
    };
  }
  /**
   Argv value computed for this task.
   */
  const argv = simpleArgv(expanded,);
  if (argv === null) {
    return 'run array item uses shell syntax that cannot become an argv list';
  }
  /**
   Base value computed for this task.
   */
  const base = {
    workdir: '.',
    timeout: 900,
    extraEnv: {},
    writer: false,
    usage: false,
    watch: false,
    outputs: [],
  };
  /**
   Classified value computed for this task.
   */
  const classified = commandOf({
    argv,
    base,
    taskName: task.name,
    packageBuildsDist: packageBuildsDistFor({
      repo,
      packagePath: task.packagePath,
    },),
  },);
  if ((typeof classified) === 'string') {
    return classified;
  }
  return {
    kind: 'argv',
    argv: classified.argv ?? [],
  };
}

/**
 Validate an argv command and return a leaf plan or a reason.

 @param argv - executable words

 @param base - shared plan fields

 @returns argv/node-inline plan or unsupported reason
 */
function commandOf({
  argv,
  base,
  taskName,
  packageBuildsDist,
}: {
  readonly argv: readonly string[];
  readonly base: Omit<TaskPlan, 'kind' | 'argv' | 'args'>;
  readonly taskName: string;
  readonly packageBuildsDist: boolean;
},): TaskPlan | string {
  if (argv.length === 0) {
    return 'command is empty';
  }
  /**
   First value computed for this task.
   */
  const first = argv[0];
  if (first === undefined) {
    return 'command is empty';
  }
  if (first.startsWith('./',) || first.startsWith('/',)
    || first.startsWith('../',)) {
    return `relative command ${first} is built at run time and cannot be a Pants system_binary`;
  }
  /**
   Assignment value computed for this task.
   */
  const assignment = /^[A-Za-z_][A-Za-z0-9_]*=.*/u.exec(first,);
  if (assignment !== null) {
    return 'an environment assignment before another task cannot pass through a Pants dependency';
  }
  if (!/^[A-Za-z0-9][A-Za-z0-9_.+-]*$/u.test(first,)) {
    return `command ${first} is not a plain executable name Pants can resolve`;
  }
  /**
   Outputs value computed for this task.
   */
  const outputs = outputsFor({
    argv,
    taskName,
    packageBuildsDist,
  },);
  if ((first === 'node') && (argv[1] === '--input-type=module-typescript')
    && (argv[2] === '-e')) {
    return {
      ...base,
      kind: 'node-inline',
      args: argv.slice(1,),
      outputs,
    };
  }
  return {
    ...base,
    kind: 'argv',
    argv,
    outputs,
  };
}

/**
 Whether package.json for one package names dist as a published folder.

 @param repo - repository task index

 @param packagePath - repository-relative package path

 @returns true when the package's manifest publishes dist
 */
function packageBuildsDistFor({
  repo,
  packagePath,
}: {
  readonly repo: RepositoryTasks;
  readonly packagePath: string;
},): boolean {
  /**
   Package metadata by repository-relative path.
   */
  const infos = repo.packageInfo;
  if (infos === undefined) {
    return false;
  }
  /**
   The package's metadata.
   */
  const info = infos.get(packagePath,);
  if (info === undefined) {
    return false;
  }
  return info.buildsDist;
}

/**
 Infer output directories from a leaf command for sandbox capture.

 @param argv - executable words

 @param taskName - owning task name

 @param packageBuildsDist - whether the package manifest names dist

 @returns output directories

 @example
 ```ts
 outputsFor({ argv: ['rolldown', '--config', 'rolldown.node.config.ts'], taskName: 'build', packageBuildsDist: false, },);
 ```
 */
function outputsFor({
  argv,
  taskName,
  packageBuildsDist,
}: {
  readonly argv: readonly string[];
  readonly taskName: string;
  readonly packageBuildsDist: boolean;
},): string[] {
  /**
   Command value computed for this task.
   */
  const command = argv[0];
  if ((command === 'rolldown') && (!argv.includes('--watch',))) {
    return ['dist',];
  }
  if ((command === 'node') && taskName.startsWith('build',)
    && packageBuildsDist) {
    return ['dist',];
  }
  return [];
}

//endregion Classification
