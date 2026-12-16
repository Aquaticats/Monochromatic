/**
 Tests that a shallow clone logs a resolved published date only when the GitHub
 fallback actually returned one.

 A stand-in `gh` returns empty slurped pages for a path the API has no commits
 for, the shape a real `gh api --paginate --slurp` answers with no results.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import spawn from 'nano-spawn';

import {
  getPostDates,
  type Logger,
} from '../../dist/final/node/index.mjs';

/**
 Package root, two levels up from this file's `src/lib` directory.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '../..',
);

/**
 Ignored directory the fixture repository is created under; it sits inside the
 package root because the repo-relative path lookup runs git from the checkout.
 */
const FIXTURE_ROOT = join(
  PACKAGE_ROOT,
  '.cache',
  'test-fixtures',
);

/**
 Program standing in for `gh`, answering every commits query with no commits.
 
 The outer array holding one empty page is what `gh api --paginate --slurp`
 writes for an empty result.
 */
const EMPTY_GH_PAGES = '[[]]';

/**
 Program standing in for `gh`, recording every info line the date lookup logs.
 *
 @param lines - array receiving each info message

 @returns logger accepted by `getPostDates`
 */
function recordingLogger(lines: string[],): Logger {
  return {
    debug: function noop(): void {},
    error: function error(message: string,): void {
      lines.push(message,);
    },
    fatal: function fatal(message: string,): void {
      lines.push(message,);
    },
    flush: function flush(): Promise<void> {
      return Promise.resolve();
    },
    info: function info(message: string,): void {
      lines.push(message,);
    },
    trace: function trace(): void {},
    warn: function warn(message: string,): void {
      lines.push(message,);
    },
  };
}

await describe({
  name: getPostDates.name,
  // One at a time: the case owns the process's search path.
  concurrency: 1,
  children: [
    it({
      name: 'does not claim the published date was resolved when the API returned none',
      fn: async function noFalseResolutionLog(): Promise<void> {
        await mkdir(FIXTURE_ROOT, { recursive: true, },);
        /**
         Scratch directory holding the fixture repository and stand-in program.
         */
        const scratch = await mkdtemp(join(FIXTURE_ROOT, 'git-dates-shallow-log-',),);
        /**
         Fixture repository path.
         */
        const repository = join(scratch, 'repository',);
        /**
         Directory holding the stand-in gh program.
         */
        const bin = join(scratch, 'bin',);
        /**
         Post file the fixture commits and then reads dates for.
         */
        const postPath = join(repository, 'post.mdx',);
        await mkdir(repository,);
        await mkdir(bin,);
        /**
         Executable stand-in found as `gh`.
         */
        const program = join(bin, 'gh',);
        await writeFile(
          program,
          `#!/usr/bin/env node\nprocess.stdout.write(${JSON.stringify(EMPTY_GH_PAGES,)});\n`,
        );
        await chmod(program, 0o700,);
        /**
         Git environment for the throwaway repository.
         */
        const gitEnv = {
          ...fixtureGitEnvironment(),
          HOME: repository,
          GIT_TERMINAL_PROMPT: '0',
          GIT_AUTHOR_NAME: 'Fixture Author',
          GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
          GIT_COMMITTER_NAME: 'Fixture Author',
          GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
          GIT_AUTHOR_DATE: '2026-01-01T00:00:00+00:00',
          GIT_COMMITTER_DATE: '2026-01-01T00:00:00+00:00',
        };
        await spawn(standingGitProgram, ['init', '--quiet', '.'], { cwd: repository, env: gitEnv, },);
        await writeFile(postPath, 'one\n',);
        await spawn(standingGitProgram, ['add', '--all', '--', '.'], { cwd: repository, env: gitEnv, },);
        await spawn(standingGitProgram, ['commit', '--quiet', '--message', 'add post', '--', 'post.mdx'], { cwd: repository, env: gitEnv, },);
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
         Info lines the lookup logged.
         */
        const lines: string[] = [];
        await getPostDates({
          filePath: postPath,
          isShallow: true,
          githubSlug: 'owner/repo',
          l: recordingLogger(lines,),
          repoDir: repository,
        },);

        expect(lines.some(function isResolutionLine(line,) {
          return line.includes('resolved published date',);
        },),).toBe(false,);
        expect(lines.some(function isIncompleteLine(line,) {
          return line.includes('git history incomplete',);
        },),).toBe(true,);
      },
    },),
  ],
},);
