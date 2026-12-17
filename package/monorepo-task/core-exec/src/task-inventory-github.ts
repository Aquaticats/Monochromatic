/**
 Computes which tasks GitHub reaches directly or through another task it starts.

 @module
 */

import type { TaskReferences, } from './task-inventory-references-types.ts';

/**
 Which tasks GitHub starts or reaches.
 */
export type GithubReach = {
  readonly direct: ReadonlySet<string>;
  readonly reachable: ReadonlySet<string>;
};

/**
 Computes tasks GitHub reaches directly or through wait edges.

 @param references - reference sets by task name
 
 @param waits - waitsFor edges by task name

 @returns direct and reachable sets

 @example
 ```ts
 githubReach({ references, waits }).direct;
 ```
 */
export function githubReach({
  references,
  waits,
}: {
  readonly references: ReadonlyMap<string, TaskReferences>;
  readonly waits: ReadonlyMap<string, readonly string[]>;
}): GithubReach {
  /**
   The direct value.
   */
  const direct = new Set<string>();
  for (const [name, summary,] of references) {
    if (summary.workflow
      .length
      > 0)
      direct.add(name,);
  }
  /**
   The reachable value.
   */
  const reachable = new Set<string>();
  /**
   The queue value.
   */
  const queue = [...direct,];
  while (queue.length > 0) {
    /**
     The name value.
     */
    const name = queue.pop();
    if ((name === undefined) || reachable.has(name,))
      continue;
    reachable.add(name,);
    for (const waited of waits.get(name,) ?? []) {
      if (!reachable.has(waited,))
        queue.push(waited,);
    }
  }
  return {
    direct,
    reachable,
  };
}
