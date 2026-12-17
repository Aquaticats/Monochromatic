/**
 Resolves task references into the wait graph: declared dependencies, body calls and fanout targets.

 @module
 */

import type {
  GraphEdges,
  GraphTask,
} from './task-inventory-types.ts';

/**
 Whether a task name matches a wildcard reference with one trailing star or none.

 @param name - full task name
 
 @param pattern - full pattern

 @returns whether the pattern matches
 */
function matchesWildcard({
  name,
  pattern,
}: {
  readonly name: string;
  readonly pattern: string
},): boolean {
  /**
   The star value.
   */
  const star = pattern.indexOf('*',);
  if (star === (-1))
    return name === pattern;
  /**
   The prefix value.
   */
  const prefix = pattern.slice(
    0,
    star,
  );
  /**
   The suffix value.
   */
  const suffix = pattern.slice(star + 1,);
  return name.startsWith(prefix,) && name.endsWith(suffix,);
}

/**
 Expands one reference from a task against every known task name.

 @param task - referring task and its package
 
 @param reference - raw reference word
 
 @param names - every full task name

 @returns matching full task names
 */
function resolveReference({
  task,
  reference,
  names,
}: {
  readonly task: GraphTask;
  readonly reference: string;
  readonly names: ReadonlySet<string>;
}): readonly string[] {
  /**
   The local prefix value.
   */
  const localPrefix = task.packagePath === undefined ? '//:' : `//${task.packagePath}:`;
  /**
   The pattern value.
   */
  const pattern = reference.startsWith('//',) ? reference : `${localPrefix}${reference}`;
  if (pattern.includes('*',)) {
    return [...names,]
      .filter(function matches(name) { return matchesWildcard({
        name,
        pattern,
      },); },)
      .toSorted();
  }
  if (names.has(pattern,))
    return [pattern,];
  if (!reference.startsWith('//',)) {
    /**
     The as root value.
     */
    const asRoot = `//:${reference}`;
    if (names.has(asRoot,))
      return [asRoot,];
  }
  return [];
}

/**
 Computes direct children of one task name among all task names.

 @param name - fanout task name
 
 @param names - every full task name

 @returns direct child names
 */
function directChildrenOf({
  name,
  names,
}: {
  readonly name: string;
  readonly names: ReadonlySet<string>;
}): readonly string[] {
  /**
   The prefix value.
   */
  const prefix = `${name}:`;
  return [...names,]
    .filter(function child(candidate) {
      if (!candidate.startsWith(prefix,))
        return false;
      return !candidate.slice(prefix.length,)
        .includes(':',);
    },)
    .toSorted();
}

/**
 Reads the `FANOUT_TASK` environment value of one task.

 @param env - mise's env entries
 
 @param localName - task name after the config root

 @returns suffix the package fanout runs
 */
function fanoutSuffix({
  env,
  localName,
}: {
  readonly env: readonly string[];
  readonly localName: string;
}): string {
  /**
   The entry value.
   */
  const entry = env.find(function taskSuffix(value) {
    return value.startsWith('FANOUT_TASK=',);
  },);
  return entry === undefined ? localName : entry.slice('FANOUT_TASK='.length,);
}

/**
 Adds each name to a set keyed by task name.

 @param map - map being filled
 
 @param name - task name key
 
 @param value - task name to add
 */
function addName({
  map,
  name,
  value,
}: {
  readonly map: Map<string, Set<string>>;
  readonly name: string;
  readonly value: string;
}): void {
  /**
   The set value.
   */
  const set = map.get(name,) ?? new Set<string>();
  set.add(value,);
  map.set(
    name,
    set,
  );
}

/**
 Resolves every task's references to full task names and builds reverse edges.

 @param tasks - graph task inputs
 
 @param names - every full task name

 @returns edges by full task name

 @example
 ```ts
 resolveGraphEdges({ tasks, names }).get('//:build')?.waitsFor;
 ```
 */
export function resolveGraphEdges({
  tasks,
  names,
}: {
  readonly tasks: readonly GraphTask[];
  readonly names: ReadonlySet<string>;
}): ReadonlyMap<string, GraphEdges> {
  /**
   The waits by task value.
   */
  const waitsByTask = new Map<string, Set<string>>();
  /**
   The declared by task value.
   */
  const declaredByTask = new Map<string, Set<string>>();
  /**
   The body by task value.
   */
  const bodyByTask = new Map<string, Set<string>>();
  /**
   The fanout by task value.
   */
  const fanoutByTask = new Map<string, Set<string>>();
  /**
   The unresolved by task value.
   */
  const unresolvedByTask = new Map<string, Set<string>>();
  for (const task of tasks) {
    /**
     The declared value.
     */
    const declared = new Set<string>();
    /**
     The body value.
     */
    const body = new Set<string>();
    /**
     The fanout value.
     */
    const fanout = new Set<string>();
    /**
     The unresolved value.
     */
    const unresolved = new Set<string>();
    for (const reference of [
      ...task.depends,
      ...task.dependsPost,
      ...task.waitFor,
    ]) {
      /**
       The resolved value.
       */
      const resolved = resolveReference({
        task,
        reference,
        names,
      },);
      if (resolved.length === 0)
        unresolved.add(reference,);
      for (const name of resolved)
        declared.add(name,);
    }
    for (const reference of task.references) {
      /**
       The resolved value.
       */
      const resolved = resolveReference({
        task,
        reference,
        names,
      },);
      if (resolved.length === 0)
        unresolved.add(reference,);
      for (const name of resolved)
        body.add(name,);
    }
    if (task.start
      .fanout
      === 'children') {
      for (const name of directChildrenOf({
        name: task.name,
        names,
      },))
        fanout.add(name,);
    }
    if (task.start
      .fanout
      === 'packages') {
      /**
       The suffix value.
       */
      const suffix = fanoutSuffix({
        env: task.env,
        localName: task.localName,
      },);
      for (const name of names) {
        /**
         The separator value.
         */
        const separator = name.indexOf(
          ':',
          2,
        );
        if (name.startsWith('//package/',) && (name.slice(separator + 1,) === suffix))
          fanout.add(name,);
      }
    }
    /**
     The waits value.
     */
    const waits = new Set([
      ...declared,
      ...body,
      ...fanout,
    ],);
    waits.delete(task.name,);
    waitsByTask.set(
      task.name,
      waits,
    );
    declaredByTask.set(
      task.name,
      declared,
    );
    bodyByTask.set(
      task.name,
      body,
    );
    fanoutByTask.set(
      task.name,
      fanout,
    );
    unresolvedByTask.set(
      task.name,
      unresolved,
    );
  }
  /**
   The waited for by value.
   */
  const waitedForBy = new Map<string, Set<string>>();
  for (const [name, waits,] of waitsByTask) {
    for (const waited of waits)
      addName({
        map: waitedForBy,
        name: waited,
        value: name,
      },);
  }
  /**
   The result value.
   */
  const result = new Map<string, GraphEdges>();
  for (const task of tasks) {
    /**
     The waits value.
     */
    const waits = [...waitsByTask.get(task.name,) ?? [],].toSorted();
    result.set(
      task.name,
      {
        declaredWaitsFor: [...declaredByTask.get(task.name,) ?? [],].toSorted(),
        bodyWaitsFor: [...bodyByTask.get(task.name,) ?? [],].toSorted(),
        fanoutTargets: [...fanoutByTask.get(task.name,) ?? [],].toSorted(),
        waitsFor: waits,
        waitedForBy: [...waitedForBy.get(task.name,) ?? [],].toSorted(),
        unresolvedReferences: [...unresolvedByTask.get(task.name,) ?? [],].toSorted(),
      },
    );
  }
  return result;
}
