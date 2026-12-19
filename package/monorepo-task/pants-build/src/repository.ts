/**
 Reading the repository's mise task files and planning every generated BUILD file.

 @module
 */

/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-returns-check -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-immediate-mutation -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */

import {
  type Dirent,
  existsSync,
  lstatSync,
  readFileSync,
  readdirSync,
  statSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  planTask,
} from './plan.ts';
import {
  sandboxConfigFor,
} from './sandbox.ts';
import {
  collectBinaries,
} from './collect-binaries.ts';
import {
  renderPackageBuild,
  renderRootBuild,
} from './render.ts';
import {
  activePackages,
  readToml,
  tasksOf,
} from './toml.ts';
import {
  NOT_A_GIT_CHECKOUT,
  type TrackedPaths,
  trackedPathKind,
  trackedPathsOf,
} from './tracked-files.ts';
import type {
  PackageInfo,
  RepositoryTasks,
  TaskDefinition,
  TaskLookup,
  TaskPlacement,
  TaskPlan,
  TomlTable,
} from './types.ts';

//region Repository generation

/**
 Locate the repository root from a starting directory.

 @param start - absolute directory inside the repository

 @returns absolute repository root

 @example
 ```ts
 findRepositoryRoot('/repo/package/logger/core');
 ```
 */
export function findRepositoryRoot(start: string): string {
  /**
   Current value computed for this task.
   */
  const current = resolve(start,);
  if (existsSync(join(
    current,
    'pants.toml',
  ),) && existsSync(join(
    current,
    'mise.toml',
  ),)) {
    return current;
  }
  /**
   Parent value computed for this task.
   */
  const parent = dirname(current,);
  return parent === current ? current : findRepositoryRoot(parent,);
}

/**
 Generation output for one repository root.
 */
export type Generation = {
  /**
   Files keyed by repository-relative path.
   */
  readonly files: ReadonlyMap<string, string>;
  /**
   Notices naming every restricted or unsupported task.
   */
  readonly notices: readonly string[];
  /**
   Counts of tasks and emitted targets.
   */
  readonly counts: {
    readonly tasks: number;
    readonly emitted: number;
    readonly unsupported: number;
    readonly rootTasks: number;
    readonly rootEmitted: number;
  };
  /**
   Plans by package and task name, for tests and reports.
   */
  readonly packagePlans: ReadonlyMap<string, TaskPlan>;
  /**
   Planned root tasks.
   */
  readonly rootPlans: ReadonlyMap<string, TaskPlan>;
  /**
   Package metadata keyed by repository-relative package path.
   */
  readonly packageInfo: ReadonlyMap<string, PackageInfo>;
};

/**
 Package entries excluded from workspace invalidation.
 */
const IGNORED_PACKAGE_ENTRIES = new Set([
  'BUILD',
  'build',
  'bundle',
  'node_modules',
  'dist',
  'target',
]);

/**
 Retired package task mirror file name, kept out of target sources and invalidation lists.
 */
const RETIRED_PACKAGE_TASK_FILE = /^task[.]ts$/u;

/**
 Tell whether one Git ignore file names a path relative to its own folder.

 @param ignorePath - absolute Git ignore file path

 @param relativePath - path written relative to that ignore file's folder

 @returns true when a line names the path with or without edge slashes
 */
function ignoreFileNamesPath({
  ignorePath,
  relativePath,
}: {
  readonly ignorePath: string;
  readonly relativePath: string;
},): boolean {
  if (!existsSync(ignorePath,)) {
    return false;
  }
  /**
   Text the ignore file holds.
   */
  const text = readFileSync(
    ignorePath,
    'utf8',
  );
  /**
   Lines the ignore file holds.
   */
  const lines = text.split('\n',);
  /**
   Spellings that name the path in a Git ignore file.
   */
  const spellings = new Set([
    relativePath,
    `/${relativePath}`,
    `${relativePath}/`,
    `/${relativePath}/`,
  ],);
  return lines.some(function namesPath(line: string,) {
    return spellings.has(line.trim(),);
  },);
}

/**
 Tell whether a package or the root Git ignore file names its generated source folder.

 @param repoRoot - repository root

 @param packagePath - repository-relative package path

 @returns true when `src/generated` is gitignored for the package
 */
function packageIgnoresGeneratedSources({
  repoRoot,
  packagePath,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
},): boolean {
  /**
   Package ignore file path.
   */
  const packageIgnorePath = join(
    repoRoot,
    packagePath,
    '.gitignore',
  );
  /**
   Root ignore file path.
   */
  const rootIgnorePath = join(
    repoRoot,
    '.gitignore',
  );
  return ignoreFileNamesPath({
    ignorePath: packageIgnorePath,
    relativePath: 'src/generated',
  },) || ignoreFileNamesPath({
    ignorePath: rootIgnorePath,
    relativePath: `${packagePath}/src/generated`,
  },);
}

/**
 List one package's top-level tracked entries as invalidation globs.

 @param repoRoot - repository root

 @param packagePath - package path relative to root

 @param excludedOutputs - declared outputs to leave out

 @param trackedPaths - tracked paths from Git, or null outside a Git checkout

 @returns entry list with directories ending in `/**`
 */
function invalidationEntries({
  repoRoot,
  packagePath,
  excludedOutputs = [],
  trackedPaths,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
  readonly excludedOutputs?: readonly string[];
  readonly trackedPaths: TrackedPaths;
},): string[] {
  /**
   Collected values in output order.
   */
  const out: string[] = [];
  if (trackedPaths !== NOT_A_GIT_CHECKOUT) {
    /**
     Top-level names of tracked files in the package.
     */
    const names = new Set<string>();
    /**
     Top-level names that are directories in the tracked tree.
     */
    const directories = new Set<string>();
    /**
     Repository-relative prefix of the package.
     */
    const prefix = `${packagePath}/`;
    for (const path of trackedPaths) {
      if (!path.startsWith(prefix,)) {
        continue;
      }
      /**
       Package-relative path of the tracked file.
       */
      const rest = path.slice(prefix.length,);
      if (RETIRED_PACKAGE_TASK_FILE.test(rest,))
        continue;
      /**
       First slash separating top-level name from the rest of the path.
       */
      const slash = rest.indexOf('/',);
      if (slash === (-1)) {
        names.add(rest,);
        continue;
      }
      /**
       Top-level directory name.
       */
      const name = rest.slice(
        0,
        slash,
      );
      names.add(name,);
      directories.add(name,);
    }
    for (const name of [...names].toSorted()) {
      if (IGNORED_PACKAGE_ENTRIES.has(name,) || name.startsWith('.',)
        || excludedOutputs.includes(name,)) {
        continue;
      }
      out.push(directories.has(name,) ? `${name}/**` : name,);
    }
    return out;
  }
  /**
   Value of packageRoot.
   */
  const packageRoot = join(
    repoRoot,
    packagePath,
  );
  if (!existsSync(packageRoot,)) {
    return [];
  }
  for (const name of readdirSync(packageRoot,)
    .toSorted()) {
    if (IGNORED_PACKAGE_ENTRIES.has(name,)
      || name.startsWith('.',)
      || excludedOutputs.includes(name,)
      || RETIRED_PACKAGE_TASK_FILE.test(name,)) {
      continue;
    }
    /**
     Value of absolute.
     */
    const absolute = join(
      packageRoot,
      name,
    );
    try {
      if (statSync(absolute,)
        .isDirectory()) {
        out.push(`${name}/**`,);
      }
      else {
        out.push(name,);
      }
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
        throw error;
      }
    }
  }
  return out;
}


/**
 List local Cargo path dependency packages of one Cargo package.

 @param repoRoot - repository root

 @param packagePath - repository-relative package path

 @param known - package paths present in this repository

 @returns repository-relative dependency package paths
 */
function cargoPathDependencies({
  repoRoot,
  packagePath,
  known,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
  readonly known: ReadonlySet<string>;
},): string[] {
  /**
   Absolute Cargo manifest path.
   */
  const manifestPath = join(
    repoRoot,
    packagePath,
    'Cargo.toml',
  );
  if (!existsSync(manifestPath)) {
    return [];
  }
  /**
   Parsed Cargo manifest.
   */
  const document: unknown = readToml(manifestPath,);
  /**
   Pending manifest values to inspect.
   */
  const stack: unknown[] = [document,];
  /**
   Dependency package paths found.
   */
  const found = new Set<string>();
  while (stack.length > 0) {
    /**
     Current manifest value.
     */
    const current = stack.pop();
    if ((current === null) || ((typeof current) !== 'object')) {
      continue;
    }
    if (Array.isArray(current,)) {
      for (const item of current) {
        stack.push(item,);
      }
      continue;
    }
    for (const [key, value] of Object.entries(current,)) {
      if ((key === 'path') && ((typeof value) === 'string')) {
        /**
         Resolved dependency package path relative to the repository.
         */
        const target = relative(
          repoRoot,
          resolve(
            repoRoot,
            packagePath,
            value,
          ),
        );
        if ((target !== packagePath) && known.has(target,)) {
          found.add(target,);
        }
        continue;
      }
      if ((value !== null) && ((typeof value) === 'object')) {
        stack.push(value,);
      }
    }
  }
  return [...found].toSorted();
}

/**
 Whether a manifest path names the package's dist folder.

 @param value - manifest key or value

 @returns true when the text names dist
 */
function namesDistPath(value: unknown,): boolean {
  if ((typeof value) !== 'string') {
    return false;
  }
  return (value === 'dist')
    || value.startsWith('dist/')
    || (value === './dist')
    || value.startsWith('./dist/');
}

/**
 Whether package.json names dist in its files list or exports map.

 @param manifest - parsed package.json fields

 @returns true when the package publishes a dist folder
 */
function manifestNamesDist(manifest: {
  readonly files?: unknown;
  readonly exports?: unknown
},): boolean {
  /**
   Values still to inspect for a dist path.
   */
  const stack: unknown[] = [
    manifest.files,
    manifest.exports,
  ];
  while (stack.length > 0) {
    /**
     Current manifest value.
     */
    const current = stack.pop();
    if ((typeof current) === 'string') {
      if (namesDistPath(current,)) {
        return true;
      }
      continue;
    }
    if ((current === null) || ((typeof current) !== 'object')) {
      continue;
    }
    if (Array.isArray(current,)) {
      for (const item of current) {
        stack.push(item,);
      }
      continue;
    }
    for (const [key, value] of Object.entries(current,)) {
      if (namesDistPath(key,)) {
        return true;
      }
      if (namesDistPath(value,)) {
        return true;
      }
      stack.push(value,);
    }
  }
  return false;
}

/**
 Source file extensions scanned for external inputs and host commands.
 */
const SCANNED_SOURCE_EXTENSIONS = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.jsx',
  '.mjs',
  '.cjs',
  '.rs',
  '.kt',
  '.kts',
  '.py',
  '.sh',
];

/**
 Largest source file read while scanning for external inputs and host commands.
 */
const MAX_SCANNED_FILE_BYTES = 1_000_000;

/**
 Longest upper-case environment variable name kept from source scans.
 */
const MAX_ENV_NAME_LENGTH = 48;

/**
 Directories not walked while scanning package sources.
 */
const SCANNED_SKIPPED_DIRECTORIES = new Set([
  'node_modules',
  'dist',
  'target',
  'build',
  'coverage',
  '.git',
  '.cache',
  'bundle',
  'LICENSES',
  'doc',
  'docs',
]);

/**
 Scan one package's tracked source files for external repository inputs,
 host programs called through child_process, and relative imports.

 @param repoRoot - repository root

 @param packagePath - repository-relative package path

 @param trackedPaths - tracked paths from Git, or null outside a Git checkout

 @returns external inputs and each file's commands and imports
 */
function scanPackageSources({
  repoRoot,
  packagePath,
  trackedPaths,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
  readonly trackedPaths: TrackedPaths;
},): {
  readonly externalInputs: readonly string[];
  readonly sourceScriptFiles: Readonly<Record<string, {
    readonly commands: readonly string[];
    readonly imports: readonly string[];
  }>>;
  readonly envNames: readonly string[];
} {
  /**
   Repository-relative files or globs outside the package.
   */
  const externalInputs = new Set<string>();
  /**
   Child process program names and relative imports of each package-relative source file.
   */
  const sourceScriptFiles: Record<string, {
    commands: string[];
    imports: string[];
  }> = {};
  /**
   Upper-case environment variable names read by package sources.
   */
  const envNames = new Set<string>();
  /**
   Source files to scan, each with its package-relative name and repository-relative path.
   */
  const sourceFiles: {
    readonly absolute: string;
    readonly name: string;
    readonly relativePath: string;
  }[] = [];
  if (trackedPaths !== NOT_A_GIT_CHECKOUT) {
    /**
     Repository-relative prefix of the package.
     */
    const prefix = `${packagePath}/`;
    for (const trackedPath of trackedPaths) {
      if (!trackedPath.startsWith(prefix,)) {
        continue;
      }
      /**
       Package-relative path of the tracked file.
       */
      const rest = trackedPath.slice(prefix.length,);
      /**
       Path segments after the package directory.
       */
      const segments = rest.split('/',);
      /**
       File name of the tracked source.
       */
      const name = segments.at(-1,)
        ?? '';
      /**
       Directory segments between the package and the source file.
       */
      const directorySegments = segments.slice(
        0,
        -1,
      );
      if (directorySegments.some(function skippedDirectory(segment: string,) {
        return SCANNED_SKIPPED_DIRECTORIES.has(segment,) || segment.startsWith('.',);
      },)) {
        continue;
      }
      if (!SCANNED_SOURCE_EXTENSIONS.some(function extensionMatches(extension: string,) {
        return name.endsWith(extension,);
      },)) {
        continue;
      }
      /**
       Absolute path of the tracked source file.
       */
      const absolute = join(
        repoRoot,
        trackedPath,
      );
      try {
        if (lstatSync(absolute,)
          .isSymbolicLink()) {
          continue;
        }
      }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
          continue;
        }
        continue;
      }
      sourceFiles.push({
        absolute,
        name,
        relativePath: trackedPath,
      },);
    }
  }
  else {
    /**
     Directories still to scan.
     */
    const stack: string[] = [
      join(
        repoRoot,
        packagePath,
      ),
    ];
    while (stack.length > 0) {
      /**
       Directory being read.
       */
      const directory = stack.pop();
      if (directory === undefined) {
        continue;
      }
      /**
       Entries of the directory.
       */
      let entries: Dirent[] = [];
      try {
        entries = readdirSync(
          directory,
          { withFileTypes: true, },
        );
      }
      catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
          continue;
        }
        continue;
      }
      for (const entry of entries) {
        if (entry.isSymbolicLink()) {
          continue;
        }
        /**
         Absolute path of the entry.
         */
        const absolute = join(
          directory,
          entry.name,
        );
        if (entry.isDirectory()) {
          if (SCANNED_SKIPPED_DIRECTORIES.has(entry.name,)
            || entry.name
              .startsWith('.',)) {
            continue;
          }
          stack.push(absolute,);
          continue;
        }
        if ((!entry.isFile()) || (!SCANNED_SOURCE_EXTENSIONS.some(function extensionMatches(extension: string,) {
          return entry.name
            .endsWith(extension,);
        },))) {
          continue;
        }
        sourceFiles.push({
          absolute,
          name: entry.name,
          relativePath: relative(
            repoRoot,
            absolute,
          )
            .replaceAll(
            '\\',
            '/',
            ),
        },);
      }
    }
  }
  for (const sourceFile of sourceFiles) {
    /**
     Absolute path of the source file.
     */
    const { absolute, } = sourceFile;
    /**
     Repository-relative path of the source file.
     */
    const { relativePath, } = sourceFile;
    /**
     Whether this source file is a test or a test fixture.
     */
    const isTestFile = /\.(?:unit\.test|browser\.test|e2e\.test|test)\./u.test(sourceFile.name,)
      || relativePath.includes('/tests/',)
      || relativePath.includes('/test-fixture/',);
    /**
     Source text.
     */
    let text = '';
    try {
      text = readFileSync(
        absolute,
        'utf8',
      );
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
        continue;
      }
      continue;
    }
    if (text.length > MAX_SCANNED_FILE_BYTES) {
      continue;
    }
    for (const match of text.matchAll(/(?<quote>['"`])(?<body>[^'"`\n]+)\k<quote>/gu,)) {
      /**
       Raw literal text.
       */
      let candidate = (match.groups
        ?.body
        ?? '').trim();
      /**
       Index of an interpolation cut.
       */
      const interpolation = candidate.indexOf('${',);
      if (interpolation !== (-1)) {
        /**
         Literal prefix before the interpolation.
         */
        const prefix = candidate.slice(
          0,
          interpolation,
        );
        if (!prefix.endsWith('/',)) {
          continue;
        }
        candidate = prefix;
      }
      if (candidate.startsWith('./',)) {
        candidate = candidate.slice(2,);
      }
      if ((candidate === '') || candidate.startsWith('/',)
        || candidate.startsWith('..',)
        || (candidate.startsWith('.',) && (!candidate.startsWith('.github/',)))) {
        continue;
      }
      if (/[\s\\:?<>|,()]/u.test(candidate,)) {
        continue;
      }
      /**
       Whether this literal names one of the repository inputs packages
       read outside their own folder.
       */
      const sharedInput = candidate.startsWith('.github/',)
        || candidate.startsWith('package/test-fixture/',)
        || (candidate === 'package/*/*/package.json');
      if (!sharedInput) {
        continue;
      }
      if (candidate.startsWith(`${packagePath}/`) || (candidate === packagePath)) {
        continue;
      }
      if (candidate.includes('*',)) {
        /**
         Literal directory prefix before the first glob wildcard.
         */
        const prefix = candidate.slice(
          0,
          candidate.indexOf('*',),
        );
        /**
         Directory checked for the wildcard's fixed prefix.
         */
        const prefixDirectory = prefix.endsWith('/',) ? prefix.slice(
          0,
          -1,
        ) : prefix;
        if ((prefixDirectory === '') || (trackedPathKind({
          repoRoot,
          relativePath: prefixDirectory,
          trackedPaths,
        },) === 'absent')) {
          continue;
        }
        externalInputs.add(candidate,);
        continue;
      }
      /**
       Candidate path without an edge slash.
       */
      const withoutTrailing = candidate.endsWith('/',) ? candidate.slice(
        0,
        -1,
      ) : candidate;
      if (withoutTrailing === '') {
        continue;
      }
      /**
       Absolute candidate path at the repository root.
       */
      const absoluteCandidate = join(
        repoRoot,
        withoutTrailing,
      );
      /**
       Kind of the candidate path in the tracked tree or fixture.
       */
      const candidateKind = trackedPathKind({
        repoRoot,
        relativePath: withoutTrailing,
        trackedPaths,
      },);
      if (candidateKind === 'absent') {
        continue;
      }
      /**
       Whether the candidate is a directory.
       */
      const isDirectory = candidateKind === 'directory';
      /**
       Path of this candidate relative to the package directory.
       */
      const fromPackage = relative(
        join(
          repoRoot,
          packagePath,
        ),
        absoluteCandidate,
      );
      if (!fromPackage.startsWith('..',)) {
        continue;
      }
      externalInputs.add(
        (candidate.endsWith('/',) || isDirectory)
          ? `${withoutTrailing}/**`
          : withoutTrailing,
      );
    }
    /**
     Package-relative path of this source file.
     */
    const packageRelativePath = relativePath.startsWith(`${packagePath}/`,)
      ? relativePath.slice(`${packagePath}/`.length,)
      : relativePath;
    /**
     Relative import specifiers the file names.
     */
    const imports = new Set<string>();
    for (const match of text.matchAll(/(?:from\s+|import\s*\(\s*|import\s+|require\s*\(\s*)(?<quote>['"])(?<specifier>\.[^'"]*)\k<quote>/gu,)) {
      /**
       Relative module specifier.
       */
      const specifier = match.groups
        ?.specifier;
      if (specifier !== undefined) {
        imports.add(specifier,);
      }
    }
    /**
     Literal child_process commands this file invokes.
     */
    const commands = new Set<string>();
    for (const match of text.matchAll(/process\.env\.(?<name>[A-Z][A-Z0-9_]+)/gu,)) {
      /**
       Environment variable name.
       */
      const name = match.groups
        ?.name;
      if ((name !== undefined) && (name.length <= MAX_ENV_NAME_LENGTH)) {
        envNames.add(name,);
      }
    }
    for (const match of text.matchAll(/process\.env\[\s*['"](?<name>[A-Z][A-Z0-9_]+)['"]\s*\]/gu,)) {
      /**
       Environment variable name.
       */
      const name = match.groups
        ?.name;
      if ((name !== undefined) && (name.length <= MAX_ENV_NAME_LENGTH)) {
        envNames.add(name,);
      }
    }
    for (const match of text.matchAll(/\benv\.(?<name>[A-Z][A-Z0-9_]+)/gu,)) {
      /**
       Environment variable name.
       */
      const name = match.groups
        ?.name;
      if ((name !== undefined) && (name.length <= MAX_ENV_NAME_LENGTH)) {
        envNames.add(name,);
      }
    }
    for (const match of text.matchAll(/['"](?<name>[A-Z][A-Z0-9]*_[A-Z0-9_]+)['"]/gu,)) {
      /**
       Environment variable name.
       */
      const name = match.groups
        ?.name;
      if ((name !== undefined) && (name.length <= MAX_ENV_NAME_LENGTH)
        && (!name.endsWith('_ENV',))) {
        envNames.add(name,);
      }
    }
    if (!isTestFile) {
      for (const match of text.matchAll(/(?:execFileSync|execFile|spawnSync|spawn|execSync|exec)\(\s*(?<quote>['"`])(?<command>[^'"`$\\\n]+)\k<quote>/gu,)) {
        /**
         Program name from a literal first argument.
         */
        const command = (match.groups
          ?.command
          ?? '').trim();
        if (/^[A-Za-z0-9][A-Za-z0-9_.+-]*$/u.test(command,)) {
          commands.add(command,);
        }
      }
    }
    sourceScriptFiles[packageRelativePath] = {
      commands: [...commands].toSorted(),
      imports: [...imports].toSorted(),
    };
  }
  return {
    externalInputs: [...externalInputs].toSorted(),
    sourceScriptFiles,
    envNames: [...envNames].toSorted(),
  };
}

/**
 Repository-relative inputs a package manifest declares under its `pants.inputs`
 list, keeping tracked files and directories plus explicit declarations of
 ignored files, and ignoring malformed entries.

 @param repoRoot - repository root

 @param manifest - parsed package manifest

 @param packagePath - repository-relative package path

 @param trackedPaths - tracked paths from Git, or null outside a Git checkout

 @returns declared repository-relative inputs
 */
function declaredInputsOf({
  repoRoot,
  manifest,
  packagePath,
  trackedPaths,
}: {
  readonly repoRoot: string;
  readonly manifest: { readonly pants?: unknown; };
  readonly packagePath: string;
  readonly trackedPaths: TrackedPaths;
},): string[] {
  /**
   Decoded `pants` table, when the manifest carries one.
   */
  const { pants, } = manifest;
  if (((typeof pants) !== 'object') || (pants === null)) {
    return [];
  }
  /**
   Declared input values.
   */
  const { inputs, } = pants as TomlTable;
  if (!Array.isArray(inputs,)) {
    return [];
  }
  /**
   Inputs kept in declaration order.
   */
  const out: string[] = [];
  for (const item of inputs) {
    if ((typeof item) !== 'string') {
      continue;
    }
    /**
     Declared path with a leading `./` removed.
     */
    let candidate = item.trim();
    if (candidate.startsWith('./',)) {
      candidate = candidate.slice(2,);
    }
    if ((candidate === '') || candidate.startsWith('/',)
      || candidate.startsWith('..',)) {
      continue;
    }
    if (candidate.startsWith(`${packagePath}/`) || (candidate === packagePath)) {
      continue;
    }
    /**
     Kind of the declared input in the tracked tree or fixture.
     */
    const kind = trackedPathKind({
      repoRoot,
      relativePath: candidate,
      trackedPaths,
    },);
    if (kind === 'absent') {
      if (trackedPaths === NOT_A_GIT_CHECKOUT) {
        continue;
      }
      /**
       Declared path without a trailing slash.
       */
      const normalized = candidate.replace(
        /\/+$/u,
        '',
      );
      out.push(candidate.endsWith('/',) ? `${normalized}/**` : candidate,);
      continue;
    }
    out.push(kind === 'directory' ? `${candidate.replace(
      /\/+$/u,
      '',
    )}/**` : candidate,);
  }
  return out;
}

/**
 Task placements a package manifest declares under its `pants.tasks` table.

 @param manifest - parsed package manifest

 @param packagePath - repository-relative package path, for error messages

 @returns placements keyed by mise task name

 @throws When a declared environment entry is not a valid environment variable name
 */
function taskPlacementsOf({
  manifest,
  packagePath,
}: {
  readonly manifest: { readonly pants?: unknown; };
  readonly packagePath: string;
},): Record<string, TaskPlacement> {
  /**
   Decoded `pants` table, when the manifest carries one.
   */
  const { pants, } = manifest;
  if (((typeof pants) !== 'object') || (pants === null)) {
    return {};
  }
  /**
   Declared task placement table.
   */
  const { tasks, } = pants as TomlTable;
  if (((typeof tasks) !== 'object') || (tasks === null)) {
    return {};
  }
  /**
   Placements keyed by task name.
   */
  const out: Record<string, TaskPlacement> = {};
  for (const [taskName, value] of Object.entries(tasks as TomlTable,)) {
    if (((typeof value) !== 'object') || (value === null)) {
      continue;
    }
    /**
     One declared placement entry.
     */
    const entry = value as TomlTable;
    /**
     Whether the task runs in the workspace.
     */
    const workspace = entry.workspace === true;
    /**
     Whether the task runs with session cache scope.
     */
    const session = entry.session === true;
    /**
     Whether the task carries the manual tag.
     */
    const manual = entry.manual === true;
    /**
     Host program names the task declares, keeping plain executable names in order.
     */
    const binaries: string[] = [];
    if (Array.isArray(entry.binaries,)) {
      for (const item of entry.binaries) {
        if ((typeof item) !== 'string') {
          continue;
        }
        /**
         Trimmed declared program name.
         */
        const candidate = item.trim();
        if (/^[A-Za-z0-9][A-Za-z0-9_.+-]*$/u.test(candidate,)
          && (!binaries.includes(candidate,))) {
          binaries.push(candidate,);
        }
      }
    }
    /**
     Environment variable names the task declares for passthrough.
     */
    const env: string[] = [];
    if (entry.env !== undefined) {
      if (!Array.isArray(entry.env,)) {
        throw new Error(`package ${packagePath}: pants.tasks.${taskName}.env must be a list of environment variable names`,);
      }
      for (const item of entry.env) {
        if ((typeof item) !== 'string') {
          throw new Error(`package ${packagePath}: pants.tasks.${taskName}.env has a non-string entry ${String(item)}`,);
        }
        if (!/^[A-Za-z_][A-Za-z0-9_]*$/u.test(item,)) {
          throw new Error(`package ${packagePath}: pants.tasks.${taskName}.env names invalid environment variable ${JSON.stringify(item)}`,);
        }
        if (!env.includes(item,)) {
          env.push(item,);
        }
      }
    }
    /**
     Package-relative paths or globs the task writes in the checkout.
     */
    const outputs: string[] = [];
    if (entry.outputs !== undefined) {
      if (!Array.isArray(entry.outputs,)) {
        throw new Error(`package ${packagePath}: pants.tasks.${taskName}.outputs must be a list of package-relative paths`,);
      }
      for (const item of entry.outputs) {
        if ((typeof item) !== 'string') {
          throw new Error(`package ${packagePath}: pants.tasks.${taskName}.outputs has a non-string entry ${String(item)}`,);
        }
        /**
         Trimmed output path with a leading `./` removed.
         */
        let candidate = item.trim();
        if (candidate.startsWith('./',)) {
          candidate = candidate.slice(2,);
        }
        /**
         Whether the candidate is an empty path.
         */
        const isEmpty = candidate === '';
        /**
         Whether the candidate is an absolute path.
         */
        const isAbsolute = candidate.startsWith('/',);
        /**
         Path segments of the candidate.
         */
        const segments = candidate.split('/',);
        /**
         Whether the candidate ascends out of the package.
         */
        const hasParentSegment = segments.includes('..',);
        if (isEmpty
          || isAbsolute
          || hasParentSegment) {
          throw new Error(`package ${packagePath}: pants.tasks.${taskName}.outputs names invalid path ${JSON.stringify(item)}`,);
        }
        if (candidate.endsWith('/',)) {
          candidate = `${candidate}**`;
        }
        if (!outputs.includes(candidate,)) {
          outputs.push(candidate,);
        }
      }
    }
    /**
     Whether the declaration sets any field the generator reads.
     */
    const hasDeclaredField = workspace
      || session
      || manual
      || (binaries.length > 0)
      || (env.length > 0)
      || (outputs.length > 0);
    if (hasDeclaredField) {
      out[taskName] = {
        workspace,
        session,
        manual,
        binaries,
        env,
        outputs,
      };
    }
  }
  return out;
}

/**
 Read a package's Pants declarations from its `package.json` `pants` table or,
 for a package without a `package.json`, from a `pants-tasks.json` sidecar.

 @param repoRoot - repository root

 @param packagePath - repository-relative package path

 @param manifest - parsed package.json, when present

 @returns object carrying the `pants` table, empty when neither file declares one
 */
function declarationManifestOf({
  repoRoot,
  packagePath,
  manifest,
  trackedPaths,
}: {
  readonly repoRoot: string;
  readonly packagePath: string;
  readonly manifest?: { readonly pants?: unknown; };
  readonly trackedPaths: TrackedPaths;
},): { readonly pants?: unknown } {
  if (manifest !== undefined) {
    return manifest;
  }
  /**
   Repository-relative path of the sidecar declaration file.
   */
  const sidecarRelativePath = `${packagePath}/pants-tasks.json`;
  /**
   Sidecar declaration file of a package without a package.json.
   */
  const sidecarPath = join(
    repoRoot,
    sidecarRelativePath,
  );
  if (((trackedPaths === NOT_A_GIT_CHECKOUT) && (!existsSync(sidecarPath,)))
    || ((trackedPaths !== NOT_A_GIT_CHECKOUT) && (!trackedPaths.has(sidecarRelativePath,)))) {
    return {};
  }
  /**
   Parsed sidecar value.
   */
  let parsed: unknown = undefined;
  try {
    parsed = JSON.parse(readFileSync(
      sidecarPath,
      'utf8',
    ),);
  }
  catch (error) {
    throw new Error(
      `${sidecarPath} is not valid JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
  if (((typeof parsed) !== 'object') || (parsed === null)) {
    throw new Error(`${sidecarPath} must hold a JSON object`,);
  }
  return { pants: parsed, };
}

/**
 Read each package's workspace dependency closure from package.json links.

 @param repoRoot - repository root

 @param packages - active package paths

 @returns package metadata by path with hasPackageJson, hasCargo and closure
 */
function packageInfosOf({
  repoRoot,
  packages,
  trackedPaths,
}: {
  readonly repoRoot: string;
  readonly packages: readonly string[];
  readonly trackedPaths: TrackedPaths;
},): Map<string, PackageInfo> {
  /**
   Value of nameToPath.
   */
  const nameToPath = new Map<string, string>();
  /**
   Value of manifests.
   */
  const manifests = new Map<string, {
    dependencies?: Record<string, string>;
    devDependencies?: Record<string, string>;
    optionalDependencies?: Record<string, string>;
    files?: unknown;
    exports?: unknown;
    pants?: unknown;
  }>();
  for (const packagePath of packages) {
    /**
     Repository-relative path of package.json.
     */
    const manifestRelativePath = `${packagePath}/package.json`;
    /**
     Value of manifestPath.
     */
    const manifestPath = join(
      repoRoot,
      manifestRelativePath,
    );
    if (((trackedPaths === NOT_A_GIT_CHECKOUT) && (!existsSync(manifestPath)))
      || ((trackedPaths !== NOT_A_GIT_CHECKOUT) && (!trackedPaths.has(manifestRelativePath,)))) {
      continue;
    }
    /**
     Value of manifest.
     */
    const manifest = JSON.parse(readFileSync(
      manifestPath,
      'utf8'
    )) as {
      name?: string;
      dependencies?: Record<string, string>;
      devDependencies?: Record<string, string>;
      optionalDependencies?: Record<string, string>;
      files?: unknown;
      exports?: unknown;
      pants?: unknown;
    };
    manifests.set(
      packagePath,
      manifest
    );
    if ((typeof manifest.name) === 'string') {
      nameToPath.set(
        manifest.name,
        packagePath
      );
    }
  }
  /**
   Value of direct.
   */
  /**
   Package paths present in this repository.
   */
  const known = new Set(packages,);
  /**
   Direct workspace dependency paths for each package.
   */
  const direct = new Map<string, string[]>();
  for (const packagePath of packages) {
    /**
     Value of paths.
     */
    const paths: string[] = [];
    /**
     Package manifest, when the package has a package.json.
     */
    const manifest = manifests.get(packagePath,);
    if (manifest !== undefined) {
      for (const table of [
        manifest.dependencies,
        manifest.devDependencies,
        manifest.optionalDependencies
      ]) {
        for (const [name, version] of Object.entries(table ?? {})) {
          if (((typeof version) === 'string') && version.startsWith('workspace:')) {
            /**
             Value of target.
             */
            const target = nameToPath.get(name);
            if ((target !== undefined) && (target !== packagePath)) {
              paths.push(target);
            }
          }
        }
      }
    }
    paths.push(...cargoPathDependencies({
      repoRoot,
      packagePath,
      known,
    },),);
    if ((paths.length > 0) || (manifest !== undefined)) {
      direct.set(
        packagePath,
        paths
      );
    }
  }
  /**
   Value of infos.
   */
  const infos = new Map<string, PackageInfo>();
  for (const packagePath of packages) {
    /**
     Value of seen.
     */
    const seen = new Set<string>();
    /**
     Value of queue.
     */
    const queue = [...(direct.get(packagePath) ?? [])];
    while (queue.length > 0) {
      /**
       Value of current.
       */
      const current = queue.pop();
      if ((current === undefined) || seen.has(current)) {
        continue;
      }
      seen.add(current);
      queue.push(...(direct.get(current) ?? []));
    }
    /**
     Package manifest, when the package has one.
     */
    const manifest = manifests.get(packagePath,);
    /**
     Pants declarations from the package manifest or its sidecar.
     */
    const declarationManifest = declarationManifestOf({
      repoRoot,
      packagePath,
      trackedPaths,
      ...(manifest === undefined ? {} : { manifest, }),
    },);
    /**
     Task placements declared by this package's manifest or sidecar.
     */
    const taskPlacements = taskPlacementsOf({
      manifest: declarationManifest,
      packagePath,
    },);
    /**
     Outputs every task of this package declares.
     */
    const taskOutputs = [...new Set(Object.values(taskPlacements,)
      .flatMap(function outputsOf(placement: TaskPlacement,) {
        return placement.outputs;
      },),)].toSorted();
    /**
     Top-level package entries as workspace-invalidation globs.
     */
    const entries = invalidationEntries({
      repoRoot,
      packagePath,
      excludedOutputs: taskOutputs,
      trackedPaths,
    });
    /**
     External inputs and literal host commands scanned from this package's sources.
     */
    const scanned = scanPackageSources({
      repoRoot,
      packagePath,
      trackedPaths,
    },);
    /**
     Repository inputs the package manifest declares.
     */
    const declaredInputs = declaredInputsOf({
      repoRoot,
      manifest: declarationManifest,
      packagePath,
      trackedPaths,
    },);
    infos.set(
      packagePath,
      {
        hasPackageJson: manifests.has(packagePath),
        hasCargo: trackedPathKind({
          repoRoot,
          relativePath: `${packagePath}/Cargo.toml`,
          trackedPaths,
        },) === 'file',
        hasGradle: existsSync(join(
          repoRoot,
          packagePath,
          'build.gradle.kts'
        ),)
          || existsSync(join(
            repoRoot,
            packagePath,
            'build.gradle'
          ),),
        hasOpenTofu: entries.some(function isOpenTofuConfig(entry: string,): boolean {
          return entry.endsWith('.tf',);
        },),
        hasBundle: trackedPathKind({
          repoRoot,
          relativePath: `${packagePath}/bundle`,
          trackedPaths,
        },) === 'directory',
        buildsDist: manifestNamesDist(manifests.get(packagePath,) ?? {},),
        workspaceDeps: [...seen].toSorted(),
        entries,
        externalInputs: [...new Set([
          ...scanned.externalInputs,
          ...declaredInputs,
        ],)].toSorted(),
        sourceScriptFiles: scanned.sourceScriptFiles,
        envNames: scanned.envNames,
        taskPlacements,
        taskOutputs,
      }
    );
  }
  return infos;
}

/**
 Generate every BUILD file for a repository root.

 @param rootDir - repository root

 @returns generated files, notices and counts

 @example
 ```ts
 const result = generateRepository('/repo');
 result.files.get('BUILD');
 ```
 */
export function generateRepository(rootDir: string,): Generation {
  /**
   RepoRoot value computed for this task.
   */
  const repoRoot = resolve(rootDir,);
  /**
   RootConfig value computed for this task.
   */
  const rootConfig = readToml(join(
    repoRoot,
    'mise.toml',
  ),);
  /**
   Templates value computed for this task.
   */
  const templates = (rootConfig.task_templates ?? {}) as TomlTable;
  /**
   RootVars value computed for this task.
   */
  const rootVars = (rootConfig.vars ?? {}) as TomlTable;
  /**
   Paths Git tracks in this checkout, or null outside a Git checkout.
   */
  const trackedPaths = trackedPathsOf(repoRoot,);
  /**
   Packages value computed for this task.
   */
  const packages = activePackages({
    repoRoot,
    trackedPaths,
  },);
  /**
   RootTasks value computed for this task.
   */
  const rootTasks = tasksOf({
    config: rootConfig,
    templates,
    rootVars,
    packagePath: '',
  },);
  /**
   NamesByPackage value computed for this task.
   */
  const namesByPackage = new Map<string, Set<string>>();
  namesByPackage.set(
    '',
    new Set(rootTasks.map(function taskName(task: TaskDefinition,) {
      return task.name;
    },),),
  );
  /**
   PackageTasks value computed for this task.
   */
  const packageTasks = new Map<string, TaskDefinition[]>();
  /**
   PackageConfigs value computed for this task.
   */
  const packageConfigs = new Map<string, TomlTable>();
  for (const packagePath of packages) {
    /**
     Config value computed for this task.
     */
    const config = readToml(join(
      repoRoot,
      packagePath,
      'mise.toml',
    ),);
    packageConfigs.set(
      packagePath,
      config,
    );
    /**
     Tasks value computed for this task.
     */
    const tasks = tasksOf({
      config,
      templates,
      rootVars,
      packagePath,
    },);
    packageTasks.set(
      packagePath,
      tasks,
    );
    namesByPackage.set(
      packagePath,
      new Set(tasks.map(function taskName(task: TaskDefinition,) {
        return task.name;
      },),),
    );
  }
  /**
   Repo value computed for this task.
   */
  const packageInfo = packageInfosOf({
    repoRoot,
    packages,
    trackedPaths,
  });
  /**
   Sandbox input settings from the repository index.
   */
  const sandbox = sandboxConfigFor({
    rootDir: repoRoot,
    trackedPaths,
  },);
  /**
   Root `[env]` table, shared by root task planning.
   */
  const rootConfigEnv = (rootConfig.env ?? {}) as TomlTable;
  /**
   Look up one task and its package config environment for a forwarded invocation.

   @param packagePath - package path or empty string for root tasks

   @param taskName - raw mise task name

   @returns lookup result carrying the task and config environment when found
   */
  function taskFor({
    packagePath,
    taskName,
  }: {
    readonly packagePath: string;
    readonly taskName: string;
  },): TaskLookup {
    /**
     Tasks of the requested package or the root config.
     */
    const tasks = packagePath === '' ? rootTasks : (packageTasks.get(packagePath,) ?? []);
    /**
     Resolved task matching the requested name.
     */
    const task = tasks.find(function namedTask(candidate: TaskDefinition,) {
      return candidate.name === taskName;
    },);
    if (task === undefined) {
      return { found: false, };
    }
    return {
      found: true,
      task,
      configEnv: packagePath === ''
        ? rootConfigEnv
        : ((packageConfigs.get(packagePath,)
          ?.env
          ?? {}) as TomlTable),
    };
  }
  /**
   Value of repo.
   */
  const repo: RepositoryTasks = {
    taskFor,
    namesByPackage,
    packages,
    rootConfig,
    rootVars,
    templates,
    packageInfo,
    sandbox,
  };
  /**
   Files value computed for this task.
   */
  const files = new Map<string, string>();
  /**
   Notices value computed for this task.
   */
  const notices: string[] = [];
  /**
   Binaries value computed for this task.
   */
  const binaries = new Set<string>(['node',],);
  /**
   PackagePlans value computed for this task.
   */
  const packagePlans = new Map<string, TaskPlan>();
  /**
   PlansByPackage value computed for this task.
   */
  const plansByPackage = new Map<string, Map<string, TaskPlan>>();
  /**
   TaskCount value computed for this task.
   */
  let taskCount = 0;
  /**
   EmittedCount value computed for this task.
   */
  let emittedCount = 0;
  /**
   UnsupportedCount value computed for this task.
   */
  let unsupportedCount = 0;
  for (const packagePath of packages) {
    /**
     Tasks value computed for this task.
     */
    const tasks = packageTasks.get(packagePath) ?? [];
    /**
     ConfigEnv value computed for this task.
     */
    const configEnv = (packageConfigs.get(packagePath,)
      ?.env
      ?? {}) as TomlTable;
    /**
     Plans value computed for this task.
     */
    const plans = new Map<string, TaskPlan>();
    for (const task of tasks) {
      /**
       Plan value computed for this task.
       */
      const plan = planTask({
        task,
        repo,
        configEnv,
      },);
      plans.set(
        task.name,
        plan,
      );
      packagePlans.set(
        `${packagePath}\0${task.name}`,
        plan,
      );
      collectBinaries({
        plan,
        into: binaries,
      },);
      taskCount += 1;
      if (plan.kind === 'unsupported') {
        unsupportedCount += 1;
      }
      else {
        emittedCount += 1;
      }
    }
    plansByPackage.set(
      packagePath,
      plans,
    );
    /**
     Rendered value computed for this task.
     */
    const rendered = renderPackageBuild({
      packagePath,
      tasks,
      plans,
      repo,
      excludesGeneratedSources: packageIgnoresGeneratedSources({
        repoRoot,
        packagePath,
      },),
    },);
    files.set(
      `${packagePath}/BUILD`,
      rendered.text,
    );
    notesInto({
      target: notices,
      additions: rendered.notices,
    },);
  }
  /**
   RootPlans value computed for this task.
   */
  const rootPlans = new Map<string, TaskPlan>();
  for (const task of rootTasks) {
    /**
     Plan value computed for this task.
     */
    const plan = planTask({
      task,
      repo,
      configEnv: rootConfigEnv,
    },);
    rootPlans.set(
      task.name,
      plan,
    );
    collectBinaries({
      plan,
      into: binaries,
    },);
  }
  /**
   RenderedRoot value computed for this task.
   */
  const renderedRoot = renderRootBuild({
    rootTasks,
    rootPlans,
    repo,
    binaries,
    packagePlans,
  },);
  files.set(
    'BUILD',
    renderedRoot.text,
  );
  notesInto({
    target: notices,
    additions: renderedRoot.notices,
  },);
  /**
   RootEmitted value computed for this task.
   */
  let rootEmitted = 0;
  for (const plan of rootPlans.values()) {
    if (plan.kind !== 'unsupported') {
      rootEmitted += 1;
    }
  }
  return {
    files,
    notices,
    counts: {
      tasks: taskCount,
      emitted: emittedCount,
      unsupported: unsupportedCount,
      rootTasks: rootTasks.length,
      rootEmitted,
    },
    packagePlans,
    rootPlans,
    packageInfo,
  };
}

/**
 Append notices without duplicates, keeping first-seen order.

 @param target - notice list

 @param additions - notices to append

 @returns nothing
 */
function notesInto({
  target,
  additions,
}: {
  readonly target: string[];
  readonly additions: readonly string[];
},): void {
  for (const notice of additions) {
    if (!target.includes(notice,)) {
      target.push(notice,);
    }
  }
}

//endregion Repository generation
