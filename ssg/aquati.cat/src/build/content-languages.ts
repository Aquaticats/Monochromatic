/**
 The language codes a build wrote, read from the content tree.

 `src/build.ts` derives the same set as `validLangs`, the keys of `byLang`, which
 is the set of locales some post parsed in. `publish:manifest` runs after the
 build, as its own process, so it cannot read that in-memory value; it reads the
 content tree instead, where a locale is present exactly when one of its
 directories holds a post. A directory with no post is not a language the build
 wrote a page for, so it is not one either.

 The set is what `publish:cloudfront-function` renders into the distribution's
 rewrite function, so a language added to the content reaches both the manifest
 and the function in the same publish.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  isLocale,
  type Locale,
} from '../i18n/index.ts';

/**
 Extension every content file carries.
 */
const CONTENT_FILE_SUFFIX = '.mdx';

/**
 Language codes the content tree holds, in the order they are written.
 
 A code is the name of a directory under `contentDir` that `isLocale` accepts and
 that holds at least one `.mdx` file, which is the same condition `groupByLang`
 meets when it builds `byLang`.

 @internal

 @param contentDir - directory holding one folder per language

 @returns the language codes, sorted, so two builds of the same tree agree

 @example
 ```ts
 const languages = await readContentLanguages({ contentDir: 'src/content' });
 // ['ca', 'en', 'zh']
 ```
 */
export async function readContentLanguages({ contentDir, }: { readonly contentDir: string; },): Promise<readonly Locale[]> {
  /**
   Every entry directly under the content directory.
   */
  const entries = await readdir(
    contentDir,
    { withFileTypes: true, },
  );
  /**
   Directory names that are a known locale code.
   */
  const candidateCodes = entries
    .filter(function isDirectory(entry,) {
      return entry.isDirectory();
    },)
    .map(function toName(entry,) {
      return entry.name;
    },)
    .filter(function isLocaleCode(code: string,) {
      return isLocale(code,);
    },);
  /**
   Posts each candidate code holds, counted once per directory.
   */
  const postsPerCode = await Promise.all(candidateCodes.map(
    async function countPosts(code: Locale,) {
      /**
       Entries directly under this language's directory.
       */
      const languageEntries = await readdir(
        join(
          contentDir,
          code,
        ),
        { withFileTypes: true, },
      );
      /**
       Posts among those entries.
       */
      const postCount = languageEntries
        .filter(function isPostFile(entry,) {
          return entry.isFile()
            && entry.name
              .endsWith(CONTENT_FILE_SUFFIX,);
        },)
        .length;
      return [
        code,
        postCount
      ] as const;
    },
  ),);
  return postsPerCode
    .filter(function holdsAPost([, postCount,]: readonly [
      Locale,
      number
    ],) {
      return postCount > 0;
    },)
    .map(function toCode([code,]: readonly [
      Locale,
      number
    ],) {
      return code;
    },)
    .toSorted(function byCode(
      left: Locale,
      right: Locale,
    ) {
      return (left < right) ? (-1) : 1;
    },);
}
