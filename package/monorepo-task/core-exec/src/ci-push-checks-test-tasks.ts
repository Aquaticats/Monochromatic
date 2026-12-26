/**
 Which targets of a `BUILD` file are test tasks, lint tasks or inspections, and what each one's work is run with.

 A test task is a task whose name says it tests or checks. A lint task is one whose first word is `lint`, and an
 inspection is one whose first word is `inspect`; a fixer is neither. Format, build, watch, bench and audit tasks are
 other families. A wrapper with an empty body is none either: what it runs after is counted by its own name, and a
 composite `lint` with an empty body counts by its members.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  addressOf,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';

//region Constants

/**
 The words of a task's name that say it tests or checks. A name's words are what its dots separate, as
 `native.test.host` or `verify.extension`.
 */
const TEST_WORDS: ReadonlySet<string> = new Set([
  'test',
  'check',
  'verify',
  'smoke',
  'fuzz',
  'mutation',
  'conformance',
  'e2e',
]);

/**
 The first words of the families that are not tests: a task whose name starts with one is another kind of work, or a
 measurement, whatever its later words say (`lint.types.check`, `watch.test`).
 */
const OTHER_FAMILIES: ReadonlySet<string> = new Set([
  'lint',
  'format',
  'build',
  'buildAndLint',
  'buildAndTest',
  'watch',
  'inspect',
  'bench',
  'audit',
]);

/**
 The first words of the lint and inspection families the check accounts for.
 */
const LINT_AND_INSPECT_FAMILIES: ReadonlySet<string> = new Set([
  'lint',
  'inspect',
]);

/**
 The word of a task that fixes what a lint task reports, which is no check itself.
 */
const FIXER_WORD = 'fix';

/**
 The start of the names of the fixture targets, which are no checks.
 */
const LINT_FIXTURE_PREFIX = 'lint-fixture';

/**
 The kinds of target that run something. A `files` target only names files.
 */
const TASK_KINDS: ReadonlySet<string> = new Set([
  'adhoc_tool',
  'run_shell_command',
  'shell_command',
]);

/**
 The words that say a task tests or checks in a way the package tests job can run on every push.
 */
const PACKAGE_JOB_WORDS: ReadonlySet<string> = new Set([
  'test',
  'check',
  'verify',
]);

/**
 The words of the tasks a push cannot pay for unless someone says so: each has its own time budget or needs more than a
 package's folder, so a new one is run by no job until it is wired in or listed.
 */
const NOT_A_PACKAGE_JOB_WORDS: ReadonlySet<string> = new Set([
  'smoke',
  'fuzz',
  'mutation',
  'e2e',
]);

/**
 The mark that starts the name of a step of a composite task, which is no task of its own.
 */
const STEP_MARK = '_';

/**
 What the Rust targets of a `BUILD` file are run with.
 */
const RUST_RUNNABLES: ReadonlySet<string> = new Set([
  '//:cargo',
  '//:cargo-nextest',
  '//:cargo-shadow',
]);

//endregion Constants

//region What a task is

/**
 Whether a target's name says it tests or checks.

 @param name - the target's name

 @returns whether it does, and is a task of its own

 @example
 ```ts
 isTestTaskName('test.unit'); // true
 isTestTaskName('lint.types'); // false
 ```
 */
export function isTestTaskName(name: string,): boolean {
  if (name.startsWith(STEP_MARK,)) return false;
  /**
   The name's words.
   */
  const words = name.split('.',);
  return (!OTHER_FAMILIES.has(words[0] ?? '',)) && words.some(function saysSo(word: string,): boolean {
    return TEST_WORDS.has(word,);
  },);
}

/**
 Whether a target's name is a lint task or an inspection, rather than a fixer or a fixture.

 @param name - the target's name

 @returns whether it is a lint task or an inspection

 @example
 ```ts
 isLintOrInspectTaskName('lint.types'); // true
 isLintOrInspectTaskName('lint.oxlint.fix'); // false
 isLintOrInspectTaskName('lint-fixture'); // false
 ```
 */
export function isLintOrInspectTaskName(name: string,): boolean {
  if (name.startsWith(STEP_MARK,) || name.startsWith(LINT_FIXTURE_PREFIX,)) return false;
  /**
   The name's words.
   */
  const words = name.split('.',);
  return LINT_AND_INSPECT_FAMILIES.has(words[0] ?? '',)
    && (!words.includes(FIXER_WORD,));
}

/**
 Whether the package tests job runs a test task of this name, unless the task runs Cargo, another job runs it or the list
 of tasks no job runs names it.

 @param name - the target's name

 @returns whether it does

 @example
 ```ts
 isPackageJobTaskName('verify.extension'); // true
 isPackageJobTaskName('test.mutation'); // false
 ```
 */
export function isPackageJobTaskName(name: string,): boolean {
  /**
   The name's words.
   */
  const words = name.split('.',);
  return isTestTaskName(name,) && words.some(function isRunnable(word: string,): boolean {
    return PACKAGE_JOB_WORDS.has(word,);
  },)
    && (!words.some(function isBeyondAPush(word: string,): boolean {
      return NOT_A_PACKAGE_JOB_WORDS.has(word,);
    },));
}

/**
 Whether a target's own work is nothing: it runs Node on an empty script, only so that what it runs after runs.

 @param target - the target

 @returns whether its body is empty

 @example
 ```ts
 isEmptyBody(targetsIn(buildText).get('test'));
 ```
 */
export function isEmptyBody(target: BuildTarget,): boolean {
  /**
   The words the runnable is given.
   */
  const [flag, script, ...rest] = target.args;
  return (target.runnable === '//:node')
    && (flag === '-e')
    && (script === '')
    && (rest.length === 0);
}

/**
 The targets that do one task's own work: the task's target, and the steps of its own file it runs after, each only when
 its body is not empty. A task that has none is a wrapper.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns those targets, none for a wrapper or a name the file does not declare

 @example
 ```ts
 bodiesOf({ targets: targetsIn(buildText), name: 'test' });
 ```
 */
export function bodiesOf({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): readonly BuildTarget[] {
  /**
   The bodies found so far.
   */
  const bodies: BuildTarget[] = [];
  /**
   The names already followed.
   */
  const followed = new Set<string>();
  /**
   The names still to follow.
   */
  const pending = [name,];
  while (pending.length > 0) {
    /**
     The next name.
     */
    const next = pending.pop() ?? '';
    if (followed.has(next,)) continue;
    followed.add(next,);
    /**
     The target the name names.
     */
    const target = targets.get(next,);
    if ((target === undefined) || (!TASK_KINDS.has(target.kind,))) continue;
    if (!isEmptyBody(target,)) bodies.push(target,);
    for (const address of target.dependencies) {
      // A step of the task is named `:_…`, in the task's own file.
      if (address.startsWith(`:${STEP_MARK}`,)) pending.push(addressOf({
        from: '',
        address,
      },)
        .name,);
    }
  }
  return bodies;
}

/**
 The names of the test tasks one `BUILD` file declares, ordered.

 @param targets - the targets of the file

 @returns each name

 @example
 ```ts
 testTaskNamesOf({ targets: targetsIn(buildText) }); // ['test.unit', 'test.scripts']
 ```
 */
export function testTaskNamesOf({ targets, }: { readonly targets: ReadonlyMap<string, BuildTarget>; },): readonly string[] {
  return [...targets.keys(),]
    .filter(function isTestTask(name: string,): boolean {
      if (!isTestTaskName(name,)) return false;
      /**
       What does its own work.
       */
      const bodies = bodiesOf({
        targets,
        name,
      },);
      return bodies.length > 0;
    },)
    .toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 The names of the lint tasks and inspections one `BUILD` file declares, ordered. A composite `lint` whose own body is
 empty counts by its members, so it is none itself; a task with no body at all is none either.

 @param targets - the targets of the file

 @returns each name

 @example
 ```ts
 lintAndInspectTaskNamesOf({ targets: targetsIn(buildText) }); // ['lint.types', 'inspect.bundle']
 ```
 */
export function lintAndInspectTaskNamesOf({
  targets,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  return [...targets.keys(),]
    .filter(function isLintOrInspectTask(name: string,): boolean {
      if (!isLintOrInspectTaskName(name,)) return false;
      /**
       The target's own body.
       */
      const target = targets.get(name,);
      if ((target === undefined) || ((name === 'lint') && isEmptyBody(target,))) return false;
      /**
       What does its own work.
       */
      const bodies = bodiesOf({
        targets,
        name,
      },);
      return bodies.length > 0;
    },)
    .toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 Whether a task does any of its work with Cargo, which makes it Rust's.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether it does

 @example
 ```ts
 runsRust({ targets: targetsIn(buildText), name: 'test' });
 ```
 */
export function runsRust({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  return bodiesOf({
    targets,
    name,
  },)
    .some(function isRust(body: BuildTarget,): boolean {
      return RUST_RUNNABLES.has(body.runnable,);
    },);
}

/**
 The targets of its own file one task runs after, directly or through others, itself included.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns their names

 @example
 ```ts
 ownTargetsRunBy({ targets: targetsIn(buildText), name: 'test' });
 ```
 */
export function ownTargetsRunBy({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): ReadonlySet<string> {
  /**
   The names reached so far.
   */
  const reached = new Set<string>();
  /**
   The names still to follow.
   */
  const pending = [name,];
  while (pending.length > 0) {
    /**
     The next name.
     */
    const next = pending.pop() ?? '';
    if (reached.has(next,)) continue;
    reached.add(next,);
    for (const address of targets.get(next,)
      ?.dependencies
      ?? []) {
      // A target of the same folder is written `:name`.
      if (address.startsWith(':',)) pending.push(address.slice(1,),);
    }
  }
  return reached;
}

//endregion What a task is
