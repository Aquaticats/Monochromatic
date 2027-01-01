/**
 Tests that the GitHub commits fallback asks gh for slurped pages and reads
 commits whose message contains the two-character sequence `][`.

 The stand-in `gh` copies the page shapes `gh api --help` documents: each page
 is a JSON array, `--paginate --slurp` wraps every page array in an outer JSON
 array, and plain `--paginate` concatenates the page arrays with no separator.
 The commit objects keep only the fields the reader consumes, as the helper
 does not read the rest.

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
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { ghApiFirstCommitDate, type ABSENT, } from '../../dist/final/node/index.mjs';

/**
 Date of the oldest commit in the fixture, the value the fallback must return.
 */
const OLDEST_DATE = '2025-02-02T17:32:03Z';

/**
 Date of the newest commit in the fixture.
 */
const NEWEST_DATE = '2026-01-03T10:00:00Z';

/**
 Commit message carrying the sequence that split the old raw-text parser.
 */
const BRACKETED_MESSAGE = 'links [a][b] in the message';

/**
 Program standing in for `gh`.
 
 When asked for `--slurp`, it writes the outer array of page arrays that a real
 `gh api --paginate --slurp` writes. Without `--slurp`, it concatenates the
 page arrays the way plain `--paginate` does.

 @returns the program text
 */
function ghStandIn(): string {
  return `#!/usr/bin/env node
const words = process.argv.slice(2);
const newest = { commit: { author: { date: ${JSON.stringify(NEWEST_DATE,)} }, message: 'first page' } };
const oldest = { commit: { author: { date: ${JSON.stringify(OLDEST_DATE,)} }, message: ${JSON.stringify(BRACKETED_MESSAGE,)} } };
const pages = [[newest], [oldest]];
if (words.includes('--slurp')) {
  process.stdout.write(JSON.stringify(pages));
  process.exit(0);
}
process.stdout.write(pages.map((page) => JSON.stringify(page)).join(''));
process.exit(0);
`;
}

/**
 Runs the fallback against a stand-in `gh` on the process's search path.
 
 @returns what the fallback returned

 @throws when the fallback throws
 */
async function firstDateThroughStandIn(): Promise<string | typeof ABSENT> {
  /**
   Scratch directory of this call.
   */
  const scratch = await mkdtemp(join(scratchRoot(), 'git-dates-gh-',),);
  /**
   Directory holding the stand-in program.
   */
  const bin = join(scratch, 'bin',);
  await mkdir(bin,);
  /**
   Executable stand-in found as `gh`.
   */
  const program = join(bin, 'gh',);
  await writeFile(program, ghStandIn(),);
  await chmod(program, 0o700,);
  /**
   Earlier search path, restored when the call ends.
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
  return await ghApiFirstCommitDate({
    slug: 'owner/repo.js',
    repoRelPath: 'post.mdx',
  },);
}

await describe({
  name: ghApiFirstCommitDate.name,
  // One at a time: each case owns the search path of the process.
  concurrency: 1,
  children: [
    it({
      name: 'returns the oldest author date across pages when a commit message holds ][',
      fn: async function readsBracketedMessageAcrossPages(): Promise<void> {
        /**
         Oldest author date read from the slurped pages.
         */
        const date = await firstDateThroughStandIn();

        expect(date,).toBe(OLDEST_DATE,);
      },
    },),
  ],
},);
