/**
 Tests for the daily update's lock-free guard when a merge lands during its run: the text decision, the reconciliation
 against a real Git repository, and the restore that keeps a merge's entry when a group fails.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  FILE_NOT_THERE,
  MERGE_CONFLICT,
  mergedTextOf,
  MergeConflictError,
  reconcilePathsWithHead,
  realEffects,
  renderIssue,
  restoreFiles,
  type DailyUpdateEffects,
  type FileText,
  type MergeTexts,
} from '../dist/final/node/testing.mjs';
import { run, } from './daily-update-whole-path-programs-fixture.ts';
import { put, runGitStep, } from './daily-update-whole-path-repository-fixture.ts';
import {
  environmentAFixtureChildMayInherit,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

/**
 Three-way merge stand-in that joins the sides on their own lines, so the guard's choice of sides is what the test shows.
 */
async function lineMerge({
  base,
  head,
  work,
}: {
  readonly base: string;
  readonly head: string;
  readonly work: string;
},): Promise<string> {
  /**
   Head lines the base does not hold.
   */
  const added = head.split('\n',)
    .filter(function notInBase(line,) {
      return !base.split('\n',)
        .includes(line,);
    },);
  /**
   Work lines that differ from the base.
   */
  const changed = work.split('\n',)
    .filter(function changedLine(line,) {
      return !base.split('\n',)
        .includes(line,);
    },);
  return [...changed, ...added,].join('\n',);
}

/**
 Reads one path through standing Git.

 @param root - absolute repository path

 @param args - arguments after `git`

 @returns standard output

 @throws Error when Git ends nonzero
 */
async function gitText(root: string, args: readonly string[],): Promise<string> {
  /**
   The Git step's answer.
   */
  const result = await run({
    program: standingGitProgram,
    args: ['-C', root, ...args,],
    directory: root,
    environment: {
      ...environmentAFixtureChildMayInherit(),
      GIT_AUTHOR_NAME: 'Fixture',
      GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
      GIT_COMMITTER_NAME: 'Fixture',
      GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      DBUS_SESSION_BUS_ADDRESS: undefined,
      XDG_RUNTIME_DIR: undefined,
    },
  },);
  if (result.exitCode !== 0)
    throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
  return result.stdout;
}

/**
 Builds a repository on main with a catalog before and after a feature merge.

 @param base - disposable folder that holds the repository

 @returns the repository path, the base catalog, its tightened text, the base head and the merged catalog

 @throws Error when a Git step fails
 */
async function mergeRepository(base: string,): Promise<{
  readonly root: string;
  readonly before: string;
  readonly tightened: string;
  readonly baseHead: string;
  readonly merged: string;
}> {
  /**
   Repository path.
   */
  const root = join(base, 'repository',);
  /**
   Catalog entries between the floor the update tightens and the entry the feature branch adds, so Git's three-way
   merge sees two separate changes rather than one shared hunk.
   */
  const between = [
    'bytes = ">=1.12.2"',
    'clap = ">=4.6.10"',
    'serde = ">=1.0.0"',
    'tokio = ">=1.0.0"',
    'regex = ">=1.0.0"',
    'libc = ">=0.2.0"',
    'log = ">=0.4.0"',
    'rand = ">=0.8.0"',
    'once_cell = ">=1.19.0"',
    'tempfile = ">=3.0.0"',
    '',
  ].join('\n',);
  /**
   Base catalog.
   */
  const before = `[catalog]\nbase64 = ">=0.23.1"\n${between}`;
  /**
   Catalog the update tightens the floor to.
   */
  const tightened = `[catalog]\nbase64 = ">=0.24.0"\n${between}`;
  /**
   Catalog the feature branch adds an entry to.
   */
  const merged = `[catalog]\nbase64 = ">=0.23.1"\n${between}cargo_metadata = ">=0.23.1"\n`;
  await mkdir(
    root,
    { recursive: true, },
  );
  /**
   Environment naming the fixture's author and Git configuration.
   */
  const environment = {
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    HOME: join(base, 'home',),
  };
  await runGitStep({
    args: ['init', '-q', '-b', 'main', '.',],
    root,
    environment,
  },);
  await put({
    path: join(root, 'rust-catalog.toml',),
    content: before,
  },);
  await runGitStep({
    args: ['add', 'rust-catalog.toml',],
    root,
    environment,
  },);
  await runGitStep({
    args: ['commit', '-q', '-m', 'base catalog', '--', 'rust-catalog.toml',],
    root,
    environment,
  },);
  await runGitStep({
    args: ['switch', '-q', '-c', 'feature',],
    root,
    environment,
  },);
  await writeFile(join(root, 'rust-catalog.toml',), merged,);
  await runGitStep({
    args: ['commit', '-q', '-a', '-m', 'add cargo_metadata',],
    root,
    environment,
  },);
  await runGitStep({
    args: ['switch', '-q', 'main',],
    root,
    environment,
  },);
  /**
   Head before the merge lands.
   */
  const baseHead = (await gitText(root, ['rev-parse', 'HEAD',],)).trim();
  return {
    root,
    before,
    tightened,
    baseHead,
    merged,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: mergedTextOf.name,
      children: [
        ...([
          ['head', { base: 'a\n', head: 'b\n', work: 'a\n', }, 'b\n',],
          ['work', { base: 'a\n', head: 'a\n', work: 'c\n', }, 'c\n',],
          ['equal sides', { base: 'a\n', head: 'b\n', work: 'b\n', }, 'b\n',],
          ['absence kept by a side that did not move', { base: FILE_NOT_THERE, head: 'b\n', work: FILE_NOT_THERE, }, 'b\n',],
        ] as const).map(function mapsCase([label, versions, expected,],) {
          return it({
            name: `keeps the side that moved: ${label}`,
            fn: async () => {
              /**
               The decision for those versions.
               */
              const merged = await mergedTextOf({ ...versions, mergeTexts: lineMerge, },);
              expect(merged,).toEqual({ kind: 'text', text: expected, },);
            },
          },);
        },),
        it({
          name: 'merges both changed sides through the three-way merge',
          fn: async () => {
            /**
             The decision for both changed sides.
             */
            const merged = await mergedTextOf({
              base: 'a\n',
              head: 'a\nb\n',
              work: 'a\nc\n',
              mergeTexts: async function combine() {
                return 'a\nc\nb\n';
              },
            },);
            expect(merged,).toEqual({ kind: 'text', text: 'a\nc\nb\n', },);
          },
        },),
        it({
          name: 'refuses a conflict and an add beside a change',
          fn: async () => {
            /**
             The decision a conflicting merge answers.
             */
            const conflicting = await mergedTextOf({
              base: 'a\n',
              head: 'b\n',
              work: 'c\n',
              mergeTexts: async function conflict() {
                return MERGE_CONFLICT;
              },
            },);
            expect(conflicting,).toEqual({ kind: 'conflict', },);
            /**
             The decision for an absence beside a change.
             */
            const absent = await mergedTextOf({
              base: FILE_NOT_THERE,
              head: 'b\n',
              work: 'c\n',
              mergeTexts: lineMerge,
            },);
            expect(absent,).toEqual({ kind: 'conflict', },);
          },
        },),
      ],
    },),
    describe({
      name: reconcilePathsWithHead.name,
      children: [
        it({
          name: 'carries the merge entry into the stand-in update stale catalog write',
          fn: async () => {
            await using disposable = await mkdtempDisposable(join(
              scratchRoot(),
              'daily-update-merge-guard-',
            ),);
            /**
             The disposable repository and its catalog versions.
             */
            const { root, before, tightened, baseHead, merged, } = await mergeRepository(disposable.path,);
            /**
             Effects over the real repository.
             */
            const effects = realEffects(root,);
            // The stand-in update read the catalog before the merge landed.
            expect(before,).toContain('base64',);
            await runGitStep({
              args: ['merge', '-q', '--ff-only', 'feature',],
              root,
              environment: {
                GIT_AUTHOR_NAME: 'Fixture',
                GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
                GIT_COMMITTER_NAME: 'Fixture',
                GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
              },
            },);
            // The stand-in update writes back what it read earlier over the entry the merge added.
            await writeFile(join(root, 'rust-catalog.toml',), tightened,);
            // Without the guard this is the loss: the merged entry is gone.
            expect(await readFile(join(root, 'rust-catalog.toml',), 'utf8',),).toBe(tightened,);
            /**
             The branch head after reconciliation.
             */
            const headAfter = await reconcilePathsWithHead({
              effects,
              baseHead,
              paths: ['rust-catalog.toml',],
            },);
            expect(headAfter,).not.toBe(baseHead,);
            /**
             The catalog after the guard reconciled the stale write with the merge.
             */
            const stored = await readFile(join(root, 'rust-catalog.toml',), 'utf8',);
            expect(stored,).toContain('base64 = ">=0.24.0"',);
            expect(stored,).toContain('cargo_metadata = ">=0.23.1"',);
            expect(merged,).toContain('cargo_metadata',);
          },
        },),
        it({
          name: 'leaves the update text alone when no merge moved the branch',
          fn: async () => {
            /**
             A fake world whose head never moves.
             */
            const files = new Map<string, FileText>([['/r/a', 'work',],],);
            /**
             Effects over that world.
             */
            const effects: DailyUpdateEffects = {
              repository: '/r',
              runCommand: () => Promise.reject(new Error('no command is run',)),
              dirtyPaths: () => Promise.resolve([],),
              trackedPaths: () => Promise.resolve(['a',],),
              readText: (path,) => Promise.resolve(files.get(path,) ?? FILE_NOT_THERE,),
              writeText: ({ absolutePath, text, },) => {
                files.set(absolutePath, text,);
                return Promise.resolve();
              },
              removeFile: (absolutePath,) => {
                files.delete(absolutePath,);
                return Promise.resolve();
              },
              commit: () => Promise.resolve(),
              headCommit: () => Promise.resolve('h1',),
              textAtCommit: () => Promise.resolve(FILE_NOT_THERE,),
              mergeTexts: () => Promise.reject(new Error('no merge is needed',)),
              notify: () => Promise.resolve(),
              log: () => undefined,
            };
            /**
             The head the guard answers with.
             */
            const head = await reconcilePathsWithHead({
              effects,
              baseHead: 'h1',
              paths: ['a',],
            },);
            expect(head,).toBe('h1',);
            expect(files.get('/r/a',),).toBe('work',);
          },
        },),
        it({
          name: 'throws a conflict naming the path and writes neither side',
          fn: async () => {
            /**
             Files on disk in the fake world.
             */
            const files = new Map<string, FileText>([['/r/a', 'work',],],);
            /**
             Effects whose head moved and whose texts conflict.
             */
            const effects: DailyUpdateEffects = {
              repository: '/r',
              runCommand: () => Promise.reject(new Error('no command is run',)),
              dirtyPaths: () => Promise.resolve([],),
              trackedPaths: () => Promise.resolve(['a',],),
              readText: (path,) => Promise.resolve(files.get(path,) ?? FILE_NOT_THERE,),
              writeText: ({ absolutePath, text, },) => {
                files.set(absolutePath, text,);
                return Promise.resolve();
              },
              removeFile: (absolutePath,) => {
                files.delete(absolutePath,);
                return Promise.resolve();
              },
              commit: () => Promise.resolve(),
              headCommit: () => Promise.resolve('h2',),
              textAtCommit: ({ commit, },) => Promise.resolve(commit === 'h1' ? 'base' : 'head',),
              mergeTexts: async function conflict() {
                return MERGE_CONFLICT;
              },
              notify: () => Promise.resolve(),
              log: () => undefined,
            };
            /**
             What the guard threw.
             */
            let caught: unknown;
            try {
              await reconcilePathsWithHead({
                effects,
                baseHead: 'h1',
                paths: ['a',],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(MergeConflictError,);
            expect((caught as MergeConflictError).paths,).toEqual(['a',],);
            expect(files.get('/r/a',),).toBe('work',);
          },
        },),
      ],
    },),
    describe({
      name: renderIssue.name,
      children: [
        it({
          name: 'names the commits that landed during the run, not made by the update',
          fn: async () => {
            /**
             The rendered issue.
             */
            const issue = renderIssue({
              check: {
                package: 'package/a/b',
                kind: 'typescript',
                task: 'lint:types',
                timeoutMs: 1,
              },
              firstError: {
                code: 'TS2307',
                message: 'cannot find module',
                excerpt: 'error TS2307: cannot find module',
              },
              updateCommits: ['update0001',],
              baselineCommit: 'base0001',
              moves: [],
              landedCommits: [{
                commit: 'merge0001',
                subject: 'a merge that landed during the run',
              },],
            },);
            expect(issue.body,).toContain('`merge0001` a merge that landed during the run',);
            expect(issue.comment,).toContain('`merge0001` a merge that landed during the run',);
          },
        },),
      ],
    },),
    describe({
      name: restoreFiles.name,
      children: [
        it({
          name: 'puts back the merged branch text rather than the pre-merge snapshot',
          fn: async () => {
            /**
             Files on disk in the fake world.
             */
            const files = new Map<string, FileText>([['/r/a', 'stale',],],);
            /**
             Effects whose head moved since the snapshot.
             */
            const effects: DailyUpdateEffects = {
              repository: '/r',
              runCommand: () => Promise.reject(new Error('no command is run',)),
              dirtyPaths: () => Promise.resolve([],),
              trackedPaths: () => Promise.resolve(['a',],),
              readText: (path,) => Promise.resolve(files.get(path,) ?? FILE_NOT_THERE,),
              writeText: ({ absolutePath, text, },) => {
                files.set(absolutePath, text,);
                return Promise.resolve();
              },
              removeFile: (absolutePath,) => {
                files.delete(absolutePath,);
                return Promise.resolve();
              },
              commit: () => Promise.resolve(),
              headCommit: () => Promise.resolve('h2',),
              textAtCommit: () => Promise.resolve('merged',),
              mergeTexts: () => Promise.reject(new Error('no merge is needed',)),
              notify: () => Promise.resolve(),
              log: () => undefined,
            };
            await restoreFiles({
              effects,
              snapshot: new Map([['/r/a', 'before',],],),
              baseHead: 'h1',
            },);
            expect(files.get('/r/a',),).toBe('merged',);
          },
        },),
      ],
    },),
  ],
},);
