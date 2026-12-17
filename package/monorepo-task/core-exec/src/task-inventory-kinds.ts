/**
 Decides which Pants answer each task needs and groups package tasks with identical bodies.

 @module
 */

import { touchesOutsideRepository, } from './task-inventory-needs.ts';
import type {
  GraphEdges,
  TaskFacts,
} from './task-inventory-types.ts';

/**
 Examples shown for one shared text group.
 */
const EXAMPLE_LIMIT = 3;

/**
 Smallest shared text group kept.
 */
const SHARED_GROUP_MINIMUM = 2;

/**
 The Pants kinds in the order the page presents them, hard first.
 */
export const PANTS_KINDS: readonly string[] = [
  'stays-alive',
  'needs-outside-repository',
  'needs-machine-capability',
  'needs-own-workdir',
  'cross-package-or-root',
  'needs-arguments',
  'task-chain-or-fanout',
  'shell-text',
  'node-text',
  'no-body',
  'words',
];

/**
 One group of package tasks whose effective body text is identical.
 */
export type TaskTextGroup = {
  readonly signature: string;
  readonly localNames: readonly {
    readonly name: string;
    readonly count: number
  }[];
  readonly packageCount: number;
  readonly examples: readonly string[];
};

/**
 Whether a scope crosses out of the task's own package.

 @param scope - repository scope name

 @returns whether the scope is another package, root or outside the repository
 */
function isOutsideOwnScope(scope: string): boolean {
  return (scope === 'other-package') || (scope === 'root')
    || (scope === 'outside-repository');
}

/**
 Whether a task's capability map has any evidence.

 @param task - task facts

 @returns whether at least one capability matched
 */
function hasCapability({ task, }: { readonly task: TaskFacts; },): boolean {
  /**
   The lists value.
   */
  const lists = [
    task.capabilities
      .network,
    task.capabilities
      .podman,
    task.capabilities
      .display,
    task.capabilities
      .gpu,
    task.capabilities
      .password,
    task.capabilities
      .person,
    task.capabilities
      .userServices,
  ];
  return lists.some(function nonEmpty(list) {
    return list.length > 0;
  },);
}

/**
 Whether one waited task belongs to another package or to the root.

 @param task - referring task
 
 @param waited - waited task's full name

 @returns whether the edge crosses a package boundary
 */
function crossesPackage({
  task,
  waited,
}: {
  readonly task: TaskFacts;
  readonly waited: string
},): boolean {
  if (task.packagePath === undefined)
    return true;
  /**
   The separator value.
   */
  const separator = waited.indexOf(':',);
  return waited.slice(
    2,
    separator,
  ) !== task.packagePath;
}

/**
 Removes trailing slashes from one path.

 @param path - path text

 @returns path without trailing slashes

 @example
 ```ts
 withoutTrailingSlash({ path: '/repo/package/a/b/' }); // '/repo/package/a/b'
 ```
 */
function withoutTrailingSlash({ path, }: { readonly path: string; },): string {
  /**
   The state value.
   */
  const state = { end: path.length, };
  while ((state.end > 0) && (path.charAt(state.end - 1,) === '/'))
    state.end -= 1;
  return path.slice(
    0,
    state.end,
  );
}

/**
 Whether a task's declared directory differs from its package or root.

 @param task - task facts
 
 @param root - repository root

 @returns whether `dir` needs a custom workdir in Pants
 */
function hasCustomDir({
  task,
  root,
}: {
  readonly task: TaskFacts;
  readonly root: string
},): boolean {
  /**
   The expected value.
   */
  const expected = task.packagePath === undefined ? root : `${root}/${task.packagePath}`;
  /**
   The normalized value.
   */
  const normalized = withoutTrailingSlash({ path: task.dir
    .replaceAll(
    '\\',
    '/',
    ), },);
  /**
   The wanted value.
   */
  const wanted = withoutTrailingSlash({ path: expected.replaceAll(
    '\\',
    '/',
  ), },);
  return normalized !== wanted;
}

/**
 Decides which Pants answer one task needs, hard kinds first.

 @param task - task facts
 
 @param edges - resolved wait edges
 
 @param root - repository root

 @returns kind name

 @example
 ```ts
 pantsKindOf({ task, edges, root }); // 'stays-alive' for a watch task
 ```
 */
export function pantsKindOf({
  task,
  edges,
  root,
}: {
  readonly task: TaskFacts;
  readonly edges: GraphEdges;
  readonly root: string;
}): string {
  if (task.lifetime
    .value
    === 'stays')
    return 'stays-alive';
  if (touchesOutsideRepository({ io: task.io, },))
    return 'needs-outside-repository';
  if (hasCapability({ task, },))
    return 'needs-machine-capability';
  if (hasCustomDir({
    task,
    root,
  },))
    return 'needs-own-workdir';
  /**
   The cross scope value.
   */
  const crossScope = task.io
    .readScopes
    .some(function outsideScope(scope) { return isOutsideOwnScope(scope,); },)
    || task.io
      .writeScopes
      .some(function outsideScope(scope) { return isOutsideOwnScope(scope,); },)
    || edges.waitsFor
      .some(function crosses(waited) { return crossesPackage({
        task,
        waited,
      },); },)
    || (task.packagePath === undefined);
  if (crossScope)
    return 'cross-package-or-root';
  if (task.usage !== '')
    return 'needs-arguments';
  if ((task.start
    .kind
    === 'task-chain') || (task.start
      .kind
      === 'fanout'))
    return 'task-chain-or-fanout';
  if ((task.start
    .kind
    === 'shell-text') || (task.start
      .kind
      === 'mixed'))
    return 'shell-text';
  if (task.start
    .kind
    === 'node-text')
    return 'node-text';
  if (task.start
    .kind
    === 'no-body')
    return 'no-body';
  return 'words';
}

/**
 The identity key of one task's effective body text.

 @param task - task facts

 @returns shell and body joined by one newline

 @example
 ```ts
 sameTextSignatureOf({ task });
 ```
 */
export function sameTextSignatureOf({ task, }: { readonly task: TaskFacts; },): string {
  /**
   The body value.
   */
  const body = task.rawRun
    .map(function stepText(step) {
      return (typeof step) === 'string' ? step : JSON.stringify(step,);
    },)
    .join('\n',);
  return `${task.shell}\n${body}`;
}

/**
 Groups package tasks that share the same effective body text.

 @param tasks - all inventory facts

 @returns groups of at least two tasks with names and package counts

 @example
 ```ts
 sameTextGroupsOf({ tasks }).length;
 ```
 */
export function sameTextGroupsOf({
  tasks,
}: {
  readonly tasks: readonly TaskFacts[];
}): readonly TaskTextGroup[] {
  /**
   The groups value.
   */
  const groups = new Map<string, TaskFacts[]>();
  for (const task of tasks) {
    if (task.packagePath === undefined)
      continue;
    /**
     The signature value.
     */
    const signature = sameTextSignatureOf({ task, },);
    /**
     The list value.
     */
    const list = groups.get(signature,) ?? [];
    list.push(task,);
    groups.set(
      signature,
      list,
    );
  }
  /**
   The result value.
   */
  const result: TaskTextGroup[] = [];
  for (const [signature, list,] of groups) {
    if (list.length < SHARED_GROUP_MINIMUM)
      continue;
    /**
     The name counts value.
     */
    const nameCounts = new Map<string, number>();
    /**
     The packages value.
     */
    const packages = new Set<string>();
    for (const task of list) {
      nameCounts.set(
        task.localName,
        (nameCounts.get(task.localName,) ?? 0) + 1,
      );
      if (task.packagePath !== undefined)
        packages.add(task.packagePath,);
    }
    /**
     The local names value.
     */
    const localNames: {
      readonly name: string;
      readonly count: number
    }[] = [];
    for (const name of [...nameCounts.keys(),].toSorted()) {
      localNames.push({
        name,
        count: nameCounts.get(name,) ?? 0,
      },);
    }
    localNames.sort(function byCount(
      left,
      right
    ) {
      return (right.count - left.count)
        || left.name
          .localeCompare(right.name,);
    },);
    /**
     The examples value.
     */
    const examples = list.map(function nameOf(task) {
      return task.name;
    },)
      .toSorted()
      .slice(
      0,
      EXAMPLE_LIMIT,
      );
    result.push({
      signature,
      localNames,
      packageCount: packages.size,
      examples,
    },);
  }
  return result.toSorted(function bySize(
    left,
    right
  ) {
    /**
     The first value.
     */
    const first = left.examples[0] ?? '';
    /**
     The second value.
     */
    const second = right.examples[0] ?? '';
    return (right.packageCount - left.packageCount) || first.localeCompare(second,);
  },);
}
