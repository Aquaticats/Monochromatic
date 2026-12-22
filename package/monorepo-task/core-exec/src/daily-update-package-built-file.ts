/**
 Which packages' checks read a file only their own build writes, and which task each of them runs first.

 The question is answered from what a package declares and from what its own files import, never from a list of package
 names: a check reads a built file when a file of the package imports a path under a built folder (`dist/`), or when it
 imports the package by its own name and the package's `exports` answer that name with a built file. A package that
 publishes only source answers no such name, and its check reads source (`AGENTS.md` rule `ST3`,
 `doc/decision/workspace-ts-source-imports.md`).

 What runs first is the package's own declaration, read from its task listing: when the package declares
 `//<package>:buildAndLint:types`, the update runs that one task, whose first step the package chose and which may build
 another package. A package that declares none is built by the update's own answer, the first build task its `test` task
 runs and otherwise `build`.

 One limit, stated because a reader will meet it: a package that declares no combined task gets a build of its own
 package only, so a package whose check reads another package's stale built file stays red on that file, and that other
 package's own check is where its build runs.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import {
  BUILD_AND_LINT_TYPES_TASK,
  buildTaskOf,
  NO_BUILD_TASK,
} from './daily-update-package-check-discovery.ts';
import type {
  CheckEffects,
  ListedTask,
  PackageCheck,
  PackageSources,
} from './daily-update-package-check-types.ts';

/**
 What a package's check reads when it reads no file a build writes.
 */
export const NO_BUILT_FILE = '';

/**
 What a package declares when its task listing holds no task that builds and then type checks it.
 */
const NO_COMBINED_TASK = '';

/**
 What an import names when the matched form names no specifier, which no import form does.
 */
const NO_SPECIFIER = '';

/**
 A folder whose contents a build writes, named in a path as its own segment.
 */
const BUILT_FOLDER = 'dist';

/**
 Special path prefix of a relative import.
 */
const THIS_FOLDER = './';

/**
 Parent path prefix of a relative import.
 */
const PARENT_FOLDER = '../';

/**
 The length of one slash, which separates a package name from one of its subpaths.
 */
const SLASH_LENGTH = '/'.length;

/**
 Every import, re-export and dynamic import in a source file, with the specifier it names.

 @remarks
 A regex is right here: the input is one source file's text the caller has already read, the pattern holds no nested
 quantifier and so backtracks linearly, and nothing but this scan reads that text. The three forms a specifier reaches a
 file by are `from '<path>'`, `import('<path>')` and a bare `import '<path>'`.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one bounded source-file text, no nested quantifier, and the three import forms are named in the remarks above
const IMPORT_SPECIFIER = /\bfrom\s*(?<fromQuote>['"])(?<fromPath>[^'"]+)\k<fromQuote>|\bimport\s*\(\s*(?<dynamicQuote>['"])(?<dynamicPath>[^'"]+)\k<dynamicQuote>\s*\)|^\s*import\s*(?<bareQuote>['"])(?<barePath>[^'"]+)\k<bareQuote>/gmu;

/**
 Whether a path names a folder a build writes.

 @param path - a relative or an exported path

 @returns true when one of its segments is a built folder

 @example
 ```ts
 namesABuiltFolder('../dist/final/node/index.mjs'); // true
 ```
 */
export function namesABuiltFolder(path: string,): boolean {
  return path.split('/',)
    .includes(BUILT_FOLDER,);
}

/**
 Every string a declaration or an `exports` entry answers with, following conditional objects.

 @param value - an `exports` entry, a condition object, or an array of either

 @returns the paths it names, in the order written

 @example
 ```ts
 const paths = answeredPaths({ import: './dist/final/node/index.mjs', },); // ['./dist/final/node/index.mjs']
 ```
 */
export function answeredPaths(value: unknown,): readonly string[] {
  if ((typeof value) === 'string')
    return [value,];
  if (Array.isArray(value,))
    return value.flatMap(answeredPaths,);
  if (((typeof value) === 'object') && (value !== null))
    return Object.values(value,)
      .flatMap(answeredPaths,);
  return [];
}

/**
 What a package's `exports` answers one subpath with, which is what an import of the package's name resolves through.

 @param exportsField - the package's `exports`, as its declaration holds it

 @param subpath - `'.'` for the package itself, or `'./sub'` for one of its subpaths

 @returns the paths that subpath answers with, none when it answers none

 @example
 ```ts
 exportPathsOf({ exportsField: { './ts': './src/index.ts', }, subpath: './ts', },); // ['./src/index.ts']
 ```
 */
export function exportPathsOf({
  exportsField,
  subpath,
}: {
  readonly exportsField: unknown;
  readonly subpath: string;
},): readonly string[] {
  // A declaration may write `exports` as one path, which is the package itself and nothing else.
  if ((typeof exportsField) === 'string')
    return subpath === '.' ? [exportsField,] : [];
  if (((typeof exportsField) !== 'object') || (exportsField === null))
    return [];
  for (const [name, entry,] of Object.entries(exportsField,)) {
    if (name === subpath)
      return answeredPaths(entry,);
  }
  return [];
}

/**
 A package declaration's parsed content, or nothing when its text does not parse.

 @param text - the declaration's text

 @param declarationPath - repository-relative path of the declaration, or empty when the caller knows none

 @returns the parsed value, or `undefined`

 @example
 ```ts
 const parsed = parsedDeclaration({ text: '{"name":"@scope/pkg"}', declarationPath: 'package/a/b/package.json', });
 ```
 */
function parsedDeclaration({
  text,
  declarationPath,
}: {
  readonly text: string;
  readonly declarationPath: string;
},): unknown {
  // Both the filesystem reader and the in-memory package supply empty text for an absent declaration.
  // Direct imports of built files still need the source scan in builtFileReadBy.
  if (text === '')
    return undefined;
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    // A declaration that does not parse names no package and no exports, so no import of a name can read a built file.
    process.stderr
      .write(`daily-update: ${
        declarationPath === '' ? 'a package declaration' : `the package declaration ${declarationPath}`
      } did not parse, so no import of its name can read a built file: ${String(error,)}\n`,);
    return undefined;
  }
}

/**
 One field of a parsed declaration.

 @param declaration - the parsed declaration

 @param field - the field's name

 @returns the value, or `undefined` when the declaration holds none

 @example
 ```ts
 const name = fieldOf({ declaration: { name: '@scope/pkg', }, field: 'name', },); // '@scope/pkg'
 ```
 */
function fieldOf({
  declaration,
  field,
}: {
  readonly declaration: unknown;
  readonly field: string;
},): unknown {
  if (((typeof declaration) !== 'object') || (declaration === null))
    return undefined;
  for (const [name, value,] of Object.entries(declaration,)) {
    if (name === field)
      return value;
  }
  return undefined;
}

/**
 Every import form in one file's text.

 @param text - the file's text

 @returns the matches, in the order written

 @example
 ```ts
 const matches = importMatches("import { a, } from '../dist/a.mjs';");
 ```
 */
function importMatches(text: string,): readonly RegExpExecArray[] {
  return [...text.matchAll(IMPORT_SPECIFIER,)]
    .filter(function matched(match,): match is RegExpExecArray {
      return match !== null;
    },);
}

/**
 The specifier one import names.

 @param match - one match of {@link IMPORT_SPECIFIER}

 @returns the specifier, or `undefined` when the match names none

 @example
 ```ts
 const specifier = specifierOf({ ...match, },); // '../dist/final/node/index.mjs'
 ```
 */
function specifierOf(match: RegExpExecArray,): string {
  /**
   The groups the matched import form filled in.
   */
  const { groups, } = match;
  return groups?.fromPath
    ?? groups?.dynamicPath
    ?? groups?.barePath
    ?? NO_SPECIFIER;
}

/**
 Why a package's check reads a file only a build writes, or {@link NO_BUILT_FILE} when it reads none.

 @param declaration - text of the package's `package.json`

 @param declarationPath - repository-relative path of the declaration, or empty when the caller knows none

 @param sources - each of its TypeScript files, by repository-relative path

 @returns the file and the import that reads a built file, or nothing

 @example
 ```ts
 builtFileReadBy({ declaration: '', sources: [{ path: 'src/a.ts', text: "import x from '../dist/x.mjs';", },], });
 // 'src/a.ts imports ../dist/x.mjs, ...'
 ```
 */
export function builtFileReadBy({
  declaration,
  declarationPath = '',
  sources,
}: PackageSources,): string {
  /**
   The package's declaration, parsed once for its name and its exports.
   */
  const parsed = parsedDeclaration({
    text: declaration,
    declarationPath,
  },);
  /**
   The package's own name, which an import inside it can resolve through `exports` to a built file.
   */
  const name = fieldOf({
    declaration: parsed,
    field: 'name',
  },);
  /**
   That name as text, empty when the declaration holds none.
   */
  const packageName = (typeof name) === 'string' ? name : '';
  /**
   The package's `exports`, which every own-name import is resolved through.
   */
  const exportsField = fieldOf({
    declaration: parsed,
    field: 'exports',
  },);
  for (const source of sources) {
    /**
     The file's path, which a reason names.
     */
    const filePath = source.path;
    /**
     Every import form in this file.
     */
    const matches = importMatches(source.text,);
    for (const match of matches) {
      /**
       The specifier this import names.
       */
      const specifier = specifierOf(match,);
      if (specifier === NO_SPECIFIER)
        continue;
      if (specifier.startsWith(THIS_FOLDER,) || specifier.startsWith(PARENT_FOLDER,)) {
        if (namesABuiltFolder(specifier,))
          return `${filePath} imports ${specifier}, which only a build of the package writes`;
        continue;
      }
      if (packageName === '')
        continue;
      if ((specifier !== packageName) && (!specifier.startsWith(`${packageName}/`,)))
        continue;
      /**
       The subpath of `exports` this import resolves through.
       */
      const subpath = specifier === packageName
        ? '.'
        : `./${specifier.slice(packageName.length + SLASH_LENGTH,)}`;
      /**
       What that subpath answers with.
       */
      const answered = exportPathsOf({
        exportsField,
        subpath,
      },);
      if (answered.some(namesABuiltFolder,))
        return `${filePath} imports ${specifier}, which the package's own exports answer with a file only a build writes`;
    }
  }
  return NO_BUILT_FILE;
}

/**
 The checks, each with the build it runs first when its package's check reads a built file.

 The build task comes from the task listing (see `buildTaskOf`), and a package with no build task builds nothing, so its
 check is left as it is.

 @param checks - the checks, as the task listing discovered them

 @param tasks - the task listing, which says which package has a build task

 @param checkEffects - the outside world, read for each package's declaration and files

 @returns the checks, in the order given

 @example
 ```ts
 const withBuilds = await checksWithBuilds({ checks, tasks, checkEffects, },);
 ```
 */
export async function checksWithBuilds({
  checks,
  tasks,
  checkEffects,
}: {
  readonly checks: readonly PackageCheck[];
  readonly tasks: readonly ListedTask[];
  readonly checkEffects: CheckEffects;
},): Promise<readonly PackageCheck[]> {
  /**
   Every listed target by task name, which decides the build task and combined task of a package.
   */
  const byName = new Map(tasks.map(function named(task,) {
    return [
      task.name,
      task,
    ] as const;
  },),);
  /**
   The checks so far, each with its build where it needs one.
   */
  const withBuilds: PackageCheck[] = [];
  // One package is read at a time: a pass holds one package's source text, never every package's, because the whole
  // repository's TypeScript is more than the scope the update runs in can hold.
  for (const check of checks) {
    // Only a TypeScript check reads a package's built files: a Rust check compiles its own crate, so building a
    // TypeScript package's bundle would not change what it reads.
    withBuilds.push(check.kind === 'typescript'
      // oxlint-disable-next-line eslint/no-await-in-loop -- one package is read at a time on purpose: the whole repository's source text does not fit the scope's memory
      ? await buildDecisionOf({
        check,
        byName,
        checkEffects,
      },)
      : check,);
  }
  return withBuilds;
}

/**
 The check with the build it needs, or the check alone when its package has no build task or reads no built file.

 @param check - the check

 @param byName - every listed target by task name

 @param checkEffects - the outside world, read for the package's declaration and files

 @returns the check

 @example
 ```ts
 const check = await buildDecisionOf({ check, byName, checkEffects, },);
 ```
 */
function buildDecisionOf({
  check,
  byName,
  checkEffects,
}: {
  readonly check: PackageCheck;
  readonly byName: ReadonlyMap<string, ListedTask>;
  readonly checkEffects: CheckEffects;
},): Promise<PackageCheck> {
  /**
   The task that builds what this package's check reads, if it has one.
   */
  const task = buildTaskOf({
    package: check.package,
    tasks: byName,
  },);
  if (task === NO_BUILD_TASK)
    return Promise.resolve(check,);
  return readBuildOf({
    check,
    task,
    byName,
    checkEffects,
  },);
}

/**
 The combined task this check's package declares, or {@link NO_COMBINED_TASK} when its listing holds none.

 @param package - repository-relative package directory

 @param byName - every listed target by task name

 @returns the task name the package declares, or nothing

 @example
 ```ts
 combinedTaskOf({ package: 'package/a/b', byName, },); // 'buildAndLint:types'
 ```
 */
function combinedTaskOf({
  package: directory,
  byName,
}: {
  readonly package: string;
  readonly byName: ReadonlyMap<string, ListedTask>;
},): string {
  /**
   The name the combined task would have in this package's listing.
   */
  const name = `//${directory}:${BUILD_AND_LINT_TYPES_TASK}`;
  return byName.has(name,) ? BUILD_AND_LINT_TYPES_TASK : NO_COMBINED_TASK;
}

/**
 The check with the build it needs, read from its package's own files.

 @param check - the check

 @param task - name of the task that builds what the check reads

 @param byName - every listed target by task name, which says whether the package declares the combined task

 @param checkEffects - the outside world, read for the package's declaration and files

 @returns the check with its build, or the check alone when it reads no built file

 @example
 ```ts
 const check = await readBuildOf({ check, task: 'build', byName, checkEffects, },);
 ```
 */
async function readBuildOf({
  check,
  task,
  byName,
  checkEffects,
}: {
  readonly check: PackageCheck;
  readonly task: string;
  readonly byName: ReadonlyMap<string, ListedTask>;
  readonly checkEffects: CheckEffects;
},): Promise<PackageCheck> {
  /**
   Why the check reads a file that task writes, or nothing when it reads none.
   */
  const reason = builtFileReadBy(await checkEffects.readPackage(check.package,),);
  if (reason === NO_BUILT_FILE)
    return check;
  /**
   The task the package declares to run that build and then this check, or nothing when it declares none.
   */
  const combinedTask = combinedTaskOf({
    package: check.package,
    byName,
  },);
  return {
    ...check,
    build: {
      task,
      reason,
      ...(combinedTask === NO_COMBINED_TASK ? {} : { combinedTask, }),
    },
  };
}
