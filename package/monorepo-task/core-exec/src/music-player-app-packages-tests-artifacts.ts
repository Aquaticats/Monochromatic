/**
 The artifact name patterns of every package in this repository that the desktop app's Cargo metadata names, for
 pruning the target directory before a cache save.

 @module
 */

import { repositoryPackageNamesOf, } from './music-player-app-packages-tests-path-packages.ts';

/**
 The artifact name patterns of every package in this repository that the app's metadata names, the app included.

 @param metadata - Parsed `cargo metadata` document

 @param repoRoot - Checkout root

 @returns The `find -name` patterns, sorted

 @throws {@link Error} When the document holds no packages list

 @example
 ```ts
 const patterns = ownArtifactPatternsOf({ metadata, repoRoot: process.cwd() });
 ```
 */
export function ownArtifactPatternsOf({
  metadata,
  repoRoot,
}: {
  readonly metadata: unknown;
  readonly repoRoot: string;
},): readonly string[] {
  /**
   The repository packages the metadata names.
   */
  const packages = repositoryPackageNamesOf({
    metadata,
    repoRoot,
  },);
  /**
   Every pattern found so far.
   */
  const patterns = new Set<string>();
  for (const packageEntry of packages) {
    for (const rawName of [
      packageEntry.name,
      ...packageEntry.targetNames,
    ]) {
      if (rawName === '')
        continue;
      for (const name of [
        rawName,
        rawName.replaceAll(
          '-',
          '_',
        ),
      ]) {
        patterns.add(`${name}-*`,);
        patterns.add(`lib${name}-*`,);
      }
      patterns.add(`${rawName}.*`,);
    }
  }
  return [...patterns,].toSorted();
}
