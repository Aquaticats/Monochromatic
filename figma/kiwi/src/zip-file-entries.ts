/**
 Drops ZIP directory entries before extraction results are keyed by name.
 
 @example
 ```ts
 fileEntriesOnly([['images/', new Uint8Array()], ['images/a.png', new Uint8Array()]]);
 ```
 */

/**
 Suffix of a ZIP directory entry name, which holds no file content.
 */
const DIRECTORY_ENTRY_SUFFIX = '/';

/**
 One entry's filename and its extracted value, as the archive records pair them.
 */
type FileEntry<T> = readonly [
  string,
  T
];

/**
 Drops directory entries, whose names end with a slash and hold no file content.
 
 @param entries - Parsed entry name and value pairs.
 
 @returns Only the file entries.
 
 @example
 ```ts
 fileEntriesOnly([['images/', new Uint8Array()], ['images/a.png', new Uint8Array()]]);
 // [['images/a.png', Uint8Array []]]
 ```
 */
export function fileEntriesOnly<T>(
  entries: readonly FileEntry<T>[],
): FileEntry<T>[] {
  return entries.filter(function isFileEntry([fileName,]: FileEntry<T>,): boolean {
    return !fileName.endsWith(DIRECTORY_ENTRY_SUFFIX,);
  },);
}
