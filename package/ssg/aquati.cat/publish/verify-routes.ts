/**
 Which routes a publish check asks about, and which manifest entry each one
 should answer with.

 Nothing here is a list of the site's own pages: the sample routes are four fixed
 addresses the design names (the root, two language indexes and one page), two
 tag pages taken from the manifest itself, and a missing path. Each route is
 resolved to a manifest key by what the manifest holds, so a route that no
 longer exists fails the check instead of silently comparing against nothing.

 The build writes a flat layout: `index.html` at the root, `<lang>/index.html`
 for a language index, `<lang>/<name>.html` and `<lang>/tag/<tag>.html` for
 pages. So a route that names a directory needs `/index.html` and every other
 clean route needs `.html`.

 @module
 */

import {
  isFingerprintedFileName,
  type SiteBuildManifest,
} from '../src/build/publish-manifest.ts';

//region Names

/**
 A path no build holds, used to read the not-found response.

 A made-up word rather than a route a visitor might reach: this string stands
 for no program's output and no page, and it is here so the 404 assertion reads
 the not-found page rather than a page that happens to be missing later.
 */
export const NOT_FOUND_PROBE_PATH = '/en/this-page-holds-a-made-up-word';

/**
 Suffix a directory index's own key ends with.
 */
const DIRECTORY_INDEX_SUFFIX = 'index.html';

/**
 Route of the first language index, which the design names as one of the four
 fixed sample routes.
 */
const ENGLISH_INDEX_ROUTE = '/en';

/**
 Route of the page the design names beside the indexes.
 */
const FIXED_PAGE_ROUTE = '/en/about';

/**
 Route of the Catalan index, which the design names as the second-language
 sample.
 */
const CATALAN_INDEX_ROUTE = '/ca';

/**
 Tag pages the sample takes from the manifest, so the check reads one tag page
 per build rather than a slug that could disappear.
 */
const TAG_ROUTE_COUNT = 2;

/**
 Segment that marks a tag page's key, with the slashes it sits between.
 */
const TAG_SEGMENT = '/tag/';

/**
 Characters that end an attribute value in the markup the build writes.
 */
const ATTRIBUTE_DELIMITERS = [
  '"',
  "'",
  ' ',
  '\n',
  '\t',
  '(',
  ')',
] as const;

//endregion Names

//region Routes to manifest keys

/**
 One route the check asks for, with the manifest key it should answer with.
 */
export type SampleRoute = {
  readonly route: string;
  readonly key: string;
};

/**
 A route that the manifest names no file for, so the check has nothing to compare
 a response against.
 */
export class SampleRouteError extends Error {
  /**
   The route no key was found for.
   */
  readonly route: string;

  /**
   Build one route failure.

   @internal

   @param route - the route the manifest does not name

   @param message - what the manifest was searched for, in its own words
   */
  constructor(
    route: string,
    message: string,
  ) {
    super(message,);
    this.name = 'SampleRouteError';
    this.route = route;
  }
}

/**
 Drop the leading slashes a route may be written with.

 @internal

 @param route - route as a reader writes it

 @returns the route without its leading slashes, empty for the root

 @example
 ```ts
 withoutLeadingSlashes('/en/about'); // 'en/about'
 ```
 */
export function withoutLeadingSlashes(route: string,): string {
  /**
   Position of the first character that is not a slash, -1 when there is none.
   */
  const firstOther = Array.from(route,)
    .findIndex(function isNotSlash(character: string,) {
      return character !== '/';
    },);
  return (firstOther === (-1)) ? '' : route.slice(firstOther,);
}

/**
 The manifest key a route should answer with.

 @internal

 @param route - a clean route, as a visitor writes it

 @param manifest - the build's manifest, whose keys decide the layout

 @returns the key that route names

 @throws SampleRouteError when the manifest names no such file

 @example
 ```ts
 routeToServedKey({ route: '/en', manifest }); // 'en/index.html'
 routeToServedKey({ route: '/en/about', manifest }); // 'en/about.html'
 ```
 */
export function routeToServedKey(
  {
    route,
    manifest,
  }: {
    readonly route: string;
    readonly manifest: SiteBuildManifest;
  },
): string {
  /**
   The route without its leading slashes, which is a key's own spelling.
   */
  const path = withoutLeadingSlashes(route,);
  /**
   Key of the directory index this route names, when the route names a directory.
   */
  const directoryIndexKey = (path === '')
    ? DIRECTORY_INDEX_SUFFIX
    : `${path}/${DIRECTORY_INDEX_SUFFIX}`;
  if (manifest.files[directoryIndexKey] !== undefined)
    return directoryIndexKey;
  /**
   Key of the page this route names, when the route is a clean page address.
   */
  const pageKey = `${path}.html`;
  if (manifest.files[pageKey] !== undefined)
    return pageKey;
  throw new SampleRouteError(
    route,
    `no manifest entry matches ${route}: it names neither ${directoryIndexKey} nor ${pageKey}`,
  );
}

/**
 The sample routes the check reads, each with the manifest key it should answer
 with.

 The two tag pages are taken from the manifest's own keys, sorted, so the check
 follows the build's tags instead of a slug written here.

 @internal

 @param manifest - the build's manifest

 @returns every route with its key, the fixed routes first

 @throws SampleRouteError when a fixed route names no file, or when the build
   holds no tag page
 */
export function sampleRoutes({ manifest, }: { readonly manifest: SiteBuildManifest; },): readonly SampleRoute[] {
  /**
   Tag page keys the build wrote, sorted by path.
   */
  const tagKeys = Object.keys(manifest.files,)
    .filter(function isTagPage(key: string,) {
      return key.includes(TAG_SEGMENT,);
    },)
    .toSorted(function byKey(
      left: string,
      right: string,
    ) {
      return (left < right) ? (-1) : 1;
    },)
    .slice(
    0,
    TAG_ROUTE_COUNT,
    );
  if (tagKeys.length < TAG_ROUTE_COUNT) {
    throw new SampleRouteError(
      '',
      `the build holds ${String(tagKeys.length,)} tag pages and the check reads ${String(TAG_ROUTE_COUNT,)}`,
    );
  }
  /**
   The four routes the design names, each with the key it must answer with.
   */
  const fixedRoutes = [
    '/',
    ENGLISH_INDEX_ROUTE,
    FIXED_PAGE_ROUTE,
    CATALAN_INDEX_ROUTE,
  ].map(function fixedRoute(route: string,) {
    return {
      route,
      key: routeToServedKey({
        route,
        manifest,
      },),
    };
  },);
  return [
    ...fixedRoutes,
    ...tagKeys.map(function tagRoute(key: string,) {
      return {
        route: `/${key.slice(
          0,
          -'.html'.length,
        )}`,
        key,
      };
    },),
  ];
}

//endregion Routes to manifest keys

//region The fingerprinted asset a page names

/**
 The first fingerprinted asset name a page's markup names.

 The markup the build writes quotes its attribute values, so a name is read
 between those delimiters, and the name is taken as the last `/`-segment of a URL
 so a relative reference and an absolute one both answer with the file's own
 name.

 @internal

 @param html - a page's markup

 @returns a file name the page names, or the empty string when it names none

 @example
 ```ts
 fingerprintedAssetInHtml('<link href="/styles.ff45fb5dc8.css">'); // 'styles.ff45fb5dc8.css'
 ```
 */
export function fingerprintedAssetInHtml(html: string,): string {
  /**
   Every word the markup delimits, which includes the attribute values.
   */
  const words = ATTRIBUTE_DELIMITERS.reduce(
    function splitOnDelimiter(
      parts: readonly string[],
      delimiter: string,
    ): readonly string[] {
      return parts.flatMap(function splitOne(part: string,): readonly string[] {
        return part.split(delimiter,);
      },);
    },
    [html,],
  );
  /**
   The base name of the first word whose last path segment carries a
   fingerprint, or '' when the page names none.
   */
  const found = words.find(function namesAFingerprint(word: string,) {
    return isFingerprintedName(fileNameOf(word,),);
  },);
  return (found === undefined) ? '' : fileNameOf(found,);
}

/**
 The last `/`-segment of a word, which is the file name a URL ends in.

 @internal

 @param word - a word the markup delimits, such as an attribute value

 @returns the file name it ends with, or the whole word when it holds no slash

 @example
 ```ts
 fileNameOf('/styles.ff45fb5dc8.css'); // 'styles.ff45fb5dc8.css'
 ```
 */
function fileNameOf(word: string,): string {
  return word.slice(word.lastIndexOf('/',) + 1,);
}

/**
 Report whether a word is a fingerprinted file name rather than a URL that
 carries one.

 @internal

 @param fileName - candidate name, with no `/` in it

 @returns the answer, which is the manifest module's own test
 */
function isFingerprintedName(fileName: string,): boolean {
  return (fileName !== '') && isFingerprintedFileName(fileName,);
}

//endregion The fingerprinted asset a page names
