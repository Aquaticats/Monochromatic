/**
 The names of the files and the crate one lifted library's package is written at, read from the owner's answer of
 2026-11-15 and the plan's own spelling: `package/<job>/core-rust` for the package, `package/<job>/core-rust/Cargo.toml`
 for its manifest, `monochromatic-<job>` for its crate, and `monochromatic_<job>::` for the path a file names it by
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Which libraries are lifted").

 They stand in a file of their own because three readings ask them and none of them owns another
 (`the-crate-split-rounds-left-whether-a-library-has-left.ts`, its linter's reading, and what its package holds).
 */
import { join, } from 'node:path';

import {
  CORE_RUST_FOLDER,
  PACKAGE_NAME_PREFIX,
} from './the-crate-split-rounds-left-reading.ts';

/**
 The name of the manifest every Cargo package publishes itself with.
 */
const MANIFEST_FILE = 'Cargo.toml';

/**
 The folder a library's package sits in, under `package/<job>`.

 @param root - repository root the package folders are read from

 @param library - the library's job name, which the plan gives its package folder

 @returns absolute path of the folder the library's crate stands in

 @example
 ```ts
 const folder = libraryPackageFolderOf({ root: '/repo', library: 'safe-file-saving' });
 ```
 */
export function libraryPackageFolderOf({
  root,
  library,
}: {
  readonly root: string;
  readonly library: string;
},): string {
  return join(
    root,
    'package',
    library,
    CORE_RUST_FOLDER,
  );
}

/**
 The manifest one library publishes itself with, at the location the owner answered for on 2026-11-15.

 @param root - repository root the package folders are read from

 @param library - the library's job name, which the plan gives its package folder

 @returns absolute path of the library's own `Cargo.toml`

 @example
 ```ts
 const manifest = libraryManifestPathOf({ root: '/repo', library: 'safe-file-saving' });
 ```
 */
export function libraryManifestPathOf({
  root,
  library,
}: {
  readonly root: string;
  readonly library: string;
},): string {
  return join(
    libraryPackageFolderOf({
      root,
      library,
    },),
    MANIFEST_FILE,
  );
}

/**
 The crate name one library publishes itself under, which the plan gives as `monochromatic-<job>`.

 @param library - the library's job name, which the plan gives its package folder

 @returns the crate name the program's manifest names the library by

 @example
 ```ts
 const name = libraryCrateNameOf({ library: 'safe-file-saving' });
 ```
 */
export function libraryCrateNameOf({ library, }: {
  readonly library: string;
},): string {
  return `${PACKAGE_NAME_PREFIX}${library}`;
}

/**
 The spelling a Rust file names a library's crate by, which is the crate name with underscores.

 A crate named `monochromatic-safe-file-saving` is `monochromatic_safe_file_saving` in a Rust path, so a program file names
 the library's crate by writing that name and a `::` after it.

 @param library - the library's job name, which the plan gives its package folder

 @returns the text a program file writes to name the library's crate

 @example
 ```ts
 const written = cratePathOf({ library: 'safe-file-saving' });
 ```
 */
export function cratePathOf({ library, }: {
  readonly library: string;
},): string {
  /**
   The crate's name with the underscores Rust spells a hyphen with.
   */
  const identifier = libraryCrateNameOf({ library, },)
    .split('-',)
    .join('_',);
  return `${identifier}::`;
}
