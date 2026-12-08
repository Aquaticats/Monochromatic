/**
 The fewest files whose move to the other folder of a pair ends that pair of folders that use each other.

 What "ends the pair" means here, in one sentence: after the named files have moved to the other folder of the pair, no
 use runs from one folder of the pair into the other in one of the two directions, so the two folders no longer use each
 other and can be ordered one after the other.

 A file that moves keeps its uses of the files it leaves behind, and those become uses of the direction it moved into, so
 the cut is given every use among the pair's files: the two directions between the folders, and the uses among the files
 of each folder's own. A use the cut may not keep costs more than every file of the pair together, and a file of either
 folder costs one when its label changes, so the cut that pays least is the smallest set of moves that ends the pair.

 A pair of folders that use each other is ended either by moving files or by changing code, and this reading answers the
 first; the reading that asks it reads a pair whose only ending move is a whole folder's as a change of code instead.

 @module
 */

import type { Edge, } from './the-crate-split-loops-graph-sets.ts';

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
 folder that stays costs nothing either, and a use that would still run from the second folder's side of the move into the
 first folder's side costs more than every file of the pair together. The cut that pays least is therefore the smallest
 set of moves after which no use runs from the second folder's side into the first's.

 The side a file stands on is its folder's, unless it moves: a file of the first folder that moves to the second stands on
 the second folder's side, and a file of the second that moves to the first stands on the first's. So the uses the cut
 weighs include a moved file's uses of the files it leaves behind, which is why the caller gives every use among the
 pair's files and not only the two directions between the folders.

 @param first - the files of the pair's first folder

 @param second - the files of the pair's second folder

 @param uses - every use whose two ends are files of the pair, the two directions and each folder's own files included

 @returns the files to move, each to the other folder of the pair, and whether a cut of that size was found

 @example
 ```ts
 const cut = fewestFilesToMove({
   first: ['a/one.rs'],
   second: ['b/two.rs'],
   uses: [{ from: 'a/one.rs', to: 'b/two.rs' }],
 });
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
},): {
  readonly moved: readonly string[];
  readonly found: boolean
} {
  /* The IIFE keeps the cut's own tables out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function cutThePair(): {
    readonly moved: readonly string[];
    readonly found: boolean
  } {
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
    const numberOf = new Map(files.map(function numbered(
      file,
      at
    ) {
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
    function addEdge({
      from,
      to,
      weight,
    }: {
      readonly from: number;
      readonly to: number;
      readonly weight: number;
    },): void {
      if (!capacity.has(from,))
        capacity.set(
          from,
          new Map<number, number>(),
        );
      if (!capacity.has(to,))
        capacity.set(
          to,
          new Map<number, number>(),
        );
      capacity.get(from,)
        ?.set(
        to,
        (capacity.get(from,)
          ?.get(to,)
          ?? 0) + weight,
        );
      if (!reached.has(from,))
        reached.set(
          from,
          new Set<number>(),
        );
      reached.get(from,)
        ?.add(to,);
      if (!reached.has(to,))
        reached.set(
          to,
          new Set<number>(),
        );
      reached.get(to,)
        ?.add(from,);
    }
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
        addEdge({
          from: source,
          to: number,
          weight: 1,
        });
    }
    for (const file of second) {
    /**
     This file's own number.
     */
      const number = numberOf.get(file,);
      if (number !== undefined)
        addEdge({
          from: number,
          to: sink,
          weight: 1,
        });
    }
    for (const use of uses) {
    /**
     The numbers of the use's two files.
     */
      const from = numberOf.get(use.from,);
      /**
       The number of the file the use names.
       */
      const to = numberOf.get(use.to,);
      if ((from === undefined) || (to === undefined)
        || (from === to))
        continue;
      addEdge({
        from: to,
        to: from,
        weight: unusable,
      });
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
          cameFrom.set(
            next,
            place,
          );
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
        /**
         The place this edge of the path ends at.
         */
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
    for (const place of walk) {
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
      /**
     The side the use's writing file stands on after the moves.
     */
      const fromSide = onFirstSide.get(use.from,);
      if ((toSide === true) && (fromSide === false))
        return {
          moved: [],
          found: false,
        };
    }
    return {
      moved,
      found: true,
    };
  })();
}
