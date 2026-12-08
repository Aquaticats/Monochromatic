/**
 The loops of one directed graph: its strongly connected sets, the pairs of nodes that reach each other, and the fewest
 files whose move ends a pair of folders that use each other.

 A strongly connected set of two or more nodes is a loop: every node of it reaches every other through the edges, so no
 order of the nodes puts the uses one way. The walk is Tarjan's, held on a work stack rather than called back into itself
 (`AGENTS.md`, rule `RG2`): the nodes of the crate's sources run to thousands, and a recursion over them would end the
 reading on a deep enough chain.

 A pair of folders that use each other is ended either by moving files or by changing code. Which files to move is the
 smallest set whose move leaves no use running both ways, which is a cut of the pair's own file graph: a file of one
 folder pays one when its folder label changes, and a use that would still run from the other folder's new side to this
 one's costs more than every file together, so the cut never keeps it.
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
  for (const root of graph.nodes) {
    if (index.has(root,))
      continue;
    /**
     The walk's own stack, one frame per node whose edges are being read.
     */
    const frames: Frame[] = [];
    /**
     Begin one node's frame.
     */
    const begin = (node: string,): void => {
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
        edges: [...(graph.edges.get(node,)
          ?? new Set<string>()),].toSorted(),
        at: 0,
      },);
    };
    begin(root,);
    while (frames.length > 0) {
      /**
       The frame being read.
       */
      const frame = frames.at(-1,);
      if (frame === undefined)
        break;
      if (frame.at < frame.edges.length) {
        /**
         The node this edge names.
         */
        const named = frame.edges[frame.at];
        frame.at += 1;
        if (named === undefined)
          continue;
        if (!index.has(named,))
          begin(named,);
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
}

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
    .toSorted(function largestFirst(one, other) {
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
    for (const node of loop) member.set(node, loop);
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
},): readonly (readonly [string, string])[] {
  /**
   The pairs found so far.
   */
  const pairs: (readonly [string, string])[] = [];
  for (const one of graph.nodes) {
    for (const other of graph.edges.get(one,)
      ?? new Set<string>()) {
      if (one >= other)
        continue;
      if (graph.edges.get(other,)
        ?.has(one,))
        pairs.push([one, other,],);
    }
  }
  return pairs;
}

/**
 The capacity a use carries in the cut, which is larger than every file of a pair together, so the cut never keeps one.

 @param files - how many files the pair holds

 @returns that count plus one

 @example
 ```ts
 const weight = unusableWeight({ files: 12 });
 ```
 */
function unusableWeight({ files, }: {
  readonly files: number;
},): number {
  return files + 1;
}

/**
 The fewest files whose move to the other folder of a pair ends that pair.

 The pair's own file graph decides it: a file of the first folder that stays costs nothing while a file of the second
 folder that stays costs nothing either, and a use that would run from the second folder's own side into the first
 folder's own side after the move costs more than every file of the pair together. The cut that pays least is therefore
 the smallest set of moves that leaves no use running both ways.

 @param first - the files of the pair's first folder

 @param second - the files of the pair's second folder

 @param uses - every use between two files of the pair, both folders and each folder's own files included

 @returns the files to move, one to the other folder of the pair, and whether a cut of that size was found

 @example
 ```ts
 const cut = fewestFilesToMove({ first: ['a/one.rs'], second: ['b/two.rs'], uses: [{ from: 'a/one.rs', to: 'b/two.rs' }] });
 ```
 */
export function fewestFilesToMove({
  first,
  second,
  uses,
}: {
  readonly first: readonly string[];
  readonly second: readonly string[];
  readonly uses: readonly Edge[];
},): { readonly moved: readonly string[] } | { readonly found: false } {
  /**
   Every file of the pair, in one order the cut is indexed by.
   */
  const files = [
    ...first,
    ...second,
  ].toSorted();
  /**
   Each file's own number.
   */
  const numberOf = new Map(files.map(function numbered(file, at) {
    return [
      file,
      at,
    ] as const;
  },),);
  /**
   The place the first folder's side of the cut stands for.
   */
  const source = files.length;
  /**
   The place the second folder's side stands for.
   */
  const sink = files.length + 1;
  /**
   The capacity left on each edge of the residual graph.
   */
  const capacity = new Map<number, Map<number, number>>();
  /**
   The nodes each place has an edge to, which every reverse edge makes two-way.
   */
  const reached = new Map<number, Set<number>>();
  /**
   Add one edge of the residual graph.
   */
  const addEdge = (from: number, to: number, weight: number,): void => {
    if (!capacity.has(from,))
      capacity.set(from, new Map<number, number>(),);
    if (!capacity.has(to,))
      capacity.set(to, new Map<number, number>(),);
    capacity.get(from,)
      ?.set(
        to,
        (capacity.get(from,)
          ?.get(to,)
          ?? 0) + weight,
      );
    if (!reached.has(from,))
      reached.set(from, new Set<number>(),);
    reached.get(from,)
      ?.add(to,);
    if (!reached.has(to,))
      reached.set(to, new Set<number>(),);
    reached.get(to,)
      ?.add(from,);
  };
  /**
   The weight a use carries, which no cut may pay.
   */
  const unusable = unusableWeight({ files: files.length, },);
  for (const file of first) {
    /**
     This file's own number.
     */
    const number = numberOf.get(file,);
    if (number !== undefined)
      addEdge(
        source,
        number,
        1,
      );
  }
  for (const file of second) {
    /**
     This file's own number.
     */
    const number = numberOf.get(file,);
    if (number !== undefined)
      addEdge(
        number,
        sink,
        1,
      );
  }
  for (const use of uses) {
    /**
     The numbers of the use's two files.
     */
    const from = numberOf.get(use.from,);
    const to = numberOf.get(use.to,);
    if ((from === undefined) || (to === undefined) || (from === to))
      continue;
    addEdge(
      to,
      from,
      unusable,
    );
  }
  /**
   What walks from the source to the sink, one path per turn.
   */
  let flow = 0;
  for (;;) {
    /**
     The node each place was reached from on this turn.
     */
    const cameFrom = new Map<number, number>();
    /**
     The places still to look at.
     */
    const queue: number[] = [source,];
    cameFrom.set(
      source,
      source,
    );
    for (let at = 0; (at < queue.length) && (!cameFrom.has(sink,)); at += 1) {
      /**
       The place being looked at.
       */
      const place = queue[at];
      if (place === undefined)
        break;
      for (const next of reached.get(place,)
        ?? new Set<number>()) {
        if (cameFrom.has(next,))
          continue;
        if ((capacity.get(place,)
          ?.get(next,)
          ?? 0) <= 0)
          continue;
        cameFrom.set(next, place,);
        queue.push(next,);
      }
    }
    if (!cameFrom.has(sink,))
      break;
    /**
     The path found, from the sink back to the source.
     */
    const path: number[] = [sink,];
    for (;;) {
      /**
       The place the path stands on.
       */
      const place = path.at(-1,);
      if ((place === undefined) || (place === source))
        break;
      /**
       Where it was reached from.
       */
      const previous = cameFrom.get(place,);
      if (previous === undefined)
        break;
      path.push(previous,);
    }
    for (let at = path.length - 1; at > 0; at -= 1) {
      /**
       One edge of the path, from where it starts to where it ends.
       */
      const from = path[at];
      const to = path[at - 1];
      if ((from === undefined) || (to === undefined))
        continue;
      capacity.get(from,)
        ?.set(
          to,
          (capacity.get(from,)
            ?.get(to,)
            ?? 0) - 1,
        );
      capacity.get(to,)
        ?.set(
          from,
          (capacity.get(to,)
            ?.get(from,)
            ?? 0) + 1,
        );
    }
    flow += 1;
    if (flow > files.length)
      break;
  }
  /**
   Every place the source still reaches, which is the first folder's side of the cut.
   */
  const reaches = new Set<number>([source,]);
  /**
   The places to walk on from.
   */
  const walk: number[] = [source,];
  for (let at = 0; at < walk.length; at += 1) {
    /**
     The place being walked on from.
     */
    const place = walk[at];
    if (place === undefined)
      break;
    for (const next of reached.get(place,)
      ?? new Set<number>()) {
      if (reaches.has(next,))
        continue;
      if ((capacity.get(place,)
        ?.get(next,)
        ?? 0) <= 0)
        continue;
      reaches.add(next,);
      walk.push(next,);
    }
  }
  /**
   The files whose label changes: a first-folder file the source no longer reaches, and a second-folder file it does.
   */
  const moved = files.filter(function changesSide(file) {
    /**
     This file's own number.
     */
    const number = numberOf.get(file,);
    if (number === undefined)
      return false;
    if (first.includes(file,))
      return !reaches.has(number,);
    return reaches.has(number,);
  },);
  /**
   The folder each file stands in once the moves are made, `true` for the first folder's.
   */
  const onFirstSide = new Map<string, boolean>();
  for (const file of first)
    onFirstSide.set(
      file,
      !moved.includes(file,),
    );
  for (const file of second)
    onFirstSide.set(
      file,
      moved.includes(file,),
    );
  for (const use of uses) {
    /**
     The side each end of the use stands on after the moves.
     */
    const toSide = onFirstSide.get(use.to,);
    const fromSide = onFirstSide.get(use.from,);
    if ((toSide === true) && (fromSide === false))
      return { found: false, };
  }
  return { moved, };
}
