/**
 The order in which a release's checksums file lists its archives.

 @module
 */

import { zipArchiveExtension, } from './constants.ts';

/**
 The archives of a release in the order its checksums file lists them: by name, or the `.tar.gz` ones by name and then the
 `.zip` ones by name. Both are the orders the shell globs of the replaced steps gave.

 @param archives - archive names

 @param checksumsByName - whether one name order covers both kinds

 @returns the names in order

 @example
 ```ts
 checksumOrder({ archives: ['b.zip', 'a.tar.gz'], checksumsByName: true });
 ```
 */
export function checksumOrder({
  archives,
  checksumsByName,
}: {
  readonly archives: readonly string[];
  readonly checksumsByName: boolean;
}): readonly string[] {
  /**
   Every name in code point order, which is the order of a glob in the runner's `C.UTF-8` locale.
   */
  const byName = archives.toSorted();
  if (checksumsByName)
    return byName;
  return [
    ...byName.filter(function isGzip(name) {
      return !name.endsWith(zipArchiveExtension);
    }),
    ...byName.filter(function isZip(name) {
      return name.endsWith(zipArchiveExtension);
    }),
  ];
}
