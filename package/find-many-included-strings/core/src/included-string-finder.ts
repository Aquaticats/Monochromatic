/**
 Which of many strings a text includes, found in one pass over the text.

 This reads the text once for all the needles, by the method of Aho and
 Corasick: the needles are kept as a tree of their beginnings, and each node
 knows the longest shorter beginning that also ends where it does, which is
 where the reading goes on when the next character fits no child.

 Strings are compared by UTF-16 code unit, as `String.prototype.includes`
 compares them.

 @module
 */

import {
  childOf,
  codeUnitAt,
  needleTreeOf,
  type NeedleTree,
  ROOT,
} from './needle-tree.ts';

//region Links

/**
 Where each node leads when the text stops fitting, and which needles end there
 besides the node's own.
 */
type Links = {
  /**
   Node of the longest shorter beginning that ends where this one does.
   */
  readonly shorter: Int32Array;
  /**
   Nearest node along `shorter` at which a needle ends, `ROOT` when none.
   */
  readonly nextEnding: Int32Array;
};

/**
 Links one node to the longest shorter beginning it ends with.

 @param tree - Tree of the needles

 @param links - Links made so far, which hold those of every shorter beginning

 @param node - Parent of the node linked

 @param unit - Code unit leading from the parent to the node

 @param child - Node linked

 @mutates links - Gains the two links of `child`.

 @example
 ```ts
 linkChild({ tree, links, node: ROOT, unit: 97, child: 1, },);
 ```
 */
function linkChild({
  tree,
  links,
  node,
  unit,
  child,
}: {
  readonly tree: NeedleTree;
  readonly links: Links;
  readonly node: number;
  readonly unit: number;
  readonly child: number;
},): void {
  // A child of the root ends with no shorter beginning than the empty one.
  if (node === ROOT)
    return;
  /**
   Shorter beginning that goes on with this unit, or the empty one.
   */
  const fall = { node: links.shorter[node] ?? ROOT, };
  while ((fall.node !== ROOT) && (childOf({
    tree,
    node: fall.node,
    unit,
  },) === ROOT))
    fall.node = links.shorter[fall.node] ?? ROOT;
  /**
   Node of the longest shorter beginning ending where the child does.
   */
  const suffix = childOf({
    tree,
    node: fall.node,
    unit,
  },);
  links.shorter[child] = suffix;
  links.nextEnding[child] = ((suffix !== ROOT) && (tree.ending[suffix] !== 0))
    ? suffix
    : (links.nextEnding[suffix] ?? ROOT);
}

/**
 Links every node to the shorter beginnings it ends with, nearest the root first
 so that each link is made from links already made.

 @param tree - Tree of the needles

 @param nodeCount - Nodes the tree holds

 @returns Links of every node

 @example
 ```ts
 linksOf({ tree, nodeCount, },);
 ```
 */
function linksOf({
  tree,
  nodeCount,
}: {
  readonly tree: NeedleTree;
  readonly nodeCount: number;
},): Links {
  /**
   Links filled here.
   */
  const links: Links = {
    shorter: new Int32Array(nodeCount,),
    nextEnding: new Int32Array(nodeCount,),
  };
  /**
   Nodes in the order their children are linked, the root first.
   */
  const queue = new Int32Array(nodeCount,);
  /**
   Nodes put on the queue so far; the root is there from the start.
   */
  const queued = { count: 1, };
  for (let head = 0; head < queued.count; head += 1) {
    /**
     Node whose children are linked now.
     */
    const node = queue[head] ?? ROOT;
    /**
     First child of the node.
     */
    const first = tree.firstChild[node] ?? ROOT;
    if (first === ROOT)
      continue;
    queue[queued.count] = first;
    queued.count += 1;
    linkChild({
      tree,
      links,
      node,
      unit: tree.firstUnit[node] ?? 0,
      child: first,
    },);
    if (tree.branches[node] === 0)
      continue;
    for (const [unit, child,] of tree.moreChildren
      .get(node,)
      ?? []) {
      queue[queued.count] = child;
      queued.count += 1;
      linkChild({
        tree,
        links,
        node,
        unit,
        child,
      },);
    }
  }
  return links;
}

//endregion Links

//region Finding

/**
 Prepares a search for many strings at once.

 Preparing takes time in proportion to the needles' total length, and each text
 then takes time in proportion to its own length and the number of needles found
 in it, whatever the number of needles.

 @param needles - Strings looked for; the empty string is in every text

 @returns Finder answering which needles a text includes, each once

 @example
 ```ts
 const includedIn = createTreeStringFinder(['he', 'she', 'hers',],);
 includedIn('ushers',); // 'she', 'he' and 'hers'
 ```
 */
export function createTreeStringFinder(
  needles: readonly string[],
): (text: string,) => ReadonlySet<string> {
  /**
   Tree of the needles.
   */
  const {
    tree,
    nodeCount,
  } = needleTreeOf(needles,);
  /**
   Links of the tree's nodes.
   */
  const {
    shorter,
    nextEnding,
  } = linksOf({
    tree,
    nodeCount,
  },);
  /**
   Number of the text each node's needle was last reported in, so one text
   reports it once however often it holds it.
   */
  const reportedIn = new Int32Array(nodeCount,);
  /**
   Texts read so far.
   */
  const texts = { count: 0, };
  return function includedIn(text: string,): ReadonlySet<string> {
    texts.count += 1;
    /**
     Needles found in this text; the empty needle ends at the root.
     */
    const found = new Set<string>((tree.ending[ROOT] === 0) ? [] : ['',],);
    /**
     Node of the longest beginning of a needle that ends at the unit read.
     */
    const at = { node: ROOT, };
    for (let position = 0; position < text.length; position += 1) {
      /**
       Code unit read now.
       */
      const unit = codeUnitAt({
        text,
        position,
      },);
      while ((at.node !== ROOT) && (childOf({
        tree,
        node: at.node,
        unit,
      },) === ROOT))
        at.node = shorter[at.node] ?? ROOT;
      at.node = childOf({
        tree,
        node: at.node,
        unit,
      },);
      /**
       Nodes ending a needle here, longest first, up to one already reported:
       what follows it was reported with it.
       */
      const hit = {
        node: (tree.ending[at.node] === 0) ? (nextEnding[at.node] ?? ROOT) : at.node,
      };
      while ((hit.node !== ROOT) && (reportedIn[hit.node] !== texts.count)) {
        reportedIn[hit.node] = texts.count;
        found.add(needles[(tree.ending[hit.node] ?? 0) - 1] ?? '',);
        hit.node = nextEnding[hit.node] ?? ROOT;
      }
    }
    return found;
  };
}

//endregion Finding
