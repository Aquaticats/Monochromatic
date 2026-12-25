/**
 Which files `listFilesWithGit` answers, and that it asks without walking the
 folders it has no business in.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';
import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
  sep,
} from 'node:path';

import { countDiskWork, } from '../dist/final/node/count-disk-work-of-a-run.mjs';
import { listFilesWithGit, } from '../dist/final/node/list-files-with-git.mjs';
import { scratchRoot, } from '../dist/final/node/scratch-root.mjs';
import { fixtureGitEnvironment, } from './git-fixture-environment-for-tests.ts';

//region Fixtures

/**
 Built module a counted run imports.
 */
const BUILT = new URL('../dist/final/node/list-files-with-git.mjs', import.meta.url,).href;

/**
 Files of the fixture repository that Git is told of.
 */
const ADDED: readonly string[] = [
  '.gitignore',
  'package/a/b/BUILD',
  'package/a/b/src/deleted.ts',
  'package/a/b/src/kept.ts',
  'package/a/b/src/name with space é.ts',
  'package/a/b/src/sparse.ts',
  'package/a/b/src/tracked.ts',
];

/**
 Files in the ignored folder of the fixture, several folders deep.
 */
const IGNORED: readonly string[] = [
  'package/a/b/dist/one/ignored.ts',
  'package/a/b/dist/two/three/ignored.ts',
];

/**
 Git runs as a throwaway repository's should: the standing Git, and none of this
 account's settings. The helper passes this process's environment to Git, so it
 is set on the process for as long as this file runs.
 */
const environment = fixtureGitEnvironment();
Object.assign(
  process.env,
  {
    PATH: environment.PATH,
    GIT_CONFIG_NOSYSTEM: environment.GIT_CONFIG_NOSYSTEM,
    GIT_CONFIG_GLOBAL: environment.GIT_CONFIG_GLOBAL,
  },
);

/**
 Runs one Git command in the fixture and fails when Git does.

 @param folder - fixture's folder

 @param args - command and its arguments
 */
function git({
  folder,
  args,
}: {
  readonly folder: string;
  readonly args: readonly string[];
},): void {
  /**
   How the command ended.
   */
  const run = spawnSync(
    'git',
    args,
    {
      cwd: folder,
      env: environment,
      encoding: 'utf8',
    },
  );
  if (run.status !== 0)
    throw new Error(`git ${args.join(' ',)} failed: ${run.stderr}`,);
}

/**
 A repository holding a tracked file of each kind: present, deleted from the
 working folder, marked to be skipped and absent, marked to be skipped and
 present, beside a new file and an ignored folder.

 @returns The fixture's folder, removed when disposed
 */
async function fixtureRepository(): Promise<Awaited<ReturnType<typeof mkdtempDisposable>>> {
  /**
   Fixture's folder.
   */
  const folder = await mkdtempDisposable(join(
    scratchRoot(),
    'list-files-with-git-',
  ),);
  await Promise.all([
    ...ADDED,
    ...IGNORED,
    'package/a/b/src/new.ts',
  ].map(async function writeOne(path,): Promise<void> {
    await mkdir(
      dirname(join(
        folder.path,
        path,
      ),),
      { recursive: true, },
    );
    await writeFile(
      join(
        folder.path,
        path,
      ),
      path === '.gitignore' ? 'dist/\n' : '',
    );
  },),);
  git({
    folder: folder.path,
    args: ['init', '--quiet',],
  },);
  git({
    folder: folder.path,
    args: ['add', '--', ...ADDED,],
  },);
  git({
    folder: folder.path,
    args: ['update-index', '--skip-worktree', 'package/a/b/src/kept.ts', 'package/a/b/src/sparse.ts',],
  },);
  await rm(join(
    folder.path,
    'package/a/b/src/deleted.ts',
  ),);
  await rm(join(
    folder.path,
    'package/a/b/src/sparse.ts',
  ),);
  return folder;
}

/**
 Tracked files the working folder holds.
 */
const PRESENT: readonly string[] = [
  '.gitignore',
  'package/a/b/BUILD',
  'package/a/b/src/kept.ts',
  'package/a/b/src/name with space é.ts',
  'package/a/b/src/tracked.ts',
];

/**
 What one listing did to the files of the fixture outside Git's own.
 */
type ListingWork = {
  /**
   Folders it listed, relative to the fixture, sorted.
   */
  readonly listed: readonly string[];

  /**
   Files it looked up, relative to the fixture, sorted.
   */
  readonly lookedUp: readonly string[];
};

/**
 Counts one listing of the fixture's TypeScript files, all but the sparse one, in
 a process of its own.

 @param folder - fixture's folder

 @param filesAskedFor - which files the listing asks for

 @returns What it listed and what it looked up
 */
async function workOfAListing({
  folder,
  filesAskedFor,
}: {
  readonly folder: string;
  readonly filesAskedFor: 'tracked' | 'tracked-and-new';
},): Promise<ListingWork> {
  /**
   What the process touched.
   */
  const run = await countDiskWork({
    command: process.execPath,
    args: [
      '--input-type=module',
      '--eval',
      `import { listFilesWithGit } from ${JSON.stringify(BUILT,)};
      await listFilesWithGit({ repositoryRoot: ${JSON.stringify(folder,)}, filesAskedFor: ${JSON.stringify(filesAskedFor,)}, pathspecs: [':(glob)package/**/*.ts', ':(exclude,glob)**/sparse.ts'] });`,
    ],
    env: environment,
    cwd: folder,
    folders: [folder,],
  },);
  /**
   Each touched path relative to the fixture, without Git's own folder.
   */
  const touched = [...run.paths,]
    .map(function inFixture([path, work,],) {
      return {
        path: relative(
          folder,
          path,
        )
          .split(sep,)
          .join('/',),
        work,
      };
    },)
    .filter(function isOutsideGit({ path, },): boolean {
      return (path !== '.git') && (!path.startsWith('.git/',));
    },);
  return {
    listed: touched
      .filter(function isListed({ work, },): boolean {
        return work.listings > 0;
      },)
      .map(function pathOf({ path, },): string {
        return path;
      },)
      .toSorted(),
    lookedUp: touched
      .filter(function isLookedUp({ work, },): boolean {
        return work.stats > 0;
      },)
      .map(function pathOf({ path, },): string {
        return path;
      },)
      .toSorted(),
  };
}

//endregion Fixtures

await describe({
  name: listFilesWithGit.name,
  concurrency: 1,
  children: [
    it({
      name: 'answers the tracked files the working folder holds, and new ones when asked for them',
      fn: async () => {
        await using fixture = await fixtureRepository();
        expect(await listFilesWithGit({
          repositoryRoot: fixture.path,
          filesAskedFor: 'tracked',
        },),).toEqual(PRESENT,);
        expect(await listFilesWithGit({
          repositoryRoot: fixture.path,
          filesAskedFor: 'tracked-and-new',
        },),).toEqual([...PRESENT, 'package/a/b/src/new.ts',].toSorted(),);
      },
    },),

    it({
      name: 'narrows the listing to the pathspecs',
      fn: async () => {
        await using fixture = await fixtureRepository();
        expect(await listFilesWithGit({
          repositoryRoot: fixture.path,
          filesAskedFor: 'tracked',
          pathspecs: [':(glob)package/*/*/BUILD',],
        },),).toEqual(['package/a/b/BUILD',],);
      },
    },),

    it({
      name: 'lists the folder it is given when the environment names another repository',
      fn: async () => {
        await using fixture = await fixtureRepository();
        /**
         Value to put back, absent when the variable was.
         */
        const before = process.env.GIT_DIR;
        process.env.GIT_DIR = join(
          fixture.path,
          'no-such-repository',
        );
        try {
          expect(await listFilesWithGit({
            repositoryRoot: fixture.path,
            filesAskedFor: 'tracked',
          },),).toEqual(PRESENT,);
        }
        finally {
          if (before === undefined)
            delete process.env.GIT_DIR;
          else
            process.env.GIT_DIR = before;
        }
      },
    },),

    it({
      name: 'lists no folder for tracked files and looks up only the files it answers about',
      fn: async () => {
        await using fixture = await fixtureRepository();
        /**
         Work of asking for tracked files.
         */
        const work = await workOfAListing({
          folder: fixture.path,
          filesAskedFor: 'tracked',
        },);
        expect(work.listed,).toEqual([],);
        // The count sees lookups at all, so the empty answers here say something.
        expect(work.lookedUp,).toContain('package/a/b/src/tracked.ts',);
        // Git asked with `--deleted` and a pathspec that excludes would look up every file of its index.
        expect(work.lookedUp,).not.toContain('package/a/b/BUILD',);
      },
    },),

    it({
      name: 'lists no ignored folder when it asks for new files too',
      fn: async () => {
        await using fixture = await fixtureRepository();
        /**
         Work of asking for new files too.
         */
        const work = await workOfAListing({
          folder: fixture.path,
          filesAskedFor: 'tracked-and-new',
        },);
        expect(work.listed.filter(function isIgnored(path,): boolean {
          return path.startsWith('package/a/b/dist',);
        },),).toEqual([],);
        expect(work.listed,).toContain('package/a/b/src',);
      },
    },),
  ],
},);
