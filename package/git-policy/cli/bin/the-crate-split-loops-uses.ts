/**
 Every use one release file of the wrapper's crate writes, followed to the file that defines the item it names.

 A written path is resolved in two steps. The path's module segments name a module the module tree holds, and the first
 segment that is no module names an item of that module's file. When that file only re-exports the item, the use goes on
 where the re-export leads, through as many re-exports as stand between, a glob included. A use the reading cannot follow
 is kept with the kind of path that stopped it, so nothing is dropped and a count of what was read is a count of what the
 tree wrote.
 */
import type { OneFileScan, } from './the-crate-split-loops-written-in-one-file.ts';
import type { ModuleTree, } from './the-crate-split-loops-module-tree.ts';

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
 What a written path reaches, before an item is followed through the re-exports that carry it.
 */
type Reached =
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
  readonly tree: ModuleTree;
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
function reachedByPath({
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
      named.item = reached.chain.at(-1,)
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
    .get(reached.chain.join('::',),);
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
function definingFilesOf({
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
      .filter(function exports(entry) {
        return entry[1]
          .rootMacros
          .has(reached.item,);
      },)
      .map(function fileOf(entry) {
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
