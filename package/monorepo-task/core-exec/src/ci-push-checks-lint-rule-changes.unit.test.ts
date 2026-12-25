/**
 When the lint check lints the whole tree for a commit range, because the range changed what the linter reports on files it
 did not change.

 The first cases answer Git's questions from literals. The last ones run real Git in a clone made as the quick job makes
 it, which holds no file of an older commit, so the lock of the range's start has to be fetched when it is read.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  mkdtemp,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { gitIn, } from './ci-push-checks-plan-fixture.ts';
import {
  lintChangedFiles,
  LintSelectionError,
  type GitAnswer,
  type GitRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

/**
 A commit name the fixtures compare against.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 The status a program ends with when it carried its work through.
 */
const OK_STATUS = 0;

/**
 The status `git` ends with when it cannot answer.
 */
const FAILED_STATUS = 128;

/**
 The root configuration's name.
 */
const ROOT_CONFIGURATION = 'monochromatic-lint.config.jsonc';

/**
 The lock the quick job installs the linter from.
 */
const LOCK = 'chromapm.lock.json';

/**
 A lock whose linter row names one release, beside a row of another tool.

 @param linter - the linter's release

 @param other - the other tool's release

 @returns the lock's text

 @example
 ```ts
 const lock = lockOf({ linter: '1', other: '1' });
 ```
 */
function lockOf({
  linter,
  other = '1',
  platforms = ['linux-x64',],
}: {
  readonly linter: string;
  readonly other?: string;
  readonly platforms?: readonly string[];
},): string {
  return JSON.stringify({
    tools: {
      'cargo:monochromatic-lint': {
        version: linter,
        platforms,
      },
      'cargo:zizmor': { version: other, },
    },
  },);
}

//endregion The words the fixtures use

//region A Git that answers from literals

/**
 What one range and its two ends hold.
 */
type Range = {
  /**
   Every path the range changed.
   */
  readonly changed: readonly string[];
  /**
   The static files among them, which the linter reads for an ordinary range.
   */
  readonly staticFiles?: readonly string[];
  /**
   The linter configurations of the head, by path.
   */
  readonly configurations?: Readonly<Record<string, string>>;
  /**
   The lock at the range's start, or nothing when Git cannot print it.
   */
  readonly lockAtStart?: string;
  /**
   The lock at the head.
   */
  readonly lockAtHead?: string;
};

/**
 A stand-in Git that answers each question the step asks from what one range holds.

 @param range - what the range and its ends hold

 @returns the runner

 @example
 ```ts
 const run = gitOf({ range: { changed: ['doc/a.md'], staticFiles: ['doc/a.md'] } });
 ```
 */
function gitOf({ range, }: { readonly range: Range; },): GitRunner {
  const {
    changed,
    staticFiles = [],
    configurations = {},
    lockAtStart,
    lockAtHead,
  } = range;
  /**
   One NUL-terminated listing.
   */
  function listingOf(paths: readonly string[],): GitAnswer {
    return {
      status: OK_STATUS,
      stdout: paths.map(function terminated(path: string,): string {
        return `${path}\0`;
      },)
        .join('',),
    };
  }
  /**
   What `git show` prints for each object the range holds, by the object's name.
   */
  const objects = new Map<string, string>(Object.entries(configurations,)
    .map(function atHead([path, text,],): [string, string] {
      return [
        `HEAD:${path}`,
        text,
      ];
    },),);
  if (lockAtStart !== undefined) objects.set(`${SINCE_COMMIT}:${LOCK}`, lockAtStart,);
  if (lockAtHead !== undefined) objects.set(`HEAD:${LOCK}`, lockAtHead,);
  return async function answer({ args, },): Promise<GitAnswer> {
    const [verb, object = '',] = args;
    if (verb === 'diff') return listingOf(args.includes('--diff-filter=ACMRT',) ? staticFiles : changed,);
    if (verb === 'ls-files')
      return listingOf(args.includes(`:(glob)**/${ROOT_CONFIGURATION}`,) ? Object.keys(configurations,) : [],);
    /**
     What the object holds, which a range that does not hold it cannot answer.
     */
    const shown = objects.get(object,);
    return shown === undefined
      ? {
        status: FAILED_STATUS,
        stdout: '',
      }
      : {
        status: OK_STATUS,
        stdout: shown,
      };
  };
}

/**
 Runs the lint over one range and answers the path arguments each linter run was given.

 @param run - what answers the step's Git questions

 @param since - where the range starts

 @param cwd - the checkout

 @returns one list of paths per linter run; an empty list is a run over the whole tree

 @example
 ```ts
 await lintRunsOf({ run }); // [[]] for a whole-tree lint
 ```
 */
async function lintRunsOf({
  run,
  since = SINCE_COMMIT,
  cwd = '/checkout',
}: {
  readonly run: GitRunner;
  readonly since?: string;
  readonly cwd?: string;
},): Promise<readonly (readonly string[])[]> {
  /**
   The path arguments of each linter run.
   */
  const runs: (readonly string[])[] = [];
  await lintChangedFiles({
    since,
    cwd,
    runGit: run,
    runLinter: async function lint({ args, },) {
      runs.push(args,);
      return {
        status: OK_STATUS,
        stdout: '',
      };
    },
  },);
  return runs;
}

/**
 One case over literals: a range, and the linter runs it must cause.
 */
type Case = {
  readonly name: string;
  readonly range: Range;
  readonly runs: readonly (readonly string[])[];
};

/**
 The runs of a whole-tree lint: one, with no path argument.
 */
const WHOLE_TREE: readonly (readonly string[])[] = [[],];

/**
 The ranges that change what the linter reports on files they did not change.
 */
const WHOLE_TREE_CASES: readonly Case[] = [
  {
    name: 'the root configuration changed',
    range: { changed: [ROOT_CONFIGURATION,], },
    runs: WHOLE_TREE,
  },
  {
    name: 'a nested configuration was removed',
    range: { changed: ['.github/workflows/monochromatic-lint.config.jsonc',], },
    runs: WHOLE_TREE,
  },
  {
    name: 'an allow list the root configuration gives an option changed',
    range: {
      changed: ['package/a/layout-allow-list/folder-rule.txt',],
      configurations: { [ROOT_CONFIGURATION]: '[{"rules":{"r":{"allow": "package/a/layout-allow-list/folder-rule.txt"}}}]', },
    },
    runs: WHOLE_TREE,
  },
  {
    name: 'a file a nested configuration names from its own folder changed',
    range: {
      changed: ['package/b/list.txt',],
      configurations: { 'package/b/monochromatic-lint.config.jsonc': '[{"rules":{"r":{"allow":\n "list.txt"}}}]', },
    },
    runs: WHOLE_TREE,
  },
  {
    name: 'the linter\'s row of the lock changed',
    range: {
      changed: [LOCK,],
      lockAtStart: lockOf({ linter: '1', },),
      lockAtHead: lockOf({ linter: '2', },),
    },
    runs: WHOLE_TREE,
  },
  {
    name: 'the lock of the range\'s start cannot be read',
    range: {
      changed: [LOCK,],
      lockAtHead: lockOf({ linter: '1', },),
    },
    runs: WHOLE_TREE,
  },
  {
    name: 'the lock of the range\'s start is not JSON',
    range: {
      changed: [LOCK,],
      lockAtStart: '{',
      lockAtHead: lockOf({ linter: '1', },),
    },
    runs: WHOLE_TREE,
  },
  {
    name: 'the check\'s own exemptions changed',
    range: { changed: ['package/monorepo-task/core-exec/src/ci-push-checks-lint-exemptions.ts',], },
    runs: WHOLE_TREE,
  },
];

/**
 The ranges that are linted as the files they changed, as before.
 */
const CHANGED_FILES_CASES: readonly Case[] = [
  {
    name: 'only another tool\'s row of the lock changed',
    range: {
      changed: [LOCK, 'doc/a.md',],
      staticFiles: ['doc/a.md',],
      lockAtStart: lockOf({ linter: '1', other: '1', },),
      lockAtHead: lockOf({ linter: '1', other: '2', },),
    },
    runs: [['doc/a.md',],],
  },
  {
    name: 'a file a configuration only lists among the files it lints changed',
    range: {
      changed: ['doc/a.md',],
      staticFiles: ['doc/a.md',],
      configurations: { [ROOT_CONFIGURATION]: '[{"files": ["doc/a.md"]}, {"ignores": ["x", "doc/a.md"]}]', },
    },
    runs: [['doc/a.md',],],
  },
  {
    name: 'the linter\'s sources changed, which reach the check only with a release the lock names',
    range: {
      changed: ['package/linter/monochromatic-lint/src/lib.rs',],
      staticFiles: ['package/linter/monochromatic-lint/src/lib.rs',],
    },
    runs: [['package/linter/monochromatic-lint/src/lib.rs',],],
  },
  {
    name: 'only a test of the check changed',
    range: { changed: ['package/monorepo-task/core-exec/src/ci-push-checks-lint-files.unit.test.ts',], },
    runs: [],
  },
];

//endregion A Git that answers from literals

//region A clone made as the quick job makes it

/**
 The lock's two releases of the real clones.
 */
const RELEASES = ['1', '2',] as const;

/**
 A source repository of two commits and a clone of it that holds no file of the first commit.
 */
type Clone = AsyncDisposable & {
  /**
   The source repository, which the clone fetches from.
   */
  readonly source: string;
  /**
   The clone.
   */
  readonly checkout: string;
  /**
   The first commit, where the range starts.
   */
  readonly since: string;
  /**
   What runs Git in the clone.
   */
  readonly run: GitRunner;
};

/**
 Creates the source repository and the clone.

 @param second - the files the second commit writes

 @returns the fixture; declare it with `await using`

 @throws Error when a Git command of the fixture fails, or the clone already holds the old lock

 @example
 ```ts
 await using clone = await createClone({ second: { 'doc/a.md': 'two\n' } });
 ```
 */
async function createClone({ second, }: { readonly second: Readonly<Record<string, string>>; },): Promise<Clone> {
  /**
   The fixture's own folder, under the harness scratch root and never the system temporary directory.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'ci-lint-rule-changes-',),);
  const source = join(folder, 'source',);
  const checkout = join(folder, 'checkout',);
  await mkdir(source,);
  await mkdir(join(folder, 'home',),);
  /**
   Runs one Git command that must succeed, and answers what it printed.
   */
  async function git({
    at,
    args,
  }: {
    readonly at: string;
    readonly args: readonly string[];
  },): Promise<string> {
    const answer = await gitIn({
      folder,
      checkout: at,
      args,
    },);
    if (answer.status !== OK_STATUS) throw new Error(`git ${args.join(' ',)} failed: ${answer.stderr}`,);
    return answer.stdout
      .trim();
  }
  /**
   Writes files into the source and commits them.
   */
  async function commit(files: Readonly<Record<string, string>>,): Promise<string> {
    await Promise.all(Object.entries(files,)
      .map(async function put([path, text,],): Promise<void> {
        await mkdir(dirname(join(source, path,),), { recursive: true, },);
        await writeFile(join(source, path,), text,);
      },),);
    await git({
      at: source,
      args: ['add', '--', ...Object.keys(files,),],
    },);
    await git({
      at: source,
      args: ['commit', '--quiet', '-m', 'fixture', '--', ...Object.keys(files,),],
    },);
    return await git({
      at: source,
      args: ['rev-parse', 'HEAD',],
    },);
  }
  await git({
    at: source,
    args: ['init', '--quiet', '--initial-branch=main', '.',],
  },);
  // GitHub always allows a filtered clone; a local repository has to be told to.
  await git({
    at: source,
    args: ['config', 'uploadpack.allowFilter', 'true',],
  },);
  /**
   The first commit holds the first lock.
   */
  const since = await commit({
    [LOCK]: lockOf({ linter: RELEASES[0], },),
    'doc/a.md': 'one\n',
  },);
  await commit(second,);
  await git({
    at: folder,
    args: ['clone', '--quiet', '--filter=blob:none', `file://${source}`, checkout,],
  },);
  return {
    source,
    checkout,
    since,
    run: async function run({ args, },): Promise<GitAnswer> {
      return await gitIn({
        folder,
        checkout,
        args,
      },);
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Whether the clone lacks the lock of the range's start, asked without fetching it.

 @param clone - the clone

 @returns whether Git lists that file among the missing ones

 @example
 ```ts
 await oldLockIsMissing({ clone });
 ```
 */
async function oldLockIsMissing({ clone, }: { readonly clone: Clone; },): Promise<boolean> {
  /**
   The object name of the old lock, read in the source.
   */
  const name = (await clone.run({
    file: 'git',
    args: ['ls-tree', '--object-only', clone.since, '--', LOCK,],
    cwd: clone.checkout,
  },)).stdout
    .trim();
  /**
   Every object of the history, a missing one marked with a question mark.
   */
  const listed = (await clone.run({
    file: 'git',
    args: ['rev-list', '--objects', '--all', '--missing=print',],
    cwd: clone.checkout,
  },)).stdout;
  return (name !== '') && listed.includes(`?${name}`,);
}

//endregion A clone made as the quick job makes it

await describe({
  name: lintChangedFiles.name,
  children: [
    describe({
      name: 'a range that changes what the linter reports on unchanged files is linted as the whole tree',
      children: WHOLE_TREE_CASES.map(function toCase(one: Case,) {
        return it({
          name: one.name,
          fn: async () => {
            expect(await lintRunsOf({ run: gitOf({ range: one.range, },), },),).toStrictEqual(one.runs,);
          },
        },);
      },),
    },),
    describe({
      name: 'any other range is linted as the files it changed',
      children: CHANGED_FILES_CASES.map(function toCase(one: Case,) {
        return it({
          name: one.name,
          fn: async () => {
            expect(await lintRunsOf({ run: gitOf({ range: one.range, },), },),).toStrictEqual(one.runs,);
          },
        },);
      },),
    },),
    describe({
      name: 'the log says what the range changed, so a reader knows why every file was read',
      // One at a time: both replace the writer of standard output.
      concurrency: 1,
      children: [
        {
          name: 'names the configuration and both releases',
          changed: [ROOT_CONFIGURATION, LOCK,],
          lockAtHead: lockOf({ linter: '2', },),
          said: `(${ROOT_CONFIGURATION}; ${LOCK} (cargo:monochromatic-lint 1 to 2))`,
        },
        {
          name: 'says the row changed when it names the same release',
          changed: [LOCK,],
          lockAtHead: lockOf({ linter: '1', platforms: ['linux-x64', 'macos-arm64',], },),
          said: `(${LOCK} (cargo:monochromatic-lint 1, its row changed))`,
        },
      ].map(function toCase(one,) {
        return it({
          name: one.name,
          fn: async (context,) => {
            /**
             What the step wrote to standard output.
             */
            const write = context.sinon
              .stub(process.stdout, 'write',)
              .returns(true,);
            await lintRunsOf({
              run: gitOf({
                range: {
                  changed: one.changed,
                  lockAtStart: lockOf({ linter: '1', },),
                  lockAtHead: one.lockAtHead,
                },
              },),
            },);
            expect(write,).toHaveBeenCalledWith(
              `The range changes what the linter reports on files it does not change ${one.said}, so this step lints the whole tree\n`,
            );
          },
        },);
      },),
    },),
    it({
      name: 'fails rather than guessing when Git cannot say what the range changed',
      fn: async () => {
        /**
         What the lint threw.
         */
        let caught: unknown;
        try {
          await lintRunsOf({
            run: async function refuse(): Promise<GitAnswer> {
              return {
                status: FAILED_STATUS,
                stdout: '',
              };
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(LintSelectionError,);
      },
    },),
    describe({
      name: 'in a clone that holds no file of an older commit',
      children: [
        it({
          name: 'fetches the lock of the range\'s start and lints the whole tree when the linter\'s release changed',
          fn: async () => {
            await using clone = await createClone({ second: { [LOCK]: lockOf({ linter: RELEASES[1], },), }, },);
            expect(await oldLockIsMissing({ clone, },),).toBe(true,);
            expect(await lintRunsOf({
              run: clone.run,
              since: clone.since,
              cwd: clone.checkout,
            },),).toStrictEqual(WHOLE_TREE,);
            expect(await oldLockIsMissing({ clone, },),).toBe(false,);
          },
        },),
        it({
          name: 'fetches that lock and lints only the changed files when another row of it changed',
          fn: async () => {
            await using clone = await createClone({
              second: {
                [LOCK]: lockOf({ linter: RELEASES[0], other: '2', },),
                'doc/a.md': 'two\n',
              },
            },);
            expect(await lintRunsOf({
              run: clone.run,
              since: clone.since,
              cwd: clone.checkout,
            },),).toStrictEqual([['doc/a.md',],],);
          },
        },),
        it({
          name: 'lints the whole tree when that lock cannot be fetched',
          fn: async () => {
            await using clone = await createClone({
              second: {
                [LOCK]: lockOf({ linter: RELEASES[0], other: '2', },),
                'doc/a.md': 'two\n',
              },
            },);
            // The source moves away, so the fetch on demand has nowhere to go.
            await rename(clone.source, `${clone.source}-gone`,);
            expect(await lintRunsOf({
              run: clone.run,
              since: clone.since,
              cwd: clone.checkout,
            },),).toStrictEqual(WHOLE_TREE,);
          },
        },),
      ],
    },),
  ],
},);
