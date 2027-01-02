/**
 Tests that a build which asks for it dates its posts by the files' own times, without GitHub and without history.

 The checks of the repository build the site on rented machines, which hold one commit and are signed in nowhere.

 @module
 */

import {
  mkdtempDisposable,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ABSENT,
  getPostDates,
  type Logger,
} from '../../dist/final/node/index.mjs';

/**
 Time the sample post carries.
 */
const WRITTEN_AT = new Date('2026-03-04T05:06:07.000Z',);

/**
 Logger that keeps nothing.
 */
const silent: Logger = {
  debug: function debug(): void {},
  error: function error(): void {},
  fatal: function fatal(): void {},
  flush: async function flush(): Promise<void> {},
  info: function info(): void {},
  trace: function trace(): void {},
  warn: function warn(): void {},
};

/**
 Asks for the dates of a post in a clone without history and without a remote at GitHub.

 @param folder - throwaway folder the post is written to

 @returns what the build would date it
 */
async function datesOfAPostIn(folder: string,): ReturnType<typeof getPostDates> {
  /**
   Sample post.
   */
  const post = join(
    folder,
    'post.mdx',
  );
  await writeFile(
    post,
    'one\n',
  );
  await utimes(
    post,
    WRITTEN_AT,
    WRITTEN_AT,
  );
  return await getPostDates({
    filePath: post,
    isShallow: true,
    githubSlug: ABSENT,
    l: silent,
    repoDir: folder,
  },);
}

await describe({
  name: 'the dates of a post in a clone without history',
  // Both cases read the same variable of this process.
  concurrency: 1,
  children: [
    it({
      name: "are the file's own times when the build asks for them",
      fn: async () => {
        await using folder = await mkdtempDisposable(join(
          scratchRoot(),
          'post-dates-from-file-times-',
        ),);
        process.env.SITE_DATES_FROM_FILE_TIMES = 'true';
        using _unset = {
          [Symbol.dispose](): void {
            delete process.env.SITE_DATES_FROM_FILE_TIMES;
          },
        };
        /**
         What the build would date the post.
         */
        const dates = await datesOfAPostIn(folder.path,);
        expect(dates.published,).toStrictEqual(WRITTEN_AT,);
        expect(dates.updated,).toStrictEqual(WRITTEN_AT,);
      },
    },),
    it({
      name: 'are refused otherwise, so a published page never carries the day of its build',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(
          scratchRoot(),
          'post-dates-from-file-times-',
        ),);
        /**
         What the lookup threw.
         */
        let caught: unknown;
        try {
          await datesOfAPostIn(folder.path,);
        }
        catch (error) {
          caught = error;
        }
        expect(String(caught,),).toContain('no GitHub remote configured',);
      },
    },),
  ],
},);
