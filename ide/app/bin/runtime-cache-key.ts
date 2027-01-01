// The folders of the unpacked runtime cache, read as the questions the bundle checks ask of them.
// What: whether a folder name below `<cache>/monochromatic-ide/runtime/` is one build's key folder, and whether a file
// below that runtime folder is a key folder's `last-used` marker, as a path relative to the runtime folder.
// Why: each build unpacks its parsers into a folder named by a digest of its embedded files, and the application's own
// retention (src/runtime/retention.rs, `is_key`) removes only folders of that shape and nothing else. A check that
// read a folder of another shape as this build's cache would look for the parsers where they never are, and one that
// counted another build's marker file as an unpacked parser would report a cache holding files nobody wrote.
// The predicate is the shared lowercase hexadecimal reader, tested in runtime-cache-key.test.ts.
import { isHexadecimalText } from './hexadecimal-text.ts';

/**
 The number of hexadecimal digits a key folder's name is made of.
 */
const runtimeCacheKeyLength = 16;

/**
 The name of the marker file each key folder carries, whose modification time is the folder's last use.
 */
const lastUsedMarkerName = 'last-used';

/**
 The character a key folder's name and the files inside it are divided by.
 */
const pathSeparator = '/';

/**
 Whether `name` is the name of one build's key folder below the runtime cache: exactly 16 lowercase hexadecimal digits.

 What: the answer an anchored `^[0-9a-f]{16}$` pattern gave to the same name.

 
 @returns whether the name has the shape this application gives a key folder
 
 @param name - the folder name to read
 
 @internal
 */
export function isRuntimeCacheKeyFolderName(name: string): boolean {
  return isHexadecimalText({
    text: name,
    length: runtimeCacheKeyLength
  });
}

/**
 Whether `relativePath` is a key folder's `last-used` marker, as a path below the runtime folder.

 What: the answer an anchored `^[0-9a-f]{16}/last-used$` pattern gave to the same path. Every start renews the marker
 of its own key folder, so a start that unpacked anything leaves a file below the runtime folder that is neither a key
 folder's name nor one of those markers.

 
 @returns whether the path is the marker of a key folder
 
 @param relativePath - the path below the runtime folder to read
 
 @internal
 */
export function isRuntimeCacheLastUsedMarker(relativePath: string): boolean {
  /**
   The marker value.
   */
  const marker = pathSeparator + lastUsedMarkerName;
  if (!relativePath.endsWith(marker)) return false;
  /**
   The folder value.
   */
  const folder = relativePath.slice(
    0,
    -marker.length
  );
  return isRuntimeCacheKeyFolderName(folder);
}
