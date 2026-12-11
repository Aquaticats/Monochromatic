/**
 One path under the crate's `src/`, with the source root's folder in front of it.

 A crate whose `[lib]` and `[[bin]]` paths stand at `src/lib.rs` and `src/main.rs` has no source folder: the source root
 is `src/` itself, and every path a move builds stands directly under it. This is the one place that difference is
 spelled, so no caller writes `src//x` or `native//x`.

 This module stands apart from `bin/native-source-layout.ts` because the placement module needs this helper and the layout
 module needs the placement module's error class: a helper in the layout module would make the two import each other.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 The path of one file or folder under the crate's `src/`, with the source root in front of it.

 @param sourceFolder - the source root's path under `src/`, empty when the sources stand at `src/` itself

 @param path - the path under the source root

 @returns the path under `src/`

 @example
 ```ts
 underSourceRoot({ sourceFolder: 'native', path: 'the_lock/mod.rs' }); // 'native/the_lock/mod.rs'
 underSourceRoot({ sourceFolder: '', path: 'the_lock/mod.rs' }); // 'the_lock/mod.rs'
 ```
 */
export function underSourceRoot({
  sourceFolder,
  path,
}: {
  readonly sourceFolder: string;
  readonly path: string;
},): string {
  return sourceFolder === '' ? path : `${sourceFolder}/${path}`;
}
