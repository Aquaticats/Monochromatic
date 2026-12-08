/**
 The path of one file of the crate, as every reading of a placement names it: its path under the crate's `src` folder, the
 module it declares, the modules it stands inside, the folder it sits in, the crate it stands in, and whether a row of its own places it at all.

 Two file names no row places, and both are the plan's own decision rather than a gap a reading fills: an old folder
 `mod.rs`, which the plan replaces with a new index file rather than moving, and a sidecar, which follows its subject.
 */
import { PROGRAM_CRATE, } from './the-crate-split-rounds-left-reading.ts';

/**
 The file name an old folder index carries, which the plan replaces rather than moves.
 */
export const OLD_INDEX_FILE = 'mod.rs';

/**
 The ending a sidecar's name carries, which follows its subject rather than a row of its own.
 */
const SIDECAR_ENDING = '_tests.rs';

/**
 The module a file declares: its own name, and for an old index file the folder's name.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns the module name

 @example
 ```ts
 const module = moduleOf({ pathUnderSource: 'native/foundation/private_storage.rs' });
 ```
 */
export function moduleOf({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): string {
  /**
   The path's segments, of which the last is the file's own name.
   */
  const segments = pathUnderSource.split('/',);
  /**
   The file's own name.
   */
  const name = segments.at(-1,) ?? '';
  /**
   Its name without the Rust ending, which for an old index file is `mod`.
   */
  const stem = name.endsWith('.rs',) ? name.slice(
    0,
    -'.rs'.length,
  ) : name;
  if (stem !== 'mod')
    return stem;
  return segments.at(-2,) ?? '';
}

/**
 Whether a file is an old folder index file, which the plan replaces with a new index file rather than moving.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns true when the file is an old folder's `mod.rs`

 @example
 ```ts
 const old = isOldIndexFile({ pathUnderSource: 'native/lock/mod.rs' });
 ```
 */
export function isOldIndexFile({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): boolean {
  return (pathUnderSource.split('/',)
    .at(-1,)
    ?? '') === OLD_INDEX_FILE;
}

/**
 Whether a file is a sidecar, which follows its subject rather than taking a row of its own.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns true when the file's name ends in `_tests.rs`

 @example
 ```ts
 const follows = isSidecar({ pathUnderSource: 'native/lock/index_lock_evidence_tests.rs' });
 ```
 */
export function isSidecar({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): boolean {
  return pathUnderSource.endsWith(SIDECAR_ENDING,);
}

/**
 The modules a file stands inside, outermost first: the folders it sits in, and then the module it declares.

 A path that begins `super::` or `self::` is read from the module of the file that holds it, so a reading of it needs the
 whole chain rather than the file's own module name. A sidecar is a module inside the module its subject declares, which
 is what its `#[path]` line and the `mod` line beside it make it, so a sidecar's chain is its subject's chain and then the
 sidecar itself. An old folder index is the folder's own module, whose chain is the folders above it.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @param subjects - each sidecar's subject, by the sidecar's own path under `src`, which is the file its `#[path]` or
 `mod` line stands in rather than the file of the sidecar's own name

 @returns the module names the file stands inside, the file's own module last

 @example
 ```ts
 const chain = moduleChainOf({ pathUnderSource: 'native/foundation/private_storage_tests.rs', subjects: new Map() });
 ```
 */
export function moduleChainOf({
  pathUnderSource,
  subjects,
}: {
  readonly pathUnderSource: string;
  readonly subjects: ReadonlyMap<string, string>;
},): readonly string[] {
  /**
   The path's segments, of which the last is the file's own name.
   */
  const segments = pathUnderSource.split('/',);
  /**
   The folders the file sits in, which are the modules above it.
   */
  const folders = segments.slice(
    0,
    -1,
  );
  /**
   The file's own name.
   */
  const name = segments.at(-1,) ?? '';
  /**
   The file's own name without the Rust ending, which is the module a file that is no old index file declares.
   */
  const stem = name.endsWith('.rs',) ? name.slice(
    0,
    -'.rs'.length,
  ) : name;
  if (isOldIndexFile({ pathUnderSource, },))
    return folders;
  if (isSidecar({ pathUnderSource, },)) {
    /**
     The subject the tree says declares this sidecar, by its own path under `src`.
     */
    const subjectUnderSource = subjects.get(pathUnderSource,);
    /**
     The modules that subject stands inside, which the sidecar is declared in.
     */
    const subject = subjectUnderSource === undefined
      ? [
        ...folders,
        name.slice(
          0,
          -SIDECAR_ENDING.length,
        ),
      ]
      : moduleChainOf({
        pathUnderSource: subjectUnderSource,
        subjects,
      },);
    return [
      ...subject,
      stem,
    ];
  }
  return [
    ...folders,
    stem,
  ];
}

/**
 The crate a file stands in and its path inside that crate, read from its path under the crate's `src` folder.

 A library's files stand under a folder named for the library as the project's own file spells it, and that spelling is a
 module name where the library's crate name carries hyphens: `linux-file-and-disk-calls` is the folder
 `linux_file_and_disk_calls`, and a reading that looked for the crate name itself would take every file of that library
 for a file of the program. A library whose files fold into the program stands under no folder of its own, so its files
 are the program's.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @param crateOfSpelledFolder - the crate each library's spelled folder names, and no entry for a crate that folds into the
 program

 @returns the crate the path puts the file in, and the file's path inside that crate

 @example
 ```ts
 const placed = crateAndPathOf({ pathUnderSource: 'parallel_work_within_a_budget/running_jobs/shared.rs', crateOfSpelledFolder: new Map([['parallel_work_within_a_budget', 'parallel-work-within-a-budget']]) });
 ```
 */
export function crateAndPathOf({
  pathUnderSource,
  crateOfSpelledFolder,
}: {
  readonly pathUnderSource: string;
  readonly crateOfSpelledFolder: ReadonlyMap<string, string>;
},): {
  readonly crate: string;
  readonly path: string;
} {
  /**
   The first folder the file stands under, and everything after it.
   */
  const [first, ...rest] = pathUnderSource.split('/',);
  /**
   The crate that folder names, and nothing when no library the split lifts stands under it.
   */
  const crate = first === undefined ? undefined : crateOfSpelledFolder.get(first,);
  if (crate !== undefined)
    return {
      crate,
      path: rest.join('/',),
    };
  return {
    crate: PROGRAM_CRATE,
    path: pathUnderSource,
  };
}

/**
 The folder a file sits in, as the plan's folder map keys it: its path under the crate's `src` folder without its name.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns the folder, and an empty text for a file directly under `src`

 @example
 ```ts
 const folder = folderOf({ pathUnderSource: 'native/foundation/private_storage.rs' });
 ```
 */
export function folderOf({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): string {
  /**
   Where the file's own name begins.
   */
  const cut = pathUnderSource.lastIndexOf('/',);
  return cut === (-1) ? '' : pathUnderSource.slice(
    0,
    cut,
  );
}

/**
 Whether a file is one the plan places by a row of its own: not an old index file and not a sidecar.

 @param pathUnderSource - the file's path under the crate's `src` folder, with forward slashes

 @returns true when a reading of one file's placement applies to it

 @example
 ```ts
 const placed = isPlacedByItsOwnRow({ pathUnderSource: 'native/lock/index_lock_evidence.rs' });
 ```
 */
export function isPlacedByItsOwnRow({ pathUnderSource, }: {
  readonly pathUnderSource: string;
},): boolean {
  return (!isOldIndexFile({ pathUnderSource, },)) && (!isSidecar({ pathUnderSource, },));
}
