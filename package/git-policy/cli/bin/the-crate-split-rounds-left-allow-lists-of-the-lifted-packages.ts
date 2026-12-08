/**
 The two layout allow lists of every lifted package, beside the crate a lift leaves its files in.

 A library the plan lifts leaves the program crate for `package/<job>/core-rust`, and the repository linter reads an
 allow list at the path the block that names it gives, taken from where the configuration file sits
 (`monochromatic-lint.config.jsonc`, the git wrapper's layout block). So a lifted package's two lists stand beside its
 crate, at `package/<job>/core-rust/layout-allow-list/file-rule.txt` and `.../folder-rule.txt`, and a round that counts a
 tolerated finding of either rule counts it wherever its file stands
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the crate":
 "A round of the command that counts a kind of defect reads the crate and the lifted packages").

 The packages read here are the plan's own decision, `layout-placement/the-libraries-the-split-lifts.json`, through
 `liftedLibrariesReadingOf`, and never a list written in this file. A package is there only when a manifest stands at
 `package/<job>/core-rust/Cargo.toml` and declares a package, which is `manifestStands` in
 `the-crate-split-rounds-left-sources.ts`: a folder of Rust files that no manifest declares is no crate a lift has left
 behind.

 A decision that cannot be read answers no package and no refusal of its own here. The rounds that read the same list,
 5, 10, 11 and 13, keep the whole command red while it cannot be read, so a line of this file that names no package
 counts nothing it could not see, and the split is still held by those lines.
 */
import { join, } from 'node:path';

import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  CORE_RUST_FOLDER,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import { manifestStands, } from './the-crate-split-rounds-left-sources.ts';

//region The two lists every lifted package owes

/**
 The folder beside a package's crate that holds its layout allow lists, at the name the program's own folder carries.
 */
const ALLOW_LIST_FOLDER = 'layout-allow-list';

/**
 The file the file-order rule's allow list is written in, at the name the program's own list carries.
 */
const FILE_RULE_LIST_FILE = 'file-rule.txt';

/**
 The file the folder-uses rule's allow list is written in.
 */
const FOLDER_RULE_LIST_FILE = 'folder-rule.txt';

/**
 The manifest every Cargo package publishes itself with.
 */
const MANIFEST_FILE = 'Cargo.toml';

//endregion The two lists every lifted package owes

//region Every lifted package that stands

/**
 One library the plan lifts whose manifest stands, with the two allow lists its crate stands beside.

 Both paths are answered, so a round of either layout rule reads the same packages once and only once, and a later line
 of the family reads the same folder without a second reading of the libraries.
 */
export type StandingLiftedPackage = {
  /**
   The library's job name, which the plan gives its package folder and its crate's name.
   */
  readonly library: string;
  /**
   Absolute path of the file-order rule's allow list of that package.
   */
  readonly fileRuleAllowList: string;
  /**
   Absolute path of the folder-uses rule's allow list of that package.
   */
  readonly folderRuleAllowList: string;
};

/**
 One library the plan lifts, with the folder its crate would stand in and whether a manifest that declares a package is
 there.
 */
type AskedPackage = {
  /**
   The library's job name.
   */
  readonly library: string;
  /**
   Absolute path of the folder its crate would stand in.
   */
  readonly packageFolder: string;
  /**
   Whether a manifest at that folder stands and declares a package.
   */
  readonly stands: boolean;
};

/**
 Every library the plan lifts whose package stands, with the two layout allow lists each owes.

 A library the plan lifts whose package folder holds no manifest that declares a package is left out: no lift has put a
 crate there, so no rule of the project is owed an allow list for it yet.

 @param context - repository root the decision and the package folders are read from

 @returns one reading per standing package, in the order the plan lifts the libraries

 @example
 ```ts
 const packages = await standingLiftedPackagesOf({ root: '/repo' });
 ```
 */
export async function standingLiftedPackagesOf(
  context: ReadingContext,
): Promise<readonly StandingLiftedPackage[]> {
  /**
   The libraries the plan lifts, in the order it lifts them, and no library when the decision cannot be read.
   */
  const { lifted, } = await liftedLibrariesReadingOf(context,);
  /**
   Each library with the folder its crate would stand in, and whether a manifest that declares a package stands there.
   */
  const asked: readonly AskedPackage[] = await Promise.all(lifted.map(async function askedOf(library) {
    /**
     The folder the library's crate stands in, which the plan gives as `package/<job>/core-rust`.
     */
    const packageFolder = join(
      context.root,
      'package',
      library,
      CORE_RUST_FOLDER,
    );
    return {
      library,
      packageFolder,
      stands: await manifestStands({ path: join(
        packageFolder,
        MANIFEST_FILE,
      ), },),
    };
  },),);
  return asked
    .filter(function stands(one) {
      return one.stands;
    },)
    .map(function listsOf(one) {
      return {
        library: one.library,
        fileRuleAllowList: join(
          one.packageFolder,
          ALLOW_LIST_FOLDER,
          FILE_RULE_LIST_FILE,
        ),
        folderRuleAllowList: join(
          one.packageFolder,
          ALLOW_LIST_FOLDER,
          FOLDER_RULE_LIST_FILE,
        ),
      };
    },);
}

//endregion Every lifted package that stands
