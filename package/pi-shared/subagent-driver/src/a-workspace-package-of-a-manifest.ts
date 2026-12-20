/**
 The workspace package one `package.json` declares, as the refresh needs it to follow a plugin's dependencies to the folders its bundle
 is built from.

 A workspace package is known by its manifest's `name` and sits in its own folder below the checkout. The dependency names it declares
 are kept as written: a name that matches another workspace package is followed, and an external package's name is not.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The manifest fields whose names are packages the workspace package reads when it is built, tested or loaded.
 */
const DEPENDENCY_FIELDS: readonly string[] = [
  'dependencies',
  'devDependencies',
  'optionalDependencies',
  'peerDependencies',
];

//endregion Constants

//region What a manifest declares

/**
 One workspace package of a checkout: its name, its folder below the checkout, and the packages its manifest names.
 */
export type WorkspacePackage = {
  /**
   The package's name, which another package's manifest spells to depend on it.
   */
  readonly name: string;

  /**
   The package's folder below the checkout, with forward slashes, which is the path prefix a changed file is matched against.
   */
  readonly folder: string;

  /**
   Every package name the manifest names in a dependency field, whether or not it is a workspace package.
   */
  readonly dependencyNames: readonly string[];
};

/**
 What parsing a manifest's text answered: the value, or nothing when the text is not JSON.
 */
type ParsedManifest =
  | {
    readonly ok: true;
    readonly value: unknown
  }
    | { readonly ok: false };

/**
 Parses a manifest text that may be no JSON at all.

 @param manifestText - the text of a `package.json`

 @returns the value, or nothing when the text is not JSON

 @example
 ```ts
 const read = parsedManifestText({ manifestText: '{}', },);
 ```
 */
function parsedManifestText({ manifestText, }: { readonly manifestText: string },): ParsedManifest {
  try {
    return {
      ok: true,
      value: JSON.parse(manifestText,) as unknown,
    };
  }
  catch (error) {
    // The plugin walk reports a manifest that is not JSON as its own line, which names the folder and the reason.
    void caughtValueText(error,);
    return { ok: false, };
  }
}

/**
 Reads what one `package.json` declares as a workspace package.

 A manifest that is not JSON, or names no package, leaves no workspace package: the plugin walk already reports an unreadable manifest
 as its own line, and a package without a name cannot be reached through another package's dependency names.

 @param folder - the package's folder below the checkout

 @param manifestText - the text of that folder's `package.json`

 @returns the workspace package, absent when the text names none

 @example
 ```ts
 const { workspacePackage } = workspacePackageOfManifest({ folder: 'package/alpha/core', manifestText, },);
 ```
 */
export function workspacePackageOfManifest({
  folder,
  manifestText,
}: {
  readonly folder: string;
  readonly manifestText: string;
},): { readonly workspacePackage?: WorkspacePackage } {
  /**
   The manifest as a value, which is anything when the text is not JSON.
   */
  const read = parsedManifestText({ manifestText, },);
  if (!read.ok) {
    return {};
  }
  /**
   The parsed manifest, which only a JSON object is read further.
   */
  const parsed = read.value;
  if (!isRecord(parsed,)) {
    return {};
  }
  /**
   The package's declared name.
   */
  const {name} = parsed;
  if (((typeof name) !== 'string') || (name.length === 0)) {
    return {};
  }
  /**
   Every dependency name with no name twice, in the order the fields and their entries were read.
   */
  const dependencyNames: string[] = [];
  for (const field of DEPENDENCY_FIELDS) {
    /**
     What that dependency field holds, which only a record contributes names from.
     */
    const declared = parsed[field];
    if (!isRecord(declared,)) {
      continue;
    }
    for (const [dependencyName, specifier] of Object.entries(declared,)) {
      if (((typeof specifier) === 'string') && (!dependencyNames.includes(dependencyName,))) {
        dependencyNames.push(dependencyName,);
      }
    }
  }
  return {
    workspacePackage: {
      name,
      folder,
      dependencyNames,
    },
  };
}

//endregion What a manifest declares
