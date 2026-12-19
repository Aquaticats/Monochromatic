/**
 Tests for reading a timestamp's UTC author offset, for the content-changing
 commit query's line format, for the skip-list filter over its result, and for
 the dates a throwaway repository yields.
 
 The date tests build their own repository, so they read git's real answer
 rather than a stand-in for it: a file is added, moved, edited, then rewrapped in
 one more commit that the skip list names. A listed commit must date nothing, and
 the same repository read without the list must show the difference.
 
 @module
 */

import {
  mkdtemp,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import spawn from 'nano-spawn';

import {
  ABSENT,
  authorOffsetMinutes,
  dropSkippedCommits,
  getPostDates,
  getPostDatesForFiles,
  splitCommitAuthorDate,
  textChangedWords,
  UPDATED_DATE_SKIP_HASHES,
  UPDATED_DATE_SKIP_HASH_SET,
  wordsOutsideCodeBlocks,
  type CommitAuthorDate,
} from '../../dist/final/node/index.mjs';

//region Fixtures

/**
 Length of a full commit hash, as `git rev-parse` writes one.
 
 A short hash of another length never matches a listed entry, so the list's own
 test holds every entry to this length.
 */
const FULL_COMMIT_HASH_LENGTH = 40;

/**
 Characters a full commit hash is spelled with.
 */
const HEX_DIGITS = new Set([
  '0', '1', '2', '3', '4', '5', '6', '7',
  '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
],);

/**
 Author dates the fixture commits are made at, oldest first.
 
 Fixed rather than taken from the clock, so a date assertion says which commit
 the build picked and not merely that it picked one.
 */
const FIXTURE_DATES = {
  added: '2026-01-01T00:00:00+00:00',
  moved: '2026-01-02T00:00:00+00:00',
  edited: '2026-01-03T00:00:00+00:00',
  rewrapped: '2026-01-04T00:00:00+00:00',
} as const;

/**
 Author dates for the whitespace and code-block fixture commits.
 */
const WHITESPACE_DATES = {
  added: '2026-02-01T00:00:00+00:00',
  wrapped: '2026-02-02T00:00:00+00:00',
  codeSpaced: '2026-02-03T00:00:00+00:00',
  rewrapped: '2026-02-04T00:00:00+00:00',
} as const;

/**
 Logger the date tests hand to `getPostDates`, tagged as the test's own so a log
 line names its caller.
 */
const testLogger = tagged({
  tag: 'git-dates-test',
  l: logger,
},);

/**
 Report whether a string is a full commit hash and nothing else.
 
 @param value - candidate text
 
 @returns `true` when `value` is 40 characters of lowercase hex
 */
function isFullCommitHash(value: string,): boolean {
  return (value.length === FULL_COMMIT_HASH_LENGTH)
    && value.split('',)
      .every(function isHexDigit(character,) {
        return HEX_DIGITS.has(character,);
      },);
}

/**
 Returns the value an operation threw, so a test can assert on it.
 
 @param operation - work expected to throw, synchronous or asynchronous
 
 @returns whatever the operation threw
 
 @throws when the operation returns instead of throwing, so a test that lost its
   subject fails loudly instead of asserting against nothing
 */
async function errorFrom(operation: () => unknown,): Promise<unknown> {
  try {
    await operation();
  }
  catch (error) {
    return error;
  }
  throw new Error('the operation returned a value instead of throwing',);
}

/**
 Runs one git command in a fixture repository.
 
 The shared fixture Git environment names the standing Git, skips the account's
 Git configuration, omits the session places, and keeps the fixture's own home,
 so the fixture reaches neither the account's Git configuration nor a service
 manager of this machine.
 
 @param directory - fixture repository to run in
 
 @param args - git subcommand and arguments
 
 @param authorDate - author and committer date to stamp, `undefined` for the clock
 
 @returns captured stdout
 */
async function runFixtureGit(
  {
    directory,
    args,
    authorDate,
  }: {
    readonly directory: string;
    readonly args: readonly string[];
    readonly authorDate?: string;
  },
): Promise<string> {
  /**
   Environment overrides, merged over the test process's own environment.
  */
  const env = {
    ...fixtureGitEnvironment(),
    HOME: directory,
    GIT_TERMINAL_PROMPT: '0',
    GIT_AUTHOR_NAME: 'Fixture Author',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture Author',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    ...(authorDate === undefined ? {} : {
      GIT_AUTHOR_DATE: authorDate,
      GIT_COMMITTER_DATE: authorDate,
    }),
  };
  /**
   Captured stdout of the git command.
   */
  const { stdout, } = await spawn(
    standingGitProgram,
    args,
    {
      cwd: directory,
      env,
    },
  );
  return stdout;
}

/**
 Commits the named paths at one author date and returns the new commit's hash.
 
 Every path is staged and then named on the commit itself, so the fixture's
 standing Git commits exactly those paths.
 
 @param directory - fixture repository
 
 @param message - commit subject
 
 @param authorDate - author and committer date to stamp
 
 @param paths - repository-relative paths the commit covers
 
 @returns full hash of the commit just made
 */
async function commitFixture(
  {
    directory,
    message,
    authorDate,
    paths,
  }: {
    readonly directory: string;
    readonly message: string;
    readonly authorDate: string;
    readonly paths: readonly string[];
  },
): Promise<string> {
  await runFixtureGit({
    directory,
    args: [
      'add',
      '--all',
      '--',
      '.',
    ],
  },);
  await runFixtureGit({
    directory,
    authorDate,
    args: [
      'commit',
      '--quiet',
      '--message',
      message,
      '--',
      ...paths,
    ],
  },);
  /**
   Hash of the commit just made, read back from `HEAD`.
  */
  const head = await runFixtureGit({
    directory,
    args: [
      'rev-parse',
      'HEAD',
    ],
  },);
  return head.trim();
}

/**
 A throwaway repository holding one post file with a four-commit history.
 */
type FixtureRepository = {
  /**
   Repository root of the fixture.
  */
  readonly directory: string;
  /**
   Absolute path of the post file the four commits touched.
  */
  readonly postPath: string;
  /**
   Hash of the commit that rewrapped the file, the one the skip list names.
  */
  readonly rewrappedHash: string;
};

/**
 Builds a repository whose post file was added, moved, edited, then rewrapped.
 
 Each commit carries its own author date, so a test names the commit a date came
 from instead of comparing two spans of the clock.
 
 @returns the fixture's directory, file path and commit hashes
 */
async function buildFixtureRepository(): Promise<FixtureRepository> {
  /**
   Unique scratch directory for this fixture, never the system temporary
   directory.
  */
  const directory = await mkdtemp(join(
    scratchRoot(),
    'git-dates-fixture-',
  ),);
  await runFixtureGit({
    directory,
    args: [
      'init',
      '--quiet',
      '.',
    ],
  },);
  /**
   Repository-relative name the file starts under.
  */
  const originalPath = 'post.mdx';
  /**
   Repository-relative name the file is moved to.
  */
  const movedPath = 'moved.mdx';
  await writeFile(
    join(
      directory,
      originalPath,
    ),
    'one\ntwo\nthree\nfour\nfive\n',
  );
  await commitFixture({
    directory,
    message: 'add the post',
    authorDate: FIXTURE_DATES.added,
    paths: [originalPath,],
  },);
  await runFixtureGit({
    directory,
    args: [
      'mv',
      originalPath,
      movedPath,
    ],
  },);
  await commitFixture({
    directory,
    message: 'move the post',
    authorDate: FIXTURE_DATES.moved,
    paths: [originalPath, movedPath,],
  },);
  await writeFile(
    join(
      directory,
      movedPath,
    ),
    'one\ntwo\nthree\nfour\nFIVE\n',
  );
  await commitFixture({
    directory,
    message: 'edit the post',
    authorDate: FIXTURE_DATES.edited,
    paths: [movedPath,],
  },);
  await writeFile(
    join(
      directory,
      movedPath,
    ),
    'one\ntwo\nthree\nfour\nFIVE\nsix\n',
  );
  /**
   Hash of the commit that rewrapped the file, and the hash the tests list.
  */
  const rewrappedHash = await commitFixture({
    directory,
    message: 'rewrap the post',
    authorDate: FIXTURE_DATES.rewrapped,
    paths: [movedPath,],
  },);
  return {
    directory,
    postPath: join(
      directory,
      movedPath,
    ),
    rewrappedHash,
  };
}

/**
 Repository the date readings share: after it is built, a test only reads it,
 so the readings can run concurrently.
 */
const fixture = await buildFixtureRepository();

/**
 Repository holding a post whose newer commits changed only white space,
 another whose code block whitespace changed, and one whose only commits are
 whitespace-only.
 */
type WhitespaceFixture = {
  readonly directory: string;
  readonly prosePath: string;
  readonly codePath: string;
  readonly blankFirstPath: string;
  readonly editedPath: string;
};

/**
 Builds the whitespace and code-block fixture repository.
 
 @returns fixture directory and its three post paths
 */
async function buildWhitespaceRepository(): Promise<WhitespaceFixture> {
  /**
   Unique scratch directory for the fixture.
   */
  const directory = await mkdtemp(join(
    scratchRoot(),
    'git-dates-whitespace-fixture-',
  ),);
  await runFixtureGit({
    directory,
    args: ['init', '--quiet', '.',],
  },);
  await writeFile(
    join(directory, 'prose.mdx',),
    'one\ntwo\nthree\n\n```ts\n  code\n```\n',
  );
  await writeFile(
    join(directory, 'code.mdx',),
    'text\n\n~~~\n  code\n~~~\n',
  );
  await writeFile(
    join(directory, 'blank-first.mdx',),
    '  \n\n',
  );
  await writeFile(
    join(directory, 'edited.mdx',),
    'one\ntwo\n',
  );
  await commitFixture({
    directory,
    message: 'add the whitespace fixture posts',
    authorDate: WHITESPACE_DATES.added,
    paths: [
      'prose.mdx',
      'code.mdx',
      'blank-first.mdx',
      'edited.mdx',
    ],
  },);
  await writeFile(
    join(directory, 'prose.mdx',),
    'one two three\n\n```ts\n  code\n```\n',
  );
  await writeFile(
    join(directory, 'blank-first.mdx',),
    '\n   \n',
  );
  await writeFile(
    join(directory, 'edited.mdx',),
    'one TWO\n',
  );
  await commitFixture({
    directory,
    message: 'rewrap prose and blank-first and change a word in edited',
    authorDate: WHITESPACE_DATES.wrapped,
    paths: [
      'prose.mdx',
      'blank-first.mdx',
      'edited.mdx',
    ],
  },);
  await writeFile(
    join(directory, 'code.mdx',),
    'text\n\n~~~\n   code\n~~~\n',
  );
  await commitFixture({
    directory,
    message: 'change spacing inside the code block',
    authorDate: WHITESPACE_DATES.codeSpaced,
    paths: ['code.mdx',],
  },);
  await writeFile(
    join(directory, 'edited.mdx',),
    'one\nTWO\n',
  );
  await commitFixture({
    directory,
    message: 'move the line break in edited without changing its words',
    authorDate: WHITESPACE_DATES.rewrapped,
    paths: ['edited.mdx',],
  },);
  return {
    directory,
    prosePath: join(directory, 'prose.mdx',),
    codePath: join(directory, 'code.mdx',),
    blankFirstPath: join(directory, 'blank-first.mdx',),
    editedPath: join(directory, 'edited.mdx',),
  };
}

/**
 Shared fixture repository with whitespace-only and code-block history.
 */
const whitespaceFixture = await buildWhitespaceRepository();

/**
 Repository holding a single commit whose hash the skip list names.
 */
async function buildSingleListedCommitRepository(): Promise<{
  readonly directory: string;
  readonly postPath: string;
  readonly hash: string;
}> {
  /**
   Unique scratch directory for this fixture.
  */
  const directory = await mkdtemp(join(
    scratchRoot(),
    'git-dates-listed-only-fixture-',
  ),);
  await runFixtureGit({
    directory,
    args: [
      'init',
      '--quiet',
      '.',
    ],
  },);
  await writeFile(
    join(
      directory,
      'post.mdx',
    ),
    'only one commit touches this file\n',
  );
  /**
   Hash of the fixture's only commit, which the test lists as skipped.
  */
  const hash = await commitFixture({
    directory,
    message: 'add the post',
    authorDate: FIXTURE_DATES.added,
    paths: ['post.mdx',],
  },);
  return {
    directory,
    postPath: join(
      directory,
      'post.mdx',
    ),
    hash,
  };
}

//endregion Fixtures

/**
 Timestamp/offset pairs covering every shape the parser has to tell apart.
 */
const OFFSET_CASES = [
  {
    timestamp: '2026-05-14T06:00:00+08:00',
    expected: 480,
    reason: 'an eastern offset written by git log --format=%aI',
  },
  {
    timestamp: '2026-05-14T06:00:00-05:00',
    expected: -300,
    reason: 'a western offset',
  },
  {
    timestamp: '2026-05-14T06:00:00+00:00',
    expected: 0,
    reason: 'UTC written as a zero offset',
  },
  {
    timestamp: '2026-05-14T06:00:00Z',
    expected: 0,
    reason: 'UTC written with the Z designator, as the GitHub API does',
  },
  {
    timestamp: '2026-05-14T06:00:00',
    expected: 0,
    reason: 'a timestamp carrying no offset at all',
  },
  {
    timestamp: '2026-05-14T06:00:00+05:30',
    expected: 330,
    reason: 'a half-hour offset',
  },
  {
    timestamp: '2026-05-14T06:00:00+8:00',
    expected: 0,
    reason: 'a malformed offset whose hour field is not two digits',
  },
] as const;

/**
 Commit pairs the skip-list filter is driven with.
 */
const COMMIT_PAIRS: readonly CommitAuthorDate[] = [
  {
    hash: '1111111111111111111111111111111111111111',
    authorDate: '2026-03-01T00:00:00+00:00',
  },
  {
    hash: '2222222222222222222222222222222222222222',
    authorDate: '2026-02-01T00:00:00+00:00',
  },
  {
    hash: '3333333333333333333333333333333333333333',
    authorDate: '2026-01-01T00:00:00+00:00',
  },
] as const;

await describe({
  name: '',
  timeout: 60_000,
  children: [
    //region Author offset

    describe({
      name: authorOffsetMinutes.name,
      children: OFFSET_CASES.map(function offsetCase({ timestamp, expected, reason, },) {
        return it({
          name: `reads ${String(expected,)} minutes from ${timestamp} (${reason})`,
          fn: async function readsOffset(): Promise<void> {
            expect(authorOffsetMinutes(timestamp,),).toBe(expected,);
          },
        },);
      },),
    },),

    //endregion Author offset

    //region The query's line format

    //region Word comparison

    describe({
      name: wordsOutsideCodeBlocks.name,
      children: [
        it({
          name: 'collapses line breaks and margins outside fenced code blocks',
          fn: async function collapsesProse(): Promise<void> {
            expect(wordsOutsideCodeBlocks('one\ntwo\n',),).toBe(
              wordsOutsideCodeBlocks('one two\n',),
            );
            expect(textChangedWords({
              before: 'one\r\ntwo\r\n',
              after: 'one two\n',
            },),).toBe(false,);
            expect(textChangedWords({
              before: 'one\n two\n three\n',
              after: 'one\ntwo three\n',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'treats CRLF and LF line endings inside a code block as the same content',
          fn: async function crlfCodeBlock(): Promise<void> {
            expect(textChangedWords({
              before: 'text\n\n```ts\n  x\n```\n',
              after: 'text\r\n\r\n```ts\r\n  x\r\n```\r\n',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'keeps indentation inside backtick and tilde code blocks',
          fn: async function keepsCodeWhitespace(): Promise<void> {
            expect(textChangedWords({
              before: '```ts\n  x\n```\n',
              after: '```ts\n x\n```\n',
            },),).toBe(true,);
            expect(textChangedWords({
              before: '~~~\r\n\tx\r\n~~~\r\n',
              after: '~~~\r\n x\r\n~~~\r\n',
            },),).toBe(true,);
            expect(textChangedWords({
              before: '```\nunclosed\n',
              after: '```\nunclosed \n',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'ignores fence indentation and treats a backtick in an info string as prose',
          fn: async function fenceEdges(): Promise<void> {
            expect(textChangedWords({
              before: ' ```\nx\n ```\n',
              after: '```\nx\n```\n',
            },),).toBe(false,);
            expect(textChangedWords({
              before: '```not`fence\n  a\n',
              after: '```not`fence\na\n',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports a changed word as a word change',
          fn: async function wordChanged(): Promise<void> {
            expect(textChangedWords({
              before: 'one two\n',
              after: 'one three\n',
            },),).toBe(true,);
          },
        }),
      ],
    },),

    //endregion Word comparison

    describe({
      name: splitCommitAuthorDate.name,
      children: [
        it({
          name: 'splits a full hash from the ISO-8601 author date that follows it',
          fn: async function splitsWellFormedLine(): Promise<void> {
            expect(splitCommitAuthorDate(
              '616bd6a8d521194264147c5148264c26516a9f41 2025-02-02T17:32:03-05:00',
            ),).toEqual({
              hash: '616bd6a8d521194264147c5148264c26516a9f41',
              authorDate: '2025-02-02T17:32:03-05:00',
            },);
          },
        },),
        it({
          name: 'rejects a line with no author date after the hash',
          fn: async function rejectsLineWithoutDate(): Promise<void> {
            /** Error the split threw instead of returning a pair. */
            const caught = await errorFrom(function split(): unknown {
              return splitCommitAuthorDate('616bd6a8d521194264147c5148264c26516a9f41',);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('616bd6a8d521194264147c5148264c26516a9f41',);
          },
        },),
      ],
    },),

    //endregion The query's line format

    //region The skip-list filter

    describe({
      name: dropSkippedCommits.name,
      children: [
        it({
          name: 'keeps every commit when the list names none of them',
          fn: async function keepsAll(): Promise<void> {
            expect(dropSkippedCommits({
              commits: COMMIT_PAIRS,
              skipHashes: new Set<string>(),
            },),).toEqual(COMMIT_PAIRS,);
          },
        },),
        it({
          name: 'drops a listed commit in the middle and keeps the order of the rest',
          fn: async function dropsMiddle(): Promise<void> {
            expect(dropSkippedCommits({
              commits: COMMIT_PAIRS,
              skipHashes: new Set(['2222222222222222222222222222222222222222',],),
            },),).toEqual([
              COMMIT_PAIRS[0],
              COMMIT_PAIRS[2],
            ],);
          },
        },),
        it({
          name: 'drops a listed newest commit, leaving the next older one first',
          fn: async function dropsNewest(): Promise<void> {
            expect(dropSkippedCommits({
              commits: COMMIT_PAIRS,
              skipHashes: new Set(['1111111111111111111111111111111111111111',],),
            },).at(0,),).toEqual(COMMIT_PAIRS[1],);
          },
        },),
        it({
          name: 'drops every commit when the list names all of them',
          fn: async function dropsAll(): Promise<void> {
            expect(dropSkippedCommits({
              commits: COMMIT_PAIRS,
              skipHashes: new Set(COMMIT_PAIRS.map(function hashOf(commit,) {
                return commit.hash;
              },),),
            },),).toEqual([],);
          },
        },),
        it({
          name: 'has nothing to drop when the file has no commit',
          fn: async function nothingToDrop(): Promise<void> {
            expect(dropSkippedCommits({
              commits: [],
              skipHashes: UPDATED_DATE_SKIP_HASH_SET,
            },),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The skip-list filter

    //region The checked-in list

    describe({
      name: 'UPDATED_DATE_SKIP_HASHES',
      children: [
        it({
          name: 'holds the same full commit hashes as the set built from it',
          fn: async function holdsFullHashes(): Promise<void> {
            expect(UPDATED_DATE_SKIP_HASHES.length,).toBe(UPDATED_DATE_SKIP_HASH_SET.size,);
          },
        },),
        ...UPDATED_DATE_SKIP_HASHES.map(function hashShape(hash,) {
          return it({
            name: `holds ${hash} as a full commit hash`,
            fn: async function fullHash(): Promise<void> {
              expect(isFullCommitHash(hash,),).toBe(true,);
            },
          },);
        },),
      ],
    },),

    //endregion The checked-in list

    //region Dates from a real repository

    describe({
      name: getPostDates.name,
      children: [
        it({
          name: 'takes published from the commit that added the file, across a later move',
          fn: async function publishedAcrossMove(): Promise<void> {
            /** Dates the build resolved for the fixture's post file. */
            const dates = await getPostDates({
              filePath: fixture.postPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: fixture.directory,
              skipHashes: new Set([fixture.rewrappedHash,],),
            },);
            expect(dates.published,).toEqual(new Date(FIXTURE_DATES.added,),);
          },
        },),
        it({
          name: 'takes updated from the newest content change the skip list does not name',
          fn: async function updatedFromEdit(): Promise<void> {
            /** Dates the build resolved for the fixture's post file. */
            const dates = await getPostDates({
              filePath: fixture.postPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: fixture.directory,
              skipHashes: new Set([fixture.rewrappedHash,],),
            },);
            expect(dates.updated,).toEqual(new Date(FIXTURE_DATES.edited,),);
            expect(dates.updatedOffsetMinutes,).toBe(0,);
          },
        },),
        it({
          name: 'shows the rewrapped date once the list stops naming that commit',
          fn: async function listedCommitMoves(): Promise<void> {
            /** Dates resolved with the rewrap commit listed as skipped. */
            const listed = await getPostDates({
              filePath: fixture.postPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: fixture.directory,
              skipHashes: new Set([fixture.rewrappedHash,],),
            },);
            /** Dates resolved from the same repository with an empty skip list. */
            const unlisted = await getPostDates({
              filePath: fixture.postPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: fixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(unlisted.updated,).toEqual(new Date(FIXTURE_DATES.rewrapped,),);
            expect(unlisted.updated,).not.toEqual(listed.updated,);
          },
        },),
        it({
          name: 'never dates the post by the commit that only moved the file',
          fn: async function moveIsNotADate(): Promise<void> {
            /** Dates resolved with an empty skip list, so git is the only filter. */
            const dates = await getPostDates({
              filePath: fixture.postPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: fixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(dates.published,).not.toEqual(new Date(FIXTURE_DATES.moved,),);
            expect(dates.updated,).not.toEqual(new Date(FIXTURE_DATES.moved,),);
          },
        },),
        it({
          name: 'falls back to file mtime for a file with no commit at all',
          fn: async function untrackedFileFallsBack(): Promise<void> {
            /** Untracked file written into the shared fixture, never committed. */
            const filePath = join(
              fixture.directory,
              'untracked.mdx',
            );
            await writeFile(
              filePath,
              'authored, not committed\n',
            );
            /** Modification time the fallback is expected to read. */
            const { mtimeMs, } = await stat(filePath,);
            /** Dates resolved for the untracked file. */
            const dates = await getPostDates({
              filePath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: fixture.directory,
            },);
            expect(dates.published.getTime(),).toBe(Math.trunc(mtimeMs,),);
            expect(dates.updated.getTime(),).toBe(Math.trunc(mtimeMs,),);
          },
        },),
        it({
          name: 'keeps the first commit dates when the only commit is one the list names',
          fn: async function onlyListedCommitKeepsDates(): Promise<void> {
            /** Repository whose single commit the test then lists as skipped. */
            const listed = await buildSingleListedCommitRepository();
            /** Dates resolved with the only commit listed as skipped. */
            const dates = await getPostDates({
              filePath: listed.postPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: listed.directory,
              skipHashes: new Set([listed.hash,],),
            },);
            expect(dates.published,).toEqual(new Date(FIXTURE_DATES.added,),);
            expect(dates.updated,).toEqual(new Date(FIXTURE_DATES.added,),);
          },
        },),
        it({
          name: 'ignores a whitespace-only newer commit and still dates a post whose only newer commits are such ones',
          fn: async function whitespaceOnlyCommitIgnored(): Promise<void> {
            /** Dates resolved for the prose post with the newer rewrap ignored. */
            const dates = await getPostDates({
              filePath: whitespaceFixture.prosePath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: whitespaceFixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(dates.published,).toEqual(new Date(WHITESPACE_DATES.added,),);
            expect(dates.updated,).toEqual(new Date(WHITESPACE_DATES.added,),);
          },
        },),
        it({
          name: 'keeps the date of a word edit when a newer commit only moves line breaks',
          fn: async function wordEditSurvivesRewrap(): Promise<void> {
            /** Dates resolved for the post whose word edit precedes a rewrap. */
            const dates = await getPostDates({
              filePath: whitespaceFixture.editedPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: whitespaceFixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(dates.published,).toEqual(new Date(WHITESPACE_DATES.added,),);
            expect(dates.updated,).toEqual(new Date(WHITESPACE_DATES.wrapped,),);
          },
        },),
        it({
          name: 'still dates a post whose commits changed only whitespace',
          fn: async function whitespaceOnlyHistoryHasDate(): Promise<void> {
            /** Dates resolved for a post whose two commits both hold only whitespace. */
            const dates = await getPostDates({
              filePath: whitespaceFixture.blankFirstPath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: whitespaceFixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(dates.published,).toEqual(new Date(WHITESPACE_DATES.added,),);
            expect(dates.updated,).toEqual(new Date(WHITESPACE_DATES.added,),);
          },
        },),
        it({
          name: 'counts a whitespace change inside a fenced code block',
          fn: async function codeBlockWhitespaceCounts(): Promise<void> {
            /** Dates resolved for the code post. */
            const dates = await getPostDates({
              filePath: whitespaceFixture.codePath,
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: whitespaceFixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(dates.published,).toEqual(new Date(WHITESPACE_DATES.added,),);
            expect(dates.updated,).toEqual(new Date(WHITESPACE_DATES.codeSpaced,),);
          },
        },),
        it({
          name: 'resolves a batch of posts with the same dates as single lookups',
          fn: async function batchMatchesSingle(): Promise<void> {
            /** Dates resolved for a batch of fixture posts. */
            const batch = await getPostDatesForFiles({
              filePaths: [
                whitespaceFixture.prosePath,
                whitespaceFixture.codePath,
              ],
              isShallow: false,
              githubSlug: ABSENT,
              l: testLogger,
              repoDir: whitespaceFixture.directory,
              skipHashes: new Set<string>(),
            },);
            expect(batch.get(whitespaceFixture.prosePath,)?.updated,).toEqual(
              new Date(WHITESPACE_DATES.added,),
            );
            expect(batch.get(whitespaceFixture.codePath,)?.updated,).toEqual(
              new Date(WHITESPACE_DATES.codeSpaced,),
            );
          },
        },),
        it({
          name: 'rejects a shallow clone that has no GitHub remote to ask',
          fn: async function shallowWithoutSlug(): Promise<void> {
            /** Error the date lookup threw instead of resolving dates. */
            const caught = await errorFrom(function resolveDates(): Promise<unknown> {
              return getPostDates({
                filePath: fixture.postPath,
                isShallow: true,
                githubSlug: ABSENT,
                l: testLogger,
                repoDir: fixture.directory,
              },);
            },);
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('Shallow clone detected',);
          },
        },),
      ],
    },),

    //endregion Dates from a real repository
  ],
},);
