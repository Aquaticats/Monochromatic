/**
 Guards that only the listed real consumers call TypeScript's own compiler or packages.

 A package manifest that declares `typescript`, a source import of `typescript` or its API subpaths, a path into
 `node_modules/typescript`, or a `tsc` or `tsgo` command makes the repository depend on Microsoft's compiler again.
 The repository checks and lints with `tsrs`; the exceptions below are the declaration bundler's optional peer and the
 tests that compare pinned old TypeScript releases on purpose.

 The scan reads committed files only and leaves out documentation folders, which hold historical records, and paused or
 deprecated trees, which are outside the workspace and were left untouched by the move.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  trackedRepositoryFiles,
} from '../dist/final/node/testing.mjs';

//region The check's constants

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Trees whose committed files are not part of the workspace and were left out of the move.
 */
const outOfScopePrefixes = [
  'doc/',
  'package-deprecated/',
  'package-paused/',
] as const;

/**
 Real consumers that may name TypeScript's own compiler or packages.

 Each entry carries the reason the file stays, so a reader knows what removal would have to replace it.
 */
const realConsumers: Readonly<Record<string, string>> = {
  'package.json': 'Root installs the catalog typescript only to satisfy the optional peer dependency of rolldown-plugin-dts; this package uses its Oxc generator.',
  'pnpm-workspace.yaml': 'Catalog pins typescript for the root manifest that satisfies the optional peer dependency of rolldown-plugin-dts.',
  'package/upstream-fork/deepmerge-ts.fuzz/': 'Compares pinned TypeScript releases (including the tsc 6 and 7 releases) on purpose; its mutation image installs its own pinned typescript.',
  'package/ide/app/bin/typescript-in-store.ts': 'Reads the root-installed TypeScript compiler from the shared store so the confinement check can observe automatic type acquisition, which tsrs 7.1.0 does not implement.',
};

/**
 One file whose only match is fixture text a test builds, not a call TypeScript's compiler.
 */
const fixtureTextExceptions: Readonly<Record<string, string>> = {
  'package/toml-edit/core/src/normalize-table-header-key-quoting.unit.test.ts': 'The test builds a sample tasks file whose task command is the string tsc; the test never runs it.',
  'package/monorepo-task/core-exec/src/typescript-compiler-callers.unit.test.ts': 'This guard names the compiler and package patterns it searches for.',
};

/**
 File suffixes whose text can call another compiler or declare its package.
 */
const callableSuffixes = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.jsx',
  '.mjs',
  '.cjs',
  '.json',
  '.jsonc',
  '.yaml',
  '.yml',
  '.toml',
  '.rs',
  '.sh',
] as const;

/**
 File names that are task or container definitions regardless of suffix.
 */
const callableNames = [
  'BUILD',
] as const;

/**
 Package dependency fields a workspace manifest may declare.
 */
const dependencyFields = [
  'dependencies',
  'devDependencies',
  'peerDependencies',
  'optionalDependencies',
  'overrides',
  'patchedDependencies',
] as const;

/**
 Shapes that call TypeScript's own compiler or packages.

 Each entry carries a label used in the failure so the matching text is recognisable.
 */
const compilerCallPatterns = [
  {
    label: "imports or resolves typescript or its subpaths",
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- one line of source or manifest text, fixed alternation of four call forms, no nested quantifier.
    pattern: /(?:from|import|require|resolve)\s*\(?\s*['"]typescript(?:\/[^'"]*)?['"]/u,
  },
  {
    label: 'names the typescript store package path',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- one path fragment on one line, no quantifier.
    pattern: /node_modules\/typescript\b/u,
  },
  {
    label: 'names a tsc or tsgo executable under node_modules',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- one path fragment on one line, no quantifier.
    pattern: /node_modules\/\.bin\/(?:tsc|tsgo)\b/u,
  },
  {
    label: 'quotes tsc or tsgo as a command',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- one quoted command token on one line, fixed alternation of two names.
    pattern: /['"](?:tsc|tsgo)(?:\.js|\.exe)?['"]/u,
  },
  {
    label: 'imports a typescript API subpath',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- one module specifier on one line, fixed alternation of three subpaths.
    pattern: /['"]typescript\/(?:sync|ast|fs)(?:['"/])/u,
  },
] as const;

/**
 Shell-style files whose plain command words can run a compiler.
 */
const shellLikeSuffixes = [
  '.sh',
] as const;

/**
 One whole command word that runs TypeScript's own compiler in a task or container file.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one bounded word scan of a single line, no nested quantifier, fixed alternation of two compiler names.
const COMMAND_WORD = /\b(?:tsc|tsgo)\b/u;

/**
 One offending line found by the scan.
 */
type Offence = {
  readonly file: string;
  readonly line: number;
  readonly detail: string;
};

//endregion

//region Scan

/**
 Whether a committed path is one this check skips.

 @param path - repository-relative path

 @returns true for documentation, paused and deprecated trees

 @example
 ```ts
 isOutOfScope('doc/planning/type-checks.md'); // true
 ```
 */
function isOutOfScope(path: string,): boolean {
  return outOfScopePrefixes.some(function startsWithPrefix(prefix,) {
    return path.startsWith(prefix,);
  },);
}

/**
 Whether a committed path can hold a compiler call.

 @param path - repository-relative path

 @returns true for source, manifest, configuration and task files the scan reads

 @example
 ```ts
 isCallableFile('package/a/b/src/index.ts'); // true
 ```
 */
function isCallableFile(path: string,): boolean {
  if (isOutOfScope(path,))
    return false;
  if (path.startsWith('package/upstream-fork/deepmerge-ts.fuzz/',))
    return false;
  if (Object.hasOwn(realConsumers, path,))
    return false;
  if (Object.hasOwn(fixtureTextExceptions, path,))
    return false;
  if (callableNames.some(function hasName(name,) {
    return (path === name) || (path.endsWith(`/${name}`,));
  },))
    return true;
  if (path.endsWith('Containerfile',) || path.includes('Dockerfile',))
    return true;
  return callableSuffixes.some(function hasSuffix(suffix,) {
    return path.endsWith(suffix,);
  },);
}

/**
 Whether a committed path is a shell-style command file.
 */
function isShellLikeFile(path: string,): boolean {
  if ((path === 'BUILD') || (path.endsWith('/BUILD',)))
    return true;
  if ((path.endsWith('Containerfile',)) || (path.includes('Dockerfile',)))
    return true;
  if (path.startsWith('.github/',))
    return true;
  return shellLikeSuffixes.some(function hasSuffix(suffix,) {
    return path.endsWith(suffix,);
  },);
}

/**
 Whether a value is a plain JSON object.

 @param value - parsed JSON value

 @returns true when the value is an object and not an array

 @example
 ```ts
 isRecord({ dependencies: {} }); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return (((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,)));
}

/**
 Whether a value is a plain JSON object whose every property is a string, as a dependency map is.

 @param value - parsed JSON value

 @returns true when the value is such an object

 @example
 ```ts
 isStringRecord({ typescript: 'catalog:' }); // true
 ```
 */
function isStringRecord(value: unknown,): value is Record<string, string> {
  return (isRecord(value,)
    && Object.values(value,).every(function isString(entry,) {
      return ((typeof entry) === 'string');
    },));
}

/**
 Read one dependency field from a parsed package manifest.

 @param manifest - parsed JSON value holding the manifest

 @param field - dependency field name

 @returns the string map, absent when the manifest does not declare the field

 @example
 ```ts
 manifestFieldOf({ manifest: { dependencies: {} }, field: 'dependencies' });
 ```
 */
function manifestFieldOf({
  manifest,
  field,
}: {
  readonly manifest: unknown;
  readonly field: string;
},): { readonly declared?: Readonly<Record<string, string>> } {
  if (!isRecord(manifest,))
    return {};
  if (!Object.hasOwn(manifest, field,))
    return {};
  const value = manifest[field];
  if (!isStringRecord(value,))
    return {};
  return { declared: value, };
}

/**
 Whether a path is inside an allowed real-consumer directory.

 @param path - repository-relative path

 @returns true when the file belongs to a directory that stays

 @example
 ```ts
 isInRealConsumerDirectory('package/upstream-fork/deepmerge-ts.fuzz/src/recall-tsc.ts'); // true
 ```
 */
function isInRealConsumerDirectory(path: string,): boolean {
  return Object.keys(realConsumers,).some(function isPrefix(prefix,) {
    return (prefix.endsWith('/',)) && (path.startsWith(prefix,));
  },);
}

/**
 Whether one line of a file is a whole-line comment of Rust, where the repository explains code by its TypeScript
 equivalent, imports included.

 @param path - repository-relative path

 @param line - the line

 @returns true for a line that is nothing but a Rust comment

 @example
 ```ts
 isRustComment({ path: 'package/a/b/src/lib.rs', line: "/// import type { A } from 'typescript';", }); // true
 ```
 */
function isRustComment({
  path,
  line,
}: {
  readonly path: string;
  readonly line: string;
},): boolean {
  return path.endsWith('.rs',)
    && line.trimStart()
      .startsWith('//',);
}

/**
 Find every compiler call in one file's text.

 @param path - repository-relative path

 @param text - the file's text

 @returns the offending lines

 @example
 ```ts
 compilerCallsIn({ path: 'package/a/b/src/index.ts', text: "import ts from 'typescript';", });
 ```
 */
function compilerCallsIn({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): readonly Offence[] {
  const offences: Offence[] = [];
  const lines = text.split('\n',);
  for (const [index, line,] of lines.entries()) {
    if (isRustComment({
      path,
      line,
    },)) continue;
    for (const { label, pattern, } of compilerCallPatterns) {
      if (pattern.test(line,))
        offences.push({
          file: path,
          line: index + 1,
          detail: label,
        },);
    }
    if ((isShellLikeFile(path,)) && (COMMAND_WORD.test(line,))) {
      offences.push({
        file: path,
        line: index + 1,
        detail: 'runs tsc or tsgo in a command file',
      },);
    }
  }
  return offences;
}

/**
 Find every manifest dependency on TypeScript and every compiler call in committed files.

 @returns checked file count and offending entries

 @example
 ```ts
 await offendingReferences();
 ```
 */
async function offendingReferences(): Promise<{
  readonly checkedFileCount: number;
  readonly offences: readonly Offence[];
}> {
  const trackedFiles = await trackedRepositoryFiles({ repositoryRoot, },);
  const offences: Offence[] = [];
  const files = trackedFiles.filter(function include(path,) {
    return (isCallableFile(path,)) && (!isInRealConsumerDirectory(path,));
  },);
  const texts = await Promise.all(files.map(async function readTracked(path,) {
    return {
      path,
      /** Text of one committed file. */
      text: await readFile(
        `${repositoryRoot}/${path}`,
        'utf8',
      ),
    };
  },),);
  for (const { path, text, } of texts) {
    if ((path === 'package.json') || (path.endsWith('/package.json',))) {
      const manifest = JSON.parse(text,) as unknown;
      for (const field of dependencyFields) {
        const { declared, } = manifestFieldOf({ manifest, field, });
        if (declared === undefined)
          continue;
        for (const name of Object.keys(declared,)) {
          if ((name === 'typescript') || name.endsWith('>typescript',))
            offences.push({
              file: path,
              line: 1,
              detail: `declares ${name} in ${field}`,
            },);
        }
      }
      continue;
    }
    offences.push(...compilerCallsIn({
      path,
      text,
    },),);
  }
  return {
    checkedFileCount: texts.length,
    offences,
  };
}

//endregion

//region Tests

await describe({
  name: '',
  children: [
    describe({
      name: 'TypeScript compiler callers',
      children: [
        it({
          name: 'name TypeScript\'s own compiler only in the listed real consumers',
          fn: async () => {
            const scan = await offendingReferences();
            expect(scan.checkedFileCount,)
              .toBeGreaterThan(0,);
            expect(scan.offences,)
              .toEqual([],);
          },
        },),
        it({
          name: 'finds a call in Rust and in TypeScript, and passes over the TypeScript example of a Rust comment',
          fn: async () => {
            const importLine = "import type { ReadonlyArray } from 'typescript';";
            expect(compilerCallsIn({
              path: 'package/a/b/src/lib.rs',
              text: `  // ${importLine}\n/// ${importLine}\n//! ${importLine}`,
            },),)
              .toEqual([],);
            expect(compilerCallsIn({
              path: 'package/a/b/src/lib.rs',
              text: '// A comment.\nCommand::new("tsc")',
            },)
              .map(function lineOf({ line, },) {
                return line;
              },),)
              .toEqual([2,],);
            expect(compilerCallsIn({
              path: 'package/a/b/src/index.ts',
              text: importLine,
            },)
              .length,)
              .toBe(1,);
          },
        },),
      ],
    },),
  ],
},);

//endregion
