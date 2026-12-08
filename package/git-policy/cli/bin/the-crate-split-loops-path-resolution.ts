/**
 What one written path reaches: the module a path's segments land in, the item it names, and whether the path names
 another crate at all.

 A `use` path is resolved against the module that writes it before it is resolved against another crate: `use super::sibling;`
 reaches the module above the writing file, `use a_name::item;` reaches a module of the same folder or a name the file
 declares, and `use crate::a::B;` starts at the crate's root. A path whose first segment names no module of this crate and
 no name the file declares belongs to another crate, and is no use of this one (`layout-placement` says nothing about it).

 @module
 */

import type { ModuleTree, } from './the-crate-split-loops-module-tree.ts';
import type { OneFileScan, } from './the-crate-split-loops-written-in-one-file.ts';

/**
 What a written path reaches, before an item is followed through the re-exports that carry it.
 */
export type Reached =
  | {
    readonly kind: 'module';
    readonly file: string;
    readonly item: string
  }
    | {
      readonly kind: 'item';
      readonly file: string;
      readonly item: string
    }
    | { readonly kind: 'outside' }
    | { readonly kind: 'no module' }
    | { readonly kind: 'nothing' };

/**
 Everything a use is resolved against: the module tree, what each file declares, and what each file re-exports.
 */
export type ResolutionContext = {
  /**
   The module tree of the crate, which says which module each chain names.
   */
  readonly tree: ModuleTree;
  /**
   What each file the tree reaches declares and writes.
   */
  readonly scans: ReadonlyMap<string, OneFileScan>;
  /**
   The names the crate's own root is written with, besides `crate`, `self` and `super`.
   */
  readonly crateNames: readonly string[];
};

/**
 The module segments a path starts from, when its first write is a keyword of the crate's own tree.

 @param segments - the path's segments as the file writes them

 @param here - the file that writes the path

 @param context - the module tree and the crate's own names

 @returns the chain the path starts from, the segments left, and whether the path names another crate

 @example
 ```ts
 const start = startOf({ segments: ['super', 'lock'], here: 'native/index/mod.rs', context });
 ```
 */
function startOf({
  segments,
  here,
  context,
}: {
  readonly segments: readonly string[];
  readonly here: string;
  readonly context: ResolutionContext;
},): {
  readonly chain: readonly string[];
  readonly rest: readonly string[];
  readonly outside: boolean
} {
  /**
   The first segment, which decides what the path is written against.
   */
  const [first,] = segments;
  if (first === undefined)
    return {
      chain: [],
      rest: [],
      outside: true,
    };
  if ((first === 'crate')
    || context.crateNames
      .includes(first,)) {
    return {
      chain: [],
      rest: segments.slice(1,),
      outside: false,
    };
  }
  /**
   The file's own module chain, which `self` names and a bare path is resolved against.
   */
  const own = context.tree
    .positionOfFile
    .get(here,)
    ?.chain
    ?? [];
  if (first === 'self') {
    return {
      chain: own,
      rest: segments.slice(1,),
      outside: false,
    };
  }
  if (first !== 'super') {
    /**
     The chain a submodule of this file would have, which a `use` path starting with a bare name reaches because a
     `use` path is resolved against the module that writes it before it is resolved against another crate.
     */
    const deeper = [
      ...own,
      first,
    ];
    if (context.tree
      .fileOfChain
      .has(deeper.join('::',),)) {
      return {
        chain: deeper,
        rest: segments.slice(1,),
        outside: false,
      };
    }
    /**
     Whether this file declares the name itself, which its own module holds as an item.
     */
    const declared = context.scans
      .get(here,)
      ?.definitions
      .has(first,)
      ?? false;
    if (declared) {
      return {
        chain: own,
        rest: segments,
        outside: false,
      };
    }
    return {
      chain: [],
      rest: [],
      outside: true,
    };
  }
  /**
   How many modules above the writing file the path climbs, one per leading `super`.
   */
  const climbs = segments.findIndex(function notSuper(segment) {
    return segment !== 'super';
  },);
  /**
   That count, and every segment for a path made of `super` alone.
   */
  const climbed = climbs === (-1) ? segments.length : climbs;
  return {
    chain: own.slice(
      0,
      Math.max(
        0,
        own.length - climbed,
      ),
    ),
    rest: segments.slice(climbed,),
    outside: false,
  };
}

/**
 What one written path reaches, without following the item through a re-export.

 @param segments - the path's segments as the file writes them

 @param here - the file that writes the path

 @param context - the module tree and the crate's own names

 @returns the module the path lands in and the item it names, or the reason no file of the crate is reached

 @example
 ```ts
 const reached = reachedByPath({ segments: ['crate', 'lock', 'Lock'], here: 'native/lib.rs', context });
 ```
 */
export function reachedByPath({
  segments,
  here,
  context,
}: {
  readonly segments: readonly string[];
  readonly here: string;
  readonly context: ResolutionContext;
},): Reached {
  /**
   The chain the path starts from and the segments left after it.
   */
  const start = startOf({
    segments,
    here,
    context,
  },);
  if (start.outside)
    return { kind: 'outside', };
  return walkTheChain({
    chain: start.chain,
    rest: start.rest,
    context,
  },);
}

/**
 Walk a path's remaining segments down the module tree, and say what the path landed on.

 @param chain - the module chain the path starts from

 @param rest - the segments left after that chain

 @param context - the module tree and the crate's own names

 @returns the module the path lands in and the item it names, or the reason no file of the crate is reached

 @example
 ```ts
 const reached = walkTheChain({ chain: [], rest: ['lock', 'Lock'], context });
 ```
 */
function walkTheChain({
  chain,
  rest,
  context,
}: {
  readonly chain: readonly string[];
  readonly rest: readonly string[];
  readonly context: ResolutionContext;
},): Reached {
  /**
   The module chain the path has reached so far.
   */
  const reached = { chain, };
  /**
   The item the path names, once a segment is no module.
   */
  const named = { item: '', };
  /**
   Whether the path ended on a module's own file rather than on an item inside one.
   */
  const endsOnAModule = { yes: false, };
  for (const segment of rest) {
    /**
     The chain this segment names, when it names a module.
     */
    const deeper = [
      ...reached.chain,
      segment,
    ];
    if (context.tree
      .fileOfChain
      .has(deeper.join('::',),)) {
      reached.chain = deeper;
      named.item = segment;
      endsOnAModule.yes = true;
      continue;
    }
    if (segment === 'self') {
      named.item = reached.chain
        .at(-1,)
        ?? '';
      endsOnAModule.yes = true;
      break;
    }
    named.item = segment;
    endsOnAModule.yes = false;
    break;
  }
  if (named.item === '')
    return { kind: 'nothing', };
  /**
   The file the chain names, which holds the item or the module.
   */
  const file = context.tree
    .fileOfChain
    .get(reached.chain
      .join('::',),);
  if (file === undefined)
    return { kind: 'no module', };
  return endsOnAModule.yes ? {
    kind: 'module',
    file,
    item: named.item,
  } : {
    kind: 'item',
    file,
    item: named.item,
  };
}
