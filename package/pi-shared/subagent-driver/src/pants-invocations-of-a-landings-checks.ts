/**
 Groups a landing's expanded checks into the Pants invocations that run them: independent checks that need the same goal and
 the same argument words go to one Pants call so Pants runs their targets beside each other, while a build or native target
 runs in an earlier wave before the checks that read what it builds.

 @module
 */

import {
  type PantsGoal,
  pantsGoalOfLandingCheck,
} from './the-pants-goal-of-a-landing-check.ts';

/**
 The character that separates a check's task from argument words passed after ` -- `.
 */
const ARGUMENT_SEPARATOR = ' -- ';

/**
 The prefix every full Pants target address starts with.
 */
const ROOT_ADDRESS_PREFIX = '//';

/**
 The marker that starts a package task's task name inside its text.
 */
const PACKAGE_TASK_SEPARATOR = ':';

/**
 The prefix of a task that builds what another check reads.
 */
const BUILD_TASK_PREFIX = 'build';

/**
 The prefix of a task that native-builds what another check reads.
 */
const NATIVE_TASK_PREFIX = 'native';

/**
 The separator between the goal and the pass-through words in an invocation's grouping key.
 */
const GROUP_KEY_SEPARATOR = '\u0000';

/**
 One check to run, with its task name and any argument words after ` -- `.
 */
export type CheckRequest = {
  /**
   The task as the settings wrote it, which names the check in its line.
   */
  readonly what: string;

  /**
   The task name, with `//package/` when it names a package task.
   */
  readonly task: string;

  /**
   The argument words after ` -- `, if any.
   */
  readonly words: readonly string[];
};

/**
 One check with the Pants target, goal and wave position the invocation planner gives it.
 */
export type PantsCheck = {
  /**
   The check's text as the settings wrote it.
   */
  readonly what: string;

  /**
   The check's parsed task and argument words.
   */
  readonly request: CheckRequest;

  /**
   The Pants target address the check runs.
   */
  readonly target: string;

  /**
   The Pants goal that runs the target's committed kind.
   */
  readonly goal: PantsGoal;

  /**
   The position of the check in the expanded check list, which orders its line.
   */
  readonly order: number;
};

/**
 One Pants call: one goal over one or more independent targets that share the same argument words.
 */
export type PantsInvocation = {
  /**
   The Pants goal this call runs.
   */
  readonly goal: PantsGoal;

  /**
   The complete argument words after `pants`, including `--no-pantsd` and any `--` words.
   */
  readonly words: readonly string[];

  /**
   The checks this call runs, in the order they were expanded.
   */
  readonly checks: readonly PantsCheck[];
};

/**
 Splits text at whitespace into argument words.

 @param text - the text to split

 @returns the nonempty words

 @example
 ```ts
 const words = wordsOfText('a  b\nc',);
 ```
 */
function wordsOfText(text: string,): readonly string[] {
  /**
   The text with every kind of space turned into a plain space.
   */
  const normalized = text.split('\t',)
    .join(' ',)
    .split('\n',)
    .join(' ',)
    .split('\r',)
    .join(' ',);
  return normalized.split(' ',)
    .filter(function nonempty(word,) {
      return word !== '';
    },);
}

/**
 Splits a check's text into its task and the argument words after ` -- `.

 @param what - the settings' check text

 @returns the task name as the command runs it, and its extra words

 @example
 ```ts
 const request = checkRequestOf('//:lint -- package/a/README.md',);
 ```
 */
export function checkRequestOf(what: string,): CheckRequest {
  /**
   Where the task ends and its argument words begin.
   */
  const separator = what.indexOf(ARGUMENT_SEPARATOR,);
  /**
   The task part, without trailing space.
   */
  const taskPart = ((separator === (-1)) ? what : what.slice(
    0,
    separator,
  )).trim();
  /**
   The argument words after the separator, if any.
   */
  const argumentText = (separator === (-1)) ? '' : what.slice(separator + ARGUMENT_SEPARATOR.length,)
    .trim();
  return {
    what,
    task: taskPart.startsWith(ROOT_ADDRESS_PREFIX,) ? taskPart : `//package/${taskPart}`,
    words: (argumentText === '') ? [] : wordsOfText(argumentText,),
  };
}

/**
 The Pants address of a check's package task, with each colon after the first written as a dot.

 @param task - the task name, such as `//package/monorepo-task/core-exec:test:unit`

 @returns the target address, such as `//package/monorepo-task/core-exec:test.unit`

 @example
 ```ts
 const address = pantsTargetAddressOf('//package/monorepo-task/core-exec:test:unit');
 ```
 */
export function pantsTargetAddressOf(task: string,): string {
  /**
   Where the package path ends and the target name begins.
   */
  const colonAt = task.indexOf(
    PACKAGE_TASK_SEPARATOR,
    ROOT_ADDRESS_PREFIX.length,
  );
  if (colonAt === (-1)) {
    return task;
  }
  /**
   The target name with every colon replaced by a dot.
   */
  const targetName = task.slice(colonAt + 1,)
    .split(PACKAGE_TASK_SEPARATOR,)
    .join('.',);
  return `${task.slice(
    0,
    colonAt,
  )}:${targetName}`;
}

/**
 Reads the task name of one check, without a package prefix or argument words.

 @param what - the check's text

 @returns its task name

 @example
 ```ts
 const task = taskNameOfCheck('package/a:build -- x',);
 ```
 */
function taskNameOfCheck(what: string,): string {
  /**
   The task part before any argument words.
   */
  const taskPart = (what.split(ARGUMENT_SEPARATOR,)[0] ?? what).trim();
  /**
   Where the task name starts after its package prefix.
   */
  const colonAt = taskPart.lastIndexOf(PACKAGE_TASK_SEPARATOR,);
  return (colonAt === (-1)) ? taskPart : taskPart.slice(colonAt + 1,);
}

/**
 Says whether a check builds what a later check reads, which must run before that later check.

 @param what - the check's text

 @returns whether its task name starts with `build` or `native`

 @example
 ```ts
 const builds = isBuildCheck('package/a:build');
 ```
 */
function isBuildCheck(what: string,): boolean {
  /**
   The task name without the package prefix.
   */
  const task = taskNameOfCheck(what,);
  return task.startsWith(BUILD_TASK_PREFIX,) || task.startsWith(NATIVE_TASK_PREFIX,);
}

/**
 Groups the checks of one wave into one Pants call per goal and argument-word set, in first-seen order.

 @param checks - the checks of this wave, in expanded order

 @returns one invocation per goal and argument words, each holding its targets

 @example
 ```ts
 const invocations = invocationsOfChecks([check]);
 ```
 */
function invocationsOfChecks(checks: readonly PantsCheck[],): readonly PantsInvocation[] {
  /**
   Invocations by goal and argument words, in first-seen order.
   */
  const byKey = new Map<string, {
    readonly goal: PantsGoal;
    readonly words: readonly string[];
    readonly checks: readonly PantsCheck[];
  }>();
  for (const check of checks) {
    /**
     The key naming this check's goal and argument words.
     */
    const key = `${check.goal}${GROUP_KEY_SEPARATOR}${check.request
      .words
      .join(GROUP_KEY_SEPARATOR,)}`;
    /**
     The invocation this check joins, when one exists already.
     */
    const existing = byKey.get(key,);
    if (existing === undefined) {
      byKey.set(
        key,
        {
          goal: check.goal,
          words: check.request
            .words,
          checks: [check,],
        },
      );
      continue;
    }
    byKey.set(
      key,
      {
        goal: existing.goal,
        words: existing.words,
        checks: [
          ...existing.checks,
          check,
        ],
      },
    );
  }
  return [...byKey.values()].map(function invocationOf(group,) {
    return {
      goal: group.goal,
      words: [
        '--no-pantsd',
        group.goal,
        ...group.checks
          .map(function targetOf(check,) {
            return check.target;
          },),
        ...((group.words
          .length
          === 0) ? [] : [
            '--',
            ...group.words,
          ]),
      ],
      checks: group.checks,
    };
  },);
}

/**
 Plans the Pants calls of one landing's expanded checks: a build wave first where a build or native target must precede checks,
 then one concurrent wave of independent checks grouped into one call per goal and argument words.

 @param checks - the expanded check texts, in order

 @param checkoutFolder - the checks worktree the targets' BUILD files are read from

 @returns the waves of invocations, each wave run beside the others and the waves in order

 @example
 ```ts
 const waves = await pantsInvocationWavesOf({ checks: ['pkg:test:unit', '//:check:files',], checkoutFolder: '/repo', });
 ```
 */
export async function pantsInvocationWavesOf({
  checks,
  checkoutFolder,
}: {
  readonly checks: readonly string[];
  readonly checkoutFolder: string;
},): Promise<readonly (readonly PantsInvocation[])[]> {
  /**
   Every check with its goal and target, in expanded order.
   */
  const planned: PantsCheck[] = await Promise.all(checks.map(async function plan(
    what,
    order,
  ) {
    /**
     The check's parsed task and argument words.
     */
    const request = checkRequestOf(what,);
    /**
     The Pants target address the check runs.
     */
    const target = pantsTargetAddressOf(request.task,);
    return {
      what,
      request,
      target,
      goal: await pantsGoalOfLandingCheck({
        checkoutFolder,
        address: target,
      },),
      order,
    };
  },),);
  /**
   The checks that build what a later check reads, which run before the rest.
   */
  const prerequisites = planned.filter(function builds(check,) {
    return isBuildCheck(check.what,);
  },);
  /**
   The independent checks that run after any build they read.
   */
  const independent = planned.filter(function doesNotBuild(check,) {
    return !isBuildCheck(check.what,);
  },);
  /**
   The waves to run, in order.
   */
  const waves: (readonly PantsInvocation[])[] = [];
  if (prerequisites.length > 0) {
    waves.push(invocationsOfChecks(prerequisites,),);
  }
  if (independent.length > 0) {
    waves.push(invocationsOfChecks(independent,),);
  }
  return waves;
}
