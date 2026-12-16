/**
 Holds every package whose unit tests read its own built copy to a task that builds before the tests run.

 A unit test imports its subject from the package's built output or its own package name, or spawns a path into that
 output (issues 1658 and 6637). The shared `test:unit` template builds nothing, and a child task that extends it cannot
 prepend a build to the inherited `run`; the ordering is declared as `depends` on the task that runs the unit files, and
 `package/config/pnpr` is the model. A package whose tests read only its sources (and a package with no build task)
 needs no build and is not held to this.

 The scan reads every active package's manifest, task file and unit test files, follows local relative imports, and
 reports the packages that reach their own build without a build dependency. Two controls keep the scan honest: it must
 find the model and the packages issue 6637 names, and it must stay silent about a package that ships its source.

 @module
 */

import {
  existsSync,
  statSync,
} from 'node:fs';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region The words, paths and types the scan reads

/**
 Repository root, because a test file runs with its package folder as the working directory.
 */
const REPOSITORY_ROOT: string = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Folders a unit test scan never descends into: dependencies and build products.
 */
const SKIPPED_FOLDERS = ['**/node_modules/**', '**/dist/**', '**/bundle/**',] as const;

/**
 Build output root that always counts as a package's own artifact.
 */
const ARTIFACT_PREFIX = 'dist';

/**
 Bundle output root some plugins commit rather than gitignore; its shipping folder comes from the manifest.
 */
const BUNDLE_PREFIX = 'bundle';

/**
 Source target prefix discarded from shipping directories, so an import of source is not mistaken for an artifact.
 */
const SOURCE_PREFIX = 'src/';

/**
 Suffixes naming TypeScript source; a target ending in one outside a build folder is source, not a build product.
 */
const SOURCE_SUFFIXES = ['.ts', '.tsx', '.mts', '.cts',] as const;

/**
 Subpath that serves a package's TypeScript source, which is not its built copy.
 */
const SOURCE_SUBPATH = '/ts';

/**
 The words that introduce a module specifier.
 */
const SPECIFIER_KEYWORDS = new Set(['import', 'from', 'require',],);

/**
 The characters that open and close a quoted string.
 */
const QUOTES = new Set(['\'', '"',],);

/**
 Task whose scheduling the guard owns.
 */
const UNIT_TEST_TASK = 'test:unit';

/**
 The task a package without `test:unit` runs its per-category unit files from.
 */
const TEST_TASK = 'test';

/**
 Segment that names a build task, so `build`, `build:js:node` and another package's `:build` all count.
 */
const BUILD_TASK_SEGMENT = 'build';

/**
 The empty string, standing for a missing value where this scan keeps no nullish union.
 */
const NO_VALUE = '';

/**
 The model package the issue cites and the scan must find as a reader.
 */
const MODEL_DIST_READER = 'package/config/pnpr';

/**
 Packages issue 6637 names, which the scan must find as readers.
 */
const ISSUE_DIST_READERS = ['package/toml-edit/core', 'package/logger/core',] as const;

/**
 A package that builds font binaries while its unit tests read its shipped source; the scan must stay silent about it.
 */
const SOURCE_READING_PACKAGE = 'package/typeface/aquaticat';

/**
 One quoted token read from a source file.
 */
type ParsedSource = {
  /** Module specifiers the file names. */
  readonly specifiers: readonly string[];
  /** Every string value the file holds. */
  readonly strings: readonly string[];
};

/**
 Shipping targets a package manifest names, reduced to the folders that hold build products.
 */
type ManifestFacts = {
  /** The package's name, for a bare own-name import. */
  readonly name: string;
  /** Folders a build product lives in, relative to the package root. */
  readonly artifactDirs: readonly string[];
  /** The package's `exports` value, when it declares one. */
  readonly exports: unknown;
  /** The package's `main` value, when it declares one. */
  readonly main: string;
};

/**
 One package task table and its lines.
 */
type TaskTable = {
  /** The table header, trimmed. */
  readonly header: string;
  /** The lines under the header, up to the next table. */
  readonly body: readonly string[];
};

/**
 What the scan found for one package.
 */
type PackageScan = {
  /** Repository-relative package folder. */
  readonly path: string;
  /** Unit test files whose import graph reaches the package's own build output. */
  readonly readerFiles: readonly string[];
  /** Whether the package declares any build task. */
  readonly hasBuildTask: boolean;
  /** The task that runs its unit files, or {@link NO_VALUE} when the package declares none. */
  readonly unitTask: string;
  /** The names that task's `depends` entry names. */
  readonly dependencies: readonly string[];
};

//endregion

//region Reading a source file without a regex or a parser

/**
 Whether a character continues an identifier.

 @param character - one character of source

 @returns true for a letter, digit, underscore or dollar

 @example
 ```ts
 isIdentifierPart('a'); // true
 ```
 */
function isIdentifierPart(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '$');
}

/**
 Whether a character is whitespace this scan steps over.

 @param character - one character of source

 @returns true for a space, tab, carriage return or newline

 @example
 ```ts
 isWhitespace('\n'); // true
 ```
 */
function isWhitespace(character: string,): boolean {
  return (character === ' ') || (character === '\t') || (character === '\n') || (character === '\r');
}

/**
 Reads the quoted string that opens at an index.

 @param text - the source text
 @param openIndex - index of the opening quote

 @returns the string value and the index after the closing quote

 @example
 ```ts
 readString({ text: "'a'", openIndex: 0 }); // { value: 'a', next: 3 }
 ```
 */
function readString({
  text,
  openIndex,
}: {
  readonly text: string;
  readonly openIndex: number;
},): { readonly value: string; readonly next: number } {
  const quote = text[openIndex] ?? '';
  const state = { value: '', index: openIndex + 1, };
  while ((state.index < text.length) && (text[state.index] !== quote)) {
    if (text[state.index] === '\\') {
      state.value += text[state.index + 1] ?? '';
      state.index += 2;
      continue;
    }
    state.value += text[state.index] ?? '';
    state.index += 1;
  }
  return { value: state.value, next: state.index + 1, };
}

/**
 Reads a template literal's static text, noting whether it interpolates a value.

 @param text - the source text
 @param openIndex - index of the opening backtick

 @returns the template's text, whether it interpolates, and the index after the closing backtick

 @example
 ```ts
 readTemplate({ text: '`x`', openIndex: 0 });
 ```
 */
function readTemplate({
  text,
  openIndex,
}: {
  readonly text: string;
  readonly openIndex: number;
},): { readonly value: string; readonly interpolates: boolean; readonly next: number } {
  const state = { value: '', interpolates: false, index: openIndex + 1, };
  while ((state.index < text.length) && (text[state.index] !== '`')) {
    if (text[state.index] === '\\') {
      state.value += text[state.index + 1] ?? '';
      state.index += 2;
      continue;
    }
    if ((text[state.index] === '$') && (text[state.index + 1] === '{')) {
      state.interpolates = true;
      state.index += 2;
      continue;
    }
    state.value += text[state.index] ?? '';
    state.index += 1;
  }
  return { value: state.value, interpolates: state.interpolates, next: state.index + 1, };
}

/**
 The module specifiers and string values in one source file.

 Comments and string bodies are not read as code: a fixture that writes `import ... from '...'` as text is not a module
 import. A specifier is recorded only when a specifier keyword is the last token before its string.

 @param text - the source text

 @returns every module specifier and every string value

 @example
 ```ts
 tokenise("import { a } from '../dist/index.mjs'").specifiers;
 ```
 */
function tokenise(text: string,): ParsedSource {
  const specifiers: string[] = [];
  const strings: string[] = [];
  const state = { index: 0, lastKeyword: NO_VALUE, afterDot: false, };
  while (state.index < text.length) {
    const character = text[state.index] ?? '';
    if (isWhitespace(character,)) {
      state.index += 1;
      continue;
    }
    if ((character === '/') && (text[state.index + 1] === '/')) {
      while ((state.index < text.length) && (text[state.index] !== '\n')) state.index += 1;
      continue;
    }
    if ((character === '/') && (text[state.index + 1] === '*')) {
      const close = text.indexOf('*/', state.index + 2,);
      state.index = (close === (-1)) ? text.length : close + 2;
      continue;
    }
    if (QUOTES.has(character,)) {
      const read = readString({ text, openIndex: state.index, },);
      strings.push(read.value,);
      if ((state.lastKeyword !== NO_VALUE) && (!state.afterDot)) specifiers.push(read.value,);
      state.index = read.next;
      state.lastKeyword = NO_VALUE;
      state.afterDot = false;
      continue;
    }
    if (character === '`') {
      const read = readTemplate({ text, openIndex: state.index, },);
      strings.push(read.value,);
      if ((state.lastKeyword !== NO_VALUE) && (!state.afterDot) && (!read.interpolates)) {
        specifiers.push(read.value,);
      }
      state.index = read.next;
      state.lastKeyword = NO_VALUE;
      state.afterDot = false;
      continue;
    }
    if (isIdentifierPart(character,)) {
      const word = { value: '', };
      while ((state.index < text.length) && isIdentifierPart(text[state.index] ?? '',)) {
        word.value += text[state.index] ?? '';
        state.index += 1;
      }
      state.lastKeyword = ((!state.afterDot) && SPECIFIER_KEYWORDS.has(word.value,)) ? word.value : NO_VALUE;
      state.afterDot = false;
      continue;
    }
    if (character === '.') {
      state.afterDot = true;
      state.lastKeyword = NO_VALUE;
      state.index += 1;
      continue;
    }
    if (character === '(') {
      // A dynamic import or require keeps its keyword across the parenthesis.
      state.index += 1;
      state.afterDot = false;
      continue;
    }
    state.lastKeyword = NO_VALUE;
    state.afterDot = false;
    state.index += 1;
  }
  return { specifiers: [...new Set(specifiers,),], strings: [...new Set(strings,),], };
}

//endregion

//region Reading manifests and paths

/**
 The first string target inside an `exports` value, following nested conditions and alternatives.

 @param value - an `exports` target or condition table

 @returns the first string target, or {@link NO_VALUE} when none exists

 @example
 ```ts
 firstStringTarget({ default: './dist/final/index.mjs' });
 ```
 */
function firstStringTarget(value: unknown,): string {
  if ((typeof value) === 'string') return value;
  if (Array.isArray(value,)) {
    for (const item of value) {
      const found = firstStringTarget(item,);
      if (found !== NO_VALUE) return found;
    }
    return NO_VALUE;
  }
  if ((value !== null) && ((typeof value) === 'object')) {
    for (const item of Object.values(value,)) {
      const found = firstStringTarget(item,);
      if (found !== NO_VALUE) return found;
    }
  }
  return NO_VALUE;
}

/**
 Every string target in an `exports` value except the source subpaths.

 @param value - an `exports` value

 @returns every shipping target it names

 @example
 ```ts
 shippingTargets('./dist/final/node/index.mjs');
 ```
 */
function shippingTargets(value: unknown,): readonly string[] {
  if ((typeof value) === 'string') return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOf(item,) {
      return shippingTargets(item,);
    },);
  }
  if ((value !== null) && ((typeof value) === 'object')) {
    return Object.entries(value,).flatMap(function targetsOfEntry([key, target,],) {
      if ((key === './ts') || key.startsWith('./ts/',)) return [];
      return shippingTargets(target,);
    },);
  }
  return [];
}

/**
 The target an `exports` table answers for a subpath.

 @param exportsField - the manifest's `exports` value
 @param subpath - `.` for the package name, or `./sub` for a subpath

 @returns the target string, or {@link NO_VALUE} when the subpath is not exported

 @example
 ```ts
 exportTargetFor({ exportsField: { '.': './dist/index.mjs' }, subpath: '.' });
 ```
 */
function exportTargetFor({
  exportsField,
  subpath,
}: {
  readonly exportsField: unknown;
  readonly subpath: string;
},): string {
  if ((typeof exportsField) === 'string') return subpath === '.' ? exportsField : NO_VALUE;
  if ((exportsField === null) || ((typeof exportsField) !== 'object') || Array.isArray(exportsField,)) {
    return NO_VALUE;
  }
  const entries = Object.entries(exportsField,);
  const conditionalAtRoot = entries.every(function lacksSubpathKey([key,],) {
    return !key.startsWith('.',);
  },);
  if (conditionalAtRoot) return subpath === '.' ? firstStringTarget(exportsField,) : NO_VALUE;
  for (const [key, target,] of entries) {
    if (key === subpath) return firstStringTarget(target,);
  }
  return NO_VALUE;
}

/**
 Whether a manifest target names source rather than a build product.

 @param target - a target string from `exports`, `main`, `module` or `bin`

 @returns true when the target is source

 @example
 ```ts
 isSourceTarget('./src/index.ts'); // true
 ```
 */
function isSourceTarget(target: string,): boolean {
  if (target === NO_VALUE) return true;
  const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
  if (cleaned.startsWith(SOURCE_PREFIX,)) return true;
  if (cleaned.startsWith(`${ARTIFACT_PREFIX}/`,) || cleaned.startsWith(`${BUNDLE_PREFIX}/`,)) return false;
  return SOURCE_SUFFIXES.some(function endsWithSource(suffix,) {
    return cleaned.endsWith(suffix,);
  },);
}

/**
 The manifest facts the scan reads: package name, shipping folders and own-name resolution.

 @param manifest - the parsed `package.json`

 @returns the facts

 @example
 ```ts
 manifestFacts({ name: '@scope/x' });
 ```
 */
function manifestFacts(manifest: Record<string, unknown>,): ManifestFacts {
  const { exports: exportsValue, main: mainValue, module: moduleValue, bin: binValue, name: nameValue, } = manifest;
  const targets: string[] = [];
  for (const value of [mainValue, moduleValue, binValue,]) {
    if ((typeof value) === 'string') targets.push(value,);
    if ((value !== null) && ((typeof value) === 'object')) {
      for (const entry of Object.values(value,)) {
        if ((typeof entry) === 'string') targets.push(entry,);
      }
    }
  }
  targets.push(...shippingTargets(exportsValue,),);
  const dirs = new Set<string>();
  for (const target of targets) {
    if (isSourceTarget(target,)) continue;
    const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
    const slash = cleaned.lastIndexOf('/',);
    const dir = (slash === (-1)) ? cleaned : cleaned.slice(0, slash,);
    // A bare dist root is never an artifact folder: one font asset there would make all of dist an artifact.
    if ((dir !== NO_VALUE) && (dir !== ARTIFACT_PREFIX)) dirs.add(dir,);
  }
  return {
    name: (typeof nameValue) === 'string' ? nameValue : NO_VALUE,
    artifactDirs: [...dirs,],
    exports: exportsValue,
    main: (typeof mainValue) === 'string' ? mainValue : NO_VALUE,
  };
}

/**
 Resolves a relative specifier against the file that holds it.

 @param file - repository-relative path of the importing file
 @param specifier - the relative specifier

 @returns the repository-relative path the specifier names

 @example
 ```ts
 resolveRelative({ file: 'package/a/b/src/x.ts', specifier: '../dist/y.mjs' });
 ```
 */
function resolveRelative({
  file,
  specifier,
}: {
  readonly file: string;
  readonly specifier: string;
},): string {
  const segments = file.split('/',).slice(0, -1,);
  for (const part of specifier.split('/',)) {
    if ((part === '') || (part === '.')) continue;
    if (part === '..') segments.pop();
    else segments.push(part,);
  }
  return segments.join('/',);
}

/**
 Whether a path sits inside a folder.

 @param path - the path to test
 @param folder - the folder that holds it

 @returns true when path equals folder or is below it

 @example
 ```ts
 isUnder({ path: 'a/b/c', folder: 'a/b' }); // true
 ```
 */
function isUnder({ path, folder, }: { readonly path: string; readonly folder: string; },): boolean {
  return (path === folder) || path.startsWith(`${folder}/`,);
}

/**
 Whether a repository-relative path is a package's own build output.

 @param packagePath - repository-relative package folder
 @param target - repository-relative path
 @param facts - the package's shipping folders

 @returns true when target is under the package's `dist` or a shipping folder

 @example
 ```ts
 isArtifactPath({ packagePath: 'package/a/b', target: 'package/a/b/dist/x.mjs', facts });
 ```
 */
function isArtifactPath({
  packagePath,
  target,
  facts,
}: {
  readonly packagePath: string;
  readonly target: string;
  readonly facts: ManifestFacts;
},): boolean {
  if (!target.startsWith(`${packagePath}/`,)) return false;
  const rest = target.slice(packagePath.length + 1,);
  if ((rest === ARTIFACT_PREFIX) || rest.startsWith(`${ARTIFACT_PREFIX}/`,)) return true;
  return facts.artifactDirs.some(function isInArtifactDir(dir,) {
    return isUnder({ path: rest, folder: dir, },);
  },);
}

/**
 The existing local TypeScript module a relative import names, when there is one.

 @param repositoryRelativePath - path derived from the specifier

 @returns the resolved repository-relative file, or {@link NO_VALUE}

 @example
 ```ts
 localFileOf('package/a/b/src/helper');
 ```
 */
function localFileOf(repositoryRelativePath: string,): string {
  const candidates = [
    repositoryRelativePath,
    `${repositoryRelativePath}.ts`,
    `${repositoryRelativePath}.mjs`,
    `${repositoryRelativePath}/index.ts`,
    `${repositoryRelativePath}/index.mjs`,
  ];
  for (const candidate of candidates) {
    const absolute = join(REPOSITORY_ROOT, candidate,);
    if (existsSync(absolute,) && statSync(absolute,).isFile()) return candidate;
  }
  return NO_VALUE;
}

//endregion

//region Reading task tables and the repository

/**
 The sections of one `mise.toml`, each header with the lines under it.

 @param text - the file's text

 @returns every section in file order

 @example
 ```ts
 taskTablesOf('[tasks.build]\nrun = "x"\n');
 ```
 */
function taskTablesOf(text: string,): readonly TaskTable[] {
  const tables: TaskTable[] = [];
  const state = { header: '', body: [] as string[], };
  for (const line of text.split('\n',)) {
    const trimmed = line.trim();
    const opensTable = trimmed.startsWith('[',) && trimmed.endsWith(']',);
    if (opensTable) {
      if (state.header !== NO_VALUE) tables.push({ header: state.header, body: state.body, },);
      state.header = trimmed;
      state.body = [];
      continue;
    }
    if (state.header !== NO_VALUE) state.body.push(line,);
  }
  if (state.header !== NO_VALUE) tables.push({ header: state.header, body: state.body, },);
  return tables;
}

/**
 The quoted names a `depends` entry names in a task table.

 @param body - the task table's lines

 @returns the dependency names, empty when the table declares none

 @example
 ```ts
 dependencyNamesOf(['depends = ["build"]']);
 ```
 */
function dependencyNamesOf(body: readonly string[],): readonly string[] {
  const names: string[] = [];
  const state = { reading: false, };
  for (const line of body) {
    const trimmed = line.trim();
    if ((!state.reading) && trimmed.startsWith('depends',)) state.reading = true;
    if (!state.reading) continue;
    const parts = trimmed.split('"',);
    for (let index = 1; index < parts.length; index += 2) {
      const name = parts[index];
      if (name !== undefined) names.push(name,);
    }
    if (trimmed.includes(']',)) break;
  }
  return names;
}

/**
 The task table with one of its accepted headers.

 @param tables - the file's task tables
 @param headers - the accepted header spellings

 @returns the matching table, or {@link NO_VALUE} in its header

 @example
 ```ts
 tableWithHeader({ tables, headers: ['[tasks.test]'] });
 ```
 */
function tableWithHeader({
  tables,
  headers,
}: {
  readonly tables: readonly TaskTable[];
  readonly headers: readonly string[];
},): TaskTable {
  const found = tables.find(function hasHeader(table,) {
    return headers.includes(table.header,);
  },);
  return found ?? { header: NO_VALUE, body: [], };
}

/**
 Whether a package declares any build task.

 @param tables - the file's task tables

 @returns true for a `build` or `build:*` task table

 @example
 ```ts
 declaresBuildTask(taskTablesOf(text));
 ```
 */
function declaresBuildTask(tables: readonly TaskTable[],): boolean {
  return tables.some(function isBuildHeader(table,) {
    if (table.header === '[tasks.build]') return true;
    return table.header.startsWith('[tasks."build:',) || table.header.startsWith('[tasks.build:',);
  },);
}

/**
 Whether a dependency name reaches a build task.

 @param name - one dependency task name

 @returns true when a `:`-separated segment is `build`

 @example
 ```ts
 namesBuildTask('//package/a/b:build:js:node'); // true
 ```
 */
function namesBuildTask(name: string,): boolean {
  return name.split(':',).some(function isBuildSegment(segment,) {
    return segment === BUILD_TASK_SEGMENT;
  },);
}

/**
 Every unit test file of one package, excluding dependencies and build products.

 @param packagePath - repository-relative package folder

 @returns package-relative unit test file paths

 @example
 ```ts
 const files = await unitTestFiles('package/logger/core');
 ```
 */
async function unitTestFiles(packagePath: string,): Promise<readonly string[]> {
  return Array.fromAsync(glob('**/*.unit.test.ts', {
    cwd: join(REPOSITORY_ROOT, packagePath,),
    exclude: [...SKIPPED_FOLDERS,],
  },),);
}

/**
 The unit test files of one package whose import graph reaches the package's own build output.

 @param packagePath - repository-relative package folder
 @param facts - the package's manifest facts

 @returns repository-relative reader files, sorted

 @example
 ```ts
 const readers = await readerFilesOf({ packagePath: 'package/config/pnpr', facts });
 ```
 */
async function readerFilesOf({
  packagePath,
  facts,
}: {
  readonly packagePath: string;
  readonly facts: ManifestFacts;
},): Promise<readonly string[]> {
  const frontier = [...await unitTestFiles(packagePath,),];
  const seen = new Set(frontier,);
  const readers = new Set<string>();
  return drainReaders({ packagePath, facts, frontier, seen, readers, },);
}

/**
 Reads one wave of files and returns the local modules they import that the scan has not read yet.

 @param packagePath - repository-relative package folder
 @param facts - the package's manifest facts
 @param frontier - package-relative files to read in this wave
 @param seen - files already queued
 @param readers - reader files found so far

 @returns the reader files when the frontier is empty, or the next wave's readers

 @example
 ```ts
 await drainReaders({ packagePath, facts, frontier, seen, readers });
 ```
 */
async function drainReaders({
  packagePath,
  facts,
  frontier,
  seen,
  readers,
}: {
  readonly packagePath: string;
  readonly facts: ManifestFacts;
  readonly frontier: readonly string[];
  readonly seen: Set<string>;
  readonly readers: Set<string>;
},): Promise<readonly string[]> {
  if (frontier.length === 0) return [...readers,].toSorted();
  const nextFiles: string[] = [];
  const inspected = await Promise.all(frontier.map(async function inspectFile(relativeFile,) {
    const file = `${packagePath}/${relativeFile}`;
    const text = await readFile(join(REPOSITORY_ROOT, file,), 'utf8',);
    const parsed = tokenise(text,);
    const state = { readsBuild: false, locals: [] as string[], };
    for (const value of parsed.strings) {
      if ((value === NO_VALUE) || value.includes('\n',)) continue;
      const artifact = value.startsWith('./',) || value.startsWith('../',)
        ? isArtifactPath({
          packagePath,
          target: resolveRelative({ file, specifier: value, },),
          facts,
        },)
        : (value.startsWith(`${packagePath}/`,) && isArtifactPath({ packagePath, target: value, facts, },));
      if (artifact) state.readsBuild = true;
    }
    for (const specifier of parsed.specifiers) {
      if (specifier.startsWith('./',) || specifier.startsWith('../',)) {
        const resolved = resolveRelative({ file, specifier, },);
        if (isArtifactPath({ packagePath, target: resolved, facts, },)) {
          state.readsBuild = true;
        } else {
          const local = localFileOf(resolved,);
          if ((local !== NO_VALUE) && local.endsWith('.ts',) && (!seen.has(local,))) {
            state.locals.push(local,);
          }
        }
        continue;
      }
      const matchesName = (specifier === facts.name) || specifier.startsWith(`${facts.name}/`,);
      if ((facts.name === NO_VALUE) || (!matchesName)) continue;
      const subpath = (specifier === facts.name) ? '.' : `.${specifier.slice(facts.name.length,)}`;
      if ((subpath === SOURCE_SUBPATH) || subpath.startsWith(`${SOURCE_SUBPATH}/`,)) {
        const rest = specifier.slice(facts.name.length + SOURCE_SUBPATH.length + 1,);
        const local = localFileOf(`${packagePath}/src/${(rest === NO_VALUE) ? 'index' : rest}`,);
        if ((local !== NO_VALUE) && (!seen.has(local,))) state.locals.push(local,);
        continue;
      }
      const target = exportTargetFor({ exportsField: facts.exports, subpath, },)
        || ((subpath === '.') ? facts.main : NO_VALUE);
      if (isSourceTarget(target,)) {
        if (target !== NO_VALUE) {
          const stripped = target.startsWith('./',) ? target.slice(2,) : target;
          const local = localFileOf(`${packagePath}/${stripped}`,);
          if ((local !== NO_VALUE) && (!seen.has(local,))) state.locals.push(local,);
        }
      } else {
        state.readsBuild = true;
      }
    }
    return { file, readsBuild: state.readsBuild, locals: state.locals, };
  },),);
  for (const result of inspected) {
    if (result.readsBuild) readers.add(result.file,);
    for (const local of result.locals) {
      if (!seen.has(local,)) {
        seen.add(local,);
        nextFiles.push(local.slice(packagePath.length + 1,),);
      }
    }
  }
  return drainReaders({ packagePath, facts, frontier: nextFiles, seen, readers, },);
}

/**
 One unit task's name and body for a package that declares either.

 @param tables - the file's task tables

 @returns the task name, {@link NO_VALUE} when absent, and its body lines

 @example
 ```ts
 const unitTask = unitTaskOf(tables);
 ```
 */
function unitTaskOf(tables: readonly TaskTable[],): { readonly unitTask: string; readonly body: readonly string[] } {
  const unitTable = tableWithHeader({ tables, headers: ['[tasks."test:unit"]', '[tasks.test:unit]',], },);
  if (unitTable.header !== NO_VALUE) return { unitTask: UNIT_TEST_TASK, body: unitTable.body, };
  const testTable = tableWithHeader({ tables, headers: ['[tasks.test]', '[tasks."test"]',], },);
  if (testTable.header !== NO_VALUE) return { unitTask: TEST_TASK, body: testTable.body, };
  return { unitTask: NO_VALUE, body: [], };
}

/**
 Scans every active package for one that runs unit tests against its own build without a build dependency.

 @returns every package's scan, sorted by path

 @example
 ```ts
 const scans = await scanPackages();
 ```
 */
async function scanPackages(): Promise<readonly PackageScan[]> {
  const manifests = await Array.fromAsync(glob('package/*/*/mise.toml', { cwd: REPOSITORY_ROOT, },),);
  const packagePaths = manifests.map(function packageOf(manifestPath,) {
    return manifestPath.slice(0, -'/mise.toml'.length,);
  },).toSorted();
  return Promise.all(packagePaths.map(async function scanPackage(path,) {
    const taskText = await readFile(join(REPOSITORY_ROOT, path, 'mise.toml',), 'utf8',);
    const tables = taskTablesOf(taskText,);
    const hasBuildTask = declaresBuildTask(tables,);
    const selected = unitTaskOf(tables,);
    const manifestPath = join(REPOSITORY_ROOT, path, 'package.json',);
    const manifest = existsSync(manifestPath,)
      ? JSON.parse(await readFile(manifestPath, 'utf8',),) as Record<string, unknown>
      : {};
    const facts = manifestFacts(manifest,);
    const readerFiles = hasBuildTask ? await readerFilesOf({ packagePath: path, facts, },) : [];
    return {
      path,
      readerFiles,
      hasBuildTask,
      unitTask: selected.unitTask,
      dependencies: dependencyNamesOf(selected.body,),
    } satisfies PackageScan;
  },),);
}

//endregion

//region The scan and its checks

/**
 One line naming a package that reads its own build without declaring a build dependency.

 @param scan - the offending package

 @returns a line naming the package, its task and its first reader file

 @example
 ```ts
 const line = offenderLineOf(scan);
 ```
 */
function offenderLineOf(scan: PackageScan,): string {
  const task = scan.unitTask === NO_VALUE ? 'no unit test task' : scan.unitTask;
  return `${scan.path} (${String(scan.readerFiles.length,)} reader files, first ${scan.readerFiles[0] ?? scan.path}): `
    + `${task} depends on nothing naming build`;
}

/**
 One line naming a package's build-reading unit tests.

 @param scan - the package whose build is read

 @returns a line naming the package, its task and its first reader file

 @example
 ```ts
 const line = readerLineOf(scan);
 ```
 */
function readerLineOf(scan: PackageScan,): string {
  return `${scan.path} (${String(scan.readerFiles.length,)} reader files, first ${scan.readerFiles[0] ?? scan.path})`;
}

const scans = await scanPackages();
const buildPackages = scans.filter(function hasBuild(scan,) {
  return scan.hasBuildTask;
},);
const readerPackages = buildPackages.filter(function readsBuild(scan,) {
  return scan.readerFiles.length > 0;
},);
const offenders = readerPackages.filter(function lacksBuild(scan,) {
  return !scan.dependencies.some(namesBuildTask,);
},);
const offenderLines = offenders.map(offenderLineOf,);
const readerPaths = readerPackages.map(function pathOf(scan,) {
  return scan.path;
},);
const sourceReadingPaths = buildPackages
  .filter(function readsOnlySource(scan,) {
    return scan.readerFiles.length === 0;
  },)
  .map(function pathOf(scan,) {
    return scan.path;
  },);

await describe({
  name: 'package unit tests that read the built copy',
  children: [
    it({
      name: 'every package whose unit tests reach its own build declares a build dependency on the task that runs them',
      fn: async () => {
        expect(offenderLines,).toEqual([],);
      },
    },),
    it({
      name: `the scan finds the model package ${MODEL_DIST_READER}`,
      fn: async () => {
        expect(readerPaths,).toContain(MODEL_DIST_READER,);
      },
    },),
    it({
      name: 'the scan finds both packages issue 6637 names',
      fn: async () => {
        for (const packagePath of ISSUE_DIST_READERS) {
          expect(readerPaths,).toContain(packagePath,);
        }
      },
    },),
    it({
      name: `the scan stays silent about ${SOURCE_READING_PACKAGE}, whose unit tests read the source it ships`,
      fn: async () => {
        expect(sourceReadingPaths,).toContain(SOURCE_READING_PACKAGE,);
      },
    },),
    it({
      name: 'the scan reports the reader files of each package it finds',
      fn: async () => {
        for (const scan of readerPackages) {
          expect(readerLineOf(scan,),).toContain(scan.path,);
        }
      },
    },),
  ],
},);

//endregion
