/**
 Per-page asset collection pipeline.
 
 Given an HTML file inside a dist root, computes the total wire transfer
 size of the HTML itself plus every asset a browser would fetch to render it.
 */
import { readFile, } from 'node:fs/promises';
import {
  dirname,
  extname,
  join,
  resolve as pathResolve,
} from 'node:path';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import { extractCssUrls, } from './css.ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { extractHtmlRefs, } from './html.ts';
import {
  resolveReference,
  UNRESOLVABLE_REFERENCE,
} from './resolve.ts';
import {
  wireSize,
  WIRE_SIZE_UNAVAILABLE,
} from './size.ts';
import { startsWithUriScheme, } from './url-detect.ts';

/**
 Result of measuring a file's wire size: its bytes, or the sentinel when the file cannot be measured.
 */
type WireSizeResult = number | typeof WIRE_SIZE_UNAVAILABLE;

/**
 Reads and wire sizes shared by every page of one run, so a file that two pages name is read and measured once.
 */
export type WeighingCache = {
  /**
   File contents already asked for, by absolute path.
   */
  readonly textReads: Map<string, Promise<string>>;
  /**
   Wire sizes already asked for, by absolute path.
   */
  readonly wireSizes: Map<string, Promise<WireSizeResult>>;
};

/**
 Makes an empty cache for one run that weighs several pages.

 @returns cache whose reads and wire sizes every page of the run shares

 @example
 ```ts
 const cache = createWeighingCache();
 ```
 */
export function createWeighingCache(): WeighingCache {
  return {
    textReads: new Map(),
    wireSizes: new Map(),
  };
}

/**
 Result of weighing a single HTML page.
 */
export type PageWeight = {
  /**
   Path of the HTML file relative to the dist root.
   */
  readonly page: string;
  /**
   Sum of wire sizes of the HTML and every asset it references.
   */
  readonly totalBytes: number;
  /**
   Number of unique assets contributing to the total (including the HTML).
   */
  readonly resourceCount: number;
  /**
   References the walker saw but could not resolve to a file under root.
   */
  readonly missing: readonly string[];
};

/**
 Reads a UTF-8 text file once per run, reusing the read another page already asked for.
 
 @param absolutePath - absolute filesystem path
 
 @param reads - text reads already asked for, by path
 
 @returns file contents as a string
 */
function readText(
  {
    absolutePath,
    reads,
  }: {
    readonly absolutePath: string;
    readonly reads: Map<string, Promise<string>>;
  },
): Promise<string> {
  const alreadyRead = reads.get(absolutePath,);
  if (alreadyRead !== undefined)
    return alreadyRead;
  const reading = readFile(
    absolutePath,
    'utf8',
  );
  reads.set(
    absolutePath,
    reading,
  );
  return reading;
}

/**
 Sentinel returned by {@link readCssOrAbsent} when a CSS file cannot be read
 (missing, permissions, I/O). A `unique symbol`; callers narrow with
 `=== CSS_UNREADABLE` to skip dead links without aborting the walk.
 */
const CSS_UNREADABLE: unique symbol = Symbol('page-weight CSS file cannot be read',);

/**
 Reads a CSS file and returns the raw source, or {@link CSS_UNREADABLE} if it
 cannot be read.
 
 Skipping on read failure keeps the pipeline robust against broken links
 without masking them; the caller still receives the path via `missing`.
 
 @param absolutePath - absolute CSS path
 
 @param reads - text reads already asked for, by path
 
 @returns CSS source, or {@link CSS_UNREADABLE} on read failure
 */
async function readCssOrAbsent(
  {
    absolutePath,
    reads,
  }: {
    readonly absolutePath: string;
    readonly reads: Map<string, Promise<string>>;
  },
): Promise<string | typeof CSS_UNREADABLE> {
  try {
    return await readText({
      absolutePath,
      reads,
    },);
  }
  catch (error) {
    console.warn(
      `[page-weight] CSS read failed for ${absolutePath}: ${caughtValueText(error,)}`,
    );
    return CSS_UNREADABLE;
  }
}

/**
 Marker filename appended to a document base directory so the shared
 reference resolver, which resolves against a file's directory, receives the
 base directory as the reference's containing directory.
 */
const BASE_MARKER_FILENAME = '__page_weight_document_base__';

/**
 Sentinel returned by {@link documentBaseFile} when the document's
 `<base href>` names another origin, so every relative reference leaves this
 site.
 */
const EXTERNAL_DOCUMENT_BASE: unique symbol = Symbol('page-weight document base is external',);

/**
 Resolves the file whose directory the page's relative references resolve
 against: the document's first `<base href>` when it names a local path, the
 page itself when there is none, or {@link EXTERNAL_DOCUMENT_BASE} when the
 base points at another origin.
 
 @param root - absolute dist root
 
 @param htmlPath - absolute path of the HTML page
 
 @param baseHref - the document's first `<base href>`, when present
 
 @returns resolution base file, or {@link EXTERNAL_DOCUMENT_BASE}
 */
function documentBaseFile(
  {
    root,
    htmlPath,
    baseHref,
  }: {
    readonly root: string;
    readonly htmlPath: string;
    readonly baseHref?: string;
  },
): string | typeof EXTERNAL_DOCUMENT_BASE {
  if (baseHref === undefined)
    return htmlPath;
  /**
   Base href with any fragment removed; a fragment does not select a path.
   */
  const withoutFragment = nonNullishOrThrow(baseHref.split('#',)[0],);
  /**
   Base href path with its query string removed.
   */
  const withoutQuery = nonNullishOrThrow(withoutFragment.split('?',)[0],);
  /**
   Base href path trimmed of surrounding whitespace.
   */
  const basePath = withoutQuery.trim();
  if (basePath === '')
    return htmlPath;
  if (basePath.startsWith('//',) || startsWithUriScheme(basePath,))
    return EXTERNAL_DOCUMENT_BASE;
  /**
   Absolute path the base URL names on disk.
   */
  const absoluteBase = basePath.startsWith('/')
    ? pathResolve(
      root,
      `.${basePath}`,
    )
    : pathResolve(
      dirname(htmlPath,),
      basePath,
    );
  if (basePath.endsWith('/',))
    return join(
      absoluteBase,
      BASE_MARKER_FILENAME,
    );
  return absoluteBase;
}

/**
 Walks a CSS file's `url()` references into resolved absolute paths,
 recursing through `@import` chains. Skips files that read as
 {@link CSS_UNREADABLE} instead of aborting the walk.
 
 @param startPath - absolute path of the initial CSS file
 
 @param root - absolute dist root
 
 @param seen - read-only view of absolute paths already counted by the
   caller, so an asset reachable from both the HTML and the CSS graph is
   reported once
 
 @returns assets discovered through the CSS graph plus references that
   resolved to {@link UNRESOLVABLE_REFERENCE}, for the caller to merge
   into its own accumulators
 */
async function walkCss(
  {
    startPath,
    root,
    seen,
    reads,
  }: {
    readonly startPath: string;
    readonly root: string;
    readonly seen: ReadonlySet<string>;
    readonly reads: Map<string, Promise<string>>;
  },
): Promise<{
  readonly assets: readonly string[];
  readonly missing: readonly string[];
}> {
  /**
   Accumulator of unique asset paths discovered through the CSS graph.
   */
  const collected: string[] = [];
  /**
   Accumulator of references that could not be resolved to a file under root.
   */
  const missing: string[] = [];
  /**
   Local dedup view seeded from the caller's counted set; grows as new assets are discovered.
   */
  const counted = new Set<string>(seen,);
  /**
   BFS frontier so chained `@import`s are followed before the function returns.
   */
  const queue: string[] = [startPath,];
  /**
   Cycle guard so a CSS file reached twice is not re-parsed.
   */
  const visited = new Set<string>();

  while (queue.length
    > 0) {
    /**
     Next stylesheet to process; the while-condition guarantees a value.
     */
    const cssPath = nonNullishOrThrow(queue.shift(),);
    if (visited.has(cssPath,))
      continue;
    visited.add(cssPath,);

    /**
     CSS text, or `CSS_UNREADABLE` when the file cannot be read so dead links don't abort the walk.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- BFS over a queue that grows as each iteration parses imports; each step depends on the previous shift and the shared `visited` set, so parallelisation would race on dedup state.
    const source = await readCssOrAbsent({
      absolutePath: cssPath,
      reads,
    },);
    if (source === CSS_UNREADABLE)
      continue;

    for (const ref of extractCssUrls(source,)) {
      /**
       Absolute asset path, or `UNRESOLVABLE_REFERENCE` when the reference escapes the dist root.
       */
      const resolved = resolveReference({
        root,
        fromFile: cssPath,
        ref,
      },);
      if (resolved === UNRESOLVABLE_REFERENCE) {
        missing.push(ref,);
        continue;
      }
      if ((extname(resolved,)
        .toLowerCase()
        === '.css') && (!visited.has(resolved,)))
        queue.push(resolved,);
      if (!counted.has(resolved,)) {
        counted.add(resolved,);
        collected.push(resolved,);
      }
    }
  }

  return {
    assets: collected,
    missing,
  };
}

/**
 Measures one file's wire size once per run, reusing the measurement another page already asked for.

 @param asset - absolute path of the asset

 @param sizes - wire sizes already asked for, by path

 @returns the asset's wire size, or {@link WIRE_SIZE_UNAVAILABLE}
 */
function wireSizeOnce(
  {
    asset,
    sizes,
  }: {
    readonly asset: string;
    readonly sizes: Map<string, Promise<WireSizeResult>>;
  },
): Promise<WireSizeResult> {
  const alreadyMeasured = sizes.get(asset,);
  if (alreadyMeasured !== undefined)
    return alreadyMeasured;
  const measuring = wireSize(asset,);
  sizes.set(
    asset,
    measuring,
  );
  return measuring;
}

/**
 Resolves one reference found in the page or an inline style block, records
 the resolved asset, and walks its stylesheet graph when it names a CSS file.
 Extends the caller's shared accumulators in place.
 
 @param ref - raw reference string
 
 @param root - absolute dist root
 
 @param fromFile - file relative references resolve against; the document
   base file for references found in the page
 
 @param seen - paths already counted; extended in place
 
 @param assets - ordered asset paths; extended in place
 
 @param missing - references that could not be resolved; extended in place
 */
async function collectReference(
  {
    ref,
    root,
    fromFile,
    seen,
    assets,
    missing,
    reads,
  }: {
    readonly ref: string;
    readonly root: string;
    readonly fromFile: string;
    readonly seen: Set<string>;
    readonly assets: string[];
    readonly missing: string[];
    readonly reads: Map<string, Promise<string>>;
  },
): Promise<void> {
  /**
   Absolute path of the referenced asset, or `UNRESOLVABLE_REFERENCE` when it escapes the dist root.
   */
  const resolved = resolveReference({
    root,
    fromFile,
    ref,
  },);
  if (resolved === UNRESOLVABLE_REFERENCE) {
    missing.push(ref,);
    return;
  }
  if (!seen.has(resolved,)) {
    seen.add(resolved,);
    assets.push(resolved,);
  }
  if (extname(resolved,)
    .toLowerCase()
    !== '.css')
    return;
  /**
   Assets reachable through the CSS `@import` / `url()` graph rooted at this stylesheet.
   */
  const nested = await walkCss({
    startPath: resolved,
    root,
    seen,
    reads,
  },);
  for (const asset of nested.assets) {
    seen.add(asset,);
    assets.push(asset,);
  }
  for (const nestedRef of nested.missing)
    missing.push(nestedRef,);
}

/**
 Computes the wire transfer size of one HTML page.
 
 Algorithm:
 
 1. Add the HTML's own wire size.
 2. Walk HTML for referenced assets (link, script, img, picture, ...) via
    {@link extractHtmlRefs}, resolving relative references against the
    document's first `<base href>` when it names a local path.
 3. For each CSS reference, walk its `url()` graph via {@link walkCss} to
    pick up fonts, background images, and chained `@import`s.
 4. For each `<style>` block, apply the same CSS `url()` scan and base
    resolution as the page itself.
 5. Sum the unique wire sizes via {@link wireSize}, recording
    {@link WIRE_SIZE_UNAVAILABLE} assets into `missing` instead.
 
 @param htmlPath - absolute path to the HTML file
 
 @param root - absolute dist root
 
 @returns a `PageWeight` record
 
 @example
 ```ts
 const weight = await weighPage({
   htmlPath: '/srv/dist/index.html',
   root: '/srv/dist',
 });
 ```
 */
export async function weighPage(
  {
    htmlPath,
    root,
    cache = createWeighingCache(),
  }: {
    readonly htmlPath: string;
    readonly root: string;
    readonly cache?: WeighingCache;
  },
): Promise<PageWeight> {
  /**
   Accumulator for unresolvable references, surfaced on the returned record.
   */
  const missing: string[] = [];
  /**
   Dedup set seeded with the HTML so it is not re-added via a self-reference.
   */
  const seen = new Set<string>([htmlPath,],);
  /**
   Ordered list of unique asset paths, beginning with the HTML itself.
   */
  const assets: string[] = [htmlPath,];

  /**
   Raw HTML scanned for asset references.
   */
  const htmlSource = await readText({
    absolutePath: htmlPath,
    reads: cache.textReads,
  },);
  /**
   Destructured pair so direct URLs and inline `<style>` blocks can be walked separately.
   */
  const {
    urls,
    inlineStyles,
    baseHref,
  } = extractHtmlRefs(htmlSource,);
  /**
   File whose directory relative references resolve against, or
   {@link EXTERNAL_DOCUMENT_BASE} when the page's `<base href>` points at
   another origin and every relative reference is external.
   */
  const baseFile = documentBaseFile({
    root,
    htmlPath,
    ...(baseHref === undefined ? {} : { baseHref, }),
  },);
  /**
   Whether the document's base is another origin, which makes every relative
   reference leave this site while root-absolute references stay local.
   */
  const baseIsExternal = baseFile === EXTERNAL_DOCUMENT_BASE;
  /**
   File relative references resolve against; the page itself when the base is
   external, since only root-absolute references stay local then.
   */
  const resolutionBaseFile = baseIsExternal ? htmlPath : baseFile;
  /**
   References from the page and from its inline styles, in document order.
   */
  const htmlRefs: string[] = [...urls,];
  for (const inline of inlineStyles)
    htmlRefs.push(...extractCssUrls(inline,),);
  /**
   References that can resolve under the dist root; an external document base
   keeps only root-absolute ones.
   */
  const localRefs: string[] = baseIsExternal
    ? htmlRefs.filter(function keepRootAbsolute(ref: string,): boolean {
      /**
       Trimmed reference checked for a leading slash.
       */
      const trimmedRef = ref.trim();
      return trimmedRef.startsWith('/',);
    },)
    : htmlRefs;
  for (const ref of localRefs) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each collectReference reads the running `seen` set to avoid double-counting assets already claimed by earlier stylesheets, so ordering is significant and parallel calls would race on that shared dedup state.
    await collectReference({
      ref,
      root,
      fromFile: resolutionBaseFile,
      seen,
      assets,
      missing,
      reads: cache.textReads,
    },);
  }

  /**
   Wire sizes per asset, computed in parallel; `WIRE_SIZE_UNAVAILABLE` slots are surfaced via `missing` below.
   */
  const sizes = await Promise.all(
    assets.map(function measure(asset: string,): Promise<WireSizeResult> {
      return wireSizeOnce({
        asset,
        sizes: cache.wireSizes,
      },);
    },),
  );
  /**
   Sum of every successfully measured asset, with unmeasurable assets recorded into `missing`.
   */
  const totalBytes = sizes.reduce(
    function sumNonNull(
      acc: number,
      size: number | typeof WIRE_SIZE_UNAVAILABLE,
      index: number,
    ): number {
      if (size === WIRE_SIZE_UNAVAILABLE) {
        missing.push(nonNullishOrThrow(assets[index],),);
        return acc;
      }
      return acc + size;
    },
    0,
  );

  /**
   Page path stripped of the dist root prefix so the report stays readable.
   */
  const relativePage = htmlPath.startsWith(root,)
    ? htmlPath.slice(root.length
      + 1,)
    : htmlPath;

  return {
    page: relativePage,
    totalBytes,
    resourceCount: assets.length,
    missing,
  };
}
