/**
 Which checks the daily update runs for which packages, and what kind each one is.

 A check's kind decides the time bound it gets and which pool it shares. The kind comes from what the check's target
 runs: a target that compiles Rust anywhere in its command, including in a target it depends on, is a Rust check,
 whatever the target is called. The package's files cannot decide it, and the task's name cannot either
 (`doc/troubleshooting/daily-update-times-out-a-rust-check-named-lint-types.md`).

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import {
  RUST_CHECK_TIMEOUT_MS,
  TYPESCRIPT_CHECK_TIMEOUT_MS,
} from './daily-update-check-bounds.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import type {
  CheckKind,
  ListedTask,
  PackageCheck,
} from './daily-update-package-check-types.ts';
import { pantsCommandLineOf, } from './pants-task-invocation.ts';

/**
 The task that compiles a Rust crate and runs Clippy over it.
 */
export const RUST_CHECK_TASK = 'lint:clippy';

/**
 The task that type-checks a TypeScript package.
 */
export const TYPESCRIPT_CHECK_TASK = 'lint:types';

/**
 The task that runs a package's unit tests, which the fuzz packages whose original moved run after the update.
 */
export const UNIT_TEST_TASK = 'test:unit';

/**
 The task that runs Oxlint over a package, which every package runs after an update that moved the linter.
 */
export const OXLINT_TASK = 'lint:oxlint';

/**
 What kind a check of each task name is when its command names neither the Rust toolchain nor a TypeScript compiler.

 This is the fallback only. On 2026-11-28, 15 of the repository's 266 checks were a Rust compile named `lint:types`,
 and one check named `lint:types` was the TypeScript run of a package whose directory also holds a `Cargo.toml`
 (`package/git-policy/cli`).
 */
const KIND_BY_TASK_NAME: ReadonlyMap<string, CheckKind> = new Map([
  [
    RUST_CHECK_TASK,
    'rust',
  ],
  [
    TYPESCRIPT_CHECK_TASK,
    'typescript',
  ],
],);

/**
 Longest a check of each kind may run.
 */
const BOUND_BY_KIND: Readonly<Record<CheckKind, number>> = {
  rust: RUST_CHECK_TIMEOUT_MS,
  typescript: TYPESCRIPT_CHECK_TIMEOUT_MS,
};

/**
 Words that name the Rust toolchain in what a task runs. `cargo` also covers `cargo-shadow`, `cargo nextest` and
 `cargo fuzz`, and `clippy` covers a dispatcher whose command names only the lint it runs.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one bounded task-command text, no nested quantifier, and a fixed alternation of five tool names; a string scan would be longer and less clear.
const RUST_TOOLCHAIN_IN_COMMAND = /\b(?:cargo|clippy|nextest|rustc|rustup)\b/iu;

/**
 The TypeScript compiler's names in what a task runs: `tsc` for the direct tasks and `tsrs` for the wrapper and
 direct tasks, whose wrapper is `tsrs-filter`.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one bounded task-command text, no nested quantifier, and a fixed alternation of two compiler names; a string scan would not carry the word boundary.
const TYPESCRIPT_COMPILER_IN_COMMAND = /\b(?:tsc|tsrs)\b/iu;

/**
 Every package task name starts with this: two slashes and the `package` folder.
 */
const PACKAGE_TASK_PREFIX = '//package/';

/**
 The task that builds a package when nothing more specific says what builds what its check reads.
 */
export const BUILD_TASK = 'build';

/**
 The task a package declares when it needs a build before its type check: one task that runs the build and then the type
 check, because a task does only what its name says, and a caller that needs both asks for a task named for both.

 A package reaches the root template by declaring `[tasks."buildAndLint:types"] extends = "buildAndLint:types"`, which is
 the declaration this name is read from.
 */
export const BUILD_AND_LINT_TYPES_TASK = 'buildAndLint:types';

/**
 What a package's build task name starts with: `build`, `build:js`, `build:js:node`.
 */
const BUILD_TASK_PREFIX = 'build';

/**
 The task whose own commands say what a package's tests need built, which is the package saying what its check reads.
 */
const TEST_TASK = 'test';

/**
 No task of this package builds what its check reads.
 */
export const NO_BUILD_TASK = '';

/**
 Segments of a package directory: the folder `package`, a category and a name.
 */
const PACKAGE_PATH_SEGMENTS = 3;

/**
 Separates a package directory from its task in a task name.
 */
const TASK_SEPARATOR = ':';

/**
 What kind a command says its check is, or nothing when it names neither the Rust toolchain nor a TypeScript compiler.

 A command that compiles Rust anywhere is a Rust check even when `tsc` or `tsrs` runs in the same task: the compile costs
 minutes and the bound has to cover it.

 @param command - what a task runs

 @returns the kind, or nothing when the command names no tool of either kind

 @example
 ```ts
 kindFromCommand('cargo check --all-targets',); // { present: true, value: 'rust' }
 kindFromCommand("runWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', [])",); // { present: true, value: 'typescript' }
 ```
 */
function kindFromCommand(command: string,): Absence<CheckKind> {
  if (RUST_TOOLCHAIN_IN_COMMAND.test(command,))
    return present('rust',);
  if (TYPESCRIPT_COMPILER_IN_COMMAND.test(command,))
    return present('typescript',);
  return NOTHING_FOUND;
}

/**
 Everything a task runs, including the tasks its own target depends on, to the end of that chain.

 @param tasks - every listed target by task name

 @param taskName - the task to read

 @param read - the tasks read so far, so a task that depends on itself ends the walk

 @returns the commands, joined by newlines

 @example
 ```ts
 const command = commandChainOf({ tasks, taskName: '//package/a/b:lint:types', read: new Set(), },);
 ```
 */
function commandChainOf({
  tasks,
  taskName,
  read,
}: {
  readonly tasks: ReadonlyMap<string, ListedTask>;
  readonly taskName: string;
  readonly read: Set<string>;
},): string {
  if (read.has(taskName,))
    return '';
  read.add(taskName,);
  /**
   What this task runs.
   */
  const task = tasks.get(taskName,);
  /**
   This task's command and every task it depends on.
   */
  const parts: string[] = [task?.command ?? '',];
  for (const dependency of task?.dependencies ?? []) {
    if (!tasks.has(dependency,))
      continue;
    parts.push(commandChainOf({
      tasks,
      taskName: dependency,
      read,
    },),);
  }
  return parts.filter(function hasText(part,) {
    return part !== '';
  },)
    .join('\n',);
}

/**
 Picks the checks out of the listed Pants targets.

 @param tasks - every listed target; root targets and targets that are no check are ignored

 @returns one check per package and check task, ordered by package and then task

 @example
 ```ts
 checksFromTasks({ tasks: [{ name: '//package/a/b:lint:clippy', command: 'cargo clippy', },], },); // one Rust check
 ```
 */
export function checksFromTasks({
  tasks,
}: {
  readonly tasks: readonly ListedTask[];
},): readonly PackageCheck[] {
  /**
   Every listed target by task name, which a check's own command is read through.
   */
  const byName = new Map(tasks.map(function named(task,) {
    return [
      task.name,
      task,
    ] as const;
  },),);
  /**
   Checks found so far.
   */
  const checks: PackageCheck[] = [];
  for (const { name: taskName, } of tasks) {
    if (!taskName.startsWith(PACKAGE_TASK_PREFIX,))
      continue;
    /**
     Position of the colon that ends the package directory.
     */
    const separator = taskName.indexOf(TASK_SEPARATOR,);
    if (separator === (-1))
      continue;
    /**
     Package directory and task name.
     */
    const directory = taskName.slice(
      '//'.length,
      separator,
    );
    /**
     Task name after the separator.
     */
    const task = taskName.slice(separator + TASK_SEPARATOR.length,);
    /**
     What kind a check of this task name is when its command names no tool; absent for a task that is no check.
     */
    const nameKind = KIND_BY_TASK_NAME.get(task,);
    if ((nameKind !== undefined) && (directory.split('/',)
      .length
      === PACKAGE_PATH_SEGMENTS)) {
      /**
       What the check compiles, which its command decides and its name answers for a command that names neither tool.
       */
      const commandKind = kindFromCommand(commandChainOf({
        tasks: byName,
        taskName,
        read: new Set(),
      },),);
      /**
       What kind the check is: its command's own answer, or its name's when the command names neither tool.
       */
      const kind = commandKind.present ? commandKind.value : nameKind;
      checks.push({
        package: directory,
        kind,
        task,
        timeoutMs: BOUND_BY_KIND[kind],
      },);
    }
  }
  return checks.toSorted(function byPackageThenTask(
    left,
    right,
  ) {
    return `${left.package}:${left.task}`.localeCompare(`${right.package}:${right.task}`,);
  },);
}

/**
 The packages whose task listing declares one task, in package order.

 @param tasks - every listed target of every package

 @param task - the task name after the package separator, for example `test:unit`

 @returns repository-relative package directories, each once

 @example
 ```ts
 packageDirectoriesWithTask({ tasks: [{ name: '//package/a/b:test:unit', command: '', },], task: 'test:unit', },); // ['package/a/b']
 ```
 */
export function packageDirectoriesWithTask({
  tasks,
  task,
}: {
  readonly tasks: readonly ListedTask[];
  readonly task: string;
},): readonly string[] {
  /**
   Task name suffix that names this task in a package.
   */
  const suffix = `${TASK_SEPARATOR}${task}`;
  /**
   Directories found so far.
   */
  const directories = new Set<string>();
  for (const { name: taskName, } of tasks) {
    if ((!taskName.startsWith(PACKAGE_TASK_PREFIX,)) || (!taskName.endsWith(suffix,)))
      continue;
    /**
     Directory between the package prefix and the task separator.
     */
    const directory = taskName.slice(
      '//'.length,
      taskName.length - suffix.length,
    );
    /**
     Segments of the directory path.
     */
    const segments = directory.split('/',);
    if (segments.length === PACKAGE_PATH_SEGMENTS)
      directories.add(directory,);
  }
  return [...directories,].toSorted();
}

/**
 The command that runs a check, as a person types it at the repository root.

 @param check - the check

 @returns the command line

 @example
 ```ts
 reproduceCommand({ package: 'package/a/b', kind: 'rust', task: 'lint:clippy', timeoutMs: 1, },);
 // 'pants --no-pantsd export-codegen //package/a/b:lint.clippy'
 ```
 */
export function reproduceCommand(check: PackageCheck,): string {
  return pantsCommandLineOf({ task: `//${check.package}:${check.task}`, },);
}

/**
 Tasks a listed target depends on, followed transitively, including the start.

 @param tasks - every listed target by task name

 @param start - task to follow from

 @returns every task reached, in the order reached

 @example
 ```ts
 const reached = dependencyClosure({ tasks, start: '//package/a/b:test', });
 ```
 */
function dependencyClosure({
  tasks,
  start,
}: {
  readonly tasks: ReadonlyMap<string, ListedTask>;
  readonly start: string;
},): readonly string[] {
  /**
   Tasks reached so far.
   */
  const reached: string[] = [];
  /**
   Tasks waiting to be read.
   */
  const pending: string[] = [start,];
  /**
   Names already queued.
   */
  const seen = new Set<string>();
  while (pending.length > 0) {
    /**
     Next task to read.
     */
    const name = pending.shift();
    if ((name === undefined) || seen.has(name,))
      continue;
    seen.add(name,);
    reached.push(name,);
    /**
     Task reached, absent when the listing does not hold it.
     */
    const task = tasks.get(name,);
    /**
     Tasks this one depends on.
     */
    const dependencies = task?.dependencies ?? [];
    for (const dependency of dependencies) {
      if (!seen.has(dependency,))
        pending.push(dependency,);
    }
  }
  return reached;
}

/**
 The task whose build writes what a package's own check reads.

 The package's own `test` target says it when it depends on a build target or its steps carry that build's command, as
 `package/intellij-plugin/islands-black` does (whose `test` runs `build:js` first, writing the bundle): a check that reads
 the bundle its tests read needs the build its tests run. Otherwise the package's `build` target is the one.

 @param package - repository-relative package directory

 @param tasks - every listed target by task name

 @returns the task name, or {@link NO_BUILD_TASK} when the package has no build task

 @example
 ```ts
 buildTaskOf({ package: 'package/a/b', tasks, },); // 'build'
 ```
 */
export function buildTaskOf({
  package: directory,
  tasks,
}: {
  readonly package: string;
  readonly tasks: ReadonlyMap<string, ListedTask>;
},): string {
  /**
   Task name prefix of this package.
   */
  const prefix = `//${directory}`;
  /**
   Task part of a full task name in this package, or empty for another package.

   @param taskName - full task name to read

   @returns task part after the package separator, or the empty string for another package
   */
  function localTaskName(taskName: string,): string {
    return taskName.startsWith(`${prefix}:`,) ? taskName.slice(prefix.length + 1,) : '';
  }
  /**
   Build tasks the listing holds for this package.
   */
  const buildTaskNames = [...tasks.keys(),]
    .filter(function isLocalBuild(taskName,) {
      /**
       Task part of this package's name.
       */
      const localName = localTaskName(taskName,);
      return localName.startsWith(BUILD_TASK_PREFIX,);
    },);
  /**
   What the package's test target is, absent when the package declares none.
   */
  const testTask = tasks.get(`${prefix}:${TEST_TASK}`,);
  if (testTask !== undefined) {
    /**
     Every task the test target reaches.
     */
    const reached = dependencyClosure({
      tasks,
      start: testTask.name,
    },);
    for (const taskName of reached) {
      /**
       Task part of a local build task reached directly or through a test step.
       */
      const task = localTaskName(taskName,);
      if (task.startsWith(BUILD_TASK_PREFIX,) && tasks.has(taskName,))
        return task;
    }
    /**
     Commands the test target and its step targets carry.
     */
    const testCommands = new Set(reached.map(function commandOf(name,) {
      /**
       Task reached, absent when the listing does not hold it.
       */
      const reachedTask = tasks.get(name,);
      return reachedTask === undefined ? '' : reachedTask.command;
    },)
      .filter(function hasText(command,) {
        return command !== '';
      },),);
    for (const taskName of buildTaskNames) {
      /**
       Task of this build target.
       */
      const buildTask = tasks.get(taskName,);
      /**
       Command of this build target.
       */
      const command = buildTask === undefined ? '' : buildTask.command;
      if ((command !== '') && testCommands.has(command,))
        return localTaskName(taskName,);
    }
  }
  return tasks.has(`${prefix}:${BUILD_TASK}`,) ? BUILD_TASK : NO_BUILD_TASK;
}

/**
 The command that builds what a check reads, as a person types it at the repository root.

 @param check - the check with a build

 @returns the command line

 @example
 ```ts
 reproduceBuildCommand({ package: 'package/a/b', kind: 'typescript', task: 'lint:types', timeoutMs: 1, build: { task: 'build', reason: 'r', }, },);
 // 'pants --no-pantsd export-codegen //package/a/b:build'
 ```
 */
export function reproduceBuildCommand(check: PackageCheck,): string {
  /**
   The build the check runs, absent when it runs none.
   */
  const { build, } = check;
  /**
   The task that builds what the check reads.
   */
  const task = build === undefined ? BUILD_TASK : build.task;
  /**
   The package's directory.
   */
  const directory = check.package;
  return pantsCommandLineOf({ task: `//${directory}:${task}`, },);
}

/**
 The command that runs a package's own combined task, which builds what its check reads and then type checks it.

 The update runs this one command instead of the build and the check when the package declares one, so what it runs is
 what the package says must be built before its type check, including a first step that builds another package.

 @param check - the check whose package declares the combined task

 @returns the command line, as a person types it at the repository root

 @throws Error when the check's package declares no combined task, so this command would run nothing

 @example
 ```ts
 reproduceCombinedCommand({ package: 'package/a/b', kind: 'typescript', task: 'lint:types', timeoutMs: 1, build: { task: 'build', reason: 'r', combinedTask: 'buildAndLint:types', }, },);
 // 'pants --no-pantsd export-codegen //package/a/b:buildAndLint.types'
 ```
 */
export function reproduceCombinedCommand(check: PackageCheck,): string {
  /**
   The build this check runs, absent when it reads no file its package builds.
   */
  const { build, } = check;
  /**
   The task the package declares to run its build and then this check.
   */
  const task = build?.combinedTask;
  if (task === undefined)
    throw new Error(`${check.package} declares no ${BUILD_AND_LINT_TYPES_TASK} task, so nothing runs its build and its check as one command`,);
  return pantsCommandLineOf({ task: `//${check.package}:${task}`, },);
}

/**
 The command lines that reproduce what a check ran, in the order they ran.

 One command answers a check whose package declares the combined task, because that is the whole of what the update ran,
 and two answer a check that ran its build and then itself: the build when the build is what failed, and always the
 check.

 @param check - the check

 @param buildFailed - whether the build that runs before the check is what failed, so the check never ran

 @returns the commands, one or two

 @example
 ```ts
 reproduceCommands({ check, buildFailed: false, },);
 // ['pants --no-pantsd export-codegen //package/a/b:lint.types']
 ```
 */
export function reproduceCommands({
  check,
  buildFailed,
}: {
  readonly check: PackageCheck;
  readonly buildFailed: boolean;
},): readonly string[] {
  /**
   The build this check runs, absent when it reads no file its package builds.
   */
  const { build, } = check;
  if (build?.combinedTask !== undefined)
    return [reproduceCombinedCommand(check,),];
  return [
    ...(buildFailed ? [reproduceBuildCommand(check,),] : []),
    reproduceCommand(check,),
  ];
}
