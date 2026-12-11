/**
 The folders one sweep moves and the folders it never visits: every folder of the source root that holds Rust files,
 every folder the data's own table names, and every folder standing under the source root that this order leaves out.

 A folder the data names as a target is where a move puts files, so it is no source folder: a sweep that ran before
 would otherwise meet its own target folders and place each of their files at the name it already holds. A folder that
 stands and is named by nothing is a folder no move visits, and a sweep that ended "nothing left" while one stood would
 hide it, so the run lists each and ends with a status that is not 0.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 The folders of one sweep: every folder of the source root that holds Rust files, and every folder the data's own table
 names, each once, in code unit order.

 A folder the source root holds and the data's table does not is placed file by file by the data's rows, which is how
 the nested folders of `health/` and `invocation/` are placed.

 @param folders - the folders the data's own folder table names

 @param sourceFolders - the folders of the source root that hold a Rust file the data places

 @param targetFolders - the folders the data names as the targets its files move to

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 foldersPlaced({ folders: ['a'], sourceFolders: ['a', 'testing'], targetFolders: ['a_target'] });
 ```
 */
export function foldersPlaced({
  folders,
  sourceFolders,
  targetFolders = [],
}: {
  readonly folders: readonly string[];
  readonly sourceFolders: readonly string[];
  readonly targetFolders?: readonly string[];
},): readonly string[] {
  /**
   The folders the data names as targets, which no sweep moves as a source folder unless the data's own table names the
   folder itself as a source, which is the one row that places a folder's files at the names they already hold.
   */
  const targets: ReadonlySet<string> = new Set(targetFolders,);
  /**
   The folders the data's own table names as sources, which no target folder can take away.
   */
  const sources: ReadonlySet<string> = new Set(folders,);
  return [...new Set([
    ...folders,
    ...sourceFolders,
  ],),]
    .filter(function notOnlyATarget(folder): boolean {
      return sources.has(folder,) || (!targets.has(folder,));
    },)
    .toSorted();
}

/**
 Every folder a move may put a file in: the ones the order visits, the data's target folders and its rows' folders.

 @param queued - the folders the order visits

 @param targets - the folders the data's own folder targets name

 @param rows - the folders the data's rows name

 @returns each named folder once, in code unit order

 @example
 ```ts
 foldersNamed({ queued: ['a'], targets: [], rows: [] }); // ['a']
 ```
 */
export function foldersNamed({
  queued,
  targets,
  rows,
}: {
  readonly queued: readonly string[];
  readonly targets: readonly string[];
  readonly rows: readonly string[];
},): readonly string[] {
  return [...new Set([
    ...queued,
    ...targets,
    ...rows,
  ],),].toSorted();
}

/**
 Every folder standing under the source root that the order does not name.

 The order names the folders the placement data places. A folder that stands and is not named is a folder no move
 visits: the tests' own folders, a folder the rescan never listed, and a target folder another round has already made.

 @param standing - every folder standing under the source root

 @param named - every folder the order names

 @returns the standing folders the order does not name, in code unit order

 @example
 ```ts
 unnamedFolders({ standing: ['a', 'b'], named: ['a'] }); // ['b']
 ```
 */
export function unnamedFolders({
  standing,
  named,
}: {
  readonly standing: readonly string[];
  readonly named: readonly string[];
},): readonly string[] {
  /**
   The folders the order names, which the walk visits.
   */
  const visited: ReadonlySet<string> = new Set(named,);
  return standing.filter(function notNamed(folder): boolean {
    return !visited.has(folder,);
  },)
    .toSorted();
}
