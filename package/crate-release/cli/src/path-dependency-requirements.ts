/**
 The versions a manifest requires of one crate it takes through a path. Cargo resolves such a dependency only when the
 crate at that path holds a version the requirement allows, so these are what a version bump of the crate can leave
 unresolvable.

 @module
 */

import {
  findDependencyTable,
  findInlineValue,
  isDependencyTableHeader,
  isTableHeader,
} from './dependency-pin-sites.ts';
import { versionKey } from './package-version.ts';
import {
  locateValue,
  skipBlanks,
  splitManifest,
} from './toml-line.ts';

/**
 Key of the folder a dependency is taken from.
 */
const pathKey = 'path';

/**
 The requirement of a dependency written as an inline table on one line, when it has a path.

 @param body - line body

 @param crateName - crate the dependency is on

 @returns the requirement, alone in a list, or none
 */
function inlineRequirement({
  body,
  crateName,
}: {
  readonly body: string;
  readonly crateName: string;
}): readonly string[] {
  /**
   Place of the inline table, when this line depends on the crate.
   */
  const table = findDependencyTable({
    body,
    crateName,
  });
  if (!table.found)
    return [];
  /**
   Where the dependency is taken from.
   */
  const path = findInlineValue({
    body,
    tableStart: table.value,
    key: pathKey,
  });
  /**
   What it requires.
   */
  const version = findInlineValue({
    body,
    tableStart: table.value,
    key: versionKey,
  });
  if ((!path.found) || (!version.found))
    return [];
  /**
   The quoted requirement.
   */
  const { value } = version.value;
  return [value];
}

/**
 The quoted value of a key on a line of a dependency table.

 @param body - line body

 @param key - key at the start of the line

 @returns the value, alone in a list, or none when the line holds another key
 */
function lineValue({
  body,
  key,
}: {
  readonly body: string;
  readonly key: string;
}): readonly string[] {
  /**
   The value, if the line is `<key> = "..."`.
   */
  const location = locateValue({
    line: body,
    from: skipBlanks({
      line: body,
      from: 0,
    }),
    key,
  });
  if (!location.found)
    return [];
  /**
   The quoted value.
   */
  const { value } = location.value;
  return [value];
}

/**
 The requirement of a dependency written as a table of its own, when it has a path.

 @param lines - the lines of the table, up to the next header

 @returns the requirement, alone in a list, or none
 */
function tableRequirement(lines: readonly string[]): readonly string[] {
  /**
   Whether the table says where the dependency is taken from.
   */
  const hasPath = lines.some(function namesAPath(body) {
    /**
     The value of the line's path key, if it has one.
     */
    const path = lineValue({
      body,
      key: pathKey,
    });
    return path.length > 0;
  });
  return hasPath
    ? lines.flatMap(function requirementOf(body) {
      return lineValue({
        body,
        key: versionKey,
      });
    })
    : [];
}

/**
 List what a manifest requires of a crate it takes through a path, in either form a dependency is written.

 @param text - manifest text

 @param crateName - crate the dependencies are on

 @returns each requirement, those of inline tables first

 @example
 ```ts
 pathDependencyRequirements({ text: 'a = { path = "../a", version = "=1.0.0" }', crateName: 'a' }); // ['=1.0.0']
 ```
 */
export function pathDependencyRequirements({
  text,
  crateName,
}: {
  readonly text: string;
  readonly crateName: string;
}): readonly string[] {
  /**
   Line bodies of the manifest.
   */
  const { bodies } = splitManifest(text);
  return [
    ...bodies.flatMap(function inlineOf(body) {
      return inlineRequirement({
        body,
        crateName,
      });
    }),
    ...bodies.flatMap(function tableOf(
      body,
      header,
    ) {
      if (!isDependencyTableHeader({
        body,
        crateName,
      }))
        return [];
      /**
       The lines after the header.
       */
      const following = bodies.slice(header + 1);
      /**
       How many of them belong to the table: the ones before the next header.
       */
      const nextHeader = following.findIndex(function isHeader(line) {
        return isTableHeader(line);
      });
      return tableRequirement(nextHeader === (-1)
        ? following
        : following.slice(
          0,
          nextHeader,
        ));
    }),
  ];
}
