/**
 The content-tree assertions `publish:verify --only-content` makes, with no
 network request at all.

 One rule: every English post has a Catalan sibling with the same slug, because
 the site's pages are paired that way and an update that changes an English page
 is meant to change its Catalan copy in the same commit. The decisions file keeps
 one page English-only on purpose (`guess-the-tagline` has no Catalan post at
 all), so that slug is exempt by name, with its reason beside it, and the
 exemption is itself checked: an exemption whose English file is gone is
 reported, so the list cannot rot into a permission nobody uses.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  verifyLine,
  type VerifyLine,
} from './verify-lines.ts';

//region Names

/**
 Directory whose posts must carry a Catalan sibling.
 */
const ENGLISH_LANGUAGE_DIRECTORY = 'en';

/**
 Directory that must hold the sibling.
 */
const CATALAN_LANGUAGE_DIRECTORY = 'ca';

/**
 Extension every post file carries.
 */
const POST_FILE_SUFFIX = '.mdx';

/**
 Posts the two languages do not pair, each with the record that allows it.

 `guess-the-tagline` exists in English only: the decisions file records that
 Catalan has 17 posts beside English's 18, and that the one English-only page
 gets no Catalan copy. It is listed rather than counted, so a second unpaired
 post is a failure instead of a number nobody reads.
 */
const UNPAIRED_POST_EXEMPTIONS = [
  {
    fileName: 'guess-the-tagline.mdx',
    reason: 'the decisions file keeps this page English-only: Catalan has no post of this slug',
  },
] as const;

//endregion Names

//region Reading the tree

/**
 Post file names one language directory holds, sorted.

 @internal

 @param contentDir - directory holding one folder per language

 @param language - language code whose posts are read

 @returns the file names, without directories, sorted

 @example
 ```ts
 const names = await postFileNames({ contentDir: 'src/content', language: 'en' });
 // ['about.mdx', 'magicbread.mdx', ...]
 ```
 */
export async function postFileNames(
  {
    contentDir,
    language,
  }: {
    readonly contentDir: string;
    readonly language: string;
  },
): Promise<readonly string[]> {
  /**
   Every entry directly under that language's own directory.
   */
  const entries = await readdir(
    join(
      contentDir,
      language,
    ),
    { withFileTypes: true, },
  );
  return entries
    .filter(function isPostFile(entry,) {
      return entry.isFile()
        && entry.name
          .endsWith(POST_FILE_SUFFIX,);
    },)
    .map(function toName(entry,) {
      return entry.name;
    },)
    .toSorted(function byName(
      left: string,
      right: string,
    ) {
      return (left < right) ? (-1) : 1;
    },);
}

/**
 English posts whose Catalan sibling the content tree does not hold, exemptions
 aside.

 @internal

 @param contentDir - directory holding one folder per language

 @returns the unpaired English file names, in the order the English tree lists them

 @example
 ```ts
 const missing = await missingSiblingTranslations({ contentDir: 'src/content' });
 // [] when every English post has a Catalan sibling it is not exempt from
 ```
 */
export async function missingSiblingTranslations({ contentDir, }: { readonly contentDir: string; },): Promise<readonly string[]> {
  /**
   English posts, and the Catalan posts they could be paired with.
   */
  const [englishNames, catalanNames,] = await Promise.all([
    postFileNames({
      contentDir,
      language: ENGLISH_LANGUAGE_DIRECTORY,
    },),
    postFileNames({
      contentDir,
      language: CATALAN_LANGUAGE_DIRECTORY,
    },),
  ]);
  /**
   The Catalan names, as a set a reader can ask by name.
   */
  const catalanSet = new Set(catalanNames,);
  /**
   The exempt file names, as the same kind of set.
   */
  const exemptSet = new Set(UNPAIRED_POST_EXEMPTIONS.map(function toFileName(exemption,): string {
    return exemption.fileName;
  },),);
  return englishNames.filter(function hasNoSibling(name: string,) {
    return (!exemptSet.has(name,)) && (!catalanSet.has(name,));
  },);
}

/**
 Exemptions whose English post is gone, so the permission outlived the page.

 @internal

 @param contentDir - directory holding one folder per language

 @returns the exempt file names that no longer exist in English

 @example
 ```ts
 const stale = await staleSiblingExemptions({ contentDir: 'src/content' });
 // [] while every exempt page still exists
 ```
 */
export async function staleSiblingExemptions({ contentDir, }: { readonly contentDir: string; },): Promise<readonly string[]> {
  /**
   English posts, which an exemption must still name one of.
   */
  const englishNames = await postFileNames({
    contentDir,
    language: ENGLISH_LANGUAGE_DIRECTORY,
  },);
  /**
   The English names, as a set.
   */
  const englishSet = new Set(englishNames,);
  return UNPAIRED_POST_EXEMPTIONS
    .map(function toFileName(exemption,): string {
      return exemption.fileName;
    },)
    .filter(function isGone(name: string,) {
      return !englishSet.has(name,);
    },);
}

//endregion Reading the tree

//region Assertions

/**
 Every content-tree assertion, one line each, with no network request.

 @internal

 @param contentDir - directory holding one folder per language

 @returns one line per assertion, in the order they were checked

 @example
 ```ts
 const lines = await contentTreeLines({ contentDir: 'src/content' });
 ```
 */
export async function contentTreeLines({ contentDir, }: { readonly contentDir: string; },): Promise<readonly VerifyLine[]> {
  /**
   English posts without a Catalan sibling, exemptions aside.
   */
  const missing = await missingSiblingTranslations({ contentDir, },);
  /**
   Exemptions whose English post is gone.
   */
  const stale = await staleSiblingExemptions({ contentDir, },);
  return [
    verifyLine({
      ok: missing.length === 0,
      message: `${ENGLISH_LANGUAGE_DIRECTORY}/ holds a sibling in ${CATALAN_LANGUAGE_DIRECTORY}/ for every post it is not exempt from; ${missing.length === 0 ? 'all paired' : `unpaired: ${missing.join(', ',)}`}`,
    }),
    verifyLine({
      ok: stale.length === 0,
      message: `every exemption in this check still names an English post; ${stale.length === 0 ? 'all present' : `gone: ${stale.join(', ',)}`}`,
    }),
  ];
}

//endregion Assertions
