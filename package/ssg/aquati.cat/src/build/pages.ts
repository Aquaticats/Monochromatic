/**
 HTML page generation for the SSG build.

 Generates all HTML pages from posts and rendered content,
 writing each to the dist directory.
 */
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { Locale, } from '../i18n/index.ts';

import type { Post, } from '../lib/content.ts';
import type { Logger, } from '../lib/types.ts';
import { pageWritesOf, } from './page-writes.ts';
import { writePage, } from './write-page.ts';

/**
 Generates all HTML pages from posts and rendered content.

 @param posts - all loaded posts

 @param renderedContent - map of `lang/name` to rendered HTML

 @param siteUrl - base URL for canonical link construction

 @param byLang - posts grouped by locale (pre-computed by build orchestrator)

 @param validLangs - locale codes present in the content

 @param l - parent logger for tagged output

 @example
 ```ts
 await generatePages({ posts, renderedContent, siteUrl: 'https://example.com', byLang, validLangs, l: rootLogger });
 ```
 */
export async function generatePages(
  {
    posts,
    renderedContent,
    siteUrl,
    byLang,
    validLangs,
    l,
  }: {
    readonly posts: readonly Post[];
    readonly renderedContent: ReadonlyMap<string, string>;
    readonly siteUrl: string;
    readonly byLang: ReadonlyMap<Locale, readonly Post[]>;
    readonly validLangs: readonly Locale[];
    readonly l: Logger;
  },
): Promise<void> {
  /**
   Parent logger retained by tagged wrapper.
   */
  const parentLogger = l;
  /**
   Function-scoped logger tagged with the caller name for traceable log lines.
   */
  const childLogger = tagged({
    tag: generatePages.name,
    l: parentLogger,
  },);
  /**
   Every page built before any is written, so all content is prepared synchronously and one fan-out writes them.
   */
  const writes = pageWritesOf({
    posts,
    renderedContent,
    siteUrl,
    byLang,
    validLangs,
  },);

  await Promise.all(writes.map(function write(page,) {
    return writePage(page,);
  },),);
  childLogger.info(`generated ${writes.length} pages`,);
}
