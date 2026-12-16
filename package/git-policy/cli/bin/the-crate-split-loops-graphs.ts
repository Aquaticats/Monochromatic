/**
 The loops of one directed graph: the strongly connected sets of two or more nodes, in the order a reader takes them, and
 the pairs of nodes that reach each other.

 The sets themselves are the walk of `the-crate-split-loops-graph-sets.ts`; this reading only decides which of them are
 loops and gives each node the loop it stands in.

 @module
 */

import {
  type Graph,
  stronglyConnectedSetsOf,
} from './the-crate-split-loops-graph-sets.ts';

/**
 The loops of a graph: its strongly connected sets of two or more nodes, the largest first.

 @param graph - the nodes and their edges

 @returns one set per loop

 @example
 ```ts
 const loops = loopsOf({ graph });
 ```
 */
export function loopsOf({ graph, }: {
  readonly graph: Graph;
},): readonly (readonly string[])[] {
  return stronglyConnectedSetsOf({ graph, },)
    .filter(function moreThanOne(set) {
      return set.length > 1;
    },)
    .toSorted(function largestFirst(
      one,
      other
    ) {
      if (one.length !== other.length)
        return other.length - one.length;
      return one.join('\u0000',)
        .localeCompare(other.join('\u0000',),);
    },);
}

/**
 Where each node stands among the loops: the loop it is a member of, when it is in one.

 @param loops - the loops of the graph

 @returns each loop member's own loop, and every lone node left out

 @example
 ```ts
 const loopOf = loopMemberOf({ loops });
 ```
 */
export function loopMemberOf({ loops, }: {
  readonly loops: readonly (readonly string[])[];
},): ReadonlyMap<string, readonly string[]> {
  /**
   Each member's loop.
   */
  const member = new Map<string, readonly string[]>();
  for (const loop of loops)
    for (const node of loop) member.set(
      node,
      loop
    );
  return member;
}

/**
 Every pair of nodes that use each other, each pair once with its smaller node first.

 @param graph - the nodes and their edges

 @returns the pairs in code unit order

 @example
 ```ts
 const pairs = mutualPairsOf({ graph });
 ```
 */
export function mutualPairsOf({ graph, }: {
  readonly graph: Graph;
},): readonly (readonly [
  string,
  string
])[] {
  /**
   The pairs found so far.
   */
  const pairs: (readonly [
    string,
    string
  ])[] = [];
  for (const one of graph.nodes) {
    for (const other of graph.edges
      .get(one,)
      ?? new Set<string>()) {
      if (one >= other)
        continue;
      if (graph.edges
        .get(other,)
        ?.has(one,)
        === true)
        pairs.push([
          one,
          other,
        ],);
    }
  }
  return pairs;
}
