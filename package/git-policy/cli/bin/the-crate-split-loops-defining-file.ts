/**
 The file that defines one item a path reached, following the re-exports that carry the item.

 A file that only re-exports an item is no definition of it: the use goes on where the re-export leads, through as many
 re-exports as stand between, a glob included. The chain is walked with a work stack rather than by calling back into
 itself, and a name already asked about is asked once, so a re-export that leads back to itself ends the walk instead of
 running it twice (`AGENTS.md`, rule `RG2`).

 @module
 */

import {
  type Reached,
  type ResolutionContext,
  reachedByPath,
} from './the-crate-split-loops-path-resolution.ts';
import type { UnfollowedKind, } from './the-crate-split-loops-uses.ts';
import type { OneFileScan, } from './the-crate-split-loops-written-in-one-file.ts';

/**
 The files that define one item a path reached, following the re-exports that carry it.

 The re-export chain is walked with a work stack rather than by calling back into this function, and a name already asked
 about is asked once, so a re-export that leads back to itself ends the walk instead of running it twice.

 @param reached - the file and the item the path landed on

 @param context - the module tree and the crate's own names

 @returns the defining files, or the kind of stop that leaves the item defined in no file of the crate

 @example
 ```ts
 const defined = definingFilesOf({ reached: { kind: 'item', file: 'native/lock/mod.rs', item: 'Lock' }, context });
 ```
 */
export function definingFilesOf({
  reached,
  context,
}: {
  readonly reached: Reached;
  readonly context: ResolutionContext;
},): { readonly files: readonly string[] } | { readonly kind: UnfollowedKind } {
  if (reached.kind === 'module')
    return { files: [reached.file,], };
  if (reached.kind === 'no module')
    return { kind: 'no module of the crate holds the path', };
  if (reached.kind !== 'item')
    return { kind: 'the item is defined in no file the path reaches', };
  /**
   The files an item was found defined in.
   */
  const files = new Set<string>();
  /**
   The items still to ask about.
   */
  const pending: {
    readonly file: string;
    readonly item: string
  }[] = [{
    file: reached.file,
    item: reached.item,
  },];
  /**
   Every file and item already asked about.
   */
  const asked = new Set<string>();
  /**
   Whether a re-export of one of them named another crate.
   */
  const outside = { seen: false, };
  /**
   Whether a private `use` of one of the files asked about carries the name, which this reading follows no further.
   */
  const aliased = { seen: false, };
  while (pending.length > 0) {
    /**
     The item being asked about.
     */
    const one = pending.pop();
    if (one === undefined)
      break;
    /**
     This question, which is asked once.
     */
    const key = `${one.file}\u0000${one.item}`;
    if (asked.has(key,))
      continue;
    asked.add(key,);
    /**
     What the file declares and re-exports.
     */
    const scan = context.scans
      .get(one.file,);
    if (scan === undefined)
      continue;
    if (scan.definitions
      .has(one.item,)) {
      files.add(one.file,);
      continue;
    }
    for (const entry of scan.named) {
      if (!entry.exported) {
        if ((!entry.glob) && (entry.localName === one.item))
          aliased.seen = true;
        continue;
      }
      if ((!entry.glob) && (entry.localName !== one.item))
        continue;
      /**
       What this re-export names.
       */
      const reexported = reachedByPath({
        segments: entry.segments,
        here: one.file,
        context,
      },);
      if (reexported.kind === 'outside')
        outside.seen = true;
      else if (reexported.kind === 'module') {
        if (entry.glob) {
          pending.push({
            file: reexported.file,
            item: one.item,
          },);
          continue;
        }
        files.add(reexported.file,);
      }
      else if (reexported.kind === 'item') {
        if (entry.glob)
          continue;
        pending.push({
          file: reexported.file,
          item: reexported.item,
        },);
      }
    }
  }
  if (files.size > 0)
    return { files: [...files,], };
  /**
   Whether the crate root itself was one of the files asked about, which is where a `#[macro_export]` name stands.
   */
  const askedAtTheRoot = asked.has(`${context.tree
    .fileOfChain
    .get('',)
    ?? ''}\u0000${reached.item}`,);
  if (askedAtTheRoot && (!outside.seen)) {
    /**
     The files of the crate that export a macro of this name at the crate root, which a crate-root path names.
     */
    const exporters = [...context.scans
      .entries(),]
      .filter(function exports(entry: readonly [
        string,
        OneFileScan
      ],) {
        return entry[1]
          .rootMacros
          .has(reached.item,);
      },)
      .map(function fileOf(entry: readonly [
        string,
        OneFileScan
      ],) {
        return entry[0];
      },);
    if (exporters.length === 1)
      return { files: exporters, };
  }
  if (aliased.seen) {
    return { kind: 'a private `use` of the file carries the name' };
  }
  return {
    kind: outside.seen
      ? 'a re-export leads outside the crate'
      : 'the item is defined in no file the path reaches',
  };
}
