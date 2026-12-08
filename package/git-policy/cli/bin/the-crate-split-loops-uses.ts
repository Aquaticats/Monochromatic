/**
 Every use one release file of the wrapper's crate writes, followed to the file that defines the item it names.

 A written path is resolved in two steps. The path's module segments name a module the module tree holds, and the first
 segment that is no module names an item of that module's file. When that file only re-exports the item, the use goes on
 where the re-export leads, through as many re-exports as stand between, a glob included. A use the reading cannot follow
 is kept with the kind of path that stopped it, so nothing is dropped and a count of what was read is a count of what the
 tree wrote.
 */
import { definingFilesOf, } from './the-crate-split-loops-defining-file.ts';
import {
  type ResolutionContext,
  reachedByPath,
} from './the-crate-split-loops-path-resolution.ts';
import type { OneFileScan, } from './the-crate-split-loops-written-in-one-file.ts';

/**
 One use, at the file that defines the item it names.
 */
export type Use = {
  /**
   The file that writes the path.
   */
  readonly from: string;
  /**
   The path as that file writes it.
   */
  readonly written: string;
  /**
   The item the path names, or `*` for a glob of a module's names.
   */
  readonly item: string;
  /**
   The file that defines the item.
   */
  readonly to: string;
};

/**
 The kinds of use this reading cannot follow, which every one of them is counted and printed under.
 */
export type UnfollowedKind =
  | 'no module of the crate holds the path'
    | 'the item is defined in no file the path reaches'
    | 'a re-export leads outside the crate'
    | 'a private `use` of the file carries the name';

/**
 One use the reading could not follow, with the path that stopped it and the kind of stop.
 */
export type Unfollowed = {
  readonly from: string;
  readonly written: string;
  readonly kind: UnfollowedKind;
};

/**
 The uses one written path makes, at the files that define what it names.

 @param path - the path as its file writes it, with its segments

 @param here - the file that writes the path

 @param context - the module tree and the crate's own names

 @returns one use per defining file, or one unfollowed use naming the stop

 @example
 ```ts
 const uses = usesOfPath({ path: { written: 'crate::lock', segments: ['crate', 'lock'], glob: false }, here: 'native/lib.rs', context });
 ```
 */
export function usesOfPath({
  path,
  here,
  context,
}: {
  readonly path: {
    readonly written: string;
    readonly segments: readonly string[];
    readonly glob: boolean
  };
  readonly here: string;
  readonly context: ResolutionContext;
},): {
  readonly uses: readonly Use[];
  readonly own: number;
  readonly outside?: boolean;
  readonly unfollowed?: Unfollowed;
} {
  /**
   The module and item the path reaches.
   */
  const reached = reachedByPath({
    segments: path.segments,
    here,
    context,
  },);
  if (reached.kind === 'nothing') {
    return {
      uses: [],
      own: 0,
    };
  }
  if (reached.kind === 'outside') {
    return {
      uses: [],
      own: 0,
      outside: true,
    };
  }
  if (reached.kind === 'no module') {
    return {
      uses: [],
      own: 0,
      unfollowed: {
        from: here,
        written: path.written,
        kind: 'no module of the crate holds the path',
      },
    };
  }
  /**
   The files that define what it names.
   */
  const defined = definingFilesOf({
    reached,
    context,
  },);
  if ('kind' in defined) {
    /**
     Whether the file that writes the path declares the name itself, which a path written inside an inline module of
     that file names: an inline module has no file of its own, so its `self` and `super` climb inside the file.
     */
    const own = context.scans
      .get(here,)
      ?.definitions
      .has(reached.item,)
      ?? false;
    if (own) {
      return {
        uses: [],
        own: 1,
      };
    }
    return {
      uses: [],
      own: 0,
      unfollowed: {
        from: here,
        written: path.written,
        kind: defined.kind,
      },
    };
  }
  /**
   The defining files that are another file than the one that writes the path.
   */
  const others = defined.files
    .filter(function another(file) {
      return file !== here;
    },);
  return {
    uses: others.map(function use(file) {
      return {
        from: here,
        written: path.written,
        item: reached.item,
        to: file,
      };
    },),
    own: defined.files
      .length
      - others.length,
  };
}

/**
 What one tree's sources use, and which of their uses the reading could not follow.

 A path that names another crate is no use of this one and is not counted, because the command reads the crate's own
 files and nothing else.
 */
export type UsesReading = {
  readonly uses: readonly Use[];
  readonly unfollowed: readonly Unfollowed[];
  /**
   How many paths the release files wrote, the ones naming another crate included.
   */
  readonly pathsWritten: number;
  /**
   How many paths named a name that stands only in the file that writes them.
   */
  readonly usesInsideOneFile: number;
  /**
   How many paths named another crate, which is no use of this one.
   */
  readonly pathsOfAnotherCrate: number;
};

/**
 Follow every use of every release file of the crate.

 @param files - the release files, by their paths under the crate's source folder

 @param scans - what each release file declares and writes

 @param context - the module tree and the crate's own names

 @returns every use at its defining file and every use that could not be followed

 @example
 ```ts
 const reading = usesOf({ files, scans, context });
 ```
 */
export function usesOf({
  files,
  scans,
  context,
}: {
  readonly files: readonly string[];
  readonly scans: ReadonlyMap<string, OneFileScan>;
  readonly context: ResolutionContext;
},): UsesReading {
  /* The IIFE keeps the four counts out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function followAll(): UsesReading {
    /**
     Every use followed so far, and every path that stopped the reading.
     */
    const uses: Use[] = [];
    /**
     Every path the reading could not follow, in source order.
     */
    const unfollowed: Unfollowed[] = [];
    /**
     The counts the reading answers with.
     */
    const counted = {
      pathsWritten: 0,
      usesInsideOneFile: 0,
      pathsOfAnotherCrate: 0,
    };
    for (const file of files) {
      /**
       What this file declares and writes.
       */
      const scan = scans.get(file,);
      if (scan === undefined)
        continue;
      for (const path of [
        ...scan.named,
        ...scan.paths,
      ]) {
        counted.pathsWritten += 1;
        /**
         The uses and the stop this path makes.
         */
        const one = usesOfPath({
          path,
          here: file,
          context,
        },);
        uses.push(...one.uses,);
        counted.usesInsideOneFile += one.own;
        if (one.outside === true)
          counted.pathsOfAnotherCrate += 1;
        if (one.unfollowed !== undefined)
          unfollowed.push(one.unfollowed,);
      }
    }
    return {
      uses,
      unfollowed,
      ...counted,
    };
  })();
}
