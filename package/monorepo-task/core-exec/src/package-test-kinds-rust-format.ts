/**
 Which Rust crates nothing checks the format of. The push checks run a changed crate's `format.rust.check` target, so a
 crate without one can stay unformatted and nothing says so.

 Every crate is asked, sidecars too: a benchmark's or a fuzz target's source is formatted like any other.

 @module
 */

import { isRustCrateFolder, } from './ci-push-checks-rust-crates.ts';
import type { CargoManifest, } from './package-test-kinds-manifests.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import { FIXTURE_CATEGORY, } from './package-test-kinds-test-files.ts';

/**
 The kind an entry of the excuse list names to leave one crate without the target.
 */
export const RUST_FORMAT_EXCUSE_KIND = 'rust-format-check';

/**
 The target the push checks run by name.
 */
const FORMAT_CHECK_TARGET = 'format.rust.check';

/**
 The crates without a format check, and one crate's task file that has one, to copy from.

 A target of the right name counts only when it asks rustfmt to check: one that rewrites files always passes.
 A crate is a manifest with a package name, in a folder under `package/` that is no fixture and no test's own crate.

 @param repository - the loaded repository

 @returns the unchecked crate folders, ordered, and the path of the task file, empty when no crate has the target

 @example
 ```ts
 rustFormatChecksOf({ repository }); // { unchecked: ['package/a/b'], example: 'package/a/c/BUILD' }
 ```
 */
export function rustFormatChecksOf({ repository, }: { readonly repository: Repository; },): {
  readonly unchecked: readonly string[];
  readonly example: string;
} {
  /**
   The folders whose task file checks the format.
   */
  const checking = new Set(repository.targets
    .filter(function checksFormat(target,): boolean {
      return (target.name === FORMAT_CHECK_TARGET)
        && target.groups
          .flat()
          .includes('--check',);
    },)
    .map(function folderOf(target,): string {
      return target.folder;
    },),);
  /**
   Every crate asked, ordered.
   */
  const crates = [...repository.crates,]
    .filter(function isAsked([folder, manifest,]: readonly [
      string,
      CargoManifest,
    ],): boolean {
      return (manifest.name !== '') && isRustCrateFolder(folder,)
        && (!folder.startsWith(`package/${FIXTURE_CATEGORY}/`,));
    },)
    .map(function folderOfCrate([folder,]: readonly [
      string,
      CargoManifest,
    ],): string {
      return folder;
    },)
    .toSorted();
  /**
   The first crate that has the target.
   */
  const example = crates.find(function isChecked(folder,): boolean {
    return checking.has(folder,);
  },);
  return {
    unchecked: crates.filter(function isUnchecked(folder,): boolean {
      return !checking.has(folder,);
    },),
    example: example === undefined ? '' : `${example}/BUILD`,
  };
}
