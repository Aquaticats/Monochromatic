/**
 How a range selects packages from the file import graph, keeping the edges the graph cannot see: task and tsconfig
 edges, declared file reads, built paths named by literal paths, and the present rule for a package whose imports or
 manifest the graph cannot trust.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import type { DependencyGraph, } from './ci-push-checks-manifests.ts';
import {
  importersClosureOf,
  type ImportGraph,
} from './ci-push-checks-package-tests-import-graph.ts';
import {
  isDocumentationPagePath,
  workspaceFolderOf,
} from './ci-push-checks-package-tests-import-paths.ts';
import { testFileReachOf, } from './ci-push-checks-package-tests-file-selection.ts';
import { parsedJsonOf, } from './ci-push-checks-parsed-json.ts';
import { programsStartedBy, } from './ci-push-checks-package-tests-job-files.ts';
import type { PackageTestTarget, } from './ci-push-checks-package-tests-targets.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import {
  orderedFoldersOf,
  withDependentsOf,
} from './ci-push-checks-per-package-selection.ts';

//region Constants

/**
 The manifest sections whose change makes the present rule choose a package's users.
 */
const WATCHED_MANIFEST_FIELDS: readonly string[] = [
  'exports',
  'dependencies',
  'devDependencies',
  'optionalDependencies',
  'peerDependencies',
  'scripts',
];

/**
 The manifest file name whose change the selection reads by its sections.
 */
const PACKAGE_MANIFEST_NAME = 'package.json';

//endregion Constants

//region Reading a changed manifest

/**
 Whether a parsed JSON value is an object with named fields.

 @param value - the parsed value

 @returns whether fields can be read from it by name

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 One value as canonical JSON text, with object keys sorted so a reordered key is no change.

 @param value - the value to serialize

 @returns canonical JSON text

 @example
 ```ts
 canonicalJsonOf({ b: 1, a: 2 }); // '{"a":2,"b":1}'
 ```
 */
function canonicalJsonOf(value: unknown,): string {
  if (Array.isArray(value,)) {
    return `[${value.map(function itemOf(item: unknown,): string {
      return canonicalJsonOf(item,);
    },)
      .join(',',)}]`;
  }
  if (isRecord(value,)) {
    return `{${Object.keys(value,)
      .toSorted()
      .map(function entryOf(key: string,): string {
        return `${JSON.stringify(key,)}:${canonicalJsonOf(value[key],)}`;
      },)
      .join(',',)}}`;
  }
  return JSON.stringify(value,);
}

/**
 Whether a changed manifest's watched sections differ between two commits.

 @param before - the manifest at the start of the range

 @param after - the manifest at the commit under test

 @returns whether the present rule decides for this package

 @example
 ```ts
 manifestFallbackOf({ before: '{"version":"1.0.0"}', after: '{"version":"1.0.1"}' }); // false
 ```
 */
export function manifestFallbackOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): boolean {
  if (before === after) return false;
  if ((before === '') || (after === '')) return true;
  /**
   The manifest at each end as a parsed value.
   */
  const parsedBefore = parsedJsonOf(before,);
  /**
   The manifest at the commit under test as a parsed value.
   */
  const parsedAfter = parsedJsonOf(after,);
  if ((parsedBefore === undefined) || (parsedAfter === undefined)) return true;
  if ((!isRecord(parsedBefore,)) || (!isRecord(parsedAfter,))) return true;
  return WATCHED_MANIFEST_FIELDS.some(function differs(field: string,): boolean {
    return canonicalJsonOf(parsedBefore[field],) !== canonicalJsonOf(parsedAfter[field],);
  },);
}

/**
 The changed package folders whose manifest change falls back to the present rule.

 @param paths - the changed paths

 @param textAt - reads one file at one commit

 @param startCommit - the commit the range starts at

 @param headCommit - the commit under test

 @returns each package folder whose changed manifest fell back

 @example
 ```ts
 await manifestFallbackFoldersOf({ paths: ['package/a/core/package.json'], textAt, startCommit, headCommit });
 ```
 */
export async function manifestFallbackFoldersOf({
  paths,
  textAt,
  startCommit,
  headCommit,
}: {
  readonly paths: readonly string[];
  readonly textAt: (request: {
    readonly commit: string;
    readonly path: string
  },) => Promise<string>;
  readonly startCommit: string;
  readonly headCommit: string;
},): Promise<readonly string[]> {
  /**
   The package folders whose changed manifest falls back.
   */
  const folders = await Promise.all(paths.map(async function folderOfPath(path: string,) {
    if (!path.endsWith(`/${PACKAGE_MANIFEST_NAME}`,)) return undefined;
    /**
     The folder the manifest sits in.
     */
    const folder = path.slice(
      0,
      -(PACKAGE_MANIFEST_NAME.length + 1),
    );
    if (!isPackageFolder(folder,)) return undefined;
    /**
     The manifest at each end of the range.
     */
    const [before, after,] = await Promise.all([
      textAt({
        commit: startCommit,
        path,
      },),
      textAt({
        commit: headCommit,
        path,
      },),
    ],);
    return manifestFallbackOf({
      before: before ?? '',
      after: after ?? '',
    },)
      ? folder
      : undefined;
  },),);
  /**
   The folders that fell back, without the paths that stayed apart.
   */
  const kept: string[] = [];
  for (const folder of folders) {
    if (folder !== undefined) kept.push(folder,);
  }
  return orderedFoldersOf(kept,);
}

//endregion Reading a changed manifest

//region Following package edges the import graph cannot see

/**
 The programs one package's `BUILD` file starts by path in another package, as program file and starter package
 pairs.

 @param buildFiles - each package folder's `BUILD` text

 @returns each program path with the package whose tasks start it

 @example
 ```ts
 programStartsOf(new Map([['package/b/core', 'runWorkspaceNode('package/a/core', 'prog', [])']]));
 ```
 */
export function programStartsOf(
  buildFiles: ReadonlyMap<string, string>,
): readonly {
  readonly program: string;
  readonly package: string
}[] {
  /**
   The pairs found so far.
   */
  const starts: {
    readonly program: string;
    readonly package: string
  }[] = [];
  for (const [folder, text,] of buildFiles) {
    for (const program of programsStartedBy(text,)) {
      /**
       The package folder the program file sits in.
       */
      const programFolder = workspaceFolderOf(program,);
      if ((!programFolder.present) || (programFolder.value === folder)) continue;
      starts.push({
        program,
        package: folder,
      },);
    }
  }
  return starts;
}


/**
 The readers each package folder has through declared task and tsconfig edges, by the folder read.

 @param tested - the test targets of the packages the check runs

 @returns each folder's readers, once each

 @example
 ```ts
 declaredReadersOf(tested);
 ```
 */
export function declaredReadersOf(
  tested: ReadonlyMap<string, PackageTestTarget>,
): ReadonlyMap<string, readonly string[]> {
  /**
   The readers found so far, by the folder read.
   */
  const readers = new Map<string, Set<string>>();
  for (const target of tested.values()) {
    for (const dependency of [
      ...target.taskDependencyFolders,
      ...target.tsconfigFolders,
    ]) {
      /**
       The readers already recorded for the dependency.
       */
      const held = readers.get(dependency,);
      if (held === undefined) {
        readers.set(
          dependency,
          new Set([target.folder,],),
        );
      }
      else held.add(target.folder,);
    }
  }
  /**
   Each reader set as a readonly array.
   */
  const result = new Map<string, readonly string[]>();
  for (const [folder, folders,] of readers) {
    result.set(
      folder,
      [...folders,],
    );
  }
  return result;
}

/**
 The package folders of some files, each once.

 @param files - repository-relative file paths

 @returns each package folder holding one of them

 @example
 ```ts
 foldersOfFiles(['package/a/core/src/index.ts']); // ['package/a/core']
 ```
 */
function foldersOfFiles(files: Iterable<string>,): ReadonlySet<string> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  for (const file of files) {
    /**
     The folder the file sits in, when it sits in a package.
     */
    const folder = workspaceFolderOf(file,);
    if (folder.present) folders.add(folder.value,);
  }
  return folders;
}

/**
 Some folders and every folder that reads one through a package edge, directly or through other folders.

 @param folders - the folders already chosen

 @param declaredReaders - each folder's readers through declared task and tsconfig edges

 @param builtPathReadersOf - the built-path edges, by target package

 @returns the folders and their readers over those edges

 @example
 ```ts
 packageReadersClosureOf({ folders: ['package/a/core'], declaredReaders: new Map(), builtPathReadersOf: new Map() });
 ```
 */
function packageReadersClosureOf({
  folders,
  declaredReaders,
  builtPathReadersOf,
}: {
  readonly folders: Iterable<string>;
  readonly declaredReaders: ReadonlyMap<string, readonly string[]>;
  readonly builtPathReadersOf: ReadonlyMap<string, readonly string[]>;
},): ReadonlySet<string> {
  /**
   Each folder's readers over both declared and built-path edges.
   */
  const readers = new Map<string, Set<string>>();
  for (const [target, readerFolders,] of declaredReaders) {
    for (const reader of readerFolders) {
      /**
       The readers already recorded for the folder.
       */
      const held = readers.get(target,);
      if (held === undefined) {
        readers.set(
          target,
          new Set([reader,],),
        );
      }
      else held.add(reader,);
    }
  }
  for (const [target, readerFolders,] of builtPathReadersOf) {
    for (const reader of readerFolders) {
      /**
       The readers already recorded for the folder.
       */
      const held = readers.get(target,);
      if (held === undefined) {
        readers.set(
          target,
          new Set([reader,],),
        );
      }
      else held.add(reader,);
    }
  }
  /**
   The folders seen so far.
   */
  const seen = new Set<string>(folders,);
  /**
   The folders still to follow.
   */
  const pending = [...seen,];
  while (pending.length > 0) {
    /**
     The folder taken off the stack.
     */
    const current = pending.pop() ?? '';
    for (const reader of readers.get(current,) ?? []) {
      if (seen.has(reader,)) continue;
      seen.add(reader,);
      pending.push(reader,);
    }
  }
  return seen;
}

//endregion Following package edges the import graph cannot see

//region Selecting the packages of one range

/**
 The package folders one range chooses from the import graph and the edges it cannot see.

 @param changedPaths - every changed path of the range

 @param changedFolders - the package folders the changed paths sit in

 @param importGraph - the import graph of the commit

 @param graph - the dependency graph with the manifests' task and tsconfig edges

 @param tested - what the check can test

 @param readers - the packages whose declared inputs read a changed path

 @param nonFileReached - the folders the lock, content inputs and root BUILD reach under the present rule

 @param manifestFallback - the changed package folders whose manifest falls back

 @returns each selected package folder, ordered, unfiltered by what can be tested

 @example
 ```ts
 narrowedFoldersOf({ changedPaths, changedFolders, importGraph, graph, tested, readers, nonFileReached, manifestFallback });
 ```
 */
export function narrowedFoldersOf({
  changedPaths,
  changedFolders,
  importGraph,
  graph,
  tested,
  readers,
  nonFileReached,
  manifestFallback,
  programStarts = [],
}: {
  readonly changedPaths: readonly string[];
  readonly changedFolders: readonly string[];
  readonly importGraph: ImportGraph;
  readonly graph: DependencyGraph;
  readonly tested: ReadonlyMap<string, PackageTestTarget>;
  readonly readers: readonly string[];
  readonly nonFileReached: ReadonlySet<string>;
  readonly manifestFallback: readonly string[];
  readonly programStarts?: readonly {
    readonly program: string;
    readonly package: string
  }[];
},): readonly string[] {
  /**
   The files that import a changed file directly or through other files.
   */
  const importingFiles = importersClosureOf({
    files: changedPaths,
    graph: importGraph,
  },);
  /**
   Every file reached: the changed files and the files importing them.
   */
  const reachedFiles = new Set<string>([
    ...changedPaths,
    ...importingFiles,
  ],);
  /**
   The files that reach a changed documentation page through an import or a mention, so their packages run too.
   */
  const pageChangedFiles = changedPaths.filter(isDocumentationPagePath,);
  /**
   The packages that reach a changed page, and the packages whose files read pages in a form the scan cannot place.
   */
  const pageReachedPackages = pageChangedFiles.length === 0
    ? []
    : [
      ...foldersOfFiles(testFileReachOf({
        changedFiles: pageChangedFiles,
        graph: importGraph,
      },).reached
        .keys()),
      ...importGraph.documentationPageReaderFallbackFolders.keys(),
    ];
  /**
   The changed package folders and the folders of files importing them, the packages that reach a changed page and the
   packages whose tasks start a reached program by its path.
   */
  const seeds = new Set<string>([
    ...changedFolders,
    ...foldersOfFiles(reachedFiles),
    ...pageReachedPackages,
    ...programStarts.filter(function startsReachedProgram(start: {
      readonly program: string;
      readonly package: string
    },): boolean {
      return reachedFiles.has(start.program,);
    },)
      .map(function startPackage(start: {
        readonly program: string;
        readonly package: string
      },): string {
        return start.package;
      },),
  ],);
  /**
   The packages the task, tsconfig and built-path edges reach.
   */
  const declaredReached = packageReadersClosureOf({
    folders: seeds,
    declaredReaders: declaredReadersOf(tested,),
    builtPathReadersOf: importGraph.builtPathReadersOf,
  },);
  /**
   The packages the present rule selects for the changed packages, used only for a fallback.
   */
  const presentReached = withDependentsOf({
    folders: [...seeds,],
    graph,
  },);
  /**
   Every package whose files or imports the graph cannot trust.
   */
  const fallbackPackages = new Set([
    ...importGraph.unparseablePackages,
    ...importGraph.unresolvedPackages,
    ...importGraph.unreadableManifestFolders,
    ...manifestFallback,
  ],);
  /**
   The packages the fallback chooses, including the present rule's users of a changed or reached fallback package.
   */
  const fallbackReached = new Set<string>();
  for (const folder of fallbackPackages) {
    if ((!changedFolders.includes(folder,))
      && (!manifestFallback.includes(folder,))
      && (!presentReached.has(folder,))
      && (!nonFileReached.has(folder,))) continue;
    for (const reached of withDependentsOf({
      folders: [folder,],
      graph,
    },)) fallbackReached.add(reached,);
  }
  /**
   The packages whose files name a changed path in text, which choose themselves alone through that text.
   */
  const literalNaming = new Set<string>();
  for (const path of changedPaths) {
    /**
     The packages naming this path in text.
     */
    const naming = importGraph.literalPathNamingPackagesOf
      .get(path,);
    for (const folder of naming ?? []) literalNaming.add(folder,);
  }
  return orderedFoldersOf([
    ...seeds,
    ...declaredReached,
    ...fallbackReached,
    ...nonFileReached,
    ...readers,
    ...literalNaming,
  ],);
}

//endregion Selecting the packages of one range
