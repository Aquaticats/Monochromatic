/**
 The package names a lifted package may not depend on, and the path a file writes the program crate's name by.

 The plan's stand-alone test refuses a library that depends on "anything that goes into the program"
 (`doc/planning/cli-git-source-layout-target-tree.md`, "The stand-alone test"), so a lifted package's manifest may name
 neither the program's own package nor a crate the plan folds into it, and no file of it writes the program crate's name.
 Both names are read from the program's manifest and the plan's own decision, never typed here: the manifest declares the
 package, and the decision names the crates that fold.
 */
import {
  PACKAGE_NAME_PREFIX,
} from './the-crate-split-rounds-left-reading.ts';
import { packageNameOf, } from './the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts';

/**
 The character a crate name writes a hyphen with in a Rust path.
 */
const HYPHEN_IN_A_NAME = '-';

/**
 The character a Rust path writes in a crate name's place.
 */
const UNDERSCORE_IN_A_PATH = '_';

/**
 The separator a Rust path names another crate's item with.
 */
const PATH_SEPARATOR = '::';

/**
 The names a lifted package may not take, read from the program's manifest and the plan's decision.

 @param text - the program's manifest, whole

 @param folded - the crate names the plan folds into the program

 @returns the package names a lifted package may not depend on, the path a file writes the program crate's name by, and
 the program's own package name when its manifest declares one

 @example
 ```ts
 const forbidden = programPackagesIn({ text: '[package]\nname = "monochromatic-git-policy-cli"\n', folded: ['safe-file-saving'] });
 ```
 */
export function programPackagesIn({
  text,
  folded,
}: {
  readonly text: string;
  readonly folded: readonly string[];
},): {
  readonly programPackage?: string;
  readonly programCratePath?: string;
  readonly programPackages: readonly string[];
} {
  /**
   The program's own package name, which its manifest declares.
   */
  const programPackage = packageNameOf({ text, },)
    .name;
  if (programPackage === undefined)
    return { programPackages: [], };
  return {
    programPackage,
    programCratePath: `${
      programPackage.split(HYPHEN_IN_A_NAME,)
        .join(UNDERSCORE_IN_A_PATH,)
    }${PATH_SEPARATOR}`,
    programPackages: [
      programPackage,
      ...folded.map(function foldedName(one) {
        return `${PACKAGE_NAME_PREFIX}${one}`;
      },),
    ],
  };
}
