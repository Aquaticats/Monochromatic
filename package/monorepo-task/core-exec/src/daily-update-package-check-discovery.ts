/**
 Which checks the daily update runs for which packages, and what kind each one is.

 A check's kind decides the time bound it gets and which pool it shares. The kind comes from what the check's task
 runs: a task that compiles Rust anywhere in its command, including in a task it runs through `mise run`, is a Rust
 check, whatever the task is called. The package's files cannot decide it, and the task's name cannot either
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

/**
 The `mise` task that compiles a Rust crate and runs Clippy over it.
 */
export const RUST_CHECK_TASK = 'lint:clippy';

/**
 The `mise` task that type-checks a TypeScript package.
 */
export const TYPESCRIPT_CHECK_TASK = 'lint:types';

/**
 The `mise` task that runs a package's unit tests, which the fuzz packages whose original moved run after the update.
 */
export const UNIT_TEST_TASK = 'test:unit';

/**
 The `mise` task that runs Oxlint over a package, which every package runs after an update that moved the linter.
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
 A task a command runs through `mise run`, with its name as the words after the verb.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one bounded task-command text, no nested quantifier, and a fixed `mise run` prefix; the pattern reads the task word after it with a bounded negated class.
const MISE_RUN_REFERENCE = /\bmise\s+run\s+(?<task>[^\s'"]+)/gu;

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
 Everything a task runs, including the tasks its own command runs through `mise run`, to the end of that chain.

 @param commands - what each task runs, by task name

 @param taskName - the task to read

 @param read - the tasks read so far, so a task that runs itself ends the walk

 @returns the commands, joined by newlines

 @example
 ```ts
 const command = commandChainOf({ commands, taskName: '//package/a/b:lint:types', read: new Set(), },);
 ```
 */
function commandChainOf({
  commands,
  taskName,
  read,
}: {
  readonly commands: ReadonlyMap<string, string>;
  readonly taskName: string;
  readonly read: Set<string>;
},): string {
  if (read.has(taskName,))
    return '';
  read.add(taskName,);
  /**
   What this task runs.
   */
  const command = commands.get(taskName,) ?? '';
  /**
   Position of the colon that ends the package a task belongs to.
   */
  const separator = taskName.indexOf(TASK_SEPARATOR,);
  /**
   The package a bare task name in this command belongs to.
   */
  const packagePrefix = separator === (-1) ? taskName : taskName.slice(
    0,
    separator,
  );
  /**
   This task's command and every task it runs.
   */
  const parts: string[] = [command,];
  for (const match of command.matchAll(MISE_RUN_REFERENCE,)) {
    /**
     The task the command names.
     */
    const { task: reference, } = match.groups ?? {};
    if (reference === undefined)
      continue;
    parts.push(commandChainOf({
      commands,
      taskName: reference.startsWith('//',) ? reference : `${packagePrefix}:${reference}`,
      read,
    },),);
  }
  return parts.filter(function hasText(part,) {
    return part !== '';
  },)
    .join('\n',);
}

/**
 Picks the checks out of the tasks `mise tasks ls --all --json` lists.

 @param tasks - every task with what it runs; root tasks and tasks that are no check are ignored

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
   What each task runs, by task name, which a check's own command is read through.
   */
  const commands = new Map(tasks.map(function commandOf(task,) {
    return [
      task.name,
      task.command,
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
        commands,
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

 @param tasks - every task of every package, as `mise tasks ls --all --json` lists them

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
 reproduceCommand({ package: 'package/a/b', kind: 'rust', task: 'lint:clippy', timeoutMs: 1, },); // 'mise run //package/a/b:lint:clippy'
 ```
 */
export function reproduceCommand(check: PackageCheck,): string {
  return `mise run //${check.package}:${check.task}`;
}

/**
 The task whose build writes what a package's own check reads.

 The package's own `test` task says it when it runs a build task first, as `package/intellij-plugin/islands-black` does
 (`run = ["mise run build:js", "mise run test:unit"]`, whose `build` writes the plugin jar and no bundle): a check that
 reads the bundle its tests read needs the build its tests run. Otherwise the package's `build` task is the one.

 @param package - repository-relative package directory

 @param commands - what each task runs, by task name

 @returns the task name, or {@link NO_BUILD_TASK} when the package has no build task

 @example
 ```ts
 buildTaskOf({ package: 'package/a/b', commands, },); // 'build'
 ```
 */
export function buildTaskOf({
  package: directory,
  commands,
}: {
  readonly package: string;
  readonly commands: ReadonlyMap<string, string>;
},): string {
  /**
   Task name prefix of this package.
   */
  const prefix = `//${directory}`;
  /**
   What the package's test task runs, which names the build its tests need when it names one.
   */
  const testCommand = commands.get(`${prefix}:${TEST_TASK}`,) ?? '';
  for (const match of testCommand.matchAll(MISE_RUN_REFERENCE,)) {
    /**
     The task the test command runs.
     */
    const { task: reference, } = match.groups ?? {};
    if (reference === undefined)
      continue;
    /**
     Its full name, which is the reference itself when it names a package.
     */
    const taskName = reference.startsWith('//',) ? reference : `${prefix}:${reference}`;
    if (!taskName.startsWith(`${prefix}:`,))
      continue;
    /**
     The task name without its package.
     */
    const task = taskName.slice(taskName.indexOf(TASK_SEPARATOR,) + 1,);
    /**
     Whether this task is a build task the listing holds.
     */
    const isABuildTask = task.startsWith(BUILD_TASK_PREFIX,) && commands.has(taskName,);
    if (!isABuildTask)
      continue;
    return task;
  }
  return commands.has(`${prefix}:${BUILD_TASK}`,) ? BUILD_TASK : NO_BUILD_TASK;
}

/**
 The command that builds what a check reads, as a person types it at the repository root.

 @param check - the check with a build

 @returns the command line

 @example
 ```ts
 reproduceBuildCommand({ package: 'package/a/b', kind: 'typescript', task: 'lint:types', timeoutMs: 1, build: { task: 'build', reason: 'r', }, },);
 // 'mise run //package/a/b:build'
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
  return `mise run //${directory}:${task}`;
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
 // 'mise run //package/a/b:buildAndLint:types'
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
  return `mise run //${check.package}:${task}`;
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
 reproduceCommands({ check, buildFailed: false, },); // ['mise run //package/a/b:lint:types']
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
