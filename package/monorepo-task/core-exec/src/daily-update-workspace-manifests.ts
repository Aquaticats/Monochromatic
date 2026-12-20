/**
 Reading the workspace manifests and changed paths of the daily update's own commits through Git.

 The reads are the push checks' own Git readers with `-C <repository>` added, so a manifest one run reads is that commit's
 tree and never a file another session has edited on disk.

 @module
 */

import {
  changedPathsOf,
  fileTextsOf,
  treePathsOf,
} from './ci-push-checks-git.ts';
import type { ManifestFile, } from './ci-push-checks-manifests.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 The folder every tracked manifest sits under.
 */
const MANIFEST_FOLDER = 'package/';

/**
 The file name that makes a manifest a workspace package's.
 */
const PACKAGE_MANIFEST_NAME = 'package.json';

/**
 The file name that makes a manifest a crate's.
 */
const CARGO_MANIFEST_NAME = 'Cargo.toml';

/**
 A Git runner that reads the named repository, not whichever working directory the process has.

 @param repository - absolute repository path

 @returns the runner

 @example
 ```ts
 const runner = runnerForRepository('/repo');
 ```
 */
function runnerForRepository(repository: string,): ProgramRunner {
  return function runInRepository(request,) {
    return runProgram({
      program: request.program,
      args: request.program === 'git'
        ? [
          '-C',
          repository,
          ...request.args,
        ]
        : request.args,
      input: request.input ?? '',
    },);
  };
}

/**
 Whether a path is a workspace or crate manifest under a package folder.

 @param path - repository-relative path

 @returns whether the graph reads it

 @example
 ```ts
 isPackageManifest('package/logger/core/package.json'); // true
 ```
 */
function isPackageManifest(path: string,): boolean {
  if (!path.startsWith(MANIFEST_FOLDER,)) return false;
  return path.endsWith(`/${PACKAGE_MANIFEST_NAME}`,) || path.endsWith(`/${CARGO_MANIFEST_NAME}`,);
}

/**
 Every workspace and crate manifest one commit's tree holds, with its text.

 @param repository - absolute repository path

 @param commit - the commit whose tree is read

 @returns each manifest with its text, in tree order

 @throws Error when Git cannot list the tree or read its blobs

 @example
 ```ts
 const manifests = await readManifestsAtCommit({ repository: '/repo', commit: 'c1', });
 ```
 */
export async function readManifestsAtCommit({
  repository,
  commit,
}: {
  readonly repository: string;
  readonly commit: string;
},): Promise<readonly ManifestFile[]> {
  /**
   Git reads this repository.
   */
  const runner = runnerForRepository(repository,);
  /**
   Manifest paths in the commit's tree.
   */
  const paths = (await treePathsOf({
    runner,
    commit,
  },)).filter(isPackageManifest,);
  /**
   Their texts, all from one batch read of the commit's blobs.
   */
  const texts = await fileTextsOf({
    runner,
    commit,
    paths,
  },);
  /**
   The manifests paired with their paths.
   */
  const manifests: ManifestFile[] = [];
  for (const path of paths) {
    /**
     This manifest's text, absent when Git could not read it.
     */
    const text = texts.get(path,);
    if (text === undefined) continue;
    manifests.push({
      path,
      text,
    },);
  }
  return manifests;
}

/**
 Repository-relative paths two commits differ in.

 @param repository - absolute repository path

 @param before - the earlier commit

 @param after - the later commit

 @returns each changed path once

 @throws Error when Git cannot compare the commits

 @example
 ```ts
 const paths = await changedPathsBetweenCommits({ repository: '/repo', before: 'c0', after: 'c1', });
 ```
 */
export function changedPathsBetweenCommits({
  repository,
  before,
  after,
}: {
  readonly repository: string;
  readonly before: string;
  readonly after: string;
},): Promise<readonly string[]> {
  return changedPathsOf({
    runner: runnerForRepository(repository,),
    from: before,
    to: after,
  },);
}
