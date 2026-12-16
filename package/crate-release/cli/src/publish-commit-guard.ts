import { registryFileName } from './constants.ts';
import type {
  CrateEntry,
  CrateRegistry,
} from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  type CompareOptions,
  comparedWatchedPaths,
} from './push-decision.ts';
import { collectWatchSet } from './push-watch.ts';
import { commitPaths } from './release-steps.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import type { WatchSet } from './watch-paths.ts';

/**
 Runs one program call to completion and reports how it ended.
 */
export type GuardRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Record every path the release of a crate depends on, for a comparison of the release commit with the commit a publish
 run is built from.

 The paths are the same ones the push command watches before it sends a release commit: the files the release commit
 changes, the crate directory, the directories whose lockfiles the release refreshed, and the path dependency closure
 of each of those crates as `cargo metadata` reports it at the checkout.

 @param root - absolute path of the repository root

 @param entry - the crate's registry entry

 @param run - runs a program call and reports its status and output

 @returns the watch set

 @throws CrateReleaseError when a closure cannot be read

 @example
 ```ts
 await watchSetForCrate({ root: '/repo', entry, run });
 ```
 */
export async function watchSetForCrate({
  root,
  entry,
  run,
}: {
  readonly root: string;
  readonly entry: CrateEntry;
  readonly run: GuardRunner;
}): Promise<WatchSet> {
  return await collectWatchSet({
    options: {
      root,
      crateDirectory: entry.crateDirectory,
      lockDirectories: entry.lockDirectories,
    },
    run,
    commitPaths: commitPaths(entry),
  });
}

/**
 Decide whether a publish run on one commit builds the crate the release checked.

 The release commit the release workflow pushed is compared with the commit the publish run is built from. Every path
 the release depends on must be identical at both, so a commit that touches only paths outside the crate's build is
 harmless, while a change to anything the release depends on refuses the publish before any job builds or publishes.

 @param options - the checkout root, repository and scratch directory

 @param releaseCommit - full object name of the release commit the release workflow pushed

 @param headCommit - full object name of the commit the publish run is built from

 @param watch - the paths the release depends on

 @param run - runs a program call and reports its status and output

 @param writeText - writes a file by absolute path

 @param print - prints one line

 @returns true when nothing the release depends on changed, or a miss that names the refusal

 @example
 ```ts
 await verifyReleaseCommit({ options, releaseCommit, headCommit, watch, run, writeText, print: console.log });
 ```
 */
export async function verifyReleaseCommit({
  options,
  releaseCommit,
  headCommit,
  watch,
  run,
  writeText,
  print,
}: {
  readonly options: CompareOptions;
  readonly releaseCommit: string;
  readonly headCommit: string;
  readonly watch: WatchSet;
  readonly run: GuardRunner;
  readonly writeText: (input: {
    readonly path: string;
    readonly text: string
  }) => Promise<void>;
  readonly print: (line: string) => void;
}): Promise<Lookup<true>> {
  /**
   The watched paths that differ between the two commits, or why the comparison cannot be trusted.
   */
  const changed = await comparedWatchedPaths({
    options,
    run,
    writeText,
    base: releaseCommit,
    head: headCommit,
    watch,
    print,
    relativeTo: {
      moving: `the commit ${headCommit}`,
      fixed: `the release commit ${releaseCommit}`
    },
  });
  if (!changed.found)
    return missingValue(changed.reason);
  if (changed.value
    .length
    > 0)
    return missingValue(
      `Paths the release depends on changed between the release commit ${releaseCommit} and ${headCommit}: ${changed.value
        .join(', ')}`,
    );
  print(`decision: none of the watched paths changed between the release commit ${releaseCommit} and ${headCommit}`);
  return foundValue(true);
}


/**
 Refuse a publish run whose checkout holds a change to a path the release depends on since the release commit.

 The release job checked and dry-ran the crate at its release commit and pushed that commit. The publish workflow is
 dispatched with the release commit's object name; this check compares it with the commit this run builds over every
 path the release depends on. A main that moved only elsewhere is harmless and the publish goes on; a change to
 anything the release depends on throws, so the detect job fails and no publish, build or release job runs.

 @param root - absolute path of the repository root

 @param registry - the registry that names the crate's paths

 @param crate - the crate the dispatch names

 @param releaseCommit - full object name of the release commit the release workflow pushed

 @param headCommit - full object name of the commit this run is built from

 @param repo - `owner/name` of the repository the API comparison reads

 @param scratchDirectory - absolute directory for the comparison's request file

 @param run - runs a program call and reports its status and output

 @param writeText - writes a file by absolute path

 @param print - prints one line

 @throws CrateReleaseError when the crate is not one the release selected, a path closure cannot be read, or a watched
 path changed between the two commits

 @example
 ```ts
 await verifyPublishCommit({ root, registry, crate: 'forbidden-strings', releaseCommit, headCommit, repo, scratchDirectory, run, writeText, print: console.log });
 ```
 */
export async function verifyPublishCommit({
  root,
  registry,
  crate,
  releaseCommit,
  headCommit,
  repo,
  scratchDirectory,
  run,
  writeText,
  print,
}: {
  readonly root: string;
  readonly registry: CrateRegistry;
  readonly crate: string;
  readonly releaseCommit: string;
  readonly headCommit: string;
  readonly repo: string;
  readonly scratchDirectory: string;
  readonly run: GuardRunner;
  readonly writeText: (input: {
    readonly path: string;
    readonly text: string
  }) => Promise<void>;
  readonly print: (line: string) => void;
}): Promise<void> {
  /**
   The crate's registry entry, because its paths define what the release depends on.
   */
  const entry = registry.get(crate);
  if (entry === undefined)
    throw new CrateReleaseError(
      `The publish dispatch names ${JSON.stringify(crate)} with RELEASE_COMMIT=${releaseCommit}, but ${registryFileName} lists no such crate.`,
    );
  /**
   Every path the release depends on, recorded from this checkout.
   */
  const watch = await watchSetForCrate({
    root,
    entry,
    run,
  });
  /**
   Whether every watched path is identical at the release commit and this run's commit, or why not.
   */
  const verdict = await verifyReleaseCommit({
    options: {
      root,
      repo,
      scratchDirectory,
    },
    releaseCommit,
    headCommit,
    watch,
    run,
    writeText,
    print,
  });
  if (!verdict.found)
    throw new CrateReleaseError(`RELEASE COMMIT REFUSED: ${verdict.reason}; nothing was built or published.`);
  print(`release commit ${releaseCommit} matches ${headCommit} over every path the release depends on`);
}
