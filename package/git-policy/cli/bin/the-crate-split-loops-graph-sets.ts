/**
 The nodes of one directed graph and the strongly connected sets among them.

 A strongly connected set of two or more nodes is a loop: every node of it reaches every other through the edges, so no
 order of the nodes puts the uses one way. The walk is Tarjan's, held on a work stack rather than called back into itself
 (`AGENTS.md`, rule `RG2`): the nodes of the crate's sources run to thousands, and a recursion over them would end the
 reading on a deep enough chain.

 @module
 */

/**
 One edge of a graph, from the node that writes the use to the node it names.
 */
export type Edge = {
  readonly from: string;
  readonly to: string;
};

/**
 The nodes one node's edges reach.
 */
export type Adjacency = ReadonlyMap<string, ReadonlySet<string>>;

/**
 The graph an adjacency map builds from a list of edges, each node that only appears as a target included.
 */
export type Graph = {
  readonly nodes: readonly string[];
  readonly edges: Adjacency;
};

/**
 The graph a list of edges makes, with every node named once.

 @param edges - each edge's two nodes

 @returns the nodes in code unit order and each node's own edges

 @example
 ```ts
 const graph = graphOf({ edges: [{ from: 'a', to: 'b' }, { from: 'b', to: 'a' }] });
 ```
 */
export function graphOf({ edges, }: {
  readonly edges: readonly Edge[];
},): Graph {
  /**
   Each node's edges, as they are collected.
   */
  const collected = new Map<string, Set<string>>();
  for (const edge of edges) {
    /**
     The edges written from this node so far.
     */
    const out = collected.get(edge.from,)
      ?? new Set<string>();
    out.add(edge.to,);
    collected.set(
      edge.from,
      out,
    );
    if (!collected.has(edge.to,))
      collected.set(
        edge.to,
        new Set<string>(),
      );
  }
  return {
    nodes: [...collected.keys(),].toSorted(),
    edges: collected,
  };
}

/**
 Every strongly connected set of a graph, each set in code unit order.

 @param graph - the nodes and their edges

 @returns one set per strongly connected component, the loop or the lone node

 @example
 ```ts
 const sets = stronglyConnectedSetsOf({ graph });
 ```
 */
export function stronglyConnectedSetsOf({ graph, }: {
  readonly graph: Graph;
},): readonly (readonly string[])[] {
  /* The IIFE keeps the walk's counters and stacks out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function walkAll(): readonly (readonly string[])[] {
  /**
   The order each node was first seen in.
   */
    const index = new Map<string, number>();
  /**
   The lowest order the node's own component may hold.
   */
    const low = new Map<string, number>();
  /**
   The nodes whose component is not closed yet.
   */
    const onStack = new Set<string>();
  /**
   The stack those nodes stand on.
   */
    const stack: string[] = [];
  /**
   The sets closed so far.
   */
    const sets: string[][] = [];
  /**
   How many nodes have been seen.
   */
    let seen = 0;
  /**
   One node's place in the walk: where the reader stands among its edges.
   */
    type Frame = {
      readonly node: string;
      readonly edges: readonly string[];
      at: number;
    };
  /**
   The walk's own stack, one frame per node whose edges are being read.
   */
    const frames: Frame[] = [];
  /**
   Begin one node's frame, which every root and every unseen neighbour of a root is begun by.

   @param node - the node whose edges the walk begins to read
   */
    function begin({ node, }: { readonly node: string },): void {
      index.set(
        node,
        seen,
      );
      low.set(
        node,
        seen,
      );
      seen += 1;
      stack.push(node,);
      onStack.add(node,);
      frames.push({
        node,
        edges: [...(graph.edges
          .get(node,)
          ?? new Set<string>()),].toSorted(),
        at: 0,
      },);
    }
    for (const root of graph.nodes) {
      if (index.has(root,))
        continue;
      frames.length = 0;
      begin({ node: root, },);
      while (frames.length > 0) {
      /**
       The frame being read.
       */
        const frame = frames.at(-1,);
        if (frame === undefined)
          break;
        if (frame.at
          < frame.edges
            .length) {
        /**
         The node this edge names.
         */
          const named = frame.edges[frame.at];
          frame.at += 1;
          if (named === undefined)
            continue;
          if (!index.has(named,))
            begin({ node: named, },);
          else if (onStack.has(named,)) {
            low.set(
              frame.node,
              Math.min(
                low.get(frame.node,)
                  ?? 0,
                index.get(named,)
                  ?? 0,
              ),
            );
          }
          continue;
        }
        frames.pop();
      /**
       The node whose edges are all read.
       */
        const done = frame.node;
        if (low.get(done,) === index.get(done,)) {
        /**
         The set this node closes.
         */
          const set: string[] = [];
          for (;;) {
          /**
           The node taken off the stack.
           */
            const member = stack.pop();
            if (member === undefined)
              break;
            onStack.delete(member,);
            set.push(member,);
            if (member === done)
              break;
          }
          sets.push(set.toSorted(),);
        }
      /**
       The frame that called the finished node in.
       */
        const caller = frames.at(-1,);
        if (caller !== undefined) {
          low.set(
            caller.node,
            Math.min(
              low.get(caller.node,)
                ?? 0,
              low.get(done,)
                ?? 0,
            ),
          );
        }
      }
    }
    return sets;
  })();
}
