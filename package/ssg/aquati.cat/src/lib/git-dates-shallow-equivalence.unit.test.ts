/**
 Tests that a shallow clone gets the same dates as a full clone, asking GitHub
 only for the history and blob text the shallow copy does not hold.

 The stand-in `gh` answers the commits endpoint with the fixture's real commit
 hashes, dates and parents, and the contents endpoint with the real fixture text
 encoded as base64, the shapes the GitHub REST API returns.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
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
  getPostDates,
} from '../../dist/final/node/index.mjs';

/**
 Logger passed to date resolution in the fixture.
 */
const testLogger = tagged({
  tag: 'git-dates-shallow-equivalence-test',
  l: logger,
},);

/**
 Dates of the fixture's four commits, oldest first.
 */
const FIXTURE_DATES = [
  '2026-03-01T00:00:00Z',
  '2026-03-02T00:00:00Z',
  '2026-03-03T00:00:00Z',
  '2026-03-04T00:00:00Z',
] as const;

/**
 Post texts after each fixture commit.
 
 The first and third differ only outside fenced code blocks; the second and
 fourth differ inside a code block and must count.
 */
const FIXTURE_TEXTS = [
  'one\ntwo\n\n```ts\n  let x = 1;\n```\n',
  'one two\n\n```ts\n  let x = 1;\n```\n',
  'one two\n\n```ts\n   let x = 1;\n```\n',
  'one\ntwo\n\n```ts\n   let x = 1;\n```\n',
] as const;

/**
 Runs one git command in a fixture directory.
 
 @param cwd - directory to run in

 @param args - git arguments after the program name
 
 @param home - home directory the fixture Git sees

 @returns captured stdout
 */
async function runFixtureGit({
  cwd,
  args,
  home,
}: {
  readonly cwd: string;
  readonly args: readonly string[];
  readonly home: string;
}): Promise<string> {
  /**
   Environment handed to the standing Git, with no session place of this
   account.
   */
  const env = {
    ...fixtureGitEnvironment(),
    HOME: home,
    GIT_TERMINAL_PROMPT: '0',
    GIT_AUTHOR_NAME: 'Fixture Author',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture Author',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_DATE: FIXTURE_DATES[0],
    GIT_COMMITTER_DATE: FIXTURE_DATES[0],
  };
  /**
   Captured stdout of the command.
   */
  const { stdout, } = await spawn(
    standingGitProgram,
    args,
    {
      cwd,
      env,
    },
  );
  return stdout;
}

/**
 Commits the fixture post at one author date and returns the new commit hash.
 
 @param directory - fixture full-clone directory

 @param text - post text after this commit

 @param authorDate - author and committer date

 @param message - commit subject

 @returns full hash of the commit just made
 */
async function commitPost({
  directory,
  text,
  authorDate,
  message,
}: {
  readonly directory: string;
  readonly text: string;
  readonly authorDate: string;
  readonly message: string;
}): Promise<string> {
  await writeFile(
    join(directory, 'post.mdx',),
    text,
  );
  /**
   Environment stamping the fixture commit date.
   */
  const env = {
    ...fixtureGitEnvironment(),
    HOME: directory,
    GIT_TERMINAL_PROMPT: '0',
    GIT_AUTHOR_NAME: 'Fixture Author',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture Author',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    GIT_AUTHOR_DATE: authorDate,
    GIT_COMMITTER_DATE: authorDate,
  };
  await spawn(
    standingGitProgram,
    ['add', '--all', '--', '.',],
    {
      cwd: directory,
      env,
    },
  );
  await spawn(
    standingGitProgram,
    ['commit', '--quiet', '--message', message, '--', 'post.mdx',],
    {
      cwd: directory,
      env,
    },
  );
  /**
   New HEAD hash read back after the commit.
   */
  const { stdout, } = await spawn(
    standingGitProgram,
    ['rev-parse', 'HEAD',],
    {
      cwd: directory,
      env,
    },
  );
  return stdout.trim();
}

/**
 Builds the script text for the stand-in `gh` program.
 
 @param hashes - fixture commit hashes newest first

 @returns program text answering commits and contents requests
 */
function ghStandIn(hashes: readonly string[],): string {
  /**
   Commit entries newest first, with the fixture's real parents and dates.
   */
  const entries = hashes.map(function entryAt(hash, index,) {
    /**
     Real commit index in oldest-first fixture order.
     */
    const fixtureIndex = hashes.length - 1 - index;
    /**
     Parent hash, which is the next older entry in the newest-first list.
     */
    const parentHash = hashes[index + 1];
    return {
      sha: hash,
      parents: parentHash === undefined ? [] : [{ sha: parentHash, },],
      commit: {
        author: {
          date: FIXTURE_DATES[fixtureIndex],
        },
      },
    };
  },);
  /**
   Post text by commit hash, encoded as base64 like the contents API.
   */
  const texts: Record<string, { encoding: string; content: string }> = {};
  for (const [index, hash,] of hashes.entries()) {
    /**
     Real commit index in oldest-first fixture order.
     */
    const fixtureIndex = hashes.length - 1 - index;
    texts[hash] = {
      encoding: 'base64',
      content: Buffer.from(FIXTURE_TEXTS[fixtureIndex] ?? '',)
        .toString('base64',),
    };
  }
  return `#!/usr/bin/env node
const entries = ${JSON.stringify(entries,)};
const texts = ${JSON.stringify(texts,)};
const arg = process.argv.at(-1) ?? '';
if (arg.includes('/commits?')) {
  process.stdout.write(JSON.stringify([entries]));
  process.exit(0);
}
const contents = /\\/contents\\/post\\.mdx\\?ref=([^&]+)/.exec(arg);
if (contents !== null) {
  const ref = decodeURIComponent(contents[1]);
  const answer = texts[ref];
  if (answer === undefined) {
    process.stderr.write('gh: Not Found (HTTP 404)\\n');
    process.exit(1);
  }
  process.stdout.write(JSON.stringify(answer));
  process.exit(0);
}
process.stderr.write('unexpected gh call: ' + arg + '\\n');
process.exit(1);
`;
}

await describe({
  name: getPostDates.name,
  timeout: 60_000,
  // One at a time: the case owns the process's search path.
  concurrency: 1,
  children: [
    it({
      name: 'gives a shallow clone the same dates as a full clone through GitHub history and contents',
      fn: async function shallowMatchesFull(): Promise<void> {
        /**
         Scratch directory holding both clones and the stand-in program.
         */
        const scratch = await mkdtemp(join(scratchRoot(), 'git-dates-shallow-equivalence-',),);
        /**
         Full fixture clone.
         */
        const full = join(scratch, 'full',);
        /**
         Shallow fixture clone.
         */
        const shallow = join(scratch, 'shallow',);
        /**
         Directory holding the stand-in program.
         */
        const bin = join(scratch, 'bin',);
        await mkdir(full,);
        await mkdir(bin,);
        await runFixtureGit({
          cwd: full,
          home: scratch,
          args: ['init', '--quiet', '.',],
        },);
        /**
         Hashes of the four fixture commits, oldest first.
         */
        const hashes: string[] = [
          await commitPost({
            directory: full,
            text: FIXTURE_TEXTS[0],
            authorDate: FIXTURE_DATES[0],
            message: 'fixture commit 1',
          },),
          await commitPost({
            directory: full,
            text: FIXTURE_TEXTS[1],
            authorDate: FIXTURE_DATES[1],
            message: 'fixture commit 2',
          },),
          await commitPost({
            directory: full,
            text: FIXTURE_TEXTS[2],
            authorDate: FIXTURE_DATES[2],
            message: 'fixture commit 3',
          },),
          await commitPost({
            directory: full,
            text: FIXTURE_TEXTS[3],
            authorDate: FIXTURE_DATES[3],
            message: 'fixture commit 4',
          },),
        ];
        await spawn(
          standingGitProgram,
          ['-c', 'protocol.file.allow=always', 'clone', '--quiet', '--depth', '1', `file://${full}`, shallow,],
          {
            cwd: scratch,
            env: {
              ...fixtureGitEnvironment(),
              HOME: scratch,
              GIT_TERMINAL_PROMPT: '0',
            },
          },
        );
        /**
         Whether the clone answered as shallow.
         */
        const shallowAnswer = await runFixtureGit({
          cwd: shallow,
          home: scratch,
          args: ['rev-parse', '--is-shallow-repository',],
        },);
        expect(shallowAnswer.trim(),).toBe('true',);
        /**
         Stand-in program found as `gh` on the process's search path.
         */
        const program = join(bin, 'gh',);
        await writeFile(program, ghStandIn([...hashes,].toReversed(),),);
        await chmod(program, 0o700,);
        /**
         Earlier search path, restored when the case ends.
         */
        const previousPath = process.env.PATH;
        process.env.PATH = `${bin}:${previousPath ?? ''}`;
        await using restore = {
          async [Symbol.asyncDispose](): Promise<void> {
            if (previousPath === undefined)
              delete process.env.PATH;
            else
              process.env.PATH = previousPath;
            await rm(scratch, { recursive: true, force: true, },);
          },
        };
        /**
         Dates resolved from the full clone.
         */
        const fullDates = await getPostDates({
          filePath: join(full, 'post.mdx',),
          isShallow: false,
          githubSlug: ABSENT,
          l: testLogger,
          repoDir: full,
          skipHashes: new Set<string>(),
        },);
        /**
         Dates resolved from the shallow clone through the stand-in GitHub API.
         */
        const shallowDates = await getPostDates({
          filePath: join(shallow, 'post.mdx',),
          isShallow: true,
          githubSlug: 'owner/repo',
          l: testLogger,
          repoDir: shallow,
          skipHashes: new Set<string>(),
        },);
        expect(fullDates.published,).toEqual(new Date(FIXTURE_DATES[0],),);
        expect(fullDates.updated,).toEqual(new Date(FIXTURE_DATES[2],),);
        expect(shallowDates,).toEqual(fullDates,);
      },
    },),
  ],
},);
