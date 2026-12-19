/**
 Rendering one Pants target from its task plan.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  relativeDir,
} from './workdir.ts';
import {
  binaryTargetName,
  hasSystemBinaryTarget,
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
export function dependsOf({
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
 Normalize a Pants workdir and package path into one repository-relative path.

 @param packagePath - repository-relative package path

 @param workdir - Pants workdir from the plan

 @returns repository-relative directory, empty for the repository root
 */
function workdirRepoPath({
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
 Characters accepted in a Pants target name.

 The first allowed characters come first; every other character becomes an underscore.
 */
const ALLOWED_TARGET_NAME_CHARACTERS = '_-.abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';

/**
 Check whether one character can appear in a Pants target name.

 @param character - one Unicode code point

 @returns true when the character is allowed
 */
function isAllowedTargetNameCharacter(character: string,): boolean {
  return ALLOWED_TARGET_NAME_CHARACTERS.includes(character,);
}

/**
 Name the root target carrying one package's workspace dependency sources.

 @param packagePath - repository-relative package path

 @returns Pants target name
 */
export function workspaceSourcesTargetName(packagePath: string,): string {
  /**
   Sanitized package path.
   */
  const name = Array.from(
    packagePath,
    function replaceCharacter(character: string,) {
      return isAllowedTargetNameCharacter(character,) ? character : '_';
    },
  )
    .join('');

  return `workspace_sources_${name}`;
}

/**
 Name the root target carrying one package's external input files.

 @param packagePath - repository-relative package path

 @returns Pants target name
 */
export function externalInputsTargetName(packagePath: string,): string {
  /**
   Sanitized package path.
   */
  const name = Array.from(
    packagePath,
    function replaceCharacter(character: string,) {
      return isAllowedTargetNameCharacter(character,) ? character : '_';
    },
  )
    .join('');
  return `external_inputs_${name}`;
}

/**
 Whether a task writes package build outputs into the checkout.

 @param task - owning mise task

 @param plan - planned target

 @returns true for build targets and commands with declared outputs
 */
function isBuildTask({
  task,
  plan,
}: {
  readonly task: TaskDefinition;
  readonly plan: TaskPlan;
},): boolean {
  if (plan.outputs
    .length
    > 0) {
    return true;
  }
  return isBuildTaskName(task.name,);
}

/**
 Check whether a task name is a build or watch-build task.

 @param name - mise task name

 @returns true for build and watch-build tasks
 */
function isBuildTaskName(name: string,): boolean {
  return (name === 'build')
    || name.startsWith('build:',)
    || (name === 'watch:build')
    || name.startsWith('watch:build:',);
}

/**
 Check whether one task plan writes the TypeScript build info cache into the
 package folder.

 @param plan - planned target

 @returns true for a type check that writes `.cache/typescript`
 */
function planWritesTypeScriptCache(plan: TaskPlan,): boolean {
  /**
   Command words of the plan.
   */
  const words = [
    ...(plan.args ?? []),
    ...(plan.argv ?? []),
  ];
  if (plan.argv?.[0] === 'tsrs') {
    return true;
  }
  return words.some(function mentionsTsrsFilter(word: string,) {
    return word.includes('tsrs-filter',);
  },);
}

/**
 Check whether one task plan runs the Oxlint wrapper, which builds the shared
 Oxlint config into the checkout when it is missing.

 @param plan - planned target

 @returns true for an Oxlint lint task
 */
function planRunsOxlint(plan: TaskPlan,): boolean {
  /**
   Command words of the plan.
   */
  const words = [
    ...(plan.args ?? []),
    ...(plan.argv ?? []),
  ];
  return words.some(function mentionsOxlintWrapper(word: string,) {
    return word.includes('ensureOxlintConfig',)
      || word.includes('oxlint-wrapper',);
  },);
}

/**
 Calls that start a git child process, how the generator's tasks spell them.
 */
const GIT_INVOCATION_MARKERS = [
  'execFileSync',
  'execFile',
  'spawn',
  'spawnSync',
].flatMap(function markersForCommand(command: string,): string[] {
  return [
    `${command}('git'`,
    `${command}("git"`,
  ];
},);

/**
 Whether one command word starts a git child process.

 @param word - one executable or inline body word

 @returns true when the word carries a git call
 */
function wordInvokesGit(word: string,): boolean {
  return GIT_INVOCATION_MARKERS.some(function mentionsGitInvocation(marker: string,): boolean {
    return word.includes(marker,);
  },);
}

/**
 Check whether one task plan invokes git, which needs repository metadata a
 sandbox does not carry.

 @param plan - planned target

 @returns true when the plan runs git
 */
function planInvokesGit(plan: TaskPlan,): boolean {
  /**
   Command words of the plan.
   */
  const words = [
    ...(plan.args ?? []),
    ...(plan.argv ?? []),
  ];
  if (plan.argv?.[0] === 'git') {
    return true;
  }
  if (words.some(wordInvokesGit,)) {
    return true;
  }
  for (const step of plan.steps ?? []) {
    if (step.argv?.[0] === 'git') {
      return true;
    }
    if ((step.argv ?? []).some(wordInvokesGit,)) {
      return true;
    }
  }
  return false;
}

/**
 Check whether a task's plan depends on a build target whose outputs it reads
 from the checkout.

 @param plan - planned target

 @returns true when one task step addresses a build target
 */
function planDependsOnBuild(plan: TaskPlan,): boolean {
  return (plan.steps ?? [])
    .some(function stepIsBuild(step: SequenceStep,) {
      if (step.kind !== 'task') {
        return false;
      }
      /**
       Address of the step target.
       */
      const address = step.address ?? '';
      /**
       Target name after the package colon.
       */
      const target = address.startsWith(':',)
        ? address.slice(1,)
        : (address.startsWith('//',)
          ? address.slice(address.indexOf(':') + 1,)
          : address);
      return (target === 'build')
        || target.startsWith('build.',);
    },);
}

/**
 Check whether a task depends on a build task in its own package.

 @param task - owning mise task

 @returns true when one depends entry names a local build task
 */
function taskDependsOnLocalBuild(task: TaskDefinition,): boolean {
  /**
   Merged task definition.
   */
  const {merged} = task;
  /**
   Depends entries of the task.
   */
  const depends = Array.isArray(merged.depends,) ? merged.depends : [];
  return depends.some(function isLocalBuild(dep: unknown,): boolean {
    return ((typeof dep) === 'string')
      && (!dep.startsWith('//',))
      && isBuildTaskName(dep,);
  },);
}

/**
 Check whether a package has a build task that depends on another package's
 build task, whose generated or built files stay in the checkout.

 @param packagePath - repository-relative package path

 @param repo - repository task index

 @returns true when one local build task names another package's build task
 */
function packageBuildDependsOnAnotherPackageBuild({
  packagePath,
  repo,
}: {
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): boolean {
  /**
   Task names declared in the package.
   */
  const names = repo.namesByPackage
    .get(packagePath,)
    ?? new Set<string>();
  for (const name of names) {
    if (!isBuildTaskName(name,)) {
      continue;
    }
    /**
     Resolved task, when the repository index can resolve it.
     */
    const lookup = repo.taskFor?.({
      packagePath,
      taskName: name,
    },);
    if ((lookup?.found === true) && taskDependsOnAnotherPackageBuild(lookup.task,)) {
      return true;
    }
  }
  return false;
}

/**
 Check whether a task declares a dependency on another package's build task,
 whose built files stay in the checkout rather than a sandbox copy.

 @param task - owning mise task

 @returns true when one depends entry names another package's build task
 */
function taskDependsOnAnotherPackageBuild(task: TaskDefinition,): boolean {
  /**
   Merged task definition.
   */
  const {merged} = task;
  /**
   Depends entries of the task.
   */
  const depends = Array.isArray(merged.depends,) ? merged.depends : [];
  for (const dep of depends) {
    if (((typeof dep) !== 'string') || (!dep.startsWith('//',))) {
      continue;
    }
    /**
     Reference after the repository marker.
     */
    const rest = dep.slice(2,);
    /**
     First colon separating package path and task name.
     */
    const colon = rest.indexOf(':',);
    if (colon === (-1)) {
      continue;
    }
    /**
     Package path the dependency names.
     */
    const packagePath = rest.slice(
      0,
      colon,
    );
    /**
     Task name the dependency names.
     */
    const taskPart = rest.slice(colon + 1,);
    if ((packagePath !== task.packagePath)
      && ((taskPart === 'build') || taskPart.startsWith('build:',))) {
      return true;
    }
  }
  return false;
}

/**
 Explain why a task needs the checkout rather than a sandbox, or return
 undefined when it can run in the sandbox.

 @param task - owning mise task

 @param plan - planned target

 @param packagePath - repository-relative package path

 @param repo - repository task index

 @returns reason sentence, or undefined for a sandboxable task
 */
function workspaceReasonFor({
  task,
  plan,
  packagePath,
  repo,
}: {
  readonly task: TaskDefinition;
  readonly plan: TaskPlan;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): string | undefined {
  if (plan.writer) {
    return 'formats or generates files in the checkout, so it is never cached or replayed';
  }
  if (plan.workspaceReason !== undefined) {
    return plan.workspaceReason;
  }
  if (task.name === 'run') {
    return 'run tasks execute in the checkout and are never cached';
  }
  if (packagePath === '') {
    return 'root task runs in the checkout';
  }
  if (plan.kind === 'unsupported') {
    return 'unsupported target throws in the workspace so its failure is visible';
  }
  /**
   Package metadata for the current package.
   */
  const info = repo.packageInfo
    ?.get(packagePath,);
  if (info?.hasCargo === true) {
    return 'Cargo reads and writes its target folder and records it in the checkout';
  }
  if (info?.hasOpenTofu === true) {
    return 'OpenTofu reads and writes its provider cache, lock file and state in the checkout';
  }
  if (planInvokesGit(plan,)) {
    return 'invokes git, whose repository metadata a Pants sandbox lacks';
  }
  if ((task.name === 'check:bundle')
    || (task.name
      .startsWith('check:bundle:',))) {
    return 'checks the committed bundle against its build, so it reads Git metadata from the checkout';
  }
  if (planWritesTypeScriptCache(plan,)) {
    return 'writes its TypeScript build info into the package cache folder in the checkout';
  }
  if (planRunsOxlint(plan,)) {
    return 'builds the shared Oxlint config into the checkout';
  }
  if (taskDependsOnAnotherPackageBuild(task,)
    || (taskDependsOnLocalBuild(task,)
      && packageBuildDependsOnAnotherPackageBuild({
        packagePath,
        repo,
      },))) {
    return 'runs after another package build task whose outputs stay in the checkout';
  }
  if (planDependsOnBuild(plan,)) {
    return 'runs after a build task whose outputs it reads in the checkout';
  }
  if (isBuildTask({
    task,
    plan,
  },)) {
    return 'writes build outputs into the checkout where people and later tasks read them';
  }
  return undefined;
}

/**
 List workspace-invalidation globs for one workspace task: the package files,
 workspace dependency files and root configuration files it can read.

 @returns globs relative to the package BUILD directory
 */
function invalidationSourcesFor({
  packagePath,
  repo,
  extraPackages = [],
}: {
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
  readonly extraPackages?: readonly string[];
},): string[] {
  if (packagePath === '') {
    return [];
  }
  /**
   Package metadata for the current package.
   */
  const info = repo.packageInfo
    ?.get(packagePath,);
  /**
   Collected values in output order.
   */
  const out = new Set<string>(info?.entries ?? ['**/*',]);
  for (const extra of repo.sandbox
    ?.extras
    ?? []) {
    out.add(relativeDir({
      from: packagePath,
      to: extra,
    },),);
  }
  /**
   Sandbox configuration of the repository.
   */
  const {sandbox} = repo;
  if (sandbox?.hasOxlintHelpers === true) {
    for (const extra of [
      'package/config/oxlint/src/**',
      'package/config/oxlint/package.json',
      'package/config/oxlint/tsconfig.json',
      'package/config/oxlint/rolldown.node.config.ts',
      'package/oxlint-plugin/*/src/**',
      'package/oxlint-plugin/*/package.json',
      'package/oxlint-plugin/*/tsconfig.json',
      'package/oxlint-plugin/*/rolldown.node.config.ts',
    ]) {
      out.add(relativeDir({
        from: packagePath,
        to: extra,
      },),);
    }
  }
  for (const dependency of [
    ...(info?.workspaceDeps ?? []),
    ...extraPackages,
  ]) {
    if (dependency === '') {
      continue;
    }
    /**
     Value of dependencyInfo.
     */
    const dependencyInfo = repo.packageInfo
      ?.get(dependency,);
    for (const entry of dependencyInfo?.entries ?? ['**/*',]) {
      /**
       Value of prefix.
       */
      const prefix = relativeDir({
        from: packagePath,
        to: dependency,
      },);
      out.add(prefix === '.' ? entry : `${prefix}/${entry}`,);
    }
  }
  for (const external of info?.externalInputs ?? []) {
    out.add(relativeDir({
      from: packagePath,
      to: external,
    },),);
  }
  return [...out];
}

/**
 Add sandbox input targets to a target's dependencies.

 @param base - existing dependencies

 @param packagePath - repository-relative package path

 @param repo - repository task index

 @param hasBuildOutputs - whether the package BUILD declares build_outputs

 @returns dependency addresses including sandbox inputs
 */
function withSandboxDependencies({
  base,
  packagePath,
  repo,
  hasBuildOutputs,
}: {
  readonly base: readonly string[];
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
  readonly hasBuildOutputs: boolean;
},): string[] {
  /**
   Dependency addresses including sandbox inputs.
   */
  const deps = [...base];
  if (hasBuildOutputs && (!deps.includes(':build_outputs',))) {
    deps.push(':build_outputs',);
  }
  /**
   Loop binding for the surrounding operation.
   */
  const {sandbox} = repo;
  if (sandbox?.enabled !== true) {
    return deps;
  }
  for (const address of [
    sandbox.hasManifest ? '//:sandbox_deps_manifest' : null,
    sandbox.hasSetup ? '//:sandbox_setup' : null,
    sandbox.extras
      .length
      > 0 ? '//:sandbox_root_inputs' : null,
    '//:sandbox_tools',
  ]) {
    if ((address !== null) && (!deps.includes(address,))) {
      deps.push(address,);
    }
  }
  /**
   Package metadata for the current package.
   */
  const info = repo.packageInfo
    ?.get(packagePath,);
  if ((info?.workspaceDeps
    .length
    ?? 0) > 0) {
    /**
     Pants target address assembled for this entry.
     */
    const address = `//:${workspaceSourcesTargetName(packagePath,)}`;
    if (!deps.includes(address,)) {
      deps.push(address,);
    }
  }
  if ((info?.hasBundle === true) && (!deps.includes(':bundle',))) {
    deps.push(':bundle',);
  }
  if (((info?.externalInputs
    .length
    ?? 0) > 0) && (!deps.includes(`//:${externalInputsTargetName(packagePath,)}`,))) {
    deps.push(`//:${externalInputsTargetName(packagePath,)}`,);
  }
  return deps;
}

/**
 Wrap a sandboxed command through the node_modules setup script.

 @param command - executable name

 @param args - arguments after the executable

 @param workdir - Pants workdir

 @param packagePath - repository-relative package path

 @param repo - repository task index

 @returns wrapper argv for the node runnable
 */
function sandboxCommand({
  command,
  args,
  workdir,
  packagePath,
  repo,
}: {
  readonly command: string;
  readonly args: readonly string[];
  readonly workdir: string;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): string[] {
  /**
   Loop binding for the surrounding operation.
   */
  const {sandbox} = repo;
  /**
   Package metadata for the current package.
   */
  const info = repo.packageInfo
    ?.get(packagePath,);
  if ((sandbox?.enabled !== true) || (!sandbox.hasSetup)
    || (info?.hasPackageJson !== true)) {
    return command === 'node' ? [...args] : [
      command,
      ...args
    ];
  }
  /**
   Value of from.
   */
  const from = workdirRepoPath({
    packagePath,
    workdir,
  },);
  /**
   Value of setupRelative.
   */
  const setupRelative = relativeDir({
    from,
    to: sandbox.setupPath,
  },);
  return [
    setupRelative,
    '--',
    command,
    ...args,
  ];
}


/**
 Render one target's permission to read the workspace and write the checkout.

 @param plan - planned target

 @param packagePath - repository-relative package path

 @param repo - repository task index

 @param task - owning task

 @returns environment choice and workspace invalidation globs
 */
function environmentFor({
  plan,
  packagePath,
  repo,
  task,
}: {
  readonly plan: TaskPlan;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
  readonly task: TaskDefinition;
},): {
  readonly workspace: boolean;
  readonly reason?: string;
  readonly cacheScope: string;
  readonly workspaceInvalidation: readonly string[];
} {
  /**
   Value of reason.
   */
  const reason = workspaceReasonFor({
    task,
    plan,
    packagePath,
    repo,
  },);
  if (reason !== undefined) {
    /**
     Loop binding for the surrounding operation.
     */
    const {writer} = plan;
    /**
     Whether this task runs without caching and without a workspace invalidation list.
     */
    const alwaysRuns = writer || (task.name === 'run');
    /**
     Whether this task keeps no result across invocations.
     */
    const sessionScope = alwaysRuns || (plan.session === true);
    /**
     Globs whose changes invalidate this workspace task.
     */
    const workspaceInvalidation = alwaysRuns || (packagePath === '')
      ? []
      : invalidationSourcesFor({
        packagePath,
        repo,
        extraPackages: plan.extraInvalidationPackages ?? [],
      },);
    /**
     Whether this task checks committed plugin bundle files.
     */
    const readsBundle = (task.name === 'check:bundle')
      || (task.name
        .startsWith('check:bundle:',));
    /**
     Package metadata for the current package, when present.
     */
    const info = repo.packageInfo
      ?.get(packagePath,);
    /**
     Whether this task checks committed bundle files and must invalidate on bundle changes.
     */
    const shouldAddBundleInvalidation = (!alwaysRuns)
      && (packagePath !== '')
      && readsBundle
      && (info?.hasBundle === true);
    if (shouldAddBundleInvalidation && (!workspaceInvalidation.includes('bundle/**',))) {
      workspaceInvalidation.push('bundle/**',);
    }
    return {
      workspace: true,
      reason,
      cacheScope: sessionScope ? 'session' : (packagePath === '' ? 'session' : 'success'),
      workspaceInvalidation,
    };
  }
  return {
    workspace: false,
    cacheScope: plan.session === true ? 'session' : 'success',
    workspaceInvalidation: [],
  };
}

/**
 Build runnable dependency addresses for a plan's collected host programs.

 @param plan - planned target

 @returns Pants addresses of system_binary targets
 */
function runnableDependenciesFor(plan: TaskPlan,): string[] {
  return [...new Set(plan.extraBinaries,)]
    .filter(function hasTarget(command: string,) {
      return hasSystemBinaryTarget(command,);
    },)
    .toSorted()
    .map(function addressOf(command: string,) {
      return `//:${binaryTargetName(command,)}`;
    },);
}

/**
 Whether a plan renders as one inline executable command.

 @param plan - plan to check

 @returns true for an argv or inline Node plan
 */
function planIsInline(plan: TaskPlan | undefined,): boolean {
  if (plan === undefined) {
    return false;
  }
  if (plan.kind === 'argv') {
    return true;
  }
  return plan.kind === 'node-inline';
}

/**
 Whether a fanout has children and every child renders as an inline command.

 @param entries - resolved fanout children

 @returns true when every child can run as an ordered inline step
 */
function allFanoutChildrenInline(entries: readonly {
  readonly plan: TaskPlan | undefined;
}[],): boolean {
  if (entries.length === 0) {
    return false;
  }
  for (const entry of entries) {
    if (!planIsInline(entry.plan,)) {
      return false;
    }
  }
  return true;
}

/**
 Resolve an inline sequence step's own plan.

 @param address - step address

 @param plansByName - local task plans

 @param fallback - owning plan

 @returns inline plan or fallback
 */
function stepPlanFor({
  address,
  plansByName,
  fallback,
}: {
  readonly address: string | undefined;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
  readonly fallback: TaskPlan;
},): TaskPlan {
  if ((address !== undefined) && address.startsWith(':',)) {
    /**
     Value of inline.
     */
    const inline = planForAddress({
      name: address.slice(1,),
      plans: plansByName,
    },);
    if (inline !== undefined) {
      return inline;
    }
  }
  return fallback;
}

/**
 Resolve the mise task name an inline sequence step comes from.

 @param inlinePlan - inline plan of the step

 @param plansByName - local task plans

 @param fallback - owning task name when no local task matches

 @returns resolved task name
 */
function inlineStepTaskName({
  inlinePlan,
  plansByName,
  fallback,
}: {
  readonly inlinePlan: TaskPlan;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
  readonly fallback: string;
},): string {
  for (const [candidateName, candidatePlan] of plansByName) {
    if (candidatePlan === inlinePlan) {
      return candidateName;
    }
  }
  return fallback;
}

/**
 Render one inline executable sequence step, keeping its own runnable and
 environment while it waits for the previous ordered step.

 @param name - target name of the step

 @param inlinePlan - inline plan to render

 @param packagePath - repository-relative package path

 @param repo - repository task index

 @param task - owning sequence task

 @param plansByName - local task plans for resolving the inline step's task name

 @param tasksByName - resolved tasks for the inline step's declared dependencies

 @param parentEnvironment - environment of the owning sequence

 @param baseDeps - package source dependencies

 @param stepBase - first-step task dependencies

 @param ordered - previous ordered step dependency addresses

 @param sandboxDeps - base dependencies of a sandboxed target

 @param hasBuildOutputs - whether the package declares build_outputs

 @returns Starlark adhoc_tool block
 */
function renderInlineStepTarget({
  name,
  inlinePlan,
  packagePath,
  repo,
  task,
  plansByName,
  tasksByName,
  parentEnvironment,
  baseDeps,
  stepBase,
  ordered,
  sandboxDeps,
  hasBuildOutputs,
}: {
  readonly name: string;
  readonly inlinePlan: TaskPlan;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
  readonly task: TaskDefinition;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
  readonly tasksByName: ReadonlyMap<string, TaskDefinition>;
  readonly parentEnvironment: {
    readonly workspace: boolean;
    readonly cacheScope: string;
    readonly workspaceInvalidation: readonly string[];
  };
  readonly baseDeps: readonly string[];
  readonly stepBase: readonly string[];
  readonly ordered: readonly string[];
  readonly sandboxDeps: readonly string[];
  readonly hasBuildOutputs: boolean;
},): string {
  /**
   Name of the task this inline step resolves to.
   */
  const inlineTaskName = inlineStepTaskName({
    inlinePlan,
    plansByName,
    fallback: task.name,
  },);
  /**
   Task the inline step came from, when it resolves locally.
   */
  const inlineTask = tasksByName.get(inlineTaskName,);
  /**
   Dependencies declared by the inline step's own task.
   */
  const inlineDepends: string[] = [];
  if (inlineTask !== undefined) {
    /**
     Dependencies declared by the inline step's own task.
     */
    const inlineTaskDepends = dependsOf({
      task: inlineTask,
      repo,
    },);
    inlineDepends.push(...inlineTaskDepends.addresses,);
  }
  /**
   Inline task dependencies not already supplied by the sequence.
   */
  const extraDependencies = inlineDepends.filter(function notAlreadyPresent(address: string,) {
    return (!baseDeps.includes(address,))
      && (!stepBase.includes(address,))
      && (!ordered.includes(address,));
  },);
  /**
   Inline step's own environment before a workspace owner overrides it.
   */
  const inlineEnvironment = environmentFor({
    plan: inlinePlan,
    packagePath,
    repo,
    task: {
      ...task,
      name: inlineTaskName,
    },
  },);
  /**
   Executable step environment.
   */
  const stepEnvironment = parentEnvironment.workspace
    ? {
      ...inlineEnvironment,
      workspace: true,
      cacheScope: parentEnvironment.cacheScope,
      workspaceInvalidation: parentEnvironment.workspaceInvalidation,
    }
    : inlineEnvironment;
  /**
   Executable words of the inline plan.
   */
  const argv = inlinePlan.kind === 'argv' ? inlinePlan.argv ?? [] : inlinePlan.args ?? [];
  /**
   Executable name.
   */
  const command = inlinePlan.kind === 'node-inline'
    ? 'node'
    : (argv[0] ?? 'node');
  /**
   Arguments after the executable.
   */
  const rawArgs = inlinePlan.kind === 'node-inline'
    ? argv
    : argv.slice(1,);
  /**
   Wrapped arguments for the step.
   */
  const wrapped = stepEnvironment.workspace
    ? rawArgs
    : sandboxCommand({
      command,
      args: rawArgs,
      workdir: inlinePlan.workdir,
      packagePath,
      repo,
    },);
  return adhocBlock({
    name,
    runnable: stepEnvironment.workspace && (inlinePlan.kind === 'argv')
      ? `//:${binaryTargetName(argv[0] ?? '',)}`
      : '//:node',
    args: wrapped,
    dependencies: stepEnvironment.workspace
      ? [
        ...baseDeps,
        ...stepBase,
        ...ordered,
        ...extraDependencies,
      ]
      : withSandboxDependencies({
        base: [
          ...sandboxDeps,
          ...stepBase,
          ...ordered,
          ...extraDependencies,
        ],
        packagePath,
        repo,
        hasBuildOutputs,
      },),
    runnableDependencies: runnableDependenciesFor(inlinePlan,),
    workdir: inlinePlan.workdir,
    environment: stepEnvironment.workspace ? 'workspace' : undefined,
    cacheScope: stepEnvironment.cacheScope,
    extraEnv: envList({
      env: inlinePlan.extraEnv,
      names: inlinePlan.extraEnvNames ?? [],
    },),
    timeout: inlinePlan.timeout,
    outputs: [],
    workspaceInvalidation: stepEnvironment.workspaceInvalidation,
    tags: inlinePlan.tags ?? [],
  },);
}

//region Package rendering

/**
 Emit one package target from its plan.

 @param task - owning task

 @param plan - planned target

 @param packagePath - repository-relative package path

  @param hasBuildOutputs - whether the package BUILD declares build_outputs

 @param repo - repository task index

 @param plansByName - local task plans for inlining sequence steps

 @param tasksByName - resolved tasks for a sequence step's declared dependencies

 @param notices - notice sink for unknown dependencies

 @param inheritedDependencies - dependency addresses inherited from fanout ancestors

 @returns Starlark text
 */
export function renderTarget({
  task,
  plan,
  packagePath,
  hasBuildOutputs,
  repo,
  plansByName,
  tasksByName,
  notices,
  inheritedDependencies,
}: {
  readonly task: TaskDefinition;
  readonly plan: TaskPlan;
  readonly packagePath: string;
  readonly hasBuildOutputs: boolean;
  readonly repo: RepositoryTasks;
  readonly plansByName: ReadonlyMap<string, TaskPlan>;
  readonly tasksByName: ReadonlyMap<string, TaskDefinition>;
  readonly notices: string[];
  readonly inheritedDependencies: readonly string[];
},): string {
  /**
   Value of name.
   */
  const name = targetName(task.name,);
  /**
   Value of comment.
   */
  const comment = taskComment({
    task,
    packagePath,
  },);
  /**
   Value of sourceDeps.
   */
  const sourceDeps = packagePath === '' ? [] : [':sources',];
  /**
   Value of baseDeps.
   */
  const baseDeps = [
    ...sourceDeps,
    '//:gitignore',
  ];
  /**
   Value of environment.
   */
  const environment = environmentFor({
    plan,
    packagePath,
    repo,
    task,
  },);
  /**
   Value of isSandbox.
   */
  const isSandbox = !environment.workspace;
  /**
   Value of extraEnv.
   */
  const extraEnv = envList({
    env: plan.extraEnv,
    names: plan.extraEnvNames ?? [],
  },);
  /**
   Base dependencies for sandboxed targets.
   */
  const sandboxDeps = baseDeps;
  /**
   Value of depends.
   */
  const depends = dependsOf({
    task,
    repo,
  },);
  for (const unknown of depends.unknown) {
    notices.push(`task ${packagePath === '' ? '//' : `//${packagePath}`}:${task.name}: depends on unknown task ${unknown}, which Pants cannot follow`,);
  }
  /**
   Dependency addresses of this target, including fanout ancestors' declarations.
   */
  const dependencyAddresses = [...new Set([
    ...depends.addresses,
    ...inheritedDependencies,
  ],)];
  /**
   Value of workspaceHeader.
   */
  const workspaceHeader = environment.reason === undefined
    ? []
    : [`# Workspace: ${environment.reason}`];
  if (plan.kind === 'unsupported') {
    notices.push(`task ${packagePath === '' ? '//' : `//${packagePath}`}:${task.name}: ${plan.reason ?? 'unsupported'}`,);
    /**
     Value of message.
     */
    const message = `task ${packagePath === '' ? `//:${task.name}` : `//${packagePath}:${task.name}`} cannot run under Pants: ${plan.reason ?? 'unsupported'}`;
    return [
      comment,
      ...workspaceHeader,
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
          ...dependencyAddresses,
        ],
        workdir: '.',
        environment: 'workspace',
        cacheScope: 'session',
        extraEnv,
        timeout: plan.timeout,
        outputs: [],
        runnableDependencies: runnableDependenciesFor(plan,),
        tags: plan.tags ?? [],
      },),
    ].join('\n',);
  }
  if (plan.kind === 'fanout') {
    /**
     Value of children.
     */
    const children = (plan.children ?? []).map(function childAddress(child: string,) {
      if (child.startsWith('//',)) {
        return child;
      }
      /**
       Pants target address assembled for this entry.
       */
      const address = resolveAddress({
        reference: child,
        packagePath,
        repo,
      },);
      return address ?? `:${targetName(child,)}`;
    },);
    /**
     Dependency addresses including sandbox inputs.
     */
    const deps = isSandbox
      ? withSandboxDependencies({
        base: [
          ...sandboxDeps,
          ...dependencyAddresses,
          ...children,
        ],
        packagePath,
        repo,
        hasBuildOutputs,
      },)
      : [
        ...baseDeps,
        ...dependencyAddresses,
        ...children,
      ];
    return [
      comment,
      ...workspaceHeader,
      adhocBlock({
        name,
        runnable: '//:node',
        args: [
          '-e',
          '',
        ],
        dependencies: deps,
        workdir: plan.workdir,
        environment: environment.workspace ? 'workspace' : undefined,
        cacheScope: environment.cacheScope,
        extraEnv,
        timeout: plan.timeout,
        outputs: [],
        workspaceInvalidation: environment.workspaceInvalidation,
        runnableDependencies: runnableDependenciesFor(plan,),
        tags: plan.tags ?? [],
      },),
    ].join('\n',);
  }
  if (plan.kind === 'sequence') {
    /**
     Value of parts.
     */
    const parts: string[] = [
      comment,
      ...workspaceHeader,
    ];
    /**
     Value of previous.
     */
    let previous: string | null = null;
    /**
     Value of first.
     */
    let first = true;
    for (const [index, step,] of (plan.steps ?? []).entries()) {
      /**
       Value of stepName.
       */
      const stepName = `_${name}_step_${String(index,)}`;
      /**
       Value of ordered.
       */
      const ordered = previous === null ? [] : [`:${previous}`,];
      /**
       Value of stepBase.
       */
      const stepBase = first ? dependencyAddresses : [];
      first = false;
      if ((step.kind === 'plan') && (step.plan !== undefined)) {
        parts.push(renderInlineStepTarget({
          name: stepName,
          inlinePlan: step.plan,
          packagePath,
          repo,
          task,
          plansByName,
          tasksByName,
          parentEnvironment: environment,
          baseDeps,
          stepBase,
          ordered,
          sandboxDeps,
          hasBuildOutputs,
        },),);
      }
      else if ((step.kind === 'argv') || (step.kind === 'node-inline')) {
        /**
         Argument list for the step command.
         */
        const argv = step.argv ?? [];
        /**
         Value of stepCommand.
         */
        const stepCommand = step.kind === 'node-inline' ? 'node' : (argv[0] ?? 'node');
        /**
         Value of stepRawArgs.
         */
        const stepRawArgs = step.kind === 'node-inline' ? argv : argv.slice(1,);
        /**
         Value of stepWrapped.
         */
        const stepWrapped = environment.workspace
          ? stepRawArgs
          : sandboxCommand({
            command: stepCommand,
            args: stepRawArgs,
            workdir: plan.workdir,
            packagePath,
            repo,
          },);
        parts.push(adhocBlock({
          name: stepName,
          runnable: environment.workspace && (step.kind === 'argv')
            ? `//:${binaryTargetName(stepCommand,)}`
            : '//:node',
          args: stepWrapped,
          dependencies: environment.workspace
            ? [
              ...baseDeps,
              ...stepBase,
              ...ordered,
            ]
            : withSandboxDependencies({
              base: [
                ...sandboxDeps,
                ...stepBase,
                ...ordered,
              ],
              packagePath,
              repo,
              hasBuildOutputs,
            },),
          workdir: plan.workdir,
          environment: environment.workspace ? 'workspace' : undefined,
          cacheScope: environment.cacheScope,
          extraEnv,
          timeout: plan.timeout,
          outputs: environment.workspace ? [] : plan.outputs,
          workspaceInvalidation: environment.workspaceInvalidation,
          runnableDependencies: runnableDependenciesFor(plan,),
          tags: plan.tags ?? [],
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
          environment: environment.workspace ? 'workspace' : undefined,
          cacheScope: environment.cacheScope,
          extraEnv,
          timeout: plan.timeout,
          outputs: [],
          runnableDependencies: runnableDependenciesFor(plan,),
          tags: plan.tags ?? [],
        },),);
      }
      else {
        /**
         Pants target address assembled for this entry.
         */
        const address = step.address ?? '';
        /**
         Value of inlinePlan.
         */
        const inlinePlan = address.startsWith(':',)
          ? planForAddress({
            name: address.slice(1,),
            plans: plansByName,
          },)
          : undefined;
        if ((inlinePlan !== undefined) && ((inlinePlan.kind === 'argv') || (inlinePlan.kind === 'node-inline'))) {
          parts.push(renderInlineStepTarget({
            name: stepName,
            inlinePlan,
            packagePath,
            repo,
            task,
            plansByName,
            tasksByName,
            parentEnvironment: environment,
            baseDeps,
            stepBase,
            ordered,
            sandboxDeps,
            hasBuildOutputs,
          },),);
        }
        else if (inlinePlan?.kind === 'fanout') {
          /**
           Fanout child addresses resolved in the owning package.
           */
          const fanoutAddresses = (inlinePlan.children ?? [])
            .map(function childTarget(child: string,) {
              if (child.startsWith('//',)) {
                return child;
              }
              return resolveAddress({
                reference: child,
                packagePath,
                repo,
              },) ?? `:${targetName(child,)}`;
            },);
          /**
           Inline plans of the fanout's children, when all resolve locally.
           */
          const childPlans = fanoutAddresses
            .map(function childPlanOf(childAddress: string,) {
              /**
               Local plan of the fanout child.
               */
              const childPlan = childAddress.startsWith(':',)
                ? planForAddress({
                  name: childAddress.slice(1,),
                  plans: plansByName,
                },)
                : undefined;
              return {
                address: childAddress,
                plan: childPlan,
              };
            },);
          if (allFanoutChildrenInline(childPlans,)) {
            /**
             Ordered step target names created for the fanout children.
             */
            const childStepNames: string[] = [];
            for (const [childIndex, child] of childPlans.entries()) {
              /**
               Target name of this fanout child step.
               */
              const childName = childPlans.length === 1
                ? stepName
                : `${stepName}_${String(childIndex,)}`;
              /**
               Inline plan of this fanout child.
               */
              const childPlan = child.plan;
              if (childPlan === undefined) {
                continue;
              }
              parts.push(renderInlineStepTarget({
                name: childName,
                inlinePlan: childPlan,
                packagePath,
                repo,
                task,
                plansByName,
                tasksByName,
                parentEnvironment: environment,
                baseDeps,
                stepBase,
                ordered,
                sandboxDeps,
                hasBuildOutputs,
              },),);
              childStepNames.push(childName,);
            }
            if (childStepNames.length > 1) {
              /**
               Barrier target that waits for every parallel fanout child.
               */
              const barrierName = `${stepName}_done`;
              parts.push(adhocBlock({
                name: barrierName,
                runnable: '//:node',
                args: [
                  '-e',
                  '',
                ],
                dependencies: environment.workspace
                  ? [
                    ...baseDeps,
                    ...stepBase,
                    ...ordered,
                    ...childStepNames.map(function addressOf(child: string,) {
                      return `:${child}`;
                    },),
                  ]
                  : withSandboxDependencies({
                    base: [
                      ...sandboxDeps,
                      ...stepBase,
                      ...ordered,
                      ...childStepNames.map(function addressOf(child: string,) {
                        return `:${child}`;
                      },),
                    ],
                    packagePath,
                    repo,
                    hasBuildOutputs,
                  },),
                workdir: plan.workdir,
                environment: environment.workspace ? 'workspace' : undefined,
                cacheScope: environment.cacheScope,
                extraEnv,
                timeout: plan.timeout,
                outputs: [],
                workspaceInvalidation: environment.workspaceInvalidation,
                runnableDependencies: runnableDependenciesFor(plan,),
                tags: plan.tags ?? [],
              },),);
              previous = barrierName;
            }
            else {
              previous = childStepNames[0] ?? stepName;
            }
            continue;
          }
          /**
           Fallback dependency target for a fanout whose children are not all inline.
           */
          parts.push(adhocBlock({
            name: stepName,
            runnable: '//:node',
            args: [
              '-e',
              '',
            ],
            dependencies: environment.workspace
              ? [
                ...baseDeps,
                ...stepBase,
                ...ordered,
                ...(address === '' ? [] : [address,]),
              ]
              : withSandboxDependencies({
                base: [
                  ...sandboxDeps,
                  ...stepBase,
                  ...ordered,
                  ...(address === '' ? [] : [address,]),
                ],
                packagePath,
                repo,
                hasBuildOutputs,
              },),
            workdir: plan.workdir,
            environment: environment.workspace ? 'workspace' : undefined,
            cacheScope: environment.cacheScope,
            extraEnv,
            timeout: plan.timeout,
            outputs: [],
            runnableDependencies: runnableDependenciesFor(plan,),
            tags: plan.tags ?? [],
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
            dependencies: environment.workspace
              ? [
                ...baseDeps,
                ...stepBase,
                ...ordered,
                ...(address === '' ? [] : [address,]),
              ]
              : withSandboxDependencies({
                base: [
                  ...sandboxDeps,
                  ...stepBase,
                  ...ordered,
                  ...(address === '' ? [] : [address,]),
                ],
                packagePath,
                repo,
                hasBuildOutputs,
              },),
            workdir: plan.workdir,
            environment: environment.workspace ? 'workspace' : undefined,
            cacheScope: environment.cacheScope,
            extraEnv,
            timeout: plan.timeout,
            outputs: [],
            runnableDependencies: runnableDependenciesFor(plan,),
            tags: plan.tags ?? [],
          },),);
        }
      }
      previous = stepName;
    }
    /**
     Dependency addresses including sandbox inputs.
     */
    const deps = isSandbox
      ? withSandboxDependencies({
        base: [
          ...sandboxDeps,
          ...dependencyAddresses,
          ...(previous === null ? [] : [`:${previous}`,]),
        ],
        packagePath,
        repo,
        hasBuildOutputs,
      },)
      : [
        ...baseDeps,
        ...dependencyAddresses,
        ...(previous === null ? [] : [`:${previous}`,]),
      ];
    parts.push(adhocBlock({
      name,
      runnable: '//:node',
      args: [
        '-e',
        '',
      ],
      dependencies: deps,
      workdir: plan.workdir,
      environment: environment.workspace ? 'workspace' : undefined,
      cacheScope: environment.cacheScope,
      extraEnv,
      timeout: plan.timeout,
      outputs: [],
      workspaceInvalidation: environment.workspaceInvalidation,
      runnableDependencies: runnableDependenciesFor(plan,),
      tags: plan.tags ?? [],
    },),);
    return parts.join('\n',);
  }
  /**
   Argument list for the step command.
   */
  const argv = plan.kind === 'node-inline' ? (plan.args ?? []) : (plan.argv ?? []);
  /**
   Value of command.
   */
  const command = plan.kind === 'node-inline' ? 'node' : (argv[0] ?? 'node');
  /**
   Value of rawArgs.
   */
  const rawArgs = plan.kind === 'node-inline' ? argv : argv.slice(1,);
  /**
   Value of wrapped.
   */
  const wrapped = isSandbox
    ? sandboxCommand({
      command,
      args: rawArgs,
      workdir: plan.workdir,
      packagePath,
      repo,
    },)
    : rawArgs;
  /**
   Value of runnable.
   */
  const runnable = isSandbox || (plan.kind === 'node-inline')
    ? '//:node'
    : `//:${binaryTargetName(command,)}`;
  /**
   Dependency addresses including sandbox inputs.
   */
  const deps = isSandbox
    ? withSandboxDependencies({
      base: [
        ...sandboxDeps,
        ...dependencyAddresses,
      ],
      packagePath,
      repo,
      hasBuildOutputs,
    },)
    : [
      ...baseDeps,
      ...dependencyAddresses,
    ];
  return [
    comment,
    ...workspaceHeader,
    adhocBlock({
      name,
      runnable,
      args: wrapped,
      dependencies: deps,
      workdir: plan.workdir,
      environment: environment.workspace ? 'workspace' : undefined,
      cacheScope: environment.cacheScope,
      extraEnv,
      timeout: plan.timeout,
      outputs: environment.workspace ? [] : plan.outputs,
      workspaceInvalidation: environment.workspaceInvalidation,
      runnableDependencies: runnableDependenciesFor(plan,),
      tags: plan.tags ?? [],
    },),
  ].join('\n',);
}
