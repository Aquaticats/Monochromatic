/**
 Which entries that leave a crate's code for another system unlinted still leave something: a crate with code for
 Windows or macOS and no Clippy target of its own for it. The push checks' Rust lint job runs Clippy for such a crate
 unless the excuse list says why not, so an entry that no longer leaves anything is refused like any other.

 Only the crates such an entry names are read.

 @module
 */

import { posix, } from 'node:path';

import {
  otherSystemLintsOf,
  type CratePlace,
} from './ci-push-checks-rust-lint-job-other-systems.ts';
import { crateLintTargetsOf, } from './ci-push-checks-rust-lint-job-targets.ts';
import type { Excuse, } from './package-test-kinds-excuses.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';
import {
  crateSourcePathsOf,
  OTHER_SYSTEMS,
  otherSystemPlacesOf,
} from './rust-code-for-other-systems.ts';

/**
 The folders and kinds the excuse list names for another system's Clippy that still leave a run out.

 @param tree - the checkout

 @param excuses - the entries of the excuse list

 @returns each as `folder` and `kind`

 @example
 ```ts
 await unlintedOtherSystemsOf({ tree, excuses });
 // [{ folder: 'package/a/b', kind: 'rust-macos-clippy' }]
 ```
 */
export async function unlintedOtherSystemsOf({
  tree,
  excuses,
}: {
  readonly tree: CheckoutTree;
  readonly excuses: readonly Excuse[];
},): Promise<readonly {
  readonly folder: string;
  readonly kind: string;
}[]> {
  /**
   The folders some entry of these kinds names.
   */
  const folders = [...new Set(excuses.filter(function isOfAnotherSystem(excuse,): boolean {
    return OTHER_SYSTEMS.some(function isKind(system,): boolean {
      return system.excuseKind === excuse.kind;
    },);
  },)
    .map(function folderOf(excuse,): string {
      return excuse.folder;
    },),),];
  return (await Promise.all(folders.map(async function unlintedOfCrate(folder,): Promise<readonly {
    readonly folder: string;
    readonly kind: string;
  }[]> {
    /**
     The crate's task file, when it has one.
     */
    const buildPath = posix.join(
      folder,
      'BUILD',
    );
    /**
     Its own sources.
     */
    const sources = crateSourcePathsOf({
      folder,
      paths: tree.paths,
    },);
    /**
     The text of each source and of the task file.
     */
    const texts = await textsOf({
      tree,
      paths: [
        ...sources,
        ...(tree.paths
          .includes(buildPath,)
          ? [buildPath,]
          : []),
      ],
    },);
    /**
     The places of its sources that hold code for another system.
     */
    const places = sources.flatMap(function placesOfSource(path,): readonly CratePlace[] {
      return otherSystemPlacesOf({ sourceText: texts.get(path,) ?? '', },)
        .map(function withPath(place,): CratePlace {
          return {
            ...place,
            path,
          };
        },);
    },);
    // With no entry given, each system the job would run Clippy for says so.
    return otherSystemLintsOf({
      folder,
      places,
      targets: crateLintTargetsOf({
        folder,
        buildText: texts.get(buildPath,) ?? '',
      },),
      excuses: [],
    },)
      .filter(function isRun(lint,): boolean {
        return lint.kind === 'run';
      },)
      .map(function entryOf(lint,): {
        readonly folder: string;
        readonly kind: string;
      } {
        return {
          folder,
          kind: lint.system
            .excuseKind,
        };
      },);
  },),))
    .flat();
}
