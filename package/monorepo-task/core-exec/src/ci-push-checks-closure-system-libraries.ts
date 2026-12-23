/**
 The Ubuntu packages the Rust packages need before the closure check can compile them.

 The map is the one place that names a package folder's system libraries, so a job step that installs them reads the
 same names the check uses. The other branch that writes the full map replaces {@link PACKAGE_SYSTEM_LIBRARIES}; this
 module keeps the known entry until it lands.

 @module
 */

//region The packages each package folder needs

/**
 The Ubuntu package names each package folder needs installed before the closure rule can compile it.

 `package/music-player/desktop-app` is the one entry measured by the owner's round of 2026-12-23: it failed on the
 runner for want of `cmake`, and its desktop build links fontconfig, ALSA, PipeWire and clang.
 */
export const PACKAGE_SYSTEM_LIBRARIES: Readonly<Record<string, readonly string[]>> = {
  'package/music-player/desktop-app': [
    'cmake',
    'libfontconfig-dev',
    'libasound2-dev',
    'libpipewire-0.3-dev',
    'libclang-dev',
  ],
};

//endregion The packages each package folder needs

//region The packages a selection needs

/**
 Every Ubuntu package the selected package folders need, sorted and without repeats.

 @param packages - the package folders a run selected

 @param packageLibraries - the map from package folder to its Ubuntu package names

 @returns the Ubuntu package names, sorted and distinct

 @example
 ```ts
 systemLibrariesFor({ packages: ['package/music-player/desktop-app'], packageLibraries: PACKAGE_SYSTEM_LIBRARIES });
 ```
 */
export function systemLibrariesFor({
  packages,
  packageLibraries = PACKAGE_SYSTEM_LIBRARIES,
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
