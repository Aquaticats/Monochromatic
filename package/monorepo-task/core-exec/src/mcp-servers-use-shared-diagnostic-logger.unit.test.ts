/**
 Every package that serves MCP frames through `@monochromatic-dev/mcp-stdio`
 reports through the shared MCP diagnostic logger in every module.

 Standard output carries the JSON-RPC frames, so a module that builds its own
 logger root over logger-core's default console sink could send an `info`
 record into the frame stream. The packages are discovered from their manifests'
 dependency on `@monochromatic-dev/mcp-stdio`, not from a package list, and the
 scan fails when it finds no such package.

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
  type PackageFileSet,
  type PackageManifest,
  type SourceToken,
  tokenizeSource,
  trackedPackageFileSets,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Absolute path of the worktree root; this file sits four folders below it.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Workspace package whose dependency marks a package that serves MCP frames.
 */
const MCP_STDIO_PACKAGE = '@monochromatic-dev/mcp-stdio';

/**
 Factory in that package every MCP package builds its logger roots through.
 */
const SHARED_LOGGER_FACTORY = 'createDiagnosticLogger';

/**
 Logger helper that builds a root over logger-core's default logger when given no base logger.
 */
const TAGGED_LOGGER = 'tagged';

/**
 Property a `tagged` call passes its base logger through.
 */
const BASE_LOGGER_PROPERTY = 'l';

/**
 Calls that build a logger root of their own instead of the shared MCP logger.
 */
const ROOT_LOGGER_CALLS: ReadonlySet<string> = new Set([
  'createConsoleSink',
  'createDefaultSinks',
  'createLogger',
  'createStderrSink',
],);

/**
 File suffixes whose source can call a logger constructor.
 */
const SOURCE_SUFFIXES = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.jsx',
  '.mjs',
  '.cjs',
] as const;

/**
 Part of a file name that marks a unit test rather than a serving module.
 */
const TEST_FILE_MARKER = '.test.';

/**
 Punctuation that opens a nested expression inside an object literal.
 */
const OPENING_PUNCTUATION: ReadonlySet<string> = new Set([
  '(',
  '[',
  '{',
]);

/**
 Punctuation that closes a nested expression inside an object literal.
 */
const CLOSING_PUNCTUATION: ReadonlySet<string> = new Set([
  ')',
  ']',
  '}',
]);

//endregion Constants

//region Source scan

/**
 Whether one punctuation token opens a nested expression.

 @param token - token to inspect

 @returns whether it is an opening bracket or brace

 @example
 ```ts
 isOpeningPunctuation({ kind: 'punctuation', text: '{', line: 1 }); // true
 ```
 */
function isOpeningPunctuation(token: SourceToken,): boolean {
  return (token.kind === 'punctuation') && OPENING_PUNCTUATION.has(token.text,);
}

/**
 Whether one punctuation token closes a nested expression.

 @param token - token to inspect

 @returns whether it is a closing bracket or brace

 @example
 ```ts
 isClosingPunctuation({ kind: 'punctuation', text: '}', line: 1 }); // true
 ```
 */
function isClosingPunctuation(token: SourceToken,): boolean {
  return (token.kind === 'punctuation') && CLOSING_PUNCTUATION.has(token.text,);
}

/**
 Whether the object literal starting at an index has a top-level property.

 Properties nested inside a value do not count. A spread property is not an
 explicit base logger property, so a root built with one is still reported.

 @param tokens - tokenized source

 @param openIndex - index of the object literal's opening brace

 @param propertyName - top-level property name to look for

 @returns whether the object literal names that property at its top level

 @example
 ```ts
 hasTopLevelProperty({ tokens, openIndex: 2, propertyName: 'l' });
 ```
 */
function hasTopLevelProperty({
  openIndex,
  propertyName,
  tokens,
}: {
  readonly openIndex: number;
  readonly propertyName: string;
  readonly tokens: readonly SourceToken[];
},): boolean {
  /**
   Opening brace token.
   */
  const opening = tokens[openIndex];
  if ((opening === undefined)
    || (opening.kind !== 'punctuation')
    || (opening.text !== '{'))
    return false;
  /**
   Walk state while reading one object literal.
   */
  const state = {
    atPropertyStart: true,
    depth: 1,
    found: false,
  };
  for (let index = openIndex + 1; index < tokens.length; index += 1) {
    /**
     Current token under the walk.
     */
    const token = tokens[index];
    if (token === undefined)
      break;
    if (isOpeningPunctuation(token,)) {
      state.depth += 1;
      state.atPropertyStart = false;
      continue;
    }
    if (isClosingPunctuation(token,)) {
      state.depth -= 1;
      if (state.depth === 0)
        return state.found;
      state.atPropertyStart = false;
      continue;
    }
    if (state.depth === 1) {
      if ((token.kind === 'punctuation') && (token.text === ',')) {
        state.atPropertyStart = true;
        continue;
      }
      if ((token.kind === 'punctuation') && (token.text === ':')) {
        state.atPropertyStart = false;
        continue;
      }
      if (state.atPropertyStart) {
        if (((token.kind === 'identifier') || (token.kind === 'string'))
          && (token.text === propertyName)) {
          state.found = true;
          return true;
        }
        state.atPropertyStart = false;
      }
    }
  }
  return false;
}

/**
 One finding naming a logger root a module built outside the shared MCP logger.

 @param file - repository-relative path of the offending module

 @param line - one-based line of the offending call

 @param call - logger helper or constructor that made the root

 @returns finding text naming the file, line and replacement

 @example
 ```ts
 loggerRootFinding({ file: 'package/a/src/index.ts', line: 2, call: 'tagged' });
 ```
 */
function loggerRootFinding({
  call,
  file,
  line,
}: {
  readonly call: string;
  readonly file: string;
  readonly line: number;
},): string {
  return `${file}:${String(line,)} calls ${call} to make a logger root without the shared base; use ${SHARED_LOGGER_FACTORY} from ${MCP_STDIO_PACKAGE}`;
}

/**
 Find logger roots one source module builds outside the shared MCP logger.

 A `tagged` call must pass a top-level `l` base logger. A call to
 `createLogger`, `createConsoleSink`, `createStderrSink` or `createDefaultSinks`
 creates a root of its own. Comments, strings and template contents are skipped
 by the tokenizer, so prose naming a constructor never counts.

 @param sourceText - whole text of one source module

 @param file - repository-relative path used in findings

 @returns findings in source order, empty when the module uses only shared or nested loggers

 @example
 ```ts
 loggerRootFindingsInSource({
   file: 'package/a/src/index.ts',
   sourceText: "const l = tagged({ tag: 'a' });",
 });
 ```
 */
function loggerRootFindingsInSource({
  file,
  sourceText,
}: {
  readonly file: string;
  readonly sourceText: string;
},): readonly string[] {
  /**
   Tokenized source with comments and string contents skipped.
   */
  const tokens = tokenizeSource({ sourceText, },);
  /**
   Findings collected in source order.
   */
  const findings: string[] = [];
  for (let index = 0; index < tokens.length; index += 1) {
    /**
     Current token under the scan.
     */
    const token = tokens[index];
    if ((token === undefined) || (token.kind !== 'identifier'))
      continue;
    /**
     Token directly after the identifier.
     */
    const next = tokens[index + 1];
    if ((next === undefined)
      || (next.kind !== 'punctuation')
      || (next.text !== '('))
      continue;
    /**
     Token directly before the identifier.
     */
    const previous = tokens[index - 1];
    if ((previous !== undefined)
      && (previous.kind === 'punctuation')
      && (previous.text === '.'))
      continue;
    if (token.text === TAGGED_LOGGER) {
      if (!hasTopLevelProperty({
        openIndex: index + 2,
        propertyName: BASE_LOGGER_PROPERTY,
        tokens,
      },)) {
        findings.push(loggerRootFinding({
          call: TAGGED_LOGGER,
          file,
          line: token.line,
        },),);
      }
      continue;
    }
    if (ROOT_LOGGER_CALLS.has(token.text,)) {
      findings.push(loggerRootFinding({
        call: token.text,
        file,
        line: token.line,
      },),);
    }
  }
  return findings;
}

/**
 Whether a tracked path is a source module that can create a logger root.

 @param path - repository-relative path

 @returns whether the scan reads this module

 @example
 ```ts
 isSourceModule('package/mcp/mvm/src/index.ts'); // true
 ```
 */
function isSourceModule(path: string,): boolean {
  if (path.includes(TEST_FILE_MARKER,))
    return false;
  return SOURCE_SUFFIXES.some(function hasSuffix(suffix,) {
    return path.endsWith(suffix,);
  },);
}

//endregion Source scan

//region Package discovery

/**
 Whether a manifest declares a runtime dependency on the MCP stdio package.

 @param manifest - manifest fields of one workspace package

 @returns whether the package serves MCP frames through mcp-stdio

 @example
 ```ts
 dependsOnMcpStdio({ manifest });
 ```
 */
function dependsOnMcpStdio({
  manifest,
}: {
  readonly manifest: PackageManifest;
},): boolean {
  return Object.hasOwn(manifest.dependencies, MCP_STDIO_PACKAGE,)
    || Object.hasOwn(manifest.optionalDependencies, MCP_STDIO_PACKAGE,)
    || Object.hasOwn(manifest.peerDependencies, MCP_STDIO_PACKAGE,);
}

/**
 Every workspace package whose manifest depends on `@monochromatic-dev/mcp-stdio`.

 @param packageSets - workspace package manifests and their tracked files

 @returns the matching package sets, sorted as the input was

 @throws Error when no workspace package declares the dependency

 @example
 ```ts
 mcpServerPackagesOf({ packageSets });
 ```
 */
function mcpServerPackagesOf({
  packageSets,
}: {
  readonly packageSets: readonly PackageFileSet[];
},): readonly PackageFileSet[] {
  /**
   Package sets that depend on the MCP stdio package.
   */
  const packages = packageSets.filter(function servesMcp({ manifest, },) {
    return dependsOnMcpStdio({ manifest, },);
  },);
  if (packages.length === 0)
    throw new Error(`No workspace package declares a dependency on ${MCP_STDIO_PACKAGE}, so the MCP logger scan found no package to inspect`,);
  return packages;
}

/**
 Find every MCP server module that builds a logger root outside the shared logger.

 @param repositoryRoot - absolute path of the worktree root

 @returns found package folders, scanned module count and findings

 @throws Error when no package depends on `@monochromatic-dev/mcp-stdio`

 @example
 ```ts
 await scanMcpServerLoggers({ repositoryRoot: '/repo' });
 ```
 */
async function scanMcpServerLoggers({
  repositoryRoot: root,
}: {
  readonly repositoryRoot: string;
},): Promise<{
  readonly findings: readonly string[];
  readonly moduleCount: number;
  readonly packageDirectories: readonly string[];
}> {
  /**
   Workspace package manifests and files tracked in the worktree.
   */
  const packageSets = await trackedPackageFileSets({ repositoryRoot: root, },);
  /**
   Packages that serve MCP frames through the shared stdio package.
   */
  const packages = mcpServerPackagesOf({ packageSets, },);
  /**
   Scan result of each package.
   */
  const scanned = await Promise.all(packages.map(async function scanPackage(set,) {
    /**
     Source modules of this package, excluding its tests.
     */
    const modules = set.files.filter(isSourceModule,);
    /**
     Findings of each module.
     */
    const findings = await Promise.all(modules.map(async function scanModule(file,) {
      /**
       Whole source text of the module.
       */
      const sourceText = await readFile(
        `${root}/${file}`,
        'utf8',
      );
      return loggerRootFindingsInSource({
        file,
        sourceText,
      },);
    },),);
    return {
      findings: findings.flat(),
      moduleCount: modules.length,
    };
  },),);
  return {
    findings: scanned.flatMap(function findingsOf(result,) {
      return result.findings;
    },),
    moduleCount: scanned.reduce(function addModules(total, result,) {
      return total + result.moduleCount;
    }, 0,),
    packageDirectories: packages.map(function directoryOf(set,) {
      return set.directory;
    },),
  };
}

//endregion Package discovery

//region Test fixtures

/**
 Build a workspace package set with the given dependency map.

 @param directory - repository-relative package folder

 @param dependencies - runtime dependencies the manifest declares

 @returns a manifest-and-file set for discovery tests

 @example
 ```ts
 packageSetWithDependencies({ directory: 'package/a/b', dependencies: {} });
 ```
 */
function packageSetWithDependencies({
  dependencies,
  directory,
}: {
  readonly dependencies: Readonly<Record<string, string>>;
  readonly directory: string;
},): PackageFileSet {
  return {
    directory,
    files: [`${directory}/src/index.ts`,],
    manifest: {
      dependencies: { ...dependencies, },
      devDependencies: {},
      exports: {},
      name: `fixture-${directory}`,
      optionalDependencies: {},
      peerDependencies: {},
    },
  };
}

/**
 Source holding the old search-fetch root logger line as it stood before the fix.

 @returns source text with the line on line two

 @example
 ```ts
 oldSearchFetchRootSource();
 ```
 */
function oldSearchFetchRootSource(): string {
  return [
    "import { tagged, } from '@monochromatic-dev/logger-core/ts';",
    "const searchFetchMcpLogger = tagged({ tag: 'search-fetch-mcp', },);",
    '',
  ].join('\n',);
}

/**
 Source holding the old advisor settings root logger line as it stood before the fix.

 @returns source text with the line on line two

 @example
 ```ts
 oldAdvisorSettingsRootSource();
 ```
 */
function oldAdvisorSettingsRootSource(): string {
  return [
    "import { tagged, } from '@monochromatic-dev/logger-core/ts';",
    "export const settingsLogger: Logger = tagged({ tag: 'advisor-claude-code-mcp/advisor-settings', },);",
    '',
  ].join('\n',);
}

//endregion Test fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'MCP server logger roots',
      children: [
        it({
          name: 'uses the shared diagnostic logger in every module of every package that depends on mcp-stdio',
          fn: async () => {
            /**
             Scan of the real worktree packages.
             */
            const scan = await scanMcpServerLoggers({ repositoryRoot, },);
            expect(scan.packageDirectories.length,)
              .toBeGreaterThan(0,);
            expect(scan.moduleCount,)
              .toBeGreaterThan(0,);
            expect(scan.findings,)
              .toStrictEqual([],);
          },
        },),
        it({
          name: 'names the old search-fetch tagged root line with its file and line',
          fn: async () => {
            expect(loggerRootFindingsInSource({
              file: 'package/search-fetch/mcp/src/index.ts',
              sourceText: oldSearchFetchRootSource(),
            },),).toStrictEqual([
              loggerRootFinding({
                call: TAGGED_LOGGER,
                file: 'package/search-fetch/mcp/src/index.ts',
                line: 2,
              },),
            ],);
          },
        },),
        it({
          name: 'names the old advisor tagged root line with its file and line',
          fn: async () => {
            expect(loggerRootFindingsInSource({
              file: 'package/advisor/claude-code-mcp/src/advisor-settings-constants.ts',
              sourceText: oldAdvisorSettingsRootSource(),
            },),).toStrictEqual([
              loggerRootFinding({
                call: TAGGED_LOGGER,
                file: 'package/advisor/claude-code-mcp/src/advisor-settings-constants.ts',
                line: 2,
              },),
            ],);
          },
        },),
        it({
          name: 'accepts a nested tagged logger and ignores comments and strings',
          fn: async () => {
            /**
             Source combining valid usage with prose naming the banned shape.
             */
            const sourceText = [
              "import { tagged, } from '@monochromatic-dev/logger-core/ts';",
              "// const bad = tagged({ tag: 'commented', },);",
              "const quoted = \"tagged({ tag: 'inside a string', },);\";",
              "const l = tagged({ l: sharedLogger, tag: 'module', },);",
              '',
            ].join('\n',);
            expect(loggerRootFindingsInSource({
              file: 'package/test/mcp-server/src/index.ts',
              sourceText,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'rejects a module that builds a logger root with createLogger',
          fn: async () => {
            /**
             Source calling logger-core's logger constructor directly.
             */
            const sourceText = [
              "import { createLogger, } from '@monochromatic-dev/logger-core/ts';",
              'const { logger, } = createLogger({ sinks: [], },);',
              '',
            ].join('\n',);
            expect(loggerRootFindingsInSource({
              file: 'package/test/mcp-server/src/index.ts',
              sourceText,
            },),).toStrictEqual([
              loggerRootFinding({
                call: 'createLogger',
                file: 'package/test/mcp-server/src/index.ts',
                line: 2,
              },),
            ],);
          },
        },),
        it({
          name: 'finds packages by dependency and fails when none declares it',
          fn: async () => {
            /**
             Discovery over one unrelated package and one MCP server package.
             */
            const discovered = mcpServerPackagesOf({
              packageSets: [
                packageSetWithDependencies({
                  dependencies: {},
                  directory: 'package/other/package',
                },),
                packageSetWithDependencies({
                  dependencies: { [MCP_STDIO_PACKAGE]: 'workspace:*', },
                  directory: 'package/mcp/server',
                },),
              ],
            },);
            expect(discovered
              .map(function directoryOf(set,) {
                return set.directory;
              },),).toStrictEqual(['package/mcp/server',],);
            expect(() => mcpServerPackagesOf({
              packageSets: [
                packageSetWithDependencies({
                  dependencies: {},
                  directory: 'package/other/package',
                },),
              ],
            },),).toThrow(`No workspace package declares a dependency on ${MCP_STDIO_PACKAGE}`,);
          },
        },),
      ],
    },),
  ],
},);
