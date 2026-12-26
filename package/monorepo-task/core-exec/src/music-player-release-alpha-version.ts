/**
 Loads the alpha version rule from `package/crate-release/cli` so the music-player release workflow uses the one label rule
 rather than parsing an alpha a second time.

 The workflow's step programs run right after checkout, before any dependency is installed, so the rule's package name
 resolves to nothing there. Its source file imports only sibling files, so it is loaded by its relative source path from
 `src`, and from the built bundle's folder by the corresponding relative path.

 @module
 */

import { stat, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

/**
 The shape the loaded module must provide.
 */
export type AlphaVersionRule = (version: string,) => boolean;

/**
 Candidate source addresses: from `src`, then from `dist/final/node`.
 */
const CANDIDATE_URLS: readonly URL[] = [
  new URL(
    '../../../crate-release/cli/src/crates-io-version-label.ts',
    import.meta.url,
  ),
  new URL(
    '../../../../../crate-release/cli/src/crates-io-version-label.ts',
    import.meta.url,
  ),
];

/**
 Loads the crate release label rule from the first candidate source that exists.

 @returns The module's `isAlphaVersion` predicate

 @throws {@link Error} When no candidate source exists or the loaded module has no `isAlphaVersion` function

 @example
 ```ts
 const isAlphaVersion = await loadIsAlphaVersion();
 ```
 */
export async function loadIsAlphaVersion(): Promise<AlphaVersionRule> {
  for (const url of CANDIDATE_URLS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- two candidate addresses exist, tried in order.
    if ((await stat(
      fileURLToPath(url,),
      { throwIfNoEntry: false, },
    )) === undefined)
      continue;
    /**
     What the import returned.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- only the address that exists is imported.
    const imported: unknown = await import(url.href,);
    /**
     The predicate the rule module exports.
     */
    const predicate = (typeof imported) === 'object' && imported !== null
      ? Reflect.get(
        imported,
        'isAlphaVersion',
      )
      : undefined;
    if (typeof predicate !== 'function')
      throw new Error('the shared version label module has no isAlphaVersion function',);
    return predicate as AlphaVersionRule;
  }
  throw new Error(`the shared version label rule was not found at ${CANDIDATE_URLS
    .map(function asText(url: URL,): string {
      return url.href;
    },)
    .join(', ',)}`,);
}
