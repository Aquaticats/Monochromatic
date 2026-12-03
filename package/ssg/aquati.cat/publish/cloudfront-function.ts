/**
 Renders the distribution's viewer-request function from its template and the
 languages the content holds.

 The function rewrites a clean address into the flat file the build wrote:
 `en` becomes `en/index.html`, `en/about` becomes `en/about.html`, and a trailing
 slash becomes `index.html`. Which addresses are directories is the one list the
 function carries, and it is generated: a language added to the content reaches
 the function in the same publish, and a hand-typed list would not.

 The template is JavaScript, because that is what CloudFront runs; the rendered
 file beside it is what a person uploads. `test:cloudfront-function` asserts the
 checked-in file is this module's render, so a language added without a render
 fails the suite.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { readContentLanguages, } from '../src/build/content-languages.ts';
import type { Locale, } from '../src/i18n/index.ts';

//region Names

/**
 The word the template holds where the generated list of directory indexes goes.

 A word rather than a marker like `<!-- -->`, because the template is JavaScript
 and the replacement happens once, before anything parses it.
 */
export const CLOUDFRONT_TEMPLATE_PLACEHOLDER = '__DIRECTORY_INDEXES__';

/**
 Route of the site's root, which is a directory index like a language's own.
 */
const ROOT_ROUTE = '/';

/**
 Quote the generated list is written with, single, as the template's own code.
 */
const QUOTE = '\'';

//endregion Names

//region Rendering

/**
 A rendered function that would not do its job: no language to index, or a
 template that holds no place for the list.

 Used to refuse the two mistakes a render can make rather than writing a function
 that resolves no clean address correctly.
 */
export class CloudFrontFunctionError extends Error {
  /**
   Build one render failure.

   @internal

   @param message - what the render found, naming the file or the list it is about
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'CloudFrontFunctionError';
  }
}

/**
 The language list a page's own route is written with, root last.

 Sorted, so two renders of the same content agree byte for byte, and the root
 last because it is not a language but shares the shape of one.

 @internal

 @param languages - language codes the content holds

 @returns the list's own source text, quotes included

 @throws CloudFrontFunctionError when the content holds no language at all

 @example
 ```ts
 directoryIndexLiteral({ languages: ['ca', 'en', 'zh'] });
 // "/ca", "/en", "/zh", "/" each in single quotes, comma separated
 ```
 */
export function directoryIndexLiteral({ languages, }: { readonly languages: readonly Locale[]; },): string {
  if (languages.length === 0) {
    throw new CloudFrontFunctionError(
      'the content holds no language, so the function would index the root alone and resolve no clean address',
    );
  }
  return [
    ...[...languages,].toSorted(function byCode(
      left: Locale,
      right: Locale,
    ) {
      return (left < right) ? (-1) : 1;
    },)
      .map(function toQuotedRoute(code: Locale,) {
        return `${QUOTE}/${code}${QUOTE}`;
      },),
    `${QUOTE}${ROOT_ROUTE}${QUOTE}`,
  ].join(', ',);
}

/**
 The function itself: the template with its list filled in.

 @internal

 @param template - the checked-in template's text

 @param languages - language codes the content holds

 @returns the function to upload

 @throws CloudFrontFunctionError when the template holds no place for the list,
   or the content holds no language

 @example
 ```ts
 const source = renderCloudFrontFunction({ template, languages: ['ca', 'en', 'zh'] });
 ```
 */
export function renderCloudFrontFunction(
  {
    template,
    languages,
  }: {
    readonly template: string;
    readonly languages: readonly Locale[];
  },
): string {
  if (!template.includes(CLOUDFRONT_TEMPLATE_PLACEHOLDER,)) {
    throw new CloudFrontFunctionError(
      `the template holds no ${CLOUDFRONT_TEMPLATE_PLACEHOLDER}, so the language list has nowhere to go`,
    );
  }
  return template.replaceAll(
    CLOUDFRONT_TEMPLATE_PLACEHOLDER,
    directoryIndexLiteral({ languages, },),
  );
}

/**
 Read the template's text, naming what could not be read.

 @internal

 @param templatePath - the checked-in template to read

 @returns the template's text

 @throws CloudFrontFunctionError when the file cannot be read
 */
async function readTemplate(templatePath: string,): Promise<string> {
  try {
    return await readFile(
      templatePath,
      'utf8',
    );
  }
  catch (cause) {
    throw new CloudFrontFunctionError(
      `cannot read the function template at ${templatePath}: ${String(cause,)}`,
    );
  }
}

/**
 The function rendered from the checked-in template and the content tree.

 @internal

 @param contentDir - directory holding one folder per language

 @param templatePath - the checked-in template to read

 @returns the function to upload

 @throws CloudFrontFunctionError when the template or the content cannot be read,
   or the render itself refuses

 @example
 ```ts
 const source = await renderFromContent({
   contentDir: 'src/content',
   templatePath: 'cloudfront/clean-url-rewrite.template.js',
 });
 ```
 */
export async function renderFromContent(
  {
    contentDir,
    templatePath,
  }: {
    readonly contentDir: string;
    readonly templatePath: string;
  },
): Promise<string> {
  /**
   The template and the content's languages, read together.
   */
  const [template, languages,] = await Promise.all([
    readTemplate(templatePath,),
    readContentLanguages({ contentDir, },),
  ]);
  return renderCloudFrontFunction({
    template,
    languages,
  },);
}

//endregion Rendering
