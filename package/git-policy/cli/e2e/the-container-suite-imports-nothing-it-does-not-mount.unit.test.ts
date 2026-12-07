/**
 The files the container's end-to-end suite imports are files that container mounts.

 What:
  `bin/e2e-native-container.ts` starts the suite's consumer as `node /fixture/e2e/concurrent-e2e-consumer.ts`, and of
  this repository it mounts two folders and nothing else: this one at `/fixture/e2e`, and `package/caught-value/core` at
  `/fixture/caught-value`, which the suite's image links at `/node_modules/@monochromatic-dev/caught-value-core`
  (`e2e/concurrent-commits.Containerfile`). This control walks the import closure of `concurrent-e2e-consumer.ts` and
  holds every edge to a file under one of those two folders, every bare specifier to a `node:` builtin or to the
  caught-value package, and every specifier to a file that stands.

 Why:
  The container has no other file of this repository, so an import that leaves the two folders ends the suite with
  `ERR_MODULE_NOT_FOUND` there and nowhere else: on this workstation the whole repository stands beside `e2e/`, so the
  same import resolves and every check here passes. Run 1 of this round put `e2e/hook-program-fixture.ts` on
  `../bin/stand-in-node-program-files-for-tests.ts`, one edge out of the mounted folder and one the container refused;
  the round's record is `doc/the-stand-in-programs-the-tests-write-2026-12-07.md`, "What the container's suite could not
  load". That import was needless as well, because the three programs that file writes are `.cjs` names, whose extension
  states the CommonJS module type under this package's `"type": "module"`.

 Why the walk starts at the consumer and not at the whole folder:
  the consumer is the one file the container starts, so its closure is exactly the set of files the container loads; a
  file beside it that it never imports is mounted and read by nothing there.

 Why a second case walks a fixture of its own:
  a control whose walk could never see an edge out of the mounts would pass every tree (`AGENTS.md` rule `QPC`). The
  fixture holds the three shapes a walk must find (a relative edge into `bin/`, a missing file, and a bare package that
  is not the caught-value one), so a walk that stopped resolving them goes red here rather than in a container's log.

 No container, image or network is reached: the walk reads this checkout's own files, and the fixture is a folder of
 this case's own under the account's scratch.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { isMissingPathError, } from '../bin/native-gate-paths.ts';

//region Where the container mounts this repository

/**
 This folder, which the container mounts at `/fixture/e2e`.
 */
const THIS_FOLDER: string = import.meta.dirname;

/**
 The package folder, one above this one.
 */
const THE_PACKAGE_FOLDER: string = resolve(
  THIS_FOLDER,
  '..',
);

/**
 The folder the container mounts at `/fixture/caught-value`: the caught-value package's source, which the suite's image
 links into `/node_modules` under this package's name.
 */
const CAUGHT_VALUE_FOLDER: string = resolve(
  THE_PACKAGE_FOLDER,
  '..',
  '..',
  'caught-value',
  'core',
);

/**
 The one package name a specifier of the suite may name, which the container answers from the mount above.
 */
const CAUGHT_VALUE_PACKAGE_NAME = '@monochromatic-dev/caught-value-core';

/**
 The file the container starts, whose import closure is what it loads.
 */
const THE_CONSUMER = join(
  THIS_FOLDER,
  'concurrent-e2e-consumer.ts',
);

/**
 The two folders a file the closure reaches may stand under.
 */
const THE_MOUNTS: readonly string[] = [
  THIS_FOLDER,
  CAUGHT_VALUE_FOLDER,
];

//endregion Where the container mounts this repository

//region Reading the specifiers one file holds

/**
 What `indexOf` answers for a text a line does not hold, named because a bare `-1` reads as a comparison's result.
 */
const NOT_IN_THE_LINE = -1;

/**
 The marks a module specifier stands between, either of which a statement may use.
 */
const QUOTE_MARKS: readonly string[] = [
  "'",
  '"',
];

/**
 The text a statement writes its module after, for each of the three shapes an import takes.
 */
const FROM_MARKER = ' from ';
const BARE_IMPORT_MARKER = 'import ';
const DYNAMIC_IMPORT_MARKER = 'import(';

/**
 The quoted text that follows one marker on a line, which is how a statement writes the module it names.

 An index scan rather than a pattern, because this repository refuses a regular expression literal without a scoped
 justification and this scan reads a line of a file it already holds: it looks for one marker, then for the first quote
 after it, then for that quote's close on the same line.

 @param line - the line to read

 @param marker - the text the module stands after

 @returns the module in a one-entry list, or nothing when the line holds no quoted module after that marker

 @example
 ```ts
 quotedAfter({ line: `import { a, } from './b.ts';`, marker: ' from ' }); // ['./b.ts']
 ```
 */
function quotedAfter({ line, marker }: {
  readonly line: string;
  readonly marker: string;
},): readonly string[] {
  /**
   Where the marker stands, and the text the module would stand in.
   */
  const markerAt = line.indexOf(marker,);
  if (markerAt === NOT_IN_THE_LINE)
    return [];
  /**
   Everything after the marker, which holds the quote that opens the module.
   */
  const after = line.slice(markerAt + marker.length,);
  /**
   The first quote of either mark, in the order the line holds them.
   */
  const [opened] = QUOTE_MARKS
    .map(function whereItStands(quote: string,) {
      return {
        quote,
        at: after.indexOf(quote,),
      };
    },)
    .filter(function isOnTheLine(one: { readonly quote: string; readonly at: number; },): boolean {
      return one.at !== NOT_IN_THE_LINE;
    },)
    .toSorted(function earlierFirst(one: { readonly at: number; }, other: { readonly at: number; },): number {
      return (one.at) - (other.at);
    },);
  if (opened === undefined)
    return [];
  /**
   Where that quote closes, which is the same line's next one of its mark.
   */
  const closedAt = after.indexOf(opened.quote, opened.at + 1,);
  if (closedAt === NOT_IN_THE_LINE)
    return [];
  return [after.slice(opened.at + 1, closedAt,),];
}

/**
 Whether one line opens a block comment, which this repository writes without a leading mark on its inner lines.

 A doc comment's own text reads like code: its lines carry prose and, in a `@example`, whole import statements. So the
 scan tracks whether it stands inside one rather than asking a line whether it looks like a comment.

 @param text - one line's text with its indentation taken off

 @returns true when the line opens a block comment that this line does not also close

 @example
 ```ts
 opensABlockComment({ text: '/**' }); // true
 ```
 */
function opensABlockComment({ text }: { readonly text: string; },): boolean {
  if (!text.startsWith('/*',))
    return false;
  return !text.includes('*/',);
}

/**
 Whether one line closes the block comment the scan stands in.

 @param text - one line's text with its indentation taken off

 @returns true when the line holds the close of a block comment

 @example
 ```ts
 closesABlockComment({ text: ' *\/' }); // true
 ```
 */
function closesABlockComment({ text }: { readonly text: string; },): boolean {
  return text.includes('*/',);
}

/**
 Every module specifier the text of one file names, each once, in the order the file names them.

 A static import or export may break across lines, so a line that opens one is read as a statement until its module is
 found; a dynamic import stands anywhere on its line. A line inside a block comment is no code, which is what keeps a
 `@example`'s import out of the walk.

 @param text - the file's whole text

 @returns the specifiers, in the order the file names them

 @example
 ```ts
 importSpecifiersOf({ text: "import { a, } from './b.ts';" }); // ['./b.ts']
 ```
 */
function importSpecifiersOf({ text }: { readonly text: string; },): readonly string[] {
  /**
   The specifiers found, in the order the file names them.
   */
  const found: string[] = [];
  /**
   Whether the lines read so far opened a statement whose module is not on them.
   */
  let inAStatement = false;
  /**
   Whether the lines read so far stand inside a block comment.
   */
  let inAComment = false;
  for (const line of text.split('\n',)) {
    /**
     The line's own text, which begins a statement at the file's own margin.
     */
    const fromTheMargin = line.trimStart();
    if (inAComment) {
      if (closesABlockComment({ text: fromTheMargin, },))
        inAComment = false;
      continue;
    }
    if (opensABlockComment({ text: fromTheMargin, },)) {
      inAComment = true;
      continue;
    }
    if (fromTheMargin.startsWith('//',))
      continue;
    for (const dynamic of quotedAfter({ line, marker: DYNAMIC_IMPORT_MARKER, },))
      if (!found.includes(dynamic,))
        found.push(dynamic,);
    if (!inAStatement) {
      /**
       Whether this line opens a statement at the file's own margin.
       */
      const begins = beginsAStatement({ text: fromTheMargin, },);
      if (!begins)
        continue;
    }
    if (!namesAModuleHere({ text: fromTheMargin, },)) {
      // The statement this walk was reading is a declaration, whose `const from = …` names no module.
      inAStatement = false;
      continue;
    }
    /**
     The module a `from` clause on this line names, which ends the statement.
     */
    const fromClause = quotedAfter({ line: fromTheMargin, marker: FROM_MARKER, },);
    if (fromClause.length > 0) {
      for (const one of fromClause)
        if (!found.includes(one,))
          found.push(one,);
      inAStatement = false;
      continue;
    }
    /**
     The module a bare `import` on this line names, which ends the statement too.
     */
    const bare = quotedAfter({ line: fromTheMargin, marker: BARE_IMPORT_MARKER, },);
    if (bare.length > 0) {
      for (const one of bare)
        if (!found.includes(one,))
          found.push(one,);
      inAStatement = false;
      continue;
    }
    inAStatement = opensAClause({ text: fromTheMargin, },);
  }
  return found;
}

/**
 Whether one line, read from the file's own margin, begins an import or an export statement.

 @param text - the line's text with its indentation taken off

 @returns true when the line opens a statement whose module the walk must read

 @example
 ```ts
 beginsAStatement({ text: "import { a, } from './b.ts';" }); // true
 ```
 */
function beginsAStatement({ text }: { readonly text: string; },): boolean {
  if (text.startsWith('import',))
    return true;
  return text.startsWith('export',);
}

/**
 Whether one line opens a clause whose module stands on a later line, which only an import or a re-export does.

 @param text - the line's text with its indentation taken off

 @returns true when the statement continues past this line

 @example
 ```ts
 opensAClause({ text: 'import {' }); // true
 opensAClause({ text: 'export function f() {' }); // false
 ```
 */
function opensAClause({ text }: { readonly text: string; },): boolean {
  if (text.startsWith('import',))
    return true;
  /**
   The text after the word `export`, which is where a re-export's clause begins.
   */
  const afterExport = text.slice('export'.length,).trimStart();
  if (afterExport.startsWith('{',))
    return true;
  return afterExport.startsWith('*',);
}

/**
 Whether one line can name a module at all, which an import, an export or the close of a name list does.

 @param text - the line's text with its indentation taken off

 @returns true when a `from` clause or a bare import on this line is a module and not a variable named `from`

 @example
 ```ts
 namesAModuleHere({ text: "} from './b.ts';" }); // true
 namesAModuleHere({ text: 'const from = 1;' }); // false
 ```
 */
function namesAModuleHere({ text }: { readonly text: string; },): boolean {
  if (text.startsWith('import',))
    return true;
  if (text.startsWith('export',))
    return true;
  return text.startsWith('}',);
}

/**
 Whether one specifier names the caught-value package or a subpath of it, which the container's link answers.

 @param specifier - the specifier a file names

 @returns true when the package owns the specifier

 @example
 ```ts
 namesTheCaughtValuePackage({ specifier: '@monochromatic-dev/caught-value-core/ts' }); // true
 ```
 */
function namesTheCaughtValuePackage({ specifier }: { readonly specifier: string; },): boolean {
  if (specifier === CAUGHT_VALUE_PACKAGE_NAME)
    return true;
  return specifier.startsWith(`${CAUGHT_VALUE_PACKAGE_NAME}/`,);
}

/**
 The part of one subpath pattern before its star, which is the prefix a subpath is matched against.

 @param pattern - one key of a package's subpath map

 @returns the key's text before its star, or the whole key where it holds none

 @example
 ```ts
 prefixBeforeStar({ pattern: './ts/*' }); // './ts/'
 ```
 */
function prefixBeforeStar({ pattern }: { readonly pattern: string; },): string {
  /**
   The key's parts around its star, of which the first is the prefix.
   */
  const parts = pattern.split('*',);
  return parts[0] ?? pattern;
}

//endregion Reading the specifiers one file holds

//region One specifier, and the file it reaches

/**
 What one walk made of one import: the file it reached, or why no file lies there, and whether that file stands in a
 folder the container mounts.

 @param from - the file the import stands in

 @param specifier - the text the import names

 @param reached - the absolute path of the file the specifier reaches, or nothing when no file stands at it

 @param finding - what is wrong with the edge, or nothing when the container can load it
 */
type OneEdge = {
  /**
   The file the import stands in, as this walk names it.
   */
  readonly from: string;
  /**
   The specifier the file names.
   */
  readonly specifier: string;
  /**
   The file the specifier reaches, absent when no file stands at it.
   */
  readonly reached?: string;
  /**
   What the container could not load, absent for an edge it loads.
   */
  readonly finding?: string;
};

/**
 Whether one path stands inside one folder.

 @param path - the file's absolute path

 @param folder - the folder's absolute path

 @returns true when the folder is the file's folder or one of its parents

 @example
 ```ts
 standsUnder({ path: '/a/e2e/b.ts', folder: '/a/e2e' }); // true
 ```
 */
function standsUnder({ path, folder }: { readonly path: string; readonly folder: string; },): boolean {
  /**
   The file's path read from the folder, which begins with `..` for a file outside it.
   */
  const fromFolder = relative(
    folder,
    path,
  );
  if (fromFolder === '')
    return true;
  if (fromFolder === '..')
    return false;
  return !fromFolder.startsWith(`..${sep}`,);
}

/**
 The exports one package's `package.json` declares for its subpaths, which is what a bare specifier is read against.

 @param folder - the package's folder

 @returns one entry per subpath, its value the path it names, or empty text where the entry names an object

 @example
 ```ts
 await subpathExportsOf({ folder: '/repo/package/caught-value/core' });
 ```
 */
async function subpathExportsOf({ folder }: { readonly folder: string; },): Promise<Readonly<Record<string, string>>> {
  /**
   The package's own manifest, whose `exports` field is the producer's answer to a subpath.
   */
  const manifest = JSON.parse(await readFile(
    join(
      folder,
      'package.json',
    ),
    'utf8',
  ),) as { readonly exports?: unknown };
  /**
   The exports field as a record, absent when the manifest declares none.
   */
  const exported = manifest.exports;
  /**
   The subpaths, each read to the path it names where it names one string.
   */
  const subpaths: Record<string, string> = {};
  if (exported === null)
    return subpaths;
  if ((typeof exported) !== 'object')
    return subpaths;
  for (const [subpath, value] of Object.entries(exported,))
    if ((typeof value) === 'string')
      subpaths[subpath] = value;
  return subpaths;
}

/**
 The file one bare specifier of the caught-value package reaches, read the way that package's own manifest declares it.

 @param specifier - the bare specifier the file names

 @returns the file's absolute path, or nothing when the package declares no such subpath

 @example
 ```ts
 await caughtValueFileOf({ specifier: '@monochromatic-dev/caught-value-core/ts' });
 ```
 */
async function caughtValueFileOf({ specifier }: { readonly specifier: string; },): Promise<readonly string[]> {
  /**
   The subpath the specifier names, which is `./ts` for the package's TypeScript entry.
   */
  const subpath = `.${specifier.slice(CAUGHT_VALUE_PACKAGE_NAME.length,)}`;
  /**
   The subpaths the package declares, which is where its own manifest says each one stands.
   */
  const subpaths = await subpathExportsOf({ folder: CAUGHT_VALUE_FOLDER, },);
  /**
   The exact entry for this subpath, absent when only a wildcard answers it.
   */
  const exact = subpaths[subpath];
  if (exact !== undefined)
    return [resolve(
      CAUGHT_VALUE_FOLDER,
      exact,
    ),];
  /**
   The wildcard entries whose pattern this subpath begins with, longest pattern first, which is the order a subpath map
   is read in.
   */
  const wildcards: readonly string[] = Object.keys(subpaths,)
    .filter(function namesAPattern(key: string,): boolean {
      return key.includes('*',);
    },)
    .filter(function matchesTheSubpath(key: string,): boolean {
      return subpath.startsWith(prefixBeforeStar({ pattern: key, },),);
    },)
    .toSorted(function longestFirst(one: string, other: string,): number {
      return other.length - one.length;
    },);
  /**
   The wildcard that answers this subpath, absent when none does.
   */
  const [wildcard] = wildcards;
  if (wildcard === undefined)
    return [];
  /**
   The path that wildcard declares, which is the file every subpath it answers stands at.
   */
  const pattern = subpaths[wildcard];
  if (pattern === undefined)
    return [];
  /**
   The pattern's path with the subpath's remainder in place of its star.
   */
  const declared = pattern.replace('*', subpath.slice(prefixBeforeStar({ pattern: wildcard, },).length,),);
  return [resolve(
    CAUGHT_VALUE_FOLDER,
    declared,
  ),];
}

/**
 The file one relative specifier reaches, trying the ways a TypeScript source names another.

 @param from - the file the import stands in

 @param specifier - the specifier, which begins with `./` or `../`

 @returns the file's absolute path, or nothing when no file stands there

 @example
 ```ts
 await relativeFileOf({ from: '/a/e2e/x.ts', specifier: './y.ts' });
 ```
 */
async function relativeFileOf({
  from,
  specifier,
}: {
  readonly from: string;
  readonly specifier: string;
},): Promise<readonly string[]> {
  /**
   The path the specifier names before any extension is added.
   */
  const named = resolve(
    dirname(
      from,
    ),
    specifier,
  );
  /**
   The files a TypeScript source may stand at for that name, in the order a resolver tries them.
   */
  const candidates: readonly string[] = [
    named,
    `${named}.ts`,
    `${named}.mts`,
    join(
      named,
      'index.ts',
    ),
  ];
  /**
   Every candidate with the answer to whether a file stands at it, read at once so no answer waits on another.
   */
  const checked = await Promise.all(candidates.map(async function standsThere(candidate: string,) {
    return {
      candidate,
      isFile: await isAFile({ path: candidate, },),
    };
  },));
  /**
   Where the first candidate that is a file stands, absent when none of them is.
   */
  const [standing] = checked.filter(function standsAtAFile(one: { readonly isFile: boolean; },): boolean {
    return one.isFile;
  },);
  return ((standing === undefined)) ? [] : [standing.candidate,];
}

/**
 Whether a file stands at one path, answering false for a path nothing stands at.

 @param path - the path to ask about

 @returns true when the path names a file, false when it names a folder or nothing

 @example
 ```ts
 await isAFile({ path: '/a/e2e/x.ts' });
 ```
 */
async function isAFile({ path }: { readonly path: string; },): Promise<boolean> {
  try {
    return (await stat(path,)).isFile();
  }
  catch (error) {
    // A path nothing stands at is a false answer, and any other refusal of this case's own read is thrown on.
    if (isMissingPathError({ error, },))
      return false;
    throw error;
  }
}

/**
 What one specifier of one file is to the container.

 @param from - the file the import stands in

 @param specifier - the text the import names

 @param mounts - the folders the container mounts

 @returns the edge, whose `finding` is nothing when the container can load it

 @example
 ```ts
 await edgeOf({ from: '/a/e2e/x.ts', specifier: './y.ts', mounts: ['/a/e2e'] });
 ```
 */
async function edgeOf({
  from,
  specifier,
  mounts,
}: {
  readonly from: string;
  readonly specifier: string;
  readonly mounts: readonly string[];
},): Promise<OneEdge> {
  if (specifier.startsWith('.',)) {
    /**
     The file the relative specifier reaches, in a one-entry list, or nothing when no file stands at it.
     */
    const reached = await relativeFileOf({
      from,
      specifier,
    },);
    /**
     The file itself, which every branch below names.
     */
    const [file] = reached;
    if (file === undefined)
      return {
        from,
        specifier,
        finding: `${from} imports ${specifier}, and no file stands where that names`,
      };
    if (!mounts.some(function holdsIt(folder: string,): boolean {
      return standsUnder({
        path: file,
        folder,
      },);
    },))
      return {
        from,
        specifier,
        reached: file,
        finding: `${from} imports ${specifier}, which reaches ${file}, outside every folder the container mounts`,
      };
    return {
      from,
      specifier,
      reached: file,
    };
  }
  if (specifier.startsWith('node:',))
    return {
      from,
      specifier,
    };
  if (namesTheCaughtValuePackage({ specifier, },)) {
    /**
     The file the caught-value package declares for this subpath, in a one-entry list, or nothing when it declares none.
     */
    const declared = await caughtValueFileOf({ specifier, },);
    /**
     The file itself.
     */
    const [file] = declared;
    return ((file === undefined))
      ? {
        from,
        specifier,
        finding: `${from} imports ${specifier}, which ${CAUGHT_VALUE_PACKAGE_NAME} declares no file for`,
      }
      : {
        from,
        specifier,
        reached: file,
      };
  }
  return {
    from,
    specifier,
    finding: `${from} imports ${specifier}, which is no builtin and no subpath of ${CAUGHT_VALUE_PACKAGE_NAME}, so the container resolves nothing for it`,
  };
}

//endregion One specifier, and the file it reaches

//region The walk

/**
 What one walk found: every file it reached, and every edge the container could not load.

 @param files - the files the closure holds, each once, in the order the walk reached them

 @param findings - one line per edge the container could not load, empty for a closure it loads whole
 */
type OneClosure = {
  /**
   The files the closure holds.
   */
  readonly files: readonly string[];
  /**
   What the container could not load.
   */
  readonly findings: readonly string[];
};

/**
 The text of one file, in a one-entry list, or nothing when no file stands at it.

 @param file - the file's absolute path

 @returns its whole text, or nothing when the read found no file there

 @example
 ```ts
 await textOf({ file: '/a/e2e/x.ts' });
 ```
 */
async function textOf({ file }: { readonly file: string; },): Promise<readonly string[]> {
  try {
    return [await readFile(
      file,
      'utf8',
    ),];
  }
  catch (error) {
    // A file the closure names and nothing stands at is a finding of the walk's own; any other refusal of this
    // checkout's own files is thrown on.
    if (isMissingPathError({ error, },))
      return [];
    throw error;
  }
}

/**
 The import closure of one file, as the container reads it.

 @param start - the file the walk begins at

 @param mounts - the folders the container mounts

 @returns the files it reaches and every edge the container could not load

 @example
 ```ts
 await closureOf({ start: '/a/e2e/x.ts', mounts: ['/a/e2e'] });
 ```
 */
async function closureOf({
  start,
  mounts,
}: {
  readonly start: string;
  readonly mounts: readonly string[];
},): Promise<OneClosure> {
  /**
   The files reached so far, in the order the walk reached them.
   */
  const files: string[] = [];
  /**
   What the container could not load, one line per edge.
   */
  const findings: string[] = [];
  /**
   The files still to read.
   */
  const toRead: string[] = [start,];
  while (toRead.length > 0) {
    /**
     The next file to read, which the walk has not read before.
     */
    const [next] = toRead.splice(0, 1,);
    if (next === undefined)
      continue;
    if (files.includes(next,))
      continue;
    files.push(next,);
    /**
     What this file's own imports are to the container, which is read before the walk can learn what to read next.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- one file is read before the walk learns what it imports, so the next file to read is the last one's answer and no two reads can be asked together.
    const reached = await readOne({ file: next, mounts, },);
    for (const one of reached.findings)
      findings.push(one,);
    for (const one of reached.files)
      if (!files.includes(one,))
        toRead.push(one,);
  }
  return {
    files,
    findings,
  };
}

/**
 What one file of the walk imports, and what the container makes of each import.

 @param file - the file to read

 @param mounts - the folders the container mounts

 @returns the files its imports reach and the imports the container could not load

 @example
 ```ts
 await readOne({ file: '/a/e2e/x.ts', mounts: ['/a/e2e'] });
 ```
 */
async function readOne({
  file,
  mounts,
}: {
  readonly file: string;
  readonly mounts: readonly string[];
},): Promise<OneClosure> {
  /**
   The file's own text, in a one-entry list, or nothing when it cannot be read.
   */
  const text = await textOf({ file, },);
  /**
   The text itself, which the specifiers are read from.
   */
  const [whole] = text;
  if (whole === undefined)
    return {
      files: [],
      findings: [`${file} stands in the closure the consumer reaches, and nothing could be read there`,],
    };
  /**
   The specifiers this file names, each read at once because one import waits on no other.
   */
  const edges = await Promise.all(importSpecifiersOf({ text: whole, },)
    .map(async function edgeOfOne(specifier: string,) {
      return await edgeOf({
        from: file,
        specifier,
        mounts,
      },);
    },));
  /**
   The files the imports reach, each once.
   */
  const files: string[] = [];
  /**
   The imports the container could not load.
   */
  const findings: string[] = [];
  for (const edge of edges) {
    if (edge.finding === undefined)
      continue;
    findings.push(edge.finding,);
  }
  for (const { reached, } of edges) {
    if (reached === undefined)
      continue;
    if (files.includes(reached,))
      continue;
    files.push(reached,);
  }
  return {
    files,
    findings,
  };
}

//endregion The walk

//region A fixture of this case's own, holding the three shapes a walk must find

/**
 Scratch parent of this case's fixture, which is never the repository: a fixture inside `e2e/` would be read by the
 walk of the real closure.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 One folder of this case's own, made under {@link scratchParent}.

 @param name - what the folder holds, which names it for a person who finds it

 @returns the folder's path, removed when the case's scope ends

 @example
 ```ts
 await using fixture = await fixtureOf({ name: 'a-closure' });
 ```
 */
async function fixtureOf({ name }: { readonly name: string; },): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder itself, named for the case that reads it.
   */
  const folder = await mkdtempDisposable(join(
    scratchParent,
    `${name}-`,
  ),);
  return {
    path: folder.path,
    async [Symbol.asyncDispose](): Promise<void> {
      await folder[Symbol.asyncDispose]();
    },
  };
}

//endregion A fixture of this case's own, holding the three shapes a walk must find

await describe({
  name: '',
  children: [
    describe({
      name: 'the import closure of the container suite',
      children: [
        it({
          name: 'holds only files under the two folders the container mounts, and only specifiers it can resolve',
          fn: async () => {
            /**
             What the walk made of the consumer's own imports.
             */
            const closure = await closureOf({
              start: THE_CONSUMER,
              mounts: THE_MOUNTS,
            },);
            // The walk read the consumer and the files it names, so a closure of one file is a walk that resolved
            // nothing, and every finding below would be read off an empty set.
            expect(closure.files,).toContain(THE_CONSUMER,);
            expect(closure.files.length,).toBeGreaterThan(1,);
            // Joined to one line, because a bare array comparison prints `[ Array(1) ]` and leaves the file an edge
            // reached out of the failure a reader of the log would need.
            expect(closure.findings.join('\n',),).toBe('',);
          },
          timeout: 120_000,
        },),
        it({
          name: 'names the file an import of a mounted file reaches outside the mounts, and the two other shapes',
          fn: async () => {
            await using fixture = await fixtureOf({ name: 'the-container-suite-closure', },);
            /**
             The folder standing in for the mounted `e2e/`.
             */
            const mounted = join(
              fixture.path,
              'e2e',
            );
            /**
             The folder standing in for the part of the repository the container does not mount.
             */
            const beside = join(
              fixture.path,
              'bin',
            );
            await mkdir(
              mounted,
              { recursive: true, },
            );
            await mkdir(
              beside,
              { recursive: true, },
            );
            await writeFile(
              join(
                mounted,
                'consumer.ts',
              ),
              [
                "import { one, } from './one.ts';",
                "import { two, } from '../bin/two.ts';",
                "import { three, } from './three.ts';",
                "import { four, } from 'a-package-the-container-has-not';",
                '',
              ].join('\n',),
            );
            await writeFile(
              join(
                mounted,
                'one.ts',
              ),
              'export const one = 1;\n',
            );
            await writeFile(
              join(
                beside,
                'two.ts',
              ),
              'export const two = 2;\n',
            );
            /**
             What the walk made of the fixture's consumer, whose `./three.ts` stands nowhere.
             */
            const closure = await closureOf({
              start: join(
                mounted,
                'consumer.ts',
              ),
              mounts: [mounted,],
            },);
            // The file outside the mount is named with the edge that reaches it, which is the defect run 1 held.
            expect(closure.findings,).toContain(
              `${join(
                mounted,
                'consumer.ts',
              )} imports ../bin/two.ts, which reaches ${join(
                beside,
                'two.ts',
              )}, outside every folder the container mounts`,
            );
            // A specifier no file stands at is named too, because the container would stop on it as well.
            expect(closure.findings,).toContain(
              `${join(
                mounted,
                'consumer.ts',
              )} imports ./three.ts, and no file stands where that names`,
            );
            // And a bare package that is neither a builtin nor the caught-value one.
            expect(closure.findings,).toContain(
              `${join(
                mounted,
                'consumer.ts',
              )} imports a-package-the-container-has-not, which is no builtin and no subpath of ${CAUGHT_VALUE_PACKAGE_NAME}, so the container resolves nothing for it`,
            );
            expect(closure.findings.length,).toBe(3,);
          },
          timeout: 120_000,
        },),
      ],
    },),
  ],
},);
