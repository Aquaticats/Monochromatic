/**
 The Ubuntu packages the Rust packages a run selected need before the closure check can compile them.

 Which package needs what stands in {@link RUST_CLOSURE_UBUNTU_PACKAGES} alone, so the step that installs the names and
 the list a person edits cannot disagree.

 @module
 */

import { RUST_CLOSURE_UBUNTU_PACKAGES, } from './rust-closure-ubuntu-packages.ts';

//region The packages a selection needs

/**
 Every Ubuntu package the selected package folders need, sorted and without repeats.

 @param packages - the package folders a run selected

 @param packageLibraries - the map from package folder to its Ubuntu package names

 @returns the Ubuntu package names, sorted and distinct

 @example
 ```ts
 systemLibrariesFor({ packages: ['package/music-player/desktop-app'], packageLibraries: RUST_CLOSURE_UBUNTU_PACKAGES });
 ```
 */
export function systemLibrariesFor({
  packages,
  packageLibraries = RUST_CLOSURE_UBUNTU_PACKAGES,
}: {
  readonly packages: readonly string[];
  readonly packageLibraries?: Readonly<Record<string, readonly string[]>>;
},): readonly string[] {
  /**
   Every package name any selected folder names.
   */
  const names = new Set<string>();
  for (const folder of packages) {
    for (const name of packageLibraries[folder] ?? []) names.add(name,);
  }
  return [...names,].toSorted(function byName(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

//endregion The packages a selection needs
