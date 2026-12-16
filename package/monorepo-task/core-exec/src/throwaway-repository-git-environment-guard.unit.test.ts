/**
 Checks that no source file starts Git in a throwaway repository without the shared fixture environment: the standing
 Git, no session places of the account, and a runtime directory of the fixture's own where one is named.

 A test file that runs `git init` and then asks a Git command with this process's own `PATH`, `HOME`, `XDG_RUNTIME_DIR`
 and session bus hands the repository to this account's commit service, whose work after the command returns races the
 test's clean-up (issue 6989). The shared module that answers such a command lives in
 `package/test-harness/core/src/git-fixture-environment-for-tests.ts`; this check holds every package's source to it.

 The scan reads source text after comments are removed, so an example in a doc comment is no offender, and looks for the
 pair a throwaway repository site carries: a Git command or Git fixture runner, and an `init` subcommand. A file that
 has the pair must name the shared fixture environment, or one of the documented exceptions below, which says why its
 own environment already keeps this account's command service away. A file that only reads the repository it stands in
 has no `init` and is not a site this check holds.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region The check's constants

/**
 The repository root the scan walks from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The folders the scan leaves out: installed dependencies, built output and caches that hold no authored source.
 */
const EXCLUDED_FOLDERS: readonly string[] = [
  '**/.cache/**',
  '**/coverage/**',
  '**/dist/**',
  '**/node_modules/**',
  '**/target/**',
];

/**
 The GitHub Actions step that is no test and whose fixture gives its process an environment of its own: the step runs
 right after checkout with no dependency installed, so it cannot import the shared module, and its unit suite passes
 `PATH` `/usr/bin:/bin`, a scratch `HOME` and no session places.
 */
const NEGATIVE_CONTROL_STEP = 'package/monorepo-task/core-exec/src/catalog-specifiers-negative-control.ts';

/**
 The Git wrapper's end-to-end scenario fixture: it creates real-Git targets with `repository.realEnv` (a scratch
 `HOME`, no user Git config and `PATH` without this repository's wrapper) and exercises the wrapper's own commit service
 with that service's runtime directory named on purpose.
 */
const WRAPPER_SCENARIO_FIXTURE = 'package/git-policy/cli/e2e/repository-setup-fixture.ts';

/**
 The Git wrapper's end-to-end worker fixture: it runs the wrapper through `repository.wrapperEnv` with the scenario's
 own commit service runtime.
 */
const WRAPPER_WORKER_FIXTURE = 'package/git-policy/cli/e2e/worker-fixture.ts';

/**
 The Git wrapper's end-to-end hook program, embedded as text: the scenario runs it in its own environment with its own
 commit service runtime.
 */
const WRAPPER_HOOK_FIXTURE = 'package/git-policy/cli/e2e/hook-program-fixture.ts';

/**
 The Git wrapper's end-to-end service launcher fixture: its `SERVICE_GIT` path is an argument to the wrapper's own
 service program, not a Git program the fixture spawns.
 */
const WRAPPER_SERVICE_LAUNCH_FIXTURE = 'package/git-policy/cli/e2e/service-launch-fixture.ts';

/**
 The Git wrapper's latency benchmark helper: its `environment` builds a complete environment with no session place of
 the account, and a wrapped sample names the benchmark's own runtime directory for its wrapper only.
 */
const WRAPPER_BENCHMARK_HELPER = 'package/git-policy/cli/bin/native-perf-git.ts';

/**
 The only files that start Git in a throwaway repository without naming the shared environment, each with the reason
 its own environment keeps this account's command service away.
 */
const DOCUMENTED_EXCEPTIONS: ReadonlyMap<string, string> = new Map<string, string>([
  [NEGATIVE_CONTROL_STEP, 'CI workflow step; its test fixture passes PATH /usr/bin:/bin, a scratch HOME and no session places',],
  [WRAPPER_BENCHMARK_HELPER, 'Git wrapper latency benchmark; environment() is complete with no session places and a wrapped sample names its own runtime',],
  [WRAPPER_HOOK_FIXTURE, 'Git wrapper e2e embedded hook program; the scenario runs it with its own environment and service runtime',],
  [WRAPPER_SCENARIO_FIXTURE, 'the Git wrapper e2e scenario; realEnv is explicit and the wrapper tests name their own service runtime',],
  [WRAPPER_SERVICE_LAUNCH_FIXTURE, 'Git wrapper e2e service launcher; SERVICE_GIT is an argument to the wrapper service, not a Git program it spawns',],
  [WRAPPER_WORKER_FIXTURE, 'Git wrapper e2e worker fixture; it runs the wrapper through wrapperEnv with the scenario service runtime',],
],);

/**
 The child-process call names whose first word can start Git.
 */
const GIT_CALL_NAMES: readonly string[] = [
  'execFile',
  'execFileAsync',
  'execFileSync',
  'spawn',
  'spawnSync',
];

/**
 The property names a runner request can give the Git program to.
 */
const GIT_PROPERTY_NAMES: readonly string[] = [
  'command',
  'file',
  'program',
];

/**
 The local runner names a source tree uses to start Git in a fixture repository.
 */
const GIT_RUNNER_NAMES: readonly string[] = [
  'fixtureGit',
  'gitIn',
  'gitOf',
  'realGit',
];

/**
 Substrings that name the shared fixture environment, or the Git wrapper's `fixtureGit`, which runs the standing Git
 with it.
 */
const FIXTURE_ENVIRONMENT_NAMES: readonly string[] = [
  'environmentACheckChildIsGiven',
  'environmentAFixtureChildMayInherit',
  'fixtureGitEnvironment',
  'git-fixture-environment-for-tests',
];

/**
 The two quote characters a source literal can use.
 */
const QUOTE_CHARACTERS: ReadonlySet<string> = new Set<string>([
  '"',
  '\'',
]);

/**
 The characters that separate a call or property name from its value.
 */
const WHITESPACE_CHARACTERS: ReadonlySet<string> = new Set<string>([
  '\t',
  '\n',
  '\r',
  ' ',
]);

//endregion The check's constants

//region Reading source text

/**
 The source text with its comments replaced by a space, keeping every string and template literal whole.

 A doc comment example that names `git init` is no throwaway repository site, and dropping comments without touching
 strings keeps the `init` argument and import paths the scan reads.
 */
function codeWithoutComments({ source }: { readonly source: string },): string {
  return (function scan(): string {
    const kept: string[] = [];
    const cursor: {
      index: number;
      state: 'block-comment' | 'code' | 'double-quote' | 'line-comment' | 'single-quote' | 'template';
    } = {
      index: 0,
      state: 'code',
    };
    while (cursor.index < source.length) {
      const character = source[cursor.index] ?? '';
      const next = source[cursor.index + 1] ?? '';
      if (cursor.state === 'code') {
        if ((character === '/') && (next === '/')) {
          cursor.state = 'line-comment';
          kept.push(' ',);
          cursor.index += 2;
          continue;
        }
        if ((character === '/') && (next === '*')) {
          cursor.state = 'block-comment';
          kept.push(' ',);
          cursor.index += 2;
          continue;
        }
        if (character === '\'') cursor.state = 'single-quote';
        else if (character === '"') cursor.state = 'double-quote';
        else if (character === '`') cursor.state = 'template';
        kept.push(character,);
        cursor.index += 1;
        continue;
      }
      if (cursor.state === 'line-comment') {
        if (character === '\n') {
          cursor.state = 'code';
          kept.push('\n',);
        }
        cursor.index += 1;
        continue;
      }
      if (cursor.state === 'block-comment') {
        if ((character === '*') && (next === '/')) {
          cursor.state = 'code';
          cursor.index += 2;
        }
        else {
          cursor.index += 1;
        }
        continue;
      }
      kept.push(character,);
      cursor.index += 1;
      if (character === '\\') {
        if (cursor.index < source.length) {
          kept.push(source[cursor.index] ?? '',);
          cursor.index += 1;
        }
        continue;
      }
      if (
        ((cursor.state === 'single-quote') && (character === '\''))
          || ((cursor.state === 'double-quote') && (character === '"'))
          || ((cursor.state === 'template') && (character === '`'))
      ) {
        cursor.state = 'code';
      }
    }
    return kept.join('',);
  })();
}

/**
 Whether the character at one index is whitespace the scanner skips before a value.

 @param options - the source and the index to read

 @returns true when the character separates a name from its value

 @example
 ```ts
 isWhitespaceAt({ source: ' x', index: 0 });
 ```
 */
function isWhitespaceAt({ source, index }: { readonly index: number; readonly source: string },): boolean {
  const character = source.charAt(index,);
  return (character !== '') && WHITESPACE_CHARACTERS.has(character,);
}

/**
 Advances over whitespace from one index.

 @param options - the source and the index to start at

 @returns the first index whose character is no whitespace, or the end of the source

 @example
 ```ts
 indexAfterWhitespace({ source: '  x', index: 0 });
 ```
 */
function indexAfterWhitespace({ source, index }: { readonly index: number; readonly source: string },): number {
  let cursor = index;
  while (isWhitespaceAt({ source, index: cursor, },)) cursor += 1;
  return cursor;
}

/**
 Whether text at one index is a quoted literal holding exactly one word.

 @param options - the source, the index of the opening quote, and the word the literal must hold

 @returns true when the source holds the quoted word at that index

 @example
 ```ts
 hasQuotedWordAt({ source: "'git'", index: 0, word: 'git' });
 ```
 */
function hasQuotedWordAt({
  source,
  index,
  word,
}: {
  readonly index: number;
  readonly source: string;
  readonly word: string;
},): boolean {
  const quote = source.charAt(index,);
  if ((quote === '') || (!QUOTE_CHARACTERS.has(quote,))) return false;
  return source.startsWith(`${quote}${word}${quote}`, index,);
}

/**
 Whether a source file calls a child-process function with Git as its program.

 @param code - source text without its comments

 @returns true when one call names `'git'` or `'/usr/bin/git'` as its first argument

 @example
 ```ts
 callsGitProgram({ code: "spawnSync('git', ['init']);" });
 ```
 */
function callsGitProgram({ code }: { readonly code: string },): boolean {
  for (const name of GIT_CALL_NAMES) {
    const needle = `${name}(`;
    let at = code.indexOf(needle,);
    while (at !== (-1)) {
      const argument = indexAfterWhitespace({
        source: code,
        index: at + needle.length,
      },);
      if (
        hasQuotedWordAt({ source: code, index: argument, word: 'git', },)
          || hasQuotedWordAt({ source: code, index: argument, word: '/usr/bin/git', },)
      ) return true;
      at = code.indexOf(needle, at + needle.length,);
    }
  }
  return false;
}

/**
 Whether a source file gives Git as a runner request property.

 @param code - source text without its comments

 @returns true when `program`, `command` or `file` is given the quoted word `git`

 @example
 ```ts
 namesGitAsProperty({ code: "run({ program: 'git', args: ['init'] });" });
 ```
 */
function namesGitAsProperty({ code }: { readonly code: string },): boolean {
  for (const name of GIT_PROPERTY_NAMES) {
    let at = code.indexOf(name,);
    while (at !== (-1)) {
      let cursor = indexAfterWhitespace({
        source: code,
        index: at + name.length,
      },);
      if (code[cursor] === ':') {
        cursor = indexAfterWhitespace({
          source: code,
          index: cursor + 1,
        },);
        if (hasQuotedWordAt({ source: code, index: cursor, word: 'git', },)) return true;
      }
      at = code.indexOf(name, at + name.length,);
    }
  }
  return false;
}

/**
 Whether a source file calls one of the fixture Git runners by name.

 @param code - source text without its comments

 @returns true when a runner name is followed by an opening parenthesis

 @example
 ```ts
 callsGitRunner({ code: "await realGit({ repository, args: ['init'] });" });
 ```
 */
function callsGitRunner({ code }: { readonly code: string },): boolean {
  return GIT_RUNNER_NAMES.some(function isCalled(name,) {
    return code.includes(`${name}(`,);
  },);
}

/**
 Whether a source file names the shared fixture environment.

 @param code - source text without its comments

 @returns true when the shared module, its exports or the wrapper's `fixtureGit` are named

 @example
 ```ts
 namesFixtureEnvironment({ code: "env: fixtureGitEnvironment()" });
 ```
 */
function namesFixtureEnvironment({ code }: { readonly code: string },): boolean {
  return FIXTURE_ENVIRONMENT_NAMES.some(function isNamed(name,) {
    return code.includes(name,);
  },) || code.includes('fixtureGit(',);
}

/**
 Whether a source file is a fixture helper rather than a test: its file name holds `fixture` and is no `.test.ts`.

 @param path - the repository-relative path

 @returns true when the file is a fixture helper

 @example
 ```ts
 isFixtureHelperPath('package/a/b/src/some-fixture.ts');
 ```
 */
function isFixtureHelperPath(path: string,): boolean {
  const name = path.split('/',)
    .at(-1,) ?? '';
  return name.includes('fixture',) && (!name.endsWith('.test.ts',));
}

/**
 Whether a source file starts Git in a throwaway repository without naming the shared fixture environment.

 A test or other source file that makes a repository is held when it names a Git command or fixture runner; a fixture
 helper that starts Git directly is held even where `init` arrives from its caller, because it is the one place its
 commands' environment is chosen.

 @param options - the file's path and text, comments included

 @returns true when the file starts Git in a throwaway repository and names no shared fixture environment

 @example
 ```ts
 usesThrowawayGitWithoutFixtureEnvironment({ path: 'package/a/b/src/x.unit.test.ts', source: "spawnSync('git', ['init']);" });
 ```
 */
function usesThrowawayGitWithoutFixtureEnvironment({
  path,
  source,
}: {
  readonly path: string;
  readonly source: string;
},): boolean {
  const code = codeWithoutComments({ source, },);
  const callsGitDirectly = callsGitProgram({ code, },)
    || namesGitAsProperty({ code, },)
    || code.includes('standingGitProgram',)
    || code.includes("= '/usr/bin/git'",)
    || code.includes('= "/usr/bin/git"',);
  const usesGit = callsGitDirectly || callsGitRunner({ code, },);
  const makesRepository = code.includes("'init'",) || code.includes('"init"',);
  const holds = (callsGitDirectly && isFixtureHelperPath(path,)) || (usesGit && makesRepository);
  return holds && (!namesFixtureEnvironment({ code, },));
}

/**
 Every authored TypeScript file of the repository, in path order.

 @returns the repository-relative paths of every `.ts` file outside the excluded folders

 @example
 ```ts
 await repositoryTypeScriptFiles();
 ```
 */
async function repositoryTypeScriptFiles(): Promise<readonly string[]> {
  const files = await Array.fromAsync(glob('package/**/*.ts', {
    cwd: REPOSITORY_ROOT,
    exclude: [...EXCLUDED_FOLDERS,],
  },),);
  return files.toSorted();
}

//endregion Reading source text

//region The controls and the repository scan

/**
 Every authored TypeScript file of the repository, read once so each control reads the same text.
 */
const repositoryFiles = await Promise.all((await repositoryTypeScriptFiles())
  .map(async function readOne(path,) {
    return {
      path,
      source: await readFile(join(REPOSITORY_ROOT, path,), 'utf8',),
    };
  },),);

/**
 The files the scan finds starting Git in a throwaway repository without the shared fixture environment, apart from
 the documented exceptions.
 */
const violations = repositoryFiles
  .filter(function isOffender(file,) {
    return usesThrowawayGitWithoutFixtureEnvironment(file,) && (!DOCUMENTED_EXCEPTIONS.has(file.path,));
  },)
  .map(function pathOf(file,) {
    return file.path;
  },);

await describe({
  name: '',
  children: [
    describe({
      name: 'the throwaway repository Git environment guard',
      children: [
        it({
          name: 'names no authored file that starts Git in a throwaway repository without the shared fixture environment',
          fn: async (): Promise<void> => {
            expect(violations,).toStrictEqual([],);
            // The scan must have reached both the shared helper's readers and a documented exception, so an empty
            // glob cannot pass this check by reading nothing.
            const paths = repositoryFiles.map(function pathOf(file,) {
              return file.path;
            },);
            expect(paths.includes('package/git-clone-size/cli/src/cli.unit.test.ts',),).toBe(true,);
            expect(paths.includes(NEGATIVE_CONTROL_STEP,),).toBe(true,);
            expect(paths.some(function isNodeModules(path,) {
              return path.includes('/node_modules/',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'flags a throwaway repository started with Git and no shared fixture environment',
          fn: async (): Promise<void> => {
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "await spawnSync('git', ['init', '--quiet'], { cwd });",
              },),
            ).toBe(true,);
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "await run({ program: 'git', args: ['init', '--quiet'] });",
              },),
            ).toBe(true,);
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "await realGit({ repository, args: ['init', '--quiet'] });",
              },),
            ).toBe(true,);
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject-fixture.ts',
                source: "await spawn(standingGitProgram, args, { cwd });",
              },),
            ).toBe(true,);
          },
        },),
        it({
          name: 'accepts a throwaway repository whose Git or fixture runner names the shared fixture environment',
          fn: async (): Promise<void> => {
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "await execFileAsync(standingGitProgram, ['init'], { env: fixtureGitEnvironment() });",
              },),
            ).toBe(false,);
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "await fixtureGit({ directory: root, args: ['init', '--quiet'] });",
              },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'accepts a test that only reads this repository and a doc comment that shows git init',
          fn: async (): Promise<void> => {
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "await execFileSync('git', ['ls-files', '-z']);",
              },),
            ).toBe(false,);
            expect(
              usesThrowawayGitWithoutFixtureEnvironment({
                path: 'package/example/src/subject.unit.test.ts',
                source: "/**\n * await runChecked({ command: realGit, args: ['init'] });\n */\nexport const x = 1;\n",
              },),
            ).toBe(false,);
          },
        },),
        it({
          name: 'names each documented exception still existing and still one the scan would flag',
          fn: async (): Promise<void> => {
            const byPath = new Map(repositoryFiles.map(function entryOf(file,) {
              return [file.path, file,] as const;
            },),);
            for (const [path, reason,] of DOCUMENTED_EXCEPTIONS) {
              const file = byPath.get(path,);
              expect(file,).toBeDefined();
              expect(reason,).not.toBe('',);
              const flagged = file === undefined
                ? false
                : usesThrowawayGitWithoutFixtureEnvironment({
                  path,
                  source: file.source,
                },);
              expect(flagged,).toBe(true,);
            }
          },
        },),
      ],
    },),
  ],
},);
