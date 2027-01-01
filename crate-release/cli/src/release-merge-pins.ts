/**
 The check a merge of a version bump makes on the merged tree before anything is made of it: no manifest may require
 another version of the released crate through a path, because Cargo could not resolve it. A dependent the default
 branch gained while the release ran pins the version the release left, and Git merges the two without a conflict.

 @module
 */

import {
  exactPinPrefix,
  gitProgram,
  manifestFileName,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import { pathDependencyRequirements } from './path-dependency-requirements.ts';
import { gitOutput } from './release-merge-tree.ts';
import type { RepositoryAccess } from './release-refs.ts';

/**
 Folder names whose manifests no build reads: the manifests of test fixtures, which hold what a test needs, and
 installed packages.
 */
const unbuiltFolders: ReadonlySet<string> = new Set([
  'fixtures',
  'node_modules',
]);

/**
 List the manifests of a tree that name a crate.

 @param access - repository, directory and runner

 @param tree - object name of the tree

 @param crate - crate name

 @returns their repository paths, without those below a fixtures folder

 @throws CrateReleaseError when the tree cannot be searched
 */
async function manifestsNaming({
  access,
  tree,
  crate,
}: {
  readonly access: RepositoryAccess;
  readonly tree: string;
  readonly crate: string;
}): Promise<readonly string[]> {
  /**
   How the search ended: status 1 is no match.
   */
  const result = await access.run({
    program: gitProgram,
    args: [
      'grep',
      '--name-only',
      '--fixed-strings',
      '-z',
      '-e',
      crate,
      tree,
      '--',
      `:(glob)**/${manifestFileName}`,
    ],
    cwd: access.root,
  });
  if ((result.status !== 0) && (result.status !== 1))
    throw new CrateReleaseError(`git grep of the merged tree ${tree} failed: ${result.stderr
      .trim()}`);
  return result.stdout
    .split('\0')
    .filter(function isNamed(entry) {
      return entry !== '';
    })
    .map(function pathOf(entry) {
      return entry.slice(tree.length + 1);
    })
    .filter(function isBuilt(path) {
      return !path.split('/')
        .some(function isUnbuilt(folder) {
          return unbuiltFolders.has(folder);
        });
    });
}

/**
 Refuse a merged tree in which a manifest requires another version of the released crate through a path.

 @param access - repository, directory and runner

 @param tree - object name of the merged tree

 @param crate - released crate

 @param version - released version

 @throws CrateReleaseError naming the manifests and what to do in the merge by hand

 @example
 ```ts
 await assertPinsReleasedVersion({ access, tree, crate: 'monochromatic-xml-edit', version: '0.1.3' });
 ```
 */
export async function assertPinsReleasedVersion({
  access,
  tree,
  crate,
  version,
}: {
  readonly access: RepositoryAccess;
  readonly tree: string;
  readonly crate: string;
  readonly version: string;
}): Promise<void> {
  /**
   The requirement that resolves to the released version.
   */
  const released = `${exactPinPrefix}${version}`;
  /**
   The manifests that name the crate.
   */
  const paths = await manifestsNaming({
    access,
    tree,
    crate,
  });
  /**
   Those that require an exact other version, with what they require.
   */
  const stale = (await Promise.all(paths.map(async function staleRequirements(path) {
    /**
     The manifest's text in the merged tree.
     */
    const text = await gitOutput({
      access,
      args: [
        'cat-file',
        'blob',
        `${tree}:${path}`,
      ],
    });
    return pathDependencyRequirements({
      text,
      crateName: crate,
    })
      .filter(function isAnotherVersion(requirement) {
        return requirement.startsWith(exactPinPrefix) && (requirement !== released);
      })
      .map(function named(requirement) {
        return `${path} requires "${requirement}"`;
      });
  }))).flat();
  if (stale.length > 0)
    throw new CrateReleaseError(
      `The merge would leave a dependency on ${crate} that Cargo cannot resolve: ${stale.join(', ')}. After merging by hand, set each to "${released}" and run cargo update --workspace beside each Cargo.lock that names ${crate}, in the same commit.`,
    );
}
