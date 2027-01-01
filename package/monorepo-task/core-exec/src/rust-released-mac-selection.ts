/**
 Which path crates the released Mac programs reach at one commit, read from the commit's manifests so the Rust lint
 check selects them when the push selects any crate or changes a `Cargo.toml` or `Cargo.lock`.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs it with the runner's own Node.

 @module
 */

import { releasedMacClosureOfManifests, } from './rust-released-mac-manifests.ts';
import { RELEASE_REGISTRY_PATH, } from './rust-released-mac-programs.ts';

//region Constants

/**
 The manifest and lock names whose change can make a released program reach a crate no other change selects.
 */
const REACH_CHANGING_NAMES: ReadonlySet<string> = new Set([
  'Cargo.toml',
  'Cargo.lock',
],);

//endregion Constants

//region Reading the reach at a commit

/**
 Reads one file's text at one commit.
 */
type CommitFileReader = (request: {
  readonly commit: string;
  readonly path: string;
},) => Promise<string>;

/**
 Reads many files' texts at one commit in one answer.
 */
type CommitFilesReader = (request: {
  readonly commit: string;
  readonly paths: readonly string[];
},) => Promise<ReadonlyMap<string, string>>;

/**
 Each crate a released Mac program reaches at a commit, when the push selects a crate or changes a manifest or lock.

 @param selectedNotEmpty - whether the range already selected a crate

 @param paths - the changed paths the check reads

 @param cargoFolders - every folder the commit's tree holds a `Cargo.toml` for

 @param headCommit - the commit under test

 @param textAt - reads one file at a commit

 @param textsAt - reads many files at a commit in one answer, when it was given

 @returns each reached crate folder, or none when no run starts

 @example
 ```ts
 await releasedMacSelectionOf({ selectedNotEmpty: false, paths: [], cargoFolders, headCommit, textAt });
 ```
 */
export async function releasedMacSelectionOf({
  selectedNotEmpty,
  paths,
  cargoFolders,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly selectedNotEmpty: boolean;
  readonly paths: readonly string[];
  readonly cargoFolders: ReadonlySet<string>;
  readonly headCommit: string;
  readonly textAt: CommitFileReader;
  readonly textsAt?: CommitFilesReader;
},): Promise<readonly string[]> {
  /**
   Whether a manifest or lock changed.
   */
  const manifestOrLockChanged = paths.some(function isManifestOrLock(path: string,): boolean {
    /**
     The path's last part.
     */
    const name = path.slice(path.lastIndexOf('/',) + 1,);
    return REACH_CHANGING_NAMES.has(name,);
  },);
  if ((!selectedNotEmpty) && (!manifestOrLockChanged)) return [];
  /**
   Every crate's manifest path at the head commit.
   */
  const manifestPaths = [...cargoFolders,].map(function manifestOf(folder: string,): string {
    return `${folder}/Cargo.toml`;
  },);
  /**
   Each manifest's text at the head commit.
   */
  const manifestTexts = new Map<string, string>();
  if (textsAt === undefined) {
    for (const path of manifestPaths) {
      /**
       The manifest's text.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- a commit reader without a batch reads one file at a time.
      const text = await textAt({
        commit: headCommit,
        path,
      },);
      manifestTexts.set(
        path,
        text,
      );
    }
  }
  else {
    /**
     Each manifest's text from the batch read.
     */
    const read = await textsAt({
      commit: headCommit,
      paths: manifestPaths,
    },);
    for (const entry of read) manifestTexts.set(
      entry[0],
      entry[1],
    );
  }
  /**
   The release registry's text at the head commit.
   */
  const registryText = await textAt({
    commit: headCommit,
    path: RELEASE_REGISTRY_PATH,
  },);
  /**
   The crates the released Mac programs reach at this commit.
   */
  const reached = releasedMacClosureOfManifests({
    registryText,
    manifests: manifestPaths.map(function manifestOf(path: string,) {
      return {
        path,
        text: manifestTexts.get(path,) ?? '',
      };
    },),
  },);
  return [...reached.keys(),];
}

//endregion Reading the reach at a commit
