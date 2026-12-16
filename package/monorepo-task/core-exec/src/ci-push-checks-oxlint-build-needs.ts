/**
 What the Oxlint package check has to build before it lints a package: only the output its linted TypeScript imports.

 Oxlint's type-aware rules read the TypeScript project of a package, including the unit tests that import the package's
 built files and the workspace packages a source file imports through a package's own export map. A package whose
 sources reach neither its own built output nor a dependency's built output is linted from its sources alone.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only. It reads
 TypeScript import specifiers with a small linear scanner rather than a parser so a fresh checkout needs no dependency.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

//region The answer a package's imports give

/**
 What one package's linted TypeScript imports need built before the linter can judge it.

 `ownOutput` is true when a source file imports a path this package's build writes, or a generated source module the
 checkout has never written. `dependencyFolders` names the workspace packages whose built export map target a source
 imports.
 */
export type OxlintBuildNeeds = {
  /**
   Whether this package's own build output or generated source is imported.
   */
  readonly ownOutput: boolean;
  /**
   Whether a relative import names a module the checkout does not hold, which a build step writes first.
   */
  readonly generatedSource: boolean;
  /**
   Repository-relative folders of workspace packages whose built export target is imported.
   */
  readonly dependencyFolders: readonly string[];
};

/**
 What a package with no import of built output needs.

 @returns the empty need
 */
function noBuildNeeds(): OxlintBuildNeeds {
  return {
    ownOutput: false,
    generatedSource: false,
    dependencyFolders: [],
  };
}

//endregion The answer a package's imports give

//region Reading TypeScript import specifiers

/**
 The extensions this scanner reads as TypeScript sources, which are the extensions oxlint lints.
 */
const TYPESCRIPT_EXTENSIONS: readonly string[] = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
];

/**
 Folders under a package that hold no linted source: installed dependencies, build output, and ignored scratch or
 generated folders.
 */
const SKIPPED_FOLDERS: ReadonlySet<string> = new Set([
  'node_modules',
  'dist',
  'bundle',
  '.cache',
  'uses',
]);

/**
 The token after which a `/` starts a regular expression literal rather than division, so a quote inside a pattern is
 not read as a string delimiter.
 */
const REGEX_PREDECESSOR_TOKENS: ReadonlySet<string> = new Set([
  '',
  '(',
  '[',
  '{',
  ',',
  ';',
  ':',
  '=',
  '!',
  '?',
  '&',
  '|',
  '+',
  '-',
  '*',
  '%',
  '^',
  '~',
  '<',
  '>',
  'return',
  'case',
  'throw',
  'typeof',
  'void',
  'delete',
  'in',
  'of',
  'new',
  '=>',
]);

/**
 Whether a character can start or continue a JavaScript identifier.
 */
function isIdentifierCharacter({ character, }: { readonly character: string; },): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '$');
}

/**
 What one character scan found, used to track the token before `from`, `import` or `import(`.
 */
type ScanState = {
  /**
   The last significant token: an identifier word or a punctuation character.
   */
  lastToken: string;
  /**
   The significant token before {@link lastToken}, which tells `import(` from a call named import.
   */
  tokenBeforeLast: string;
  /**
   Whether the scanner is inside a template literal rather than code.
   */
  inTemplate: boolean;
  /**
   The brace depths at which a template `${` expression returns to its template literal.
   */
  readonly templateReturnDepths: number[];
  /**
   Nesting depth of `{}` currently open in code.
   */
  braceDepth: number;
  /**
   What the scan has collected.
   */
  readonly specifiers: string[];
};

/**
 Records one significant token, shifting the previous ones.
 */
function noteToken({
  state,
  token,
}: {
  readonly state: ScanState;
  readonly token: string
},): void {
  state.tokenBeforeLast = state.lastToken;
  state.lastToken = token;
}

/**
 Records a string literal when the tokens before it make it an import specifier.
 */
function noteString({
  state,
  text,
}: {
  readonly state: ScanState;
  readonly text: string;
},): void {
  if ((state.lastToken === 'from')
    || (state.lastToken === 'import')
    || ((state.lastToken === '(') && (state.tokenBeforeLast === 'import'))) {
    state.specifiers
      .push(text,);
  }
  noteToken({
    state,
    token: '<string>',
  },);
}

/**
 The string or template literal text from a quote, advancing the cursor past its closing quote.

 @param text - the whole file text
 
 @param start - index of the opening quote
 
 @param quote - the quote character or a backtick

 @returns the literal text and the index after the closing quote
 */
function literalTextAt({
  text,
  start,
  quote,
}: {
  readonly text: string;
  readonly start: number;
  readonly quote: string;
},): {
  readonly value: string;
  readonly next: number
} {
  /**
   Characters collected before any escape, raw because specifiers carry no escapes worth decoding.
   */
  const pieces: string[] = [];
  for (let index = start + 1; index < text.length; index += 1) {
    /**
     The character at the cursor.
     */
    const character = text[index] ?? '';
    if (character === '\\') {
      pieces.push(text[index + 1] ?? '',);
      index += 1;
      continue;
    }
    if (character === quote) {
      return {
        value: pieces.join('',),
        next: index + 1,
      };
    }
    pieces.push(character,);
  }
  return {
    value: pieces.join('',),
    next: text.length,
  };
}

/**
 Skips a regular expression literal, returning the index after its closing slash.

 @param text - the whole file text
 
 @param start - index of the opening slash

 @returns the index after the closing slash and its flags
 */
function regexEndAt({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number
},): number {
  /**
   Whether the scan is inside a character class, where `/` does not close the pattern.
   */
  let inClass = false;
  for (let index = start + 1; index < text.length; index += 1) {
    /**
     The character at the cursor.
     */
    const character = text[index] ?? '';
    if (character === '\\') {
      index += 1;
      continue;
    }
    if (character === '[') {
      inClass = true;
      continue;
    }
    if (character === ']') {
      inClass = false;
      continue;
    }
    if ((character === '/') && (!inClass)) return index + 1;
    if ((character === '\n') && (!inClass)) return index;
  }
  return text.length;
}

/**
 Reads every import specifier of one TypeScript source, skipping comments, strings and template literals.

 @param text - one TypeScript file's text

 @returns each specifier the file imports, in source order

 @example
 ```ts
 importSpecifiersOf({ text: `import { a } from './a.ts';\n` }); // ['./a.ts']
 ```
 */
export function importSpecifiersOf({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The scanner's mutable state.
   */
  const state: ScanState = {
    lastToken: '',
    tokenBeforeLast: '',
    inTemplate: false,
    templateReturnDepths: [],
    braceDepth: 0,
    specifiers: [],
  };
  /**
   Cursor over the file text.
   */
  let index = 0;
  while (index < text.length) {
    /**
     The character at the cursor.
     */
    const character = text[index] ?? '';
    if (state.inTemplate) {
      if (character === '\\') {
        index += 2;
        continue;
      }
      if (character === '`') {
        state.inTemplate = false;
        index += 1;
        continue;
      }
      if ((character === '$') && (text[index + 1] === '{')) {
        state.templateReturnDepths
          .push(state.braceDepth,);
        state.braceDepth += 1;
        state.inTemplate = false;
        index += 2;
        continue;
      }
      index += 1;
      continue;
    }
    if (isIdentifierCharacter({
      character,
    },)) {
      /**
       The whole identifier word starting at the cursor.
       */
      let end = index + 1;
      while ((end < text.length) && isIdentifierCharacter({ character: text[end] ?? '', },)) end += 1;
      noteToken({
        state,
        token: text.slice(
          index,
          end,
        ),
      },);
      index = end;
      continue;
    }
    if ((character === '/') && (text[index + 1] === '/')) {
      /**
       End of the line comment, or of the file.
       */
      const lineEnd = text.indexOf(
        '\n',
        index + 2,
      );
      index = lineEnd === (-1) ? text.length : lineEnd + 1;
      continue;
    }
    if ((character === '/') && (text[index + 1] === '*')) {
      /**
       End of the block comment, or of the file.
       */
      const blockEnd = text.indexOf(
        '*/',
        index + 2,
      );
      index = blockEnd === (-1) ? text.length : blockEnd + 2;
      continue;
    }
    if ((character === '\'')
      || (character === '"'))
      {
      /**
       The literal read from this quote and the cursor after its closing quote.
       */
      const literal = literalTextAt({
        text,
        start: index,
        quote: character,
      },);
      noteString({
        state,
        text: literal.value,
      },);
      index = literal.next;
      continue;
    }
    if (character === '`') {
      state.inTemplate = true;
      index += 1;
      continue;
    }
    if ((character === '/')
      && REGEX_PREDECESSOR_TOKENS.has(state.lastToken,))
      {
      index = regexEndAt({
        text,
        start: index,
      },);
      noteToken({
        state,
        token: '<regex>',
      },);
      continue;
    }
    if (character === '{') {
      state.braceDepth += 1;
      noteToken({
        state,
        token: '{',
      },);
      index += 1;
      continue;
    }
    if (character === '}') {
      state.braceDepth -= 1;
      noteToken({
        state,
        token: '}',
      },);
      if (state.templateReturnDepths
        .at(-1,)
        === state.braceDepth) {
        state.templateReturnDepths
          .pop();
        state.inTemplate = true;
      }
      index += 1;
      continue;
    }
    if ((character === '=') && (text[index + 1] === '>')) {
      noteToken({
        state,
        token: '=>',
      },);
      index += 2;
      continue;
    }
    if ((character === ' ')
      || (character === '\t')
      || (character === '\n')
      || (character === '\r'))
      {
      index += 1;
      continue;
    }
    noteToken({
      state,
      token: character,
    },);
    index += 1;
  }
  return state.specifiers;
}

//endregion Reading TypeScript import specifiers

//region Reading workspace package manifests

/**
 What one workspace package's manifest exposes to an importer.
 */
type WorkspacePackage = {
  /**
   Declared package name.
   */
  readonly name: string;
  /**
   Repository-relative package folder with forward slashes.
   */
  readonly folder: string;
  /**
   The manifest as a parsed value.
   */
  readonly manifest: Readonly<Record<string, unknown>>;
};

/**
 Cached workspace packages by checkout root, so one check run reads each manifest once.

 A test or a check creates its fixture under a folder of its own, so the cache never sees a manifest change.
 */
const workspaceCache = new Map<string, readonly WorkspacePackage[]>();

/**
 Whether a parsed JSON value is an object with named fields.
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Reads one folder's entries, treating a folder that does not exist as empty.

 @param path - the folder to list

 @returns its entries, empty when it cannot be read
 */
async function folderEntriesOf({ path, }: { readonly path: string; },): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      path,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return [];
  }
}

/**
 Reads one file's text, treating a missing file as empty.

 @param path - the file to read

 @returns the text, empty when it cannot be read
 */
async function textIfPresent({ path, }: { readonly path: string; },): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return '';
  }
}

/**
 The workspace packages of one checkout, read from `package/<category>/<name>/package.json`.

 @param cwd - the checkout root

 @returns the packages, in folder order
 */
async function workspacePackagesOf({ cwd, }: { readonly cwd: string; },): Promise<readonly WorkspacePackage[]> {
  /**
   The packages already read for this checkout root.
   */
  const cached = workspaceCache.get(cwd,);
  if (cached !== undefined) return cached;
  /**
   Every package folder found so far.
   */
  const packages: WorkspacePackage[] = [];
  /**
   The categories under `package/`.
   */
  const categories = await folderEntriesOf({ path: join(
    cwd,
    'package',
  ), },);
  for (const category of categories) {
    if (!category.isDirectory()) continue;
    /**
     The packages under this category.
     */
    const entries = await folderEntriesOf({ path: join(
      cwd,
      'package',
      category.name,
    ), },);
    for (const entry of entries) {
      if (!entry.isDirectory()) continue;
      /**
       The package folder relative to the checkout, with forward slashes.
       */
      const folder = `package/${category.name}/${entry.name}`;
      /**
       The manifest text, empty when the folder is not a package.
       */
      const text = await textIfPresent({ path: join(
        cwd,
        folder,
        'package.json',
      ), },);
      if (text === '') continue;
      /**
       The parsed manifest, when it is JSON.
       */
      let manifest: unknown;
      try {
        manifest = JSON.parse(text,);
      }
      catch (error) {
        if (!Error.isError(error,)) throw error;
        continue;
      }
      if (!isRecord(manifest,)) continue;
      /**
       The name the manifest declares, when it declares one.
       */
      const {name} = manifest;
      if ((typeof name) !== 'string') continue;
      packages.push({
        name,
        folder,
        manifest,
      },);
    }
  }
  packages.sort(function byFolder(
    left,
    right
  ) {
    return left.folder
      .localeCompare(right.folder,);
  },);
  workspaceCache.set(
    cwd,
    packages,
  );
  return packages;
}

/**
 The target paths one export map value finally resolves to, preferring a `types` condition when one is declared.

 @param value - an `exports` entry or its condition object

 @returns each target path the value names
 */
function preferredTargetsOf(value: unknown,): readonly string[] {
  if ((typeof value) === 'string') return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOfArrayItem(item,) {
      return preferredTargetsOf(item,);
    },);
  }
  if (!isRecord(value,)) return [];
  if ('types' in value) return preferredTargetsOf(value.types,);
  if ('default' in value) return preferredTargetsOf(value.default,);
  return Object.values(value,)
    .flatMap(function targetsOfCondition(condition,) {
      return preferredTargetsOf(condition,);
    },);
}

/**
 The export targets a manifest publishes for one import subpath, preferring its type targets.

 @param manifest - the dependency's parsed manifest
 
 @param subpath - `.` for the package root, or `./...`

 @returns each target path, empty when the manifest publishes nothing for the subpath
 */
function exportTargetsOf({
  manifest,
  subpath,
}: {
  readonly manifest: Readonly<Record<string, unknown>>;
  readonly subpath: string;
},): readonly string[] {
  /**
   The manifest's `exports` field, absent on packages that publish with `main` or `types` only.
   */
  const exportsField = manifest.exports;
  if ((typeof exportsField) === 'string') {
    return subpath === '.' ? [exportsField,] : [];
  }
  if (Array.isArray(exportsField,)) {
    return subpath === '.' ? preferredTargetsOf(exportsField,) : [];
  }
  if (isRecord(exportsField,)) {
    /**
     Whether the export map is a subpath map rather than a root condition object.
     */
    const hasSubpathKeys = Object.keys(exportsField,)
      .some(function isSubpathKey(key,) {
        return key.startsWith('.',);
      },);
    if (hasSubpathKeys) {
      /**
       The entry this subpath names, or nothing.
       */
      const entry = exportsField[subpath];
      return entry === undefined ? [] : preferredTargetsOf(entry,);
    }
    return subpath === '.' ? preferredTargetsOf(exportsField,) : [];
  }
  if (subpath !== '.') return [];
  if (manifest.types !== undefined) return preferredTargetsOf(manifest.types,);
  if (manifest.main !== undefined) return preferredTargetsOf(manifest.main,);
  if (manifest.module !== undefined) return preferredTargetsOf(manifest.module,);
  return [];
}

/**
 Whether one published target path names built output rather than source.

 @param target - a target path from an export map
 */
function isBuiltTarget({ target, }: { readonly target: string; },): boolean {
  /**
   The target with separators normalized for the test.
   */
  const normalized = target.replaceAll(
    '\\',
    '/',
  );
  return normalized.startsWith('./dist/',)
    || normalized.startsWith('dist/',)
    || normalized.includes('/dist/',);
}

//endregion Reading workspace package manifests

//region Resolving one import specifier

/**
 Whether a path exists as a file.
 */
async function isFile({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    /**
     The path's metadata when it exists.
     */
    const stats = await stat(path,);
    return stats.isFile();
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    return false;
  }
}

/**
 Whether a module path resolves to a file, trying the usual TypeScript extension and folder index candidates.

 @param path - absolute path without a query or hash

 @returns whether any candidate exists
 */
async function moduleExists({ path, }: { readonly path: string; },): Promise<boolean> {
  /**
   The TypeScript source candidates for an emitted JavaScript extension, which TypeScript ESM imports spell with `.js`.
   */
  const emittedExtensionSource = path.endsWith('.js',)
    ? [
      '.ts',
      '.tsx',
      '.mts',
      '.cts',
    ].map(function sourceForJs(extension,) {
      return `${path.slice(
        0,
        -'.js'.length
      )}${extension}`;
    },)
    : path.endsWith('.mjs',)
      ? [`${path.slice(
        0,
        -'.mjs'.length
      )}.mts`,]
      : path.endsWith('.cjs',)
        ? [`${path.slice(
          0,
          -'.cjs'.length
        )}.cts`,]
        : [];
  /**
   The candidates a TypeScript import resolves to.
   */
  const candidates = [
    path,
    ...emittedExtensionSource,
    `${path}.ts`,
    `${path}.tsx`,
    `${path}.mts`,
    `${path}.cts`,
    join(
      path,
      'index.ts',
    ),
  ];
  for (const candidate of candidates)
    if (await isFile({ path: candidate, },)) return true;
  return false;
}

/**
 Resolves one relative import specifier against its file and updates the need.

 @param specifier - the relative import specifier

 @param file - the absolute importing file path

 @param folderAbs - the package's absolute folder

 @param cwd - the checkout root

 @param packages - the workspace packages whose manifests resolve bare imports

 @param need - the need accumulated while scanning imports
 */
async function noteRelativeImport({
  specifier,
  file,
  folderAbs,
  cwd,
  packages,
  need,
}: {
  readonly specifier: string;
  readonly file: string;
  readonly folderAbs: string;
  readonly cwd: string;
  readonly packages: readonly WorkspacePackage[];
  readonly need: {
    ownOutput: boolean;
    generatedSource: boolean;
    readonly dependencyFolders: Set<string>;
  };
},): Promise<void> {
  /**
   The absolute target path the specifier names.
   */
  const target = resolve(
    dirname(file,),
    specifier,
  );
  /**
   The path from the package folder to the target.
   */
  const fromPackage = relative(
    folderAbs,
    target,
  );
  if ((fromPackage !== '..')
    && (!fromPackage.startsWith(`..${sep}`,)))
    {
    if ((fromPackage === 'dist') || fromPackage.startsWith(`dist${sep}`,)) {
      need.ownOutput = true;
      return;
    }
    if (await moduleExists({ path: target, },)) return;
    // A relative import that names no file the checkout holds is a generated source a build writes first.
    need.generatedSource = true;
    return;
  }
  /**
   The repository-relative target path with forward slashes.
   */
  const repositoryRelative = relative(
    cwd,
    target,
  )
    .split(sep,)
    .join('/',);
  for (const workspacePackage of packages) {
    if (!repositoryRelative.startsWith(`${workspacePackage.folder}/`,)) continue;
    /**
     The target path from that dependency's folder.
     */
    const fromDependency = repositoryRelative.slice(workspacePackage.folder
      .length
      + 1,);
    if ((fromDependency === 'dist') || fromDependency.startsWith('dist/',)) {
      need.dependencyFolders
        .add(workspacePackage.folder,);
    }
    break;
  }
}

/**
 Resolves one bare workspace import specifier and updates the need when its published target is built output.

 @param specifier - the bare import specifier

 @param folder - the importing package's repository-relative folder

 @param packages - the workspace packages whose manifests resolve bare imports

 @param need - the need accumulated while scanning imports
 */
function noteBareImport({
  specifier,
  folder,
  packages,
  need,
}: {
  readonly specifier: string;
  readonly folder: string;
  readonly packages: readonly WorkspacePackage[];
  readonly need: {
    ownOutput: boolean;
    generatedSource: boolean;
    readonly dependencyFolders: Set<string>;
  };
},): void {
  /**
   The package part of a bare specifier: `@scope/name` or `name`.
   */
  const parts = specifier.split('/',);
  /**
   How many leading path parts form the package name.
   */
  const namePartCount = specifier.startsWith('@',) ? 2 : 1;
  if (parts.length < namePartCount) return;
  /**
   The workspace package name the specifier starts with.
   */
  const name = parts.slice(
    0,
    namePartCount,
  )
    .join('/',);
  /**
   The workspace package the name belongs to, when any.
   */
  const dependency = packages.find(function nameMatches(entry,) {
    return entry.name === name;
  },);
  if (dependency === undefined) return;
  /**
   The subpath the specifier names, as an export map key.
   */
  const rest = parts.slice(namePartCount,)
    .join('/',);
  /**
   The subpath key in the package's export map.
   */
  const subpath = rest === '' ? '.' : `./${rest}`;
  /**
   Targets the package publishes for the subpath.
   */
  const targets = exportTargetsOf({
    manifest: dependency.manifest,
    subpath,
  },);
  if (!targets.some(function isBuilt(target,) {
    return isBuiltTarget({ target, },);
  },)) return;
  if (dependency.folder === folder) {
    need.ownOutput = true;
    return;
  }
  need.dependencyFolders
    .add(dependency.folder,);
}

//endregion Resolving one import specifier

//region Computing what a package's lint needs

/**
 Lists the TypeScript files under one package that oxlint reads, skipping output and dependency folders.

 @param folderAbs - the package's absolute folder

 @returns each file path
 */
async function typescriptFilesOf({ folderAbs, }: { readonly folderAbs: string; },): Promise<readonly string[]> {
  /**
   Files collected so far.
   */
  const files: string[] = [];
  /**
   Folders still to walk.
   */
  const pending: string[] = [folderAbs,];
  while (pending.length > 0) {
    /**
     The folder at the top of the work stack.
     */
    const current = pending.pop();
    if (current === undefined) break;
    /**
     Its entries, empty when it cannot be read.
     */
    const entries = await folderEntriesOf({ path: current, },);
    for (const entry of entries) {
      if (entry.isSymbolicLink()) continue;
      if (entry.isDirectory()) {
        if (SKIPPED_FOLDERS.has(entry.name,)) continue;
        pending.push(join(
          current,
          entry.name,
        ),);
        continue;
      }
      if (!entry.isFile()) continue;
      if (!TYPESCRIPT_EXTENSIONS.some(function isTypeScript(extension,) {
        return entry.name
          .endsWith(extension,);
      },)) continue;
      files.push(join(
        current,
        entry.name,
      ),);
    }
  }
  files.sort(function byPath(
    left,
    right
  ) {
    return left.localeCompare(right,);
  },);
  return files;
}

/**
 Computes what one package's linted TypeScript imports need built before oxlint can judge it.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns what to build, empty when the package is linted from its sources
 */
export async function oxlintBuildNeeds({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<OxlintBuildNeeds> {
  /**
   The package's absolute folder.
   */
  const folderAbs = join(
    cwd,
    folder,
  );
  /**
   TypeScript files the package holds, empty when the folder is absent.
   */
  const files = await typescriptFilesOf({ folderAbs, },);
  if (files.length === 0) return noBuildNeeds();
  /**
   The workspace packages whose manifests resolve bare imports.
   */
  const packages = await workspacePackagesOf({ cwd, },);
  /**
   The need accumulated while scanning imports.
   */
  const need: {
    ownOutput: boolean;
    generatedSource: boolean;
    readonly dependencyFolders: Set<string>;
  } = {
    ownOutput: false,
    generatedSource: false,
    dependencyFolders: new Set<string>(),
  };
  for (const file of files) {
    /**
     The file's text, empty when it cannot be read.
     */
    const text = await textIfPresent({ path: file, },);
    if (text === '') continue;
    for (const specifier of importSpecifiersOf({ text, },)) {
      if (specifier.startsWith('.',)) {
        await noteRelativeImport({
          specifier,
          file,
          folderAbs,
          cwd,
          packages,
          need,
        },);
        continue;
      }
      noteBareImport({
        specifier,
        folder,
        packages,
        need,
      },);
    }
  }
  return {
    ownOutput: need.ownOutput,
    generatedSource: need.generatedSource,
    dependencyFolders: [...need.dependencyFolders,].toSorted(function byFolder(
      left,
      right
    ) {
      return left.localeCompare(right,);
    },),
  };
}

/**
 Whether one package's lint needs its own build output or generated source.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns whether the package's own build is needed
 */
export async function packageNeedsOwnBuild({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<boolean> {
  /**
   What the package's imports need.
   */
  const needs = await oxlintBuildNeeds({
    folder,
    cwd,
  },);
  return needs.ownOutput || needs.generatedSource;
}

/**
 The workspace package folders whose built output one package's linted imports read.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns the dependency folders, ordered
 */
export async function dependencyBuildFolders({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<readonly string[]> {
  /**
   What the package's imports need.
   */
  const needs = await oxlintBuildNeeds({
    folder,
    cwd,
  },);
  return needs.dependencyFolders;
}

//endregion Computing what a package's lint needs
