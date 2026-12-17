/**
 Reading the dependency fields pnpm records for a workspace importer from one package manifest, as a sorted signature a lockfile
 importer block can be compared against.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from './read-pi-fields.ts';

//region Constants

/**
 The dependency fields pnpm records in a lockfile importer, in the order this module compares them.
 */
export const DEPENDENCY_SECTIONS: readonly string[] = [
  'dependencies',
  'devDependencies',
  'optionalDependencies',
];

//endregion Constants

//region Types

/**
 One dependency field of a manifest as a sorted list of names and specifiers.
 */
export type SortedDependencyEntries =
  | {
    readonly sorted: true;
    readonly entries: readonly {
      readonly name: string;
      readonly specifier: string;
    }[];
  }
    | {
      readonly sorted: false;
      readonly problem: string;
    };

/**
 What parsing one manifest's dependency fields gave: their sorted signature, or why the manifest could not be read as one.
 */
export type ManifestDependencies =
  | {
    readonly parsed: true;
    readonly signature: string;
  }
    | {
      readonly parsed: false;
      readonly problem: string;
    };

//endregion Types

//region Reading one manifest

/**
 Reads one dependency map of a manifest, sorted by name.

 @param value - the field's value in the parsed manifest

 @param section - the field's name, for the refusal

 @returns the sorted entries, or why the field is not a map of strings
 */
function sortedDependencyEntries({
  value,
  section,
}: {
  readonly value: unknown;
  readonly section: string;
}): SortedDependencyEntries {
  if (value === undefined) {
    return {
      sorted: true,
      entries: [],
    };
  }
  if (!isRecord(value,)) {
    return {
      sorted: false,
      problem: `${section} is no object`,
    };
  }
  /**
   The field's entries in name order.
   */
  const entries: {
    readonly name: string;
    readonly specifier: string;
  }[] = [];
  for (const name of Object.keys(value,)
    .toSorted()) {
    /**
     The specifier under this dependency's name.
     */
    const specifier = value[name];
    if ((typeof specifier) !== 'string') {
      return {
        sorted: false,
        problem: `${section}.${name} is no string`,
      };
    }
    entries.push({
      name,
      specifier,
    },);
  }
  return {
    sorted: true,
    entries,
  };
}

/**
 Reads the dependency fields a lockfile importer compares.

 @param manifestText - the manifest's text

 @returns their sorted signature, or why the text is no manifest

 @example
 ```ts
 const read = manifestDependenciesIn({ manifestText: '{"dependencies":{"a":"1.0.0"}}', });
 ```
 */
export function manifestDependenciesIn({ manifestText }: { readonly manifestText: string },): ManifestDependencies {
  try {
    /**
     The manifest as parsed JSON.
     */
    const parsed: unknown = JSON.parse(manifestText,);
    if (!isRecord(parsed,)) {
      return {
        parsed: false,
        problem: 'is no JSON object',
      };
    }
    /**
     One entry per compared section.
     */
    const sections: {
      readonly section: string;
      readonly entries: readonly {
        readonly name: string;
        readonly specifier: string;
      }[];
    }[] = [];
    for (const section of DEPENDENCY_SECTIONS) {
      /**
       The section's sorted entries, or its refusal.
       */
      const read = sortedDependencyEntries({
        value: parsed[section],
        section,
      },);
      if (!read.sorted) {
        return {
          parsed: false,
          problem: read.problem,
        };
      }
      sections.push({
        section,
        entries: read.entries,
      },);
    }
    return {
      parsed: true,
      signature: JSON.stringify(sections,),
    };
  }
  catch (error) {
    return {
      parsed: false,
      problem: `is not JSON: ${caughtValueText(error,)}`,
    };
  }
}

//endregion Reading one manifest
