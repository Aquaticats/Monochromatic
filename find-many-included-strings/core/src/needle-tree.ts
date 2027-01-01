/**
 The strings looked for, kept as a tree of the characters they begin with.

 A node stands for one beginning of one or more needles, node zero for the empty
 one. Most nodes of ordinary text have one child, so that child sits in two flat
 arrays and only a node with more has a map: a tree built from megabytes of text
 takes some twenty bytes for each character rather than a map for each.

 @module
 */

//region Code units

/**
 First code point that takes two code units.
 */
const FIRST_POINT_OF_TWO_UNITS = 0x1_00_00;

/**
 Value of the first high surrogate, the first of the two units of such a point.
 */
const FIRST_HIGH_SURROGATE = 0xD8_00;

/**
 Code points that share one high surrogate.
 */
const POINTS_PER_HIGH_SURROGATE = 0x4_00;

/**
 Code unit of a text at a position, which is what `String.prototype.includes`
 compares: a character of two units is matched unit by unit, so a needle that
 is one half of it is found inside it.

 `codePointAt` answers the whole character at its first unit, so the unit
 there is worked back from it.

 @param text - Text read

 @param position - Position in it, below its length

 @returns The unit's value

 @example
 ```ts
 codeUnitAt({ text: 'ab', position: 1, },); // 98
 ```
 */
export function codeUnitAt({
  text,
  position,
}: {
  readonly text: string;
  readonly position: number;
},): number {
  /**
   Code point that starts here, or the unit itself inside a pair.
   */
  const point = text.codePointAt(position,) ?? 0;
  return (point < FIRST_POINT_OF_TWO_UNITS)
    ? point
    : (FIRST_HIGH_SURROGATE + Math.floor((point - FIRST_POINT_OF_TWO_UNITS) / POINTS_PER_HIGH_SURROGATE,));
}

//endregion Code units

//region Tree

/**
 Node of the empty beginning, which is also the answer for "no node": no child
 and no longer needle can be the empty one.
 */
export const ROOT = 0;

/**
 The tree of one set of needles, in flat arrays indexed by node.
 */
export type NeedleTree = {
  /**
   Code unit leading to a node's first child.
   */
  readonly firstUnit: Uint16Array;
  /**
   Node's first child, `ROOT` when it has none.
   */
  readonly firstChild: Int32Array;
  /**
   One for a node with more than one child, so that only those are looked up in
   `moreChildren`.
   */
  readonly branches: Uint8Array;
  /**
   Further children of the nodes that have more than one, by code unit.
   */
  readonly moreChildren: Map<number, Map<number, number>>;
  /**
   One more than the index of the needle ending at a node, zero when none does.
   */
  readonly ending: Int32Array;
};

/**
 Child of a node for one code unit.

 @param tree - Tree looked in

 @param node - Node the child hangs from

 @param unit - Code unit leading to the child

 @returns The child, or `ROOT` when the node has none for this unit

 @example
 ```ts
 childOf({ tree, node: ROOT, unit: 97, },); // the node of 'a', or ROOT
 ```
 */
export function childOf({
  tree,
  node,
  unit,
}: {
  readonly tree: NeedleTree;
  readonly node: number;
  readonly unit: number;
},): number {
  /**
   First child of the node.
   */
  const first = tree.firstChild[node] ?? ROOT;
  if (first === ROOT)
    return ROOT;
  if (tree.firstUnit[node] === unit)
    return first;
  if (tree.branches[node] === 0)
    return ROOT;
  return tree.moreChildren
    .get(node,)
    ?.get(unit,)
    ?? ROOT;
}

/**
 Builds the tree of a set of needles.

 @param needles - Strings looked for

 @returns Tree holding each, with the number of its nodes

 @example
 ```ts
 needleTreeOf(['he', 'she',],);
 ```
 */
export function needleTreeOf(needles: readonly string[],): {
  readonly tree: NeedleTree;
  readonly nodeCount: number;
} {
  /**
   Most nodes the needles can need: one for each code unit, and the root.
   */
  const capacity = needles.reduce(
    function addLength(
      total,
      needle,
    ): number {
      return total + needle.length;
    },
    1,
  );
  /**
   Tree filled here.
   */
  const tree: NeedleTree = {
    firstUnit: new Uint16Array(capacity,),
    firstChild: new Int32Array(capacity,),
    branches: new Uint8Array(capacity,),
    moreChildren: new Map(),
    ending: new Int32Array(capacity,),
  };
  /**
   Nodes made so far.
   */
  const made = { count: 1, };
  needles.forEach(function addNeedle(
    needle,
    index,
  ) {
    /**
     Node of the beginning read so far.
     */
    const at = { node: ROOT, };
    for (let position = 0; position < needle.length; position += 1) {
      /**
       Code unit read now.
       */
      const unit = codeUnitAt({
        text: needle,
        position,
      },);
      /**
       Child the tree already has for it.
       */
      const known = childOf({
        tree,
        node: at.node,
        unit,
      },);
      if (known !== ROOT) {
        at.node = known;
        continue;
      }
      /**
       Node made for the longer beginning.
       */
      const child = made.count;
      made.count += 1;
      if (tree.firstChild[at.node] === ROOT) {
        tree.firstChild[at.node] = child;
        tree.firstUnit[at.node] = unit;
      }
      else {
        /**
         Further children of this node, none before its second.
         */
        const more = tree.moreChildren
          .get(at.node,)
          ?? new Map<number, number>();
        more.set(
          unit,
          child,
        );
        tree.branches[at.node] = 1;
        tree.moreChildren
          .set(
          at.node,
          more,
          );
      }
      at.node = child;
    }
    tree.ending[at.node] = index + 1;
  },);
  return {
    tree,
    nodeCount: made.count,
  };
}

//endregion Tree
