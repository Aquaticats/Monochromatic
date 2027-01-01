/**
 Which unit test files of a changed TypeScript package a push runs, and why.

 The rules, in the order they are applied to a package the push selected:

 1. The daily run, a manual run for a whole package, a branch push, a range with no record, a package whose record is
    red, a lock or workspace or tool change, a root build change, a content input or a declared read selects every unit
    test file of the package.
 2. A change outside the package's `src/` folder selects every unit test file of that package and of the packages whose
    manifests or tasks depend on it, except a `package.json` whose only change is its version line, which the check
    already leaves out of the range. A file the commit no longer holds, or a package whose imports or manifest the graph
    cannot trust, selects every unit test file of that package too.
 3. A changed file under the package's `src/` folder selects only the unit test files that can reach it:
    - a test file reaches its own changed path;
    - a test file reaches a file it imports, directly or through other files, including the source entry a built
      `dist/final/node/<entry>.mjs` import maps to through the package's rolldown configuration and exports;
    - a test file reaches a file it mentions by path or file name in a string or template, including through a module it
      imports that mentions it;
    - a test file whose import of a built file cannot be mapped to a source entry counts as reaching everything, so it is
      selected for any change that selected its package.
 4. The selection starts from every path that changed since the commit of the package tests check's last record, never
    from the latest push alone. A test file left out at that record was green there, so a change that arrived in an
    earlier push of the same range must still select it. A package the record names red runs every test file, because
    the record does not say which of its left-out files ran and passed.

 Imports only `node:` builtins and sibling modules that do, because the check chooser and the job run it with the
 runner's own Node.

 @module
 */

import type { ImportGraph, } from './ci-push-checks-package-tests-import-graph.ts';
import { workspaceFolderOf, } from './ci-push-checks-package-tests-import-paths.ts';

//region Constants

/**
 The suffix that names a unit test file.
 */
const UNIT_TEST_SUFFIX = '.unit.test.ts';

/**
 The suffix that marks an expensive test file the package tests check leaves to its own task.
 */
const EXPENSIVE_MARK = '.expensive.';

/**
 The folder whose node_modules no test search enters.
 */
const NODE_MODULES_NAME = 'node_modules';

/**
 The folders of paused and deprecated trees, which no check runs.
 */
const INACTIVE_MARKERS: readonly string[] = [
  '/deprecated/',
  '/package-deprecated/',
  '/package-paused/',
];

//endregion Constants

//region The choice type and its text

/**
 One selected unit test file and why it is run.
 */
export type SelectedUnitTestFile = {
  /**
   The file relative to its package folder.
   */
  readonly file: string;
  /**
   Why the file is run, in words a reader of the job log acts on.
   */
  readonly reason: string;
};

/**
 Which unit test files of one selected package run.
 */
export type PackageTestFileSelection =
  | {
    /**
     Whether every unit test file of the package runs.
     */
    readonly all: true;
    /**
     Why every file runs.
     */
    readonly reason: string;
  }
  | {
    /**
     Whether every unit test file of the package runs.
     */
    readonly all: false;
    /**
     Why this package runs only the files that reach changes.
     */
    readonly reason: string;
    /**
     Each selected file with its own reason.
     */
    readonly files: readonly SelectedUnitTestFile[];
    /**
     How many active unit test files the package holds.
     */
    readonly total: number;
    /**
     How many files the selection leaves out.
     */
    readonly omitted: number;
  };

/**
 The selection of each selected package, by package folder.
 */
export type PackageTestFileSelections = ReadonlyMap<string, PackageTestFileSelection>;

/**
 Whether text is a parsed object with named fields.

 @param value - the value to test

 @returns whether fields can be read from it by name

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 The text the job step reads for a package test file selection map, with no newline.

 @param selections - the selection by package folder

 @returns one JSON line

 @example
 ```ts
 encodeTestFileSelections({ selections: new Map([['package/a/core', { all: true, reason: 'the daily run' }]]) });
 ```
 */
export function encodeTestFileSelections({
  selections,
}: {
  readonly selections: PackageTestFileSelections;
}): string {
  return JSON.stringify(Object.fromEntries(selections,),);
}

/**
 Reads the package test file selection map the plan step wrote for the job step.

 @param text - the JSON text, empty when the plan wrote none

 @returns the selection by package folder, empty when the text is empty

 @throws When the text is not a selection map, so a lost selection never runs a narrowed package as a whole silently

 @example
 ```ts
 decodeTestFileSelections({ text: '{}' });
 ```
 */
export function decodeTestFileSelections({
  text,
}: {
  readonly text: string;
}): PackageTestFileSelections {
  if (text === '') return new Map();
  /**
   The parsed text.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isRecord(parsed,)) throw new Error('the package test file selection is not a JSON object',);
  /**
   The decoded selections.
   */
  const decoded = new Map<string, PackageTestFileSelection>();
  for (const [folder, value,] of Object.entries(parsed,)) {
    if (!isRecord(value,)) throw new Error(`the package test file selection of ${folder} is not an object`,);
    if (value.all === true) {
      if (typeof value.reason !== 'string') throw new Error(`the package test file selection of ${folder} has no reason`,);
      decoded.set(
        folder,
        {
          all: true,
          reason: value.reason,
        },
      );
      continue;
    }
    if ((value.all !== false) || (typeof value.reason !== 'string')
      || (!Array.isArray(value.files,)) || (typeof value.total !== 'number')
      || (typeof value.omitted !== 'number')) throw new Error(`the package test file selection of ${folder} is malformed`,);
    /**
     The selected files read from the value.
     */
    const files: SelectedUnitTestFile[] = [];
    for (const item of value.files) {
      if (!isRecord(item,) || (typeof item.file !== 'string') || (typeof item.reason !== 'string')) throw new Error(`a selected file of ${folder} is malformed`,);
      files.push({
        file: item.file,
        reason: item.reason,
      },);
    }
    decoded.set(
      folder,
      {
        all: false,
        reason: value.reason,
        files,
        total: value.total,
        omitted: value.omitted,
      },
    );
  }
  return decoded;
}

//endregion The choice type and its text

//region Reading a package's unit test files

/**
 Whether one file path lies in a paused or deprecated tree.

 @param file - path relative to the package folder or repository, with forward slashes

 @returns whether the file is inactive history

 @example
 ```ts
 isInactiveUnitTestFile('src/deprecated/a.unit.test.ts'); // true
 ```
 */
function isInactiveUnitTestFile(file: string,): boolean {
  return INACTIVE_MARKERS.some(function hasMarker(marker: string,): boolean {
    return file.startsWith(marker.slice(1,),) || file.includes(marker,);
  },);
}

/**
 The active unit test files one package holds among the commit's paths, relative to its folder and sorted.

 @param folder - the package folder

 @param paths - every path the commit's tree holds

 @returns each active unit test file relative to the package folder

 @example
 ```ts
 unitTestFilesAmongPaths({ folder: 'package/a/core', paths: ['package/a/core/src/a.unit.test.ts'] });
 ```
 */
export function unitTestFilesAmongPaths({
  folder,
  paths,
}: {
  readonly folder: string;
  readonly paths: Iterable<string>;
}): readonly string[] {
  /**
   The prefix of paths inside the package.
   */
  const prefix = `${folder}/`;
  /**
   The files found.
   */
  const files: string[] = [];
  for (const path of paths) {
    if ((!path.startsWith(prefix,)) || (!path.endsWith(UNIT_TEST_SUFFIX,))) continue;
    /**
     The file relative to its package folder.
     */
    const file = path.slice(prefix.length,);
    if (file.includes(NODE_MODULES_NAME,) || file.includes(EXPENSIVE_MARK,)
      || isInactiveUnitTestFile(file,)) continue;
    files.push(file,);
  }
  return files.toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

//endregion Reading a package's unit test files

//region Which files reach a changed path

/**
 How one file reaches a changed path.
 */
type ReachNote = {
  /**
   The changed path reached.
   */
  readonly changed: string;
  /**
   Whether the first step from this file to the next is an import or a mention.
   */
  readonly kind: 'changed' | 'import' | 'mention';
  /**
   The next file on the path to the changed file, empty when the changed file is the next one.
   */
  readonly next: string;
};

/**
 One reverse edge of the reach graph: the file that can reach the target, and how.
 */
type ReverseEdge = {
  readonly from: string;
  readonly kind: 'import' | 'mention';
};

/**
 The files that reach each changed path, and the files that reach a built import whose source cannot be told.
 */
export type TestFileReach = {
  /**
   Each file that reaches a changed path, with the first step of one path to it.
   */
  readonly reached: ReadonlyMap<string, ReachNote>;
  /**
   The files that reach a changed path through an unmapped built import, or have one themselves.
   */
  readonly reachesEverything: ReadonlySet<string>;
};

/**
 The reverse edges of every import and mention edge in the graph.

 @param graph - the commit's import graph

 @returns each target file mapped to the files that reach it and how

 @example
 ```ts
 reverseEdgesOf({ graph });
 ```
 */
function reverseEdgesOf({
  graph,
}: {
  readonly graph: ImportGraph;
}): ReadonlyMap<string, readonly ReverseEdge[]> {
  /**
   The reverse edges found so far.
   */
  const reverse = new Map<string, ReverseEdge[]>();
  /**
   Adds one reverse edge.

   @param from - the file that reaches the target

   @param target - the file reached

   @param kind - whether the edge is an import or a mention
   */
  function addEdge({
    from,
    target,
    kind,
  }: {
    readonly from: string;
    readonly target: string;
    readonly kind: 'import' | 'mention';
  },): void {
    /**
     The edges already recorded for the target.
     */
    const held = reverse.get(target,);
    if (held === undefined) reverse.set(
      target,
      [{
        from,
        kind,
      },],
    );
    else held.push({
      from,
      kind,
    },);
  }
  for (const [from, targets,] of graph.importsOf) {
    for (const target of targets) addEdge({
      from,
      target,
      kind: 'import',
    },);
  }
  for (const [from, targets,] of graph.mentionsOf) {
    for (const target of targets) addEdge({
      from,
      target,
      kind: 'mention',
    },);
  }
  return reverse;
}

/**
 The files that reach some changed paths through imports or mentions, and those that reach an unplaceable built
 import.

 @param changedFiles - the paths that changed

 @param graph - the commit's import graph

 @returns the reach notes and the files that reach everything

 @example
 ```ts
 testFileReachOf({ changedFiles: ['package/a/core/src/a.ts'], graph });
 ```
 */
export function testFileReachOf({
  changedFiles,
  graph,
}: {
  readonly changedFiles: readonly string[];
  readonly graph: ImportGraph;
}): TestFileReach {
  /**
   The reverse edges of every source path.
   */
  const reverse = reverseEdgesOf({ graph, },);
  /**
   The files reached from some changed path so far.
   */
  const reached = new Map<string, ReachNote>();
  /**
   The files still to follow backwards, each with the note to give its predecessor.
   */
  const pending: {
    readonly file: string;
    readonly changed: string;
    readonly next: string
  }[] = [];
  for (const changed of changedFiles) {
    if (!reached.has(changed,)) reached.set(
      changed,
      {
        changed,
        kind: 'changed',
        next: '',
      },
    );
    pending.push({
      file: changed,
      changed,
      next: changed,
    },);
  }
  while (pending.length > 0) {
    /**
     The file taken off the stack.
     */
    const current = pending.pop();
    if (current === undefined) break;
    for (const edge of reverse.get(current.file,) ?? []) {
      if (reached.has(edge.from,)) continue;
      reached.set(
        edge.from,
        {
          changed: current.changed,
          kind: edge.kind,
          next: current.next === current.changed ? '' : current.next,
        },
      );
      pending.push({
        file: edge.from,
        changed: current.changed,
        next: edge.from,
      },);
    }
  }
  /**
   The files that reach an unplaceable built import, themselves included.
   */
  const reachesEverything = new Set<string>();
  /**
   The files still to follow backwards from an unplaceable built import.
   */
  const everythingPending = [...graph.unmappedBuildFiles,];
  for (const file of everythingPending) reachesEverything.add(file,);
  while (everythingPending.length > 0) {
    /**
     The file taken off the stack.
     */
    const current = everythingPending.pop();
    if (current === undefined) break;
    for (const edge of reverse.get(current,) ?? []) {
      if (reachesEverything.has(edge.from,)) continue;
      reachesEverything.add(edge.from,);
      everythingPending.push(edge.from,);
    }
  }
  return {
    reached,
    reachesEverything,
  };
}

/**
 The words a selected test file's reach note gives in the job log.

 @param note - the reach note

 @returns one reason phrase

 @example
 ```ts
 reasonTextOf({ note: { changed: 'package/a/core/src/a.ts', kind: 'import', next: '' } });
 ```
 */
function reasonTextOf({ note, }: { readonly note: ReachNote; }): string {
  if (note.kind === 'changed') return 'its own file changed';
  /**
   The step word from this file to the next.
   */
  const verb = note.kind === 'import' ? 'imports' : 'mentions';
  return note.next === ''
    ? `${verb} ${note.changed}`
    : `${verb} ${note.next}, which reaches ${note.changed}`;
}

/**
 The unit test files of one package that reach any of some changed files.

 @param folder - the package folder

 @param changedFiles - the changed paths of the range

 @param graph - the commit's import graph

 @param testFiles - the package's active unit test files, relative to its folder

 @returns the selected files with their reasons, or every file when the package must run all

 @example
 ```ts
 testFilesReachingChanged({ folder: 'package/a/core', changedFiles: ['package/a/core/src/a.ts'], graph, testFiles: ['src/a.unit.test.ts'] });
 ```
 */
export function testFilesReachingChanged({
  folder,
  changedFiles,
  graph,
  testFiles,
}: {
  readonly folder: string;
  readonly changedFiles: readonly string[];
  readonly graph: ImportGraph;
  readonly testFiles: readonly string[];
}): PackageTestFileSelection {
  /**
   What reaches any changed file.
   */
  const reach = testFileReachOf({
    changedFiles,
    graph,
  },);
  /**
   The selected files in path order.
   */
  const files: SelectedUnitTestFile[] = [];
  for (const file of testFiles) {
    /**
     The repository-relative path of this test file.
     */
    const path = `${folder}/${file}`;
    /**
     The reason this file runs, empty when it reaches none of the changed files.
     */
    let reason = '';
    if (reach.reachesEverything.has(path,)) reason = 'imports a built file whose source cannot be told, so it reaches everything';
    else {
      /**
       The note of a changed path this file reaches.
       */
      const note = reach.reached.get(path,);
      if (note !== undefined) reason = reasonTextOf({ note, },);
    }
    if (reason === '') continue;
    files.push({
      file,
      reason,
    },);
  }
  return {
    all: false,
    reason: 'only the test files that reach the changed files in the range',
    files,
    total: testFiles.length,
    omitted: testFiles.length - files.length,
  };
}

//endregion Which files reach a changed path

//region Reading a folder

/**
 The package folder that holds a repository path, or an empty string outside every package folder.

 @param path - a repository-relative path

 @returns the package folder, or an empty string

 @example
 ```ts
 packageFolderOf('package/a/core/src/a.ts'); // 'package/a/core'
 ```
 */
export function packageFolderOf(path: string,): string {
  /**
   The folder of the package that holds the path.
   */
  const folder = workspaceFolderOf(path,);
  return folder.present ? folder.value : '';
}

/**
 Whether one changed path lies inside its package's source folder.

 @param path - a repository-relative changed path

 @returns whether it is under `package/<category>/<name>/src/`

 @example
 ```ts
 isInSourceFolderOfPackage('package/a/core/src/a.ts'); // true
 ```
 */
export function isInSourceFolderOfPackage(path: string,): boolean {
  /**
   The package folder holding the path.
   */
  const folder = packageFolderOf(path,);
  if (folder === '') return false;
  /**
   The path below the package folder.
   */
  const relative = path.slice(`${folder}/`.length,);
  return relative.startsWith('src/',) || (relative === 'src');
}

/**
 The path relative to its package folder, for a path inside one.

 @param path - a repository-relative path

 @returns the path below its package folder, or the path itself outside a package

 @example
 ```ts
 packageRelativeOf('package/a/core/src/a.ts'); // 'src/a.ts'
 ```
 */
export function packageRelativeOf(path: string,): string {
  /**
   The package folder holding the path.
   */
  const folder = packageFolderOf(path,);
  return folder === '' ? path : path.slice(`${folder}/`.length,);
}

//endregion Reading a folder
